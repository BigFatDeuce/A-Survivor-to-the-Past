//! Replays : enregistrement des choix, lecture, sauts et retour aux Classements.
use super::*;

impl Game {
    /// Replay : choix faits a ce pas hors des menus (taille d'ecran, bonus de niveau garde).
    pub(super) fn watch_tick_acts(&mut self) {
        let t = self.world.ticks;
        loop {
            let Some(w) = self.watch.as_mut() else { return };
            match w.peek_act(t).cloned() {
                Some(Act::View { x, y }) => {
                    w.take_act(t);
                    self.world.view_half = Vec2::new(x, y);
                    self.forged("ecran", Vec2::new(x, y) != SIM_HALF);
                }
                Some(Act::Fallback { o }) => {
                    w.take_act(t);
                    self.fallback = Some(o);
                    self.forged("bonus garde", !matches!(o, Offer::Heal | Offer::Rupees));
                }
                // partie d'une version d'avant : le menu reprendra ce choix a son heure (`Player::take_kind`)
                Some(_) if w.loose => {
                    w.take_act(t);
                }
                // choix d'un menu qui ne s'est pas ouvert : la partie a diverge
                Some(_) if w.rep.acts.iter().any(|(at, _)| *at < t) && w.desync.is_none() => {
                    w.desync = Some(t);
                    return;
                }
                _ => return,
            }
        }
    }

    /// Choix enregistre : au pas courant de la partie en cours d'enregistrement.
    pub(super) fn rec_act(&mut self, a: Act) {
        // coop : les choix de tous sont deja enregistres a leur pas (`Replay::team_cmds`)
        if self.coop_run() {
            return;
        }
        let t = self.world.ticks;
        if let Some(r) = &mut self.rec {
            r.push_act(t, a);
        }
    }

    /// Replay : le choix du menu ouvert a ce pas (None : pas encore, ou plus rien : la partie a diverge).
    /// `kind` : les choix de ce menu, pour une partie d'une version d'avant.
    pub(super) fn watch_act(&mut self, kind: fn(&Act) -> bool) -> Option<Act> {
        let t = self.world.ticks;
        let w = self.watch.as_mut()?;
        if w.loose {
            return w.take_kind(kind);
        }
        let a = w.take_act(t);
        if a.is_none() && w.desync.is_none() {
            w.desync = Some(t);
        }
        a
    }

    /// Replay : note un choix que le jeu n'aurait pas propose (`Player::forged`).
    pub(super) fn forged(&mut self, what: &str, yes: bool) {
        if let Some(w) = self.watch.as_mut().filter(|_| yes) {
            log::warn!("replay : choix impossible au pas {} ({what})", w.tick);
            w.forged = true;
        }
    }

    /// Replay : saut en cours (+/- 30 s, clic sur la barre).
    pub(super) fn seeking(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| w.seek.is_some())
    }

    /// Replay : saut vers le pas demande. En arriere, la partie reprend du debut ; les pas sont joues
    /// sans image ni son (SEEK_STEPS par image), les menus se choisissent aussitot.
    pub(super) fn seek_steps(&mut self, ctx: &mut Ctx) {
        let Some(w) = self.watch.as_mut() else { return };
        let Some(target) = w.seek else { return };
        if target < w.tick {
            let mut p = replay::Player::new(w.rep.clone());
            (p.speed, p.paused, p.seek) = (w.speed, w.paused, Some(target));
            self.watch = Some(p);
            self.restart(ctx);
        }
        for _ in 0..SEEK_STEPS {
            let at = self.watch.as_ref().map_or(0, |w| w.tick);
            if at >= target || self.state.frozen() || !self.step(ctx) {
                break;
            }
        }
        let Some(w) = self.watch.as_mut() else { return };
        if w.tick >= target || w.ended {
            w.seek = None;
            self.juice.clear();
            self.hud.toasts.clear();
        }
    }

    /// Debut d'une partie solo : enregistrement du replay (pas en essai, demo, test ni replay).
    pub(super) fn start_recording(&mut self) {
        let o = &self.opts;
        let skip = self.coop.is_some() || self.watch.is_some() || (o.demo && o.replay_out.is_none()) || o.scripted || o.uicheck || o.bench.is_some() || (o.god && o.replay_out.is_none()) || o.start_time > 0.0 || (!o.give.is_empty() && o.replay_out.is_none());
        self.rec = None;
        if skip {
            return;
        }
        self.rec_view = self.world.view_half;
        self.rec = Some(Replay {
            format: replay::FORMAT,
            version: title::VERSION.to_string(),
            seed: o.seed,
            map: o.map.clone(),
            character: o.character.clone(),
            skin: self.profile.skins.get(&o.character).copied(),
            aura: crate::custom::aura_id(&self.profile, &o.character).to_string(),
            // demo : aucun modificateur applique (voir `apply_mods`)
            mods: (!o.demo || o.replay_out.is_some()).then(|| self.world.mods.clone()),
            locked: self.world.locked_weapons.clone(),
            view: [self.rec_view.x, self.rec_view.y],
            reward_wait: if self.coop_run() { 0 } else { REWARD_TICKS },
            merchant_salt: self.merchant_salt,
            relics: self.active_relics().iter().map(|r| r.id.clone()).collect(),
            fallback: self.fallback,
            difficulty: Some(self.rules().difficulty),
            seals: self.rules().seals.iter().cloned().collect(),
            god: self.opts.god,
            give: self.opts.give.clone(),
            ..Default::default()
        });
    }

    /// Lance un replay ; `scores` : l'ecran des Classements (onglet, stage, joueurs) a retrouver ensuite.
    pub(super) fn start_replay(&mut self, ctx: &mut Ctx, rep: Replay, name: String, scores: (usize, usize, usize, usize)) {
        if !rep.playable(title::VERSION, self.opts.verify) || !self.content.characters.contains_key(&rep.character) || !self.stage_ids.contains(&rep.map) {
            self.sfx(ctx, "error");
            self.hub_toast = (self.lang.get("ui.replay_version").replace("{v}", &rep.version), 4.0);
            return;
        }
        // le profil regarde n'est qu'une copie (couleur du personnage de la partie) : rien n'est enregistre
        let mut copy = self.profile.clone();
        if let Some(k) = rep.skin {
            copy.skins.insert(rep.character.clone(), k);
        }
        // et l'aura de celui qui jouait
        copy.aura = rep.coop.as_ref().and_then(|c| c.heroes.first()).map_or(&rep.aura, |h| &h.aura).clone();
        copy.auras.clear();
        self.watch_back = Some(WatchBack {
            profile: std::mem::replace(&mut self.profile, copy),
            opts: self.opts.clone(),
            daily: self.daily.take(),
            fallback: self.fallback,
            scores,
            name,
        });
        // decor du stage, personnage et sa couleur : ceux de la partie
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        // coop : la couleur de l'hote (celle qu'il montrait aux autres)
        if let Some(h) = rep.coop.as_ref().and_then(|c| c.heroes.first()) {
            if let Some(d) = self.content.characters.get_mut(&h.character).filter(|d| d.skins.iter().any(|s| s.0 == h.skin)) {
                d.sprite.clone_from(&h.skin);
            }
        }
        self.opts.character = rep.character.clone();
        self.set_map(ctx, &rep.map);
        self.opts.seed = rep.seed;
        self.opts.start_time = 0.0;
        // ceux de la partie (essais --demo --replay-out) ; --replay-in les garde aussi pour les anciens fichiers
        if self.opts.replay_in.is_none() {
            self.opts.give.clear();
            self.opts.god = false;
        }
        self.opts.god |= rep.god || replay::loose(&rep.version, title::VERSION);
        if !rep.give.is_empty() {
            self.opts.give.clone_from(&rep.give);
        }
        self.build_view = None;
        self.run_open = false;
        replay::set_watching(true);
        self.watch = Some(replay::Player::new(rep));
        log::info!("replay : lecture");
        self.restart(ctx);
    }

    /// Fin du replay : le spectateur retrouve son profil et les Classements.
    pub(super) fn exit_replay(&mut self, ctx: &mut Ctx) {
        if let Some(w) = self.watch.as_ref().filter(|_| self.opts.replay_in.is_some()) {
            log::info!("replay : arrete au pas {} sur {}, ecart {:?}, empreinte {:x}, score {}", w.tick, w.rep.ticks(), w.desync, self.world.checksum(), self.world.player.kills);
            // --verify : une victoire sur Ganon passe par la fin du jeu, pas par la fin du replay
            if self.opts.verify {
                println!("{}", self.verify_report());
            }
            ctx.quit();
        }
        let Some(b) = self.watch_back.take() else { return };
        self.watch = None;
        self.rec = None;
        // replay de coop : ses heros et les regles de son hote ne restent pas
        self.coop_rules = None;
        self.others_vis.clear();
        self.coop_names.clear();
        self.coop_auras.clear();
        self.coop_seals.clear();
        self.coop_chars.clear();
        self.profile = b.profile;
        self.opts = b.opts;
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        let map = self.opts.map.clone();
        self.set_map(ctx, &map);
        self.fallback = b.fallback;
        self.pending_unlocks.clear();
        self.run_open = false;
        replay::set_watching(false);
        self.quit_to_title(ctx);
        self.daily = b.daily;
        let (tab, sel, stage, players) = b.scores;
        self.state = if tab == BACK_TO_TITLE { State::Title { sel } } else { State::Scores { tab, sel, stage, players } };
    }

    /// Replay demande au serveur : arrive, il se lance (`self.watch`).
    pub(super) fn poll_replay(&mut self, ctx: &mut Ctx) {
        let Some(r) = self.online.replay.take() else { return };
        let Some((name, back)) = self.replay_wait.take() else { return };
        // serveur injoignable, ou replay absent (efface, illisible)
        let offline = r.as_ref().is_err_and(|e| !e.starts_with("HTTP 4"));
        match r.ok().and_then(|t| Replay::from_text(&t.data)) {
            Some(rep) => {
                self.hub_toast.1 = 0.0;
                self.start_replay(ctx, rep, name, back);
            }
            None => {
                self.sfx(ctx, "error");
                self.toast(if offline { "ui.net.offline" } else { "ui.replay_missing" });
            }
        }
    }
}
