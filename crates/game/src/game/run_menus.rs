//! Menus d'une partie : niveau, coffre, recompense, pause, mort, victoire, et lecteur de replay.
use super::*;

impl Game {
    /// Replay en lecture : lecteur, et essais `--replay-in` / `--verify`. None : la suite est deja posee.
    pub(super) fn update_watch(&mut self, ctx: &mut Ctx, nav: &NavIn, pause: bool) -> Option<State> {
        let view = ctx.view;
        let next = {
            let w = self.watch.as_mut()?;
            if self.opts.replay_in.is_some() {
                w.speed = replay::SPEEDS.len() - 1;
                // les sauts doivent retomber sur la meme partie : en avant au 1/5, en arriere aux 3/4
                let n = w.rep.ticks();
                if self.opts.verify {
                    // --verify : la partie d'un trait, sans saut
                    // et son rythme minute par minute (journal), pour comparer une vraie partie aux simulations (`soak_pace`)
                    let g = &self.world;
                    let minute = (g.time / 60.0) as u32;
                    if minute as i32 > self.seek_test as i32 {
                        self.seek_test = minute as _;
                        let own = |id: u16, l: u32| format!("{} {l}", g.content.weapon_ids[id as usize]);
                        let arms: Vec<String> = g.weapons.iter().map(|s| own(s.id, s.level)).collect();
                        let items: Vec<String> = g.passives.iter().map(|s| format!("{} {}", g.content.passive_ids[s.id as usize], s.level)).collect();
                        log::info!("rythme {minute} min : niveau {}, {} ennemis vaincus, recharge x{:.2} | {} | {}", g.player.level, g.player.kills, g.player.stats.cooldown, arms.join(", "), items.join(", "));
                    }
                } else if self.seek_test == 0 && w.tick >= n / 5 {
                    w.seek_to(n / 2);
                    self.seek_test = 1;
                } else if self.seek_test == 1 && w.seek.is_none() && w.tick >= n * 3 / 4 {
                    w.seek_to(n / 4);
                    self.seek_test = 2;
                    log::info!("replay : saut en arriere du pas {} au pas {}", w.tick, n / 4);
                }
                if w.ended && self.opts.verify {
                    ctx.quit();
                    println!("{}", self.verify_report());
                    return None;
                } else if w.ended {
                    log::info!(
                        "replay : rejoue {} pas, ecart {:?}, empreinte {:x}, score {}",
                        w.tick,
                        w.desync,
                        self.world.checksum(),
                        self.world.player.kills
                    );
                    ctx.quit();
                }
            }
            match crate::replayui::input(nav, view, pause, w) {
                crate::replayui::Action::Quit => {
                    self.sfx(ctx, "confirm");
                    self.exit_replay(ctx);
                    return None;
                }
                crate::replayui::Action::Changed => self.sfx(ctx, "cursor"),
                crate::replayui::Action::None => {}
            }
            State::Playing
        };
        Some(next)
    }

    /// Menu de l'ecran de victoire : celui du spectateur pendant un replay.
    pub(super) fn victory_items(&self) -> Vec<&'static str> {
        if self.watch.is_some() { menus::WATCH_END.to_vec() } else { stages::victory_items(self.next_stage().is_some()) }
    }

    /// Ecran de fin d'un replay (`menus::WATCH_END`) : revoir (le saut se fait dans `replay_ahead`), ou quitter (faux).
    fn watch_pick(&mut self, ctx: &mut Ctx, nav: &NavIn, pick: Option<usize>) -> bool {
        if nav.back || pick == Some(0) {
            self.sfx(ctx, "confirm");
            self.exit_replay(ctx);
            return false;
        }
        if pick.is_some() || nav.jump_back {
            self.sfx(ctx, "confirm");
            if let Some(w) = self.watch.as_mut() {
                if pick == Some(1) { w.seek_to(0) } else { w.jump(-crate::replayui::JUMP) }
            }
        }
        true
    }

    /// Stage gagne. None : la suite est deja posee.
    pub(super) fn update_victory(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32, mut sel: usize) -> Option<State> {
        let view = ctx.view;
        let next = {
            let mut t = t + dt;
            if t - dt < 0.0 {
                // 1.4.0 : avis de recherche tamponne avant l'ecran de victoire (une touche le passe)
                let hit = chars::CAPTURE_STAMP - chars::CAPTURE_LEN;
                if t - dt < hit && t >= hit {
                    self.sfx(ctx, "hammer");
                    self.sfx(ctx, "rupee");
                }
                if t < 0.0 && t - dt > 0.4 - chars::CAPTURE_LEN && (nav.confirm || nav.click) {
                    t = 0.0;
                }
                if t >= 0.0 {
                    t = 0.0;
                    self.caught = None;
                }
            }
            let next = self.next_stage();
            let items = self.victory_items();
            // Boss Rush : le chrono defile d'abord (un appui va droit au temps)
            if let Some(e) = self.rush_end.clone().filter(|_| t >= 0.0) {
                if t < crate::rush::SET - 0.05 && t > 0.5 && (nav.confirm || nav.click) {
                    t = crate::rush::SET - 0.01;
                }
                for (s, g, r) in crate::rush::sounds(&e, t - dt, t) {
                    self.sfx_scene(ctx, s, g, r);
                }
            }
            if t <= if self.rush_end.is_some() { crate::rush::LOCK } else { stages::VICTORY_LOCK } {
                State::Victory { t, sel }
            } else {
                let (pick, moved) = stages::input_victory(nav, view, items.len(), &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick.map(|k| items[k]) {
                    _ if self.watch.is_some() => return self.watch_pick(ctx, nav, pick).then_some(State::Victory { t, sel }),
                    Some("ui.next_stage") => {
                        self.sfx(ctx, "confirm");
                        self.daily = None;
                        if let Some(id) = next {
                            self.set_map(ctx, &id);
                        }
                        self.restart(ctx);
                        return None;
                    }
                    Some("ui.stage_select") if self.coop.is_some() => {
                        self.sfx(ctx, "confirm");
                        self.coop_back_to_lobby(ctx);
                        return None;
                    }
                    Some("ui.stage_select") => {
                        self.sfx(ctx, "confirm");
                        self.quit_to_title(ctx);
                        let k = stages::suggested(&self.select_ids(), &self.profile);
                        State::StageSelect { sel: k }
                    }
                    Some("ui.world_board") => {
                        self.sfx(ctx, "confirm");
                        self.run_board(ctx);
                        return None;
                    }
                    Some(_) => {
                        self.sfx(ctx, "confirm");
                        self.coop_close();
                        self.quit_to_title(ctx);
                        return None;
                    }
                    None => State::Victory { t, sel },
                }
            }
        };
        Some(next)
    }

    /// Pause. None : la suite est deja posee.
    pub(super) fn update_paused(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> Option<State> {
        let view = ctx.view;
        let next = {
            let (pick, moved) = menus::input_pause(nav, view, &mut sel, self.fallback.is_some());
            if moved {
                self.sfx(ctx, "cursor");
            }
            match pick {
                _ if nav.back => {
                    self.sfx(ctx, "unpause");
                    self.resume(ctx);
                    return None;
                }
                Some(0) => {
                    self.sfx(ctx, "unpause");
                    self.resume(ctx);
                    return None;
                }
                Some(1) => {
                    self.sfx(ctx, "confirm");
                    self.settings.fullscreen = ctx.fullscreen;
                    State::Options { sel: 0, from_title: false }
                }
                // coop : pas de nouvelle partie seul
                Some(2) if self.coop_run() || self.quest.is_some() => {
                    self.sfx(ctx, "error");
                    State::Paused { sel }
                }
                Some(k @ (2 | 3)) => {
                    self.sfx(ctx, "dialog_open");
                    State::QuitAsk { item: k, sel: 0 }
                }
                // bonus de niveau garde : Fee <-> Rubis
                Some(_) => {
                    let o = if self.fallback == Some(Offer::Heal) { Offer::Rupees } else { Offer::Heal };
                    self.fallback = Some(o);
                    self.rec_act(Act::Fallback { o });
                    self.sfx(ctx, "confirm");
                    State::Paused { sel }
                }
                None => State::Paused { sel },
            }
        };
        Some(next)
    }

    /// « Vraiment quitter ? » None : la suite est deja posee.
    pub(super) fn update_quit_ask(&mut self, ctx: &mut Ctx, nav: &NavIn, item: usize, mut sel: usize) -> Option<State> {
        let view = ctx.view;
        let next = {
            let (pick, moved) = menus::input_quit_ask(nav, view, &mut sel);
            if moved {
                self.sfx(ctx, "cursor");
            }
            match pick {
                _ if nav.back => {
                    self.sfx(ctx, "confirm");
                    State::Paused { sel: item }
                }
                Some(1) if item == 2 => {
                    // personnages debloques pendant la partie : montres avant la nouvelle partie
                    let root = ctx.root.clone();
                    self.commit_run(&root, false);
                    self.collect_unlocks();
                    if self.pending_unlocks.is_empty() {
                        self.restart(ctx);
                    } else {
                        let items = std::mem::take(&mut self.pending_unlocks);
                        self.state = State::Unlocks { items, t: 0.0, next: menus::AfterUnlock::Restart };
                    }
                    return None;
                }
                Some(1) => {
                    self.sfx(ctx, "confirm");
                    // coop : quitter la partie, c'est quitter la salle
                    self.coop_close();
                    self.quit_to_title(ctx);
                    return None;
                }
                Some(_) => {
                    self.sfx(ctx, "confirm");
                    State::Paused { sel: item }
                }
                None => State::QuitAsk { item, sel },
            }
        };
        Some(next)
    }

    /// Montee de niveau : cartes, relance, passe. None : la suite est deja posee.
    pub(super) fn update_level_up(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, mut offers: Vec<Offer>, mut sel: usize, t: f32) -> Option<State> {
        let view = ctx.view;
        let next = {
            let t = t + dt;
            // 1.5.2 : soin ou rubis : rien a relancer ni a passer (les replays d'avant l'ont pu)
            let free = self.watch.is_some() || !menus::only_fallback(&offers);
            let avail = [free && self.world.mods.rerolls > 0, free && self.world.mods.skips > 0];
            let (mut pick, moved) = menus::input_levelup_ex(nav, view, offers.len(), &mut sel, t, avail);
            if moved {
                self.sfx(ctx, "cursor");
            }
            if self.opts.demo && t > 1.2 {
                pick = Some(match self.chaos(offers.len() + 2) {
                    Some(0) if avail[0] => menus::LevelPick::Reroll,
                    Some(1) if avail[1] => menus::LevelPick::Skip,
                    Some(k) => menus::LevelPick::Card(k % offers.len()),
                    None => menus::LevelPick::Card(0),
                });
            }
            // replay : le choix enregistre, une fois l'ecran montre (version d'avant : s'il est encore possible)
            if let Some(loose) = self.watch.as_ref().map(|w| w.loose) {
                pick = None;
                if t > WATCH_MENU || self.seeking() {
                    pick = match self.watch_act(|a| matches!(a, Act::Level { .. })) {
                        Some(Act::Level { a: LevelAct::Reroll }) => {
                            self.forged("relance", !avail[0]);
                            Some(menus::LevelPick::Reroll)
                        }
                        Some(Act::Level { a: LevelAct::Skip }) => {
                            self.forged("passe", !avail[1]);
                            Some(menus::LevelPick::Skip)
                        }
                        Some(Act::Level { a: LevelAct::Card(o) }) if !loose || self.world.can_take(o) => {
                            self.forged("carte", !offers.contains(&o));
                            let k = offers.iter().position(|&x| x == o).unwrap_or_else(|| {
                                offers[0] = o;
                                0
                            });
                            sel = k;
                            Some(menus::LevelPick::Card(k))
                        }
                        _ => Some(menus::LevelPick::Card(0)),
                    };
                }
            }
            match pick {
                // Relancer : de nouveaux choix (les cartes rentrent a nouveau)
                Some(menus::LevelPick::Reroll) => {
                    self.rec_act(Act::Level { a: LevelAct::Reroll });
                    self.world.mods.rerolls = self.world.mods.rerolls.saturating_sub(1);
                    self.coop_rerolls += 1;
                    self.sfx(ctx, "reroll");
                    let offers = self.levelup_offers(ctx);
                    let sel = if self.world.mods.rerolls > 0 { sel } else { 0 };
                    State::LevelUp { offers, sel, t: 0.15 }
                }
                // Passer : le niveau est consomme, sans rien en echange
                Some(menus::LevelPick::Skip) => {
                    self.rec_act(Act::Level { a: LevelAct::Skip });
                    self.world.mods.skips = self.world.mods.skips.saturating_sub(1);
                    self.take_level(None);
                    self.sfx(ctx, "skip");
                    self.resume(ctx);
                    return None;
                }
                Some(menus::LevelPick::Card(k)) => {
                    // choix important (fusion possible, ou niveau maximal atteint) : petite fanfare
                    // joyeuse ; choix ordinaire : aucun son (seulement l'eclair)
                    let info = menus::offer_info(&self.world, &self.vis, &self.lang, offers[k]);
                    let big = info.evo.iter().any(|e| e.2) || (info.max > 1 && info.level >= info.max);
                    // fusion choisie : meme mise en scene que dans un coffre
                    let from = match offers[k] {
                        Offer::Evolve(into) => self.world.evolution_choices_all().into_iter().find(|e| e.1 == into).map(|e| (self.world.weapons[e.0].id, into)),
                        _ => None,
                    };
                    self.rec_act(Act::Level { a: LevelAct::Card(offers[k]) });
                    self.take_level(Some(offers[k]));
                    if matches!(offers[k], Offer::Heal | Offer::Rupees) {
                        self.fallback = Some(offers[k]);
                    }
                    if let Some(evo) = from {
                        self.state = State::Chest { reward: ChestReward { evolution: Some(evo), upgrades: Vec::new() }, big: false, t: 0.0 };
                        return None;
                    }
                    if big {
                        self.sfx(ctx, "pick_big");
                    }
                    self.juice.flash([1.0, 1.0, 1.0, 0.25], 0.12);
                    self.resume(ctx);
                    // niveaux a la suite : l'ecran suivant arrive sans nouveau fondu, attente raccourcie
                    if let State::LevelUp { t, .. } = &mut self.state {
                        *t = 0.15;
                    }
                    return None;
                }
                None => State::LevelUp { offers, sel, t },
            }
        };
        Some(next)
    }

    /// Champion vaincu : recompense au choix. None : la suite est deja posee.
    pub(super) fn update_reward(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, mut offers: Vec<Reward>, mut sel: usize, t: f32) -> Option<State> {
        let view = ctx.view;
        let next = {
            let t = t + dt;
            let (mut pick, moved) = menus::input_levelup(nav, view, offers.len(), &mut sel, t);
            if moved {
                self.sfx(ctx, "cursor");
            }
            // demo : la carte choisie (la premiere ; --menu reward : la relique)
            if self.opts.demo && t > 1.2 {
                pick = Some(self.chaos(offers.len()).unwrap_or(sel));
            }
            // replay : la recompense prise (tiree avec le profil du joueur : mise a sa place si absente)
            if let Some(loose) = self.watch.as_ref().map(|w| w.loose) {
                pick = None;
                if t > WATCH_MENU || self.seeking() {
                    let r = match self.watch_act(|a| matches!(a, Act::Reward { .. })) {
                        Some(Act::Reward { r }) if !loose || reward::possible(&self.world, &self.meta, &self.run_relics, r) => r,
                        _ => offers[0],
                    };
                    let daily = self.daily.is_some() && matches!(r, Reward::Relic(_));
                    self.forged("recompense", daily || !reward::possible(&self.world, &self.meta, &self.run_relics, r));
                    let k = offers.iter().position(|&x| x == r).unwrap_or_else(|| {
                        offers[0] = r;
                        0
                    });
                    sel = k;
                    pick = Some(k);
                }
            }
            match pick {
                Some(k) => {
                    self.rec_act(Act::Reward { r: offers[k] });
                    if let Some(id) = reward::apply(&mut self.world, &self.meta, offers[k]) {
                        self.run_relics.push(id);
                        self.hud.relics = self.relic_icons(&ctx.atlas);
                    }
                    self.world.pending_rewards = self.world.pending_rewards.saturating_sub(1);
                    self.sfx(ctx, "pick_big");
                    self.juice.flash([1.0, 0.85, 1.0, 0.3], 0.15);
                    self.resume(ctx);
                    return None;
                }
                None => State::Reward { offers, sel, t },
            }
        };
        Some(next)
    }

    /// Choix de l'arme qui evolue.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_evo_choice(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, options: Vec<(usize, u16)>, big: bool, mut sel: usize, t: f32) -> State {
        let view = ctx.view;
        let t = t + dt;
        let (mut pick, moved) = menus::input_levelup(nav, view, options.len(), &mut sel, t);
        if moved {
            self.sfx(ctx, "cursor");
        }
        if self.opts.demo && t > 1.2 {
            pick = Some(self.chaos(options.len()).unwrap_or(0));
        }
        if self.watch.is_some() {
            pick = None;
            if t > WATCH_MENU || self.seeking() {
                let w = match self.watch_act(|a| matches!(a, Act::Evo { .. })) {
                    Some(Act::Evo { w }) => w,
                    _ => options[0].0,
                };
                let k = options.iter().position(|o| o.0 == w).unwrap_or(0);
                sel = k;
                pick = Some(k);
            }
        }
        match pick {
            Some(k) => {
                self.rec_act(Act::Evo { w: options[k].0 });
                self.sfx(ctx, "pick_big");
                let reward = self.take_chest(big, Some(options[k].0));
                State::Chest { reward, big, t: 0.0 }
            }
            None => State::EvoChoice { options, big, sel, t },
        }
    }

    /// Personnages et armes debloques, un par un. None : la suite est deja posee.
    pub(super) fn update_unlocks(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, mut items: Vec<menus::Unlock>, t: f32, next: menus::AfterUnlock) -> Option<State> {
        let view = ctx.view;
        let next = {
            let t2 = t + dt;
            // page affichee : les premiers ; les autres attendent la page suivante
            let n = items.len().min(menus::unlocks_per_page(view));
            // pages pleines : un son sur deux ou trois, pas une rafale
            let every = (0.3 / menus::unlock_gap(n)).ceil() as usize;
            for (i, it) in items[..n].iter().enumerate() {
                let ti = menus::unlock_at(i, n);
                if t < ti && t2 >= ti && i % every == 0 {
                    self.sfx(ctx, if matches!(it, menus::Unlock::Char(_)) { "char_unlock" } else { "weapon_unlock" });
                }
            }
            let done = menus::unlocks_done(n);
            let pressed = (nav.confirm || nav.click) && t2 > menus::UNLOCK_LOCK;
            if pressed && t2 < done {
                // appui pendant l'animation : tout apparait d'un coup (puis courte attente)
                State::Unlocks { items, t: done, next }
            } else if (pressed && t2 >= done + menus::UNLOCK_SETTLE) || (self.opts.demo && t2 > done + 1.0) {
                if items.len() > n {
                    self.sfx(ctx, "cursor");
                    items.drain(..n);
                    State::Unlocks { items, t: 0.0, next }
                } else {
                    self.sfx(ctx, "confirm");
                    match next {
                        menus::AfterUnlock::Victory => State::Victory { t: self.victory_t0(), sel: 0 },
                        menus::AfterUnlock::Dead => State::Dead { t: 0.0, sel: 0 },
                        menus::AfterUnlock::Title => self.home(),
                        menus::AfterUnlock::Glade => {
                            self.enter_glade(ctx);
                            return None;
                        }
                        menus::AfterUnlock::Restart => {
                            self.restart(ctx);
                            return None;
                        }
                    }
                }
            } else {
                State::Unlocks { items, t: t2, next }
            }
        };
        Some(next)
    }

    /// Coffre ouvert. None : la suite est deja posee.
    pub(super) fn update_chest(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, reward: ChestReward, big: bool, t: f32) -> Option<State> {
        let next = {
            let t2 = t + dt;
            let evo = reward.evolution;
            for c in chest::cues(&reward, big, t, t2) {
                match c {
                    chest::Cue::Sound(s, gain, pitch) => self.sfx_p(ctx, s, gain, pitch),
                    chest::Cue::Shake(power, secs) => self.rumble(ctx, power, secs),
                }
            }
            let done = chest::done(&reward, big);
            let press = nav.confirm || nav.click;
            // coffre de boss : un appui pendant la scene en montre la fin
            if let Some(t) = chest::skip(&reward, big, t2).filter(|_| press) {
                return Some(State::Chest { reward, big, t });
            }
            let go = t2 >= done && (press || ((self.opts.demo || self.watch.is_some()) && t2 > done + 0.5) || self.seeking());
            if go {
                self.sfx(ctx, "confirm");
                if let Some((_, into)) = evo {
                    // retour en jeu : l'arme evoluee eclate autour de Link, sa case brille
                    let pp = self.world.player.pos - Vec2::new(0.0, 8.0);
                    for k in 0..3 {
                        self.juice.ring(pp, 4.0 + k as f32 * 8.0, 60.0 + k as f32 * 30.0, 0.5 + k as f32 * 0.15, if k == 1 { GOLD } else { rgb(255, 130, 240) });
                    }
                    self.juice.debris(pp, Vec2::ZERO, 30, rgb(255, 130, 240), 170.0, true);
                    self.hud.evo_flash = Some((into, 3.0));
                    self.juice.fused += self.world.fusion_gain();
                }
                self.resume(ctx);
                return None;
            }
            State::Chest { reward, big, t: t2 }
        };
        Some(next)
    }

    /// Partie perdue. None : la suite est deja posee.
    pub(super) fn update_dead(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32, mut sel: usize) -> Option<State> {
        let view = ctx.view;
        let next = {
            let t = t + dt;
            if t <= menus::DEAD_LOCK {
                State::Dead { t, sel }
            } else {
                let (pick, moved) = menus::input_dead(nav, view, &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    _ if self.watch.is_some() => return self.watch_pick(ctx, nav, pick).then_some(State::Dead { t, sel }),
                    Some(0) => {
                        self.sfx(ctx, "confirm");
                        self.coop_close();
                        self.quit_to_title(ctx);
                        return None;
                    }
                    // coop : retour au salon, pour la partie suivante
                    Some(1) if self.coop.is_some() => {
                        self.sfx(ctx, "confirm");
                        self.coop_back_to_lobby(ctx);
                        return None;
                    }
                    Some(1) => {
                        self.sfx(ctx, "confirm");
                        self.restart(ctx);
                        return None;
                    }
                    Some(_) => {
                        self.sfx(ctx, "confirm");
                        self.run_board(ctx);
                        return None;
                    }
                    None => State::Dead { t, sel },
                }
            }
        };
        Some(next)
    }
}
