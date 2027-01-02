//! Fin d'une partie : comptes, score, records, deblocages, et bilan de `--verify`.
use super::*;

/// Rubis de la partie qui comptent dans le score : la bourse a la fin ; coop : la mieux remplie (tous ramassent pareil).
/// 1.6.1 : avec la part donnee par ses fusions.
fn purse(w: &World) -> (u32, u32) {
    std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| (p.rupees, p.fused.min(p.rupees))).max().unwrap_or((0, 0))
}

/// 1.6.1 : quarts d'ennemi donnes par la jauge de combo ; coop : a toute l'equipe, comme les ennemis vaincus.
fn combo(w: &World) -> u32 {
    std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.combo).sum()
}

impl Game {
    /// Navigateur et Android : aucun evenement de fermeture n'arrive au jeu (onglet ferme, appli tuee
    /// en arriere-plan). Le profil est donc
    /// enregistre comme si la partie etait abandonnee maintenant (toutes les 10 s et quand la page
    /// perd le focus), sans toucher au profil en memoire : la vraie fin de partie l'ecrase ensuite.
    pub(super) fn save_run_checkpoint(&mut self, ctx: &Ctx) {
        if !self.run_open || self.opts.scripted {
            return;
        }
        let keep = (self.profile.clone(), self.last_score, std::mem::take(&mut self.last_chars));
        self.checkpointing = true;
        self.commit_run(&ctx.root, false);
        self.checkpointing = false;
        (self.profile, self.last_score, self.last_chars) = keep;
        self.run_open = true;
    }

    /// Deblocages de la partie qui vient de finir : personnages puis armes.
    pub(super) fn collect_unlocks(&mut self) {
        // 0.6.5 : des centaines de personnages, plusieurs seuils parfois franchis d'un coup : tous
        // montres, page apres page (menus::unlocks_per_page)
        let mut items: Vec<menus::Unlock> = self.last_chars.iter().cloned().map(menus::Unlock::Char).collect();
        items.extend(self.run_new_weapons.drain(..).map(menus::Unlock::Weapon));
        self.pending_unlocks = items;
    }

    /// 1.4.1 : bilan de `--verify` (verificateur des scores) : la partie rejouee, son score recalcule comme
    /// `commit_run` (solo) avec la difficulte et les Sceaux du replay, et si ses modificateurs d'ennemis sont
    /// bien ceux de cette difficulte et de ces Sceaux (`mods_ok`).
    pub(super) fn verify_report(&self) -> String {
        let w = &self.world;
        let Some(p) = self.watch.as_ref() else {
            return "{}".into();
        };
        let rep = &p.rep;
        let rules = self.watched_rules(rep);
        let want = self.meta.run_mods(&rules);
        let quest = rep.mods.as_ref().and_then(|m| m.quest.as_ref());
        // Master Quest : compares par `quest::possible`
        let mods_ok = quest.is_some() || rep.mods.as_ref().is_some_and(|m| {
            let same = |a: f32, b: f32| (a - b).abs() < 1e-4;
            same(m.enemy_hp, want.enemy_hp)
                && same(m.enemy_damage, want.enemy_damage)
                && same(m.enemy_speed, want.enemy_speed)
                && same(m.spawn_rate, want.spawn_rate)
                && same(m.spawn_ramp, want.spawn_ramp)
                && same(m.xp_rate, want.xp_rate)
                && same(m.seal_growth, want.seal_growth)
                && m.slots_off == want.slots_off
                && same(m.boss_tempo, want.boss_tempo)
        });
        // 1.5.1 : personnage modifie avec les lots et les armes du jeu, dans toute l'equipe
        let heroes: Vec<&sim::mods::RunMods> = rep.mods.iter().chain(rep.coop.iter().flat_map(|c| c.heroes.iter().map(|h| &h.mods))).collect();
        let custom_ok = heroes.iter().all(|m| crate::custom::possible(&self.content, &self.meta, m));
        // 1.4.5 : partie qu'un joueur a pu faire : ni essai (--god, --give), ni progression ou choix ecrits a la main
        // shortcut: en coop, les choix (`team_cmds`) ne sont pas compares aux tirages ; a faire si des equipes trichent
        let progress = match &rep.coop {
            Some(c) => c.heroes.iter().all(|h| self.meta.mods_possible(&h.mods, &rules.seals, None)) && c.heroes.first().map(|h| &h.mods) == rep.mods.as_ref(),
            // Master Quest : ses regles a elle
            None if quest.is_some() => {
                rep.mods.as_ref().is_some_and(|m| crate::quest::possible(&self.content, &self.meta, m, &rep.relics)) && rep.reward_wait == REWARD_TICKS && Vec2::from(rep.view) == SIM_HALF && rep.fallback.is_none()
            }
            None => {
                // 1.5.0 : sur le premier stage, une fee de plus que la boutique (celle des debutants)
                let helper = (self.stage_ids.first() == Some(&rep.map)) as u32;
                let m = rep.mods.clone().map(|m| sim::mods::RunMods { revives: m.revives.saturating_sub(helper), ..m });
                m.is_some_and(|m| self.meta.mods_possible(&m, &rules.seals, Some(&rep.relics)))
                    && rep.reward_wait == REWARD_TICKS
                    && Vec2::from(rep.view) == SIM_HALF
                    && rep.fallback.is_none()
            }
        };
        let fair = !rep.god && rep.give.is_empty() && !p.forged && progress && custom_ok;
        let falls: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.falls).sum();
        // coop : ennemis de toute l'equipe, regles de l'hote (comme `commit_run`)
        let kills: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.kills).sum();
        let mult = self.meta.score_mult(&rules);
        // Boss Rush : un temps (mort de Ganon), seulement pour une victoire
        let rush = rep.map == stages::RUSH;
        let time = if rush { w.final_down.unwrap_or(w.time) } else { w.time };
        let score = match rush {
            true if w.won => crate::rush::score(time),
            true => 0,
            false => self.watched_parts(rep, &rules).total(),
        };
        serde_json::json!({
            "version": rep.version, "map": rep.map, "character": rep.character, "difficulty": rules.difficulty, "seals": rules.seals,
            "ticks": p.tick, "desync": p.desync, "mods_ok": mods_ok, "fair": fair, "score": score, "kills": kills, "players": rep.heroes(), "time": time,
            // defi du jour : refuse (`verify_runs.py`), le personnage y est le meme pour tous
            "custom": heroes.iter().any(|m| m.own_stats.is_some() || m.own_weapon.is_some()),
            "bosses": self.run_bosses, "won": w.won, "falls": falls, "mult": mult, "checksum": format!("{:x}", w.checksum()),
            // 1.5.1 : montres dans la fenetre de la partie, compares a ceux envoyes avec elle
            // 1.7.0 : Master Quest : rang de la partie, fin et equipement, compares a la quete envoyee
            "quest": quest.map(|q| {
                let k = w.carry();
                let arms: Vec<_> = k.weapons.iter().map(|w| (&w.0, w.1)).collect();
                serde_json::json!({ "game": q.game, "dead": !w.player.alive, "level": w.player.level, "weapons": arms, "items": k.passives, "relics": rep.relics })
            }),
            "guest": w.guest_won, "down": w.final_down, "marks": rush.then_some(&self.run_marks),
        })
        .to_string()
    }

    /// Replay : difficulte et Sceaux de la partie (avant la 1.4.1, ceux donnes a `--verify`).
    fn watched_rules(&self, rep: &Replay) -> Profile {
        let given = self.opts.verify_rules.clone();
        Profile {
            difficulty: rep.difficulty.or(given.as_ref().map(|g| g.0)).unwrap_or(1),
            seals: if rep.difficulty.is_some() { rep.seals.clone() } else { given.map(|g| g.1).unwrap_or_default() }.into_iter().collect(),
            ..Default::default()
        }
    }

    /// 1.6.1 : le combo et le boss du milieu comptent dans le score de cette partie enregistree.
    fn combo_era(rep: &Replay) -> bool {
        !crate::update::is_newer("1.6.1", &rep.version) || rep.version == title::VERSION
    }

    /// 1.6.1 : le combo compte dans la partie a l'ecran.
    pub(super) fn combo_on(&self) -> bool {
        self.watch.as_ref().is_none_or(|p| Self::combo_era(&p.rep))
    }

    /// Replay : detail du score de la partie rejouee (pas au Boss Rush) ; coop : ennemis et chutes de toute l'equipe.
    fn watched_parts(&self, rep: &Replay, rules: &Profile) -> profiles::ScoreParts {
        let w = &self.world;
        let team = || std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player));
        let boss = w.final_at.map(|(t, k)| (k, t, w.final_down.map_or(0, |d| profiles::speed_bonus(d - t))));
        let (mult, kw) = (self.meta.score_mult(rules), self.meta.kill_weight(rules));
        let seals = rep.difficulty.is_some().then(|| self.meta.seal_count(rules));
        let (kills, falls) = (team().map(|p| p.kills).sum(), team().map(|p| p.falls).sum());
        let mut p = profiles::score_parts(kills, w.time, self.run_bosses, w.won, mult, Some(kw), boss, Some(falls), rules.difficulty, seals);
        let (rupees, fused) = purse(w);
        p.add_rupees(Some(rupees));
        p.fusions = fused as u64 * profiles::RUPEE_POINTS;
        p.guest = profiles::guest_points(&rep.map, w.guest_won).unwrap_or(0);
        if Self::combo_era(rep) {
            p.add_run(Some(combo(w)), Some(kw), w.mid_fight, rules.difficulty, seals);
        }
        if let (Some((_, at, _)), Some(down)) = (boss, w.final_down) {
            (p.down, p.fight) = (down, down - at);
        }
        p
    }

    /// Replay fini : ce que l'ecran de fin montre au spectateur (rien n'est enregistre, `commit_run` n'est pas appele). Pas de
    /// score quand la partie rejouee n'est plus tout a fait celle qui a ete jouee.
    pub(super) fn watch_end(&mut self) {
        let Some(p) = self.watch.as_mut() else { return };
        p.ended = true;
        let (rep, exact) = (p.rep.clone(), !p.loose && p.desync.is_none() && p.rep.difficulty.is_some());
        let w = &self.world;
        let rush = rep.map == stages::RUSH;
        // Master Quest : un score au premier stage seulement
        let exact = exact && self.world.mods.quest.as_ref().is_none_or(|q| q.game == 1);
        self.last_parts = (exact && !rush).then(|| self.watched_parts(&rep, &self.watched_rules(&rep)));
        self.last_score = self.last_parts.as_ref().map(|p| (p.total(), false));
        self.rush_end = (rush && w.won).then(|| crate::rush::End {
            score: crate::rush::score(w.final_down.unwrap_or(w.time)),
            replay: true,
            before: None,
            marks: self.run_marks.clone(),
        });
    }

    /// Ajoute la partie terminee (ou abandonnee) au profil. Renvoie les rubis mis en banque.
    pub(super) fn commit_run(&mut self, root: &std::path::Path, won: bool) -> u64 {
        if !self.run_open {
            return 0;
        }
        self.run_open = false;
        self.last_score = None;
        self.last_parts = None;
        // essai des replays : la partie passe par l'enregistrement normal (scores, fichier du replay)
        let test = self.chaos(1).is_some();
        // replay de la partie : garde avec elle s'il entre dans les meilleures, envoye avec elle
        // sauvegarde en cours de partie : le replay continue et n'est pas garde (sinon un fichier toutes les 10 s)
        let rec = if self.checkpointing { None } else { self.rec.take() };
        let replay_text = rec.map(|r| r.to_text()).filter(|t| t.len() <= replay::max_bytes(&self.world.map_id, self.quest.is_some()));
        if let (Some((path, _)), Some(t)) = (self.opts.replay_out.take_if(|_| !self.checkpointing), &replay_text) {
            let ok = std::fs::write(&path, t).is_ok();
            log::info!("replay : enregistre a la fin de la partie ({ok}), {} octets, empreinte {:x}, score {}", t.len(), self.world.checksum(), self.world.player.kills);
        }
        if (self.opts.demo && !test) || self.opts.bench.is_some() || self.opts.uicheck {
            return 0;
        }
        let before = self.profile.clone();
        // sauvegarde en ligne : envoyee des le retour aux menus (cloud_frame), meme apres un echec
        if let Some(c) = &mut self.profile.cloud {
            c.dirty = true;
        }
        // regles de la partie : celles du defi du jour, de l'hote (coop) ou du joueur
        let rules = self.rules().into_owned();
        let mult = self.coop_rules.map_or_else(|| self.meta.bank_mult(&rules), |r| r.bank);
        let difficulty = self.coop_rules.map_or(rules.difficulty, |r| r.difficulty);
        // Boss Rush : le temps s'arrete a la mort de Ganon
        let rush = self.world.map_id == stages::RUSH;
        let time = if rush { self.world.final_down.unwrap_or(self.world.time) } else { self.world.time };
        self.curtains_up = false;
        self.last_aura = None;
        let w = &self.world;
        // 1.5.3 : Heros et tous les Sceaux (coop : ceux de l'hote)
        let seals = if self.coop_rules.is_some() { self.meta.seals.iter().all(|s| self.coop_seals.contains(&s.id)) } else { self.meta.all_seals(&rules) };
        let sealed = seals && difficulty + 1 >= self.meta.difficulties.len();
        let plain = self.plain();
        let p = &mut self.profile;
        let rec = p.stages.entry(w.map_id.clone()).or_default();
        let first_win = rec.played(won && self.quest.is_none(), self.daily.is_some(), time, difficulty as i32, sealed);
        // quitte ou double de la diseuse ; coop : multiplicateurs de l'hote
        let banked = (bank_amount(&w.player, won, mult) as f32 * self.run_bank_mult).round() as u64;
        p.rupees += banked;
        // 1.5.0 : cadeau de la Grande Fee a un nouveau joueur (seul)
        if self.coop_rules.is_none() && plain && stages::gift_due(&self.stage_ids, &before, &w.map_id, won || !w.player.alive) {
            p.gift = true;
            p.rupees += fairy_tip::GIFT;
            self.gift_talk = true;
        }
        let t = &mut p.totals;
        t.runs += 1;
        t.wins += won as u32;
        t.deaths += (!w.player.alive) as u32;
        t.kills += w.player.kills as u64;
        t.bosses += self.run_bosses;
        t.elites += self.run_elites;
        t.chests += self.run_chests;
        t.time += w.time as f64;
        t.rupees += w.player.rupees as u64;
        t.banked += banked;
        t.best_level = t.best_level.max(w.player.level);
        for (k, &n) in self.run_kills.iter().enumerate() {
            if n > 0 {
                *p.bestiary.entry(self.content.enemy_ids[k].clone()).or_default() += n as u64;
            }
        }
        for s in &w.weapons {
            let id = &self.content.weapon_ids[s.id as usize];
            *p.armory.entry(id.clone()).or_default() += 1;
            if self.content.weapons[s.id as usize].evolved {
                p.evolutions.insert(id.clone());
            }
        }
        for s in &w.passives {
            *p.armory.entry(self.content.passive_ids[s.id as usize].clone()).or_default() += 1;
        }
        *p.char_runs.entry(self.opts.character.clone()).or_default() += 1;
        let m = p.char_log.entry(self.opts.character.clone()).or_default();
        m.runs += 1;
        m.wins += won as u32;
        self.caught = (won && plain && p.wanted.contains(&self.opts.character)).then(|| self.opts.character.clone());
        p.totals.captured += self.caught.is_some() as u32;
        if won && plain {
            chars::wanted_won(&self.content, p, &self.opts.character);
        }
        // Sceau du hasard : nouveau tirage apres 3 min jouees avec lui (abandon compris), jamais avant
        if plain && !rush && w.time >= crate::meta::CHANCE_RUN_TIME && self.meta.luck_on(p).is_some() {
            p.chance_seed = p.chance_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(w.time.to_bits() as u64 ^ p.totals.kills);
            p.chance_spins = 0;
        }
        self.last_banked = banked;
        self.last_unlocked = None;
        self.last_relics.clear();
        // 1.4.2 : le defi du jour ne debloque aucune relique (ni celle du stage, ni celles trouvees en partie)
        if won && self.daily.is_none() {
            let mut ids: Vec<String> = self.meta.relic_of(&w.map_id).map(|r| r.id.clone()).into_iter().collect();
            ids.extend(self.run_relics.iter().cloned());
            for id in ids {
                if p.relics.insert(id.clone()) {
                    // emplacement libre : equipee d'office
                    if self.meta.equip_refusal(p, &id).is_none() {
                        p.equipped.push(id.clone());
                    }
                    self.last_relics.push(id);
                }
            }
        }
        if first_win {
            // deja a lui apres un prestige
            self.last_aura = crate::aura::of_stage(&w.map_id, &self.stage_ids).filter(|_| p.prestige == 0);
            if let Some(k) = self.stage_ids.iter().position(|s| *s == w.map_id) {
                self.last_unlocked = self.stage_ids.get(k + 1).filter(|_| k < stages::LAST).cloned();
                self.curtains_up = k == stages::LAST;
            }
            let dlc = stages::dlc_ids(&self.content);
            if let Some(k) = dlc.iter().position(|s| *s == w.map_id) {
                self.last_unlocked = dlc.get(k + 1).cloned();
            }
        }
        // modes que cette victoire vient d'ouvrir
        self.last_modes.clear();
        if stages::dlc_open(&self.stage_ids, p) && !stages::dlc_open(&self.stage_ids, &before) {
            self.last_modes.push("ui.minish_name");
        }
        if crate::quest::open(p) && !crate::quest::open(&before) {
            self.last_modes.push("ui.master_quest");
        }
        if self.quest.is_some() {
            self.commit_quest(root, won, banked, replay_text.as_deref());
        }
        // meilleurs scores du stage : ni les parties quittees (le joueur est encore en vie), ni
        // celles de moins de 30 s ; coop : score de l'equipe, a part
        let w = &self.world;
        // 1.5.3 : Boss Rush perdu : dans l'historique seulement (son score est un temps de victoire)
        let lost_rush = rush && !won;
        // Master Quest : elle a son classement a elle ; son premier stage, le meme pour tous, a aussi le sien
        let later = self.quest.is_some() && w.mods.quest.as_ref().is_none_or(|q| q.game > 1);
        if later || (!won && w.player.alive) || w.time < crate::profile::MIN_RUN_TIME {
            self.last_chars = chars::newly_unlocked(&self.content, &before, &self.profile);
            let new = self.reveal_secrets();
            self.last_chars.extend(new);
            self.last_trophies = crate::trophies::won(&self.content, &self.meta, &before, &self.profile);
            self.profile.new_chars.extend(self.last_chars.iter().cloned());
            self.profile.save(root);
            return banked;
        }
        // 1.1.4 : boss final apparu : le score s'arrete a son apparition, un bonus recompense sa chute rapide
        let boss = w.final_at.map(|(t, k)| (k, t, w.final_down.map_or(0, |d| profiles::speed_bonus(d - t))));
        // chutes de toute l'equipe (solo : le joueur)
        let run_falls: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.falls).sum();
        let rec = match self.coop_rules {
            None => {
                let mult = self.meta.score_mult(&rules);
                let kw = Some(self.meta.kill_weight(&rules));
                ScoreRecord {
                    time: w.time,
                    kills: w.player.kills,
                    level: w.player.level,
                    bosses: self.run_bosses,
                    won,
                    character: self.opts.character.clone(),
                    difficulty: rules.difficulty,
                    mult,
                    kw,
                    boss,
                    falls: Some(run_falls),
                    version: title::VERSION.to_string(),
                    published: false,
                    team: Vec::new(),
                    seals: Some(rules.seals.iter().cloned().collect()),
                    build: Some(self.run_build(&rules)),
                    ..Default::default()
                }
            }
            // coop : ennemis vaincus par toute l'equipe, regles de l'hote ; la meme partie dans chaque jeu
            Some(r) => {
                let heroes: Vec<&sim::world::Player> = {
                    let mut v: Vec<_> = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).collect();
                    v.sort_by_key(|p| p.slot);
                    v
                };
                let kills = heroes.iter().map(|p| p.kills).sum();
                ScoreRecord {
                    time: w.time,
                    kills,
                    level: heroes.iter().map(|p| p.level).max().unwrap_or(1),
                    bosses: self.run_bosses,
                    won,
                    character: self.coop_chars.clone(),
                    difficulty: r.difficulty,
                    mult: r.score,
                    kw: Some(r.kw),
                    boss,
                    falls: Some(run_falls),
                    version: title::VERSION.to_string(),
                    published: false,
                    team: self.coop_names.clone(),
                    seals: Some(self.coop_seals.clone()),
                    ..Default::default()
                }
            }
        };
        let (rupees, fused) = purse(w);
        let mut rec = ScoreRecord { rupees: Some(rupees), fusions: Some(fused), combo: Some(combo(w)), mid: w.mid_fight, guest: profiles::guest_points(&w.map_id, w.guest_won), down: w.final_down, ..rec };
        if rush {
            let mut marks = self.run_marks.clone();
            if let (Some(m), true) = (marks.last_mut(), won) {
                *m = time;
            }
            rec = ScoreRecord { score: if won { crate::rush::score(time) } else { 0 }, time, mult: 1.0, kw: None, boss: None, rupees: None, fusions: None, combo: None, mid: None, down: None, marks, ..rec };
        } else {
            let seals = self.coop_rules.map_or_else(|| self.meta.seal_count(&rules), |r| r.seals as usize);
            rec.score = rec.parts(Some(seals)).total();
        }
        let score = rec.score;
        if !rush && rec.team.is_empty() && self.quest.is_none() {
            self.profile.totals.best_score = self.profile.totals.best_score.max(score);
            let m = self.profile.char_log.entry(self.opts.character.clone()).or_default();
            m.best = m.best.max(score);
        }
        self.last_parts = if rush { None } else { profiles::parts_of(&rec) };
        rec.replay = replay_text.as_deref().map(replay::key_of);
        rec.at = profiles::now();
        // 1.4.2 : partie du defi du jour : son jour et son stage (avant la publication automatique, qui la marque)
        rec.daily = self.daily.as_ref().map(|d| (d.day, w.map_id.clone()));
        // defi du jour : chaque partie d'au moins 3 min (mort ou victoire) est envoyee, la meilleure compte
        if let Some(d) = self.daily.as_ref().filter(|_| w.time >= crate::meta::DAILY_RUN_TIME) {
            if !self.checkpointing {
                self.daily_run = Some((w.map_id.clone(), score));
                self.daily_slot = self.profile.slot;
                self.online.submit_daily(&self.submission(w.map_id.clone(), &rec, self.profile.name.clone(), replay_text.clone()), d.day);
            }
            self.profile.daily_days.insert(d.day);
        }
        // essai --demo : jamais sur le vrai classement, seulement sur un serveur d'essai
        if won && !self.profile.auto_publish_off && (!self.opts.demo || std::env::var_os("ASTP_SERVER").is_some()) {
            let name = rec.team.first().cloned().unwrap_or_else(|| self.profile.name.clone());
            self.auto_publish = Some((w.map_id.clone(), rec.clone(), name, replay_text.clone()));
        }
        // 1.5.3 : l'historique garde la partie et son replay, meme moins bonne que les autres
        let run = crate::runs::Run { map: w.map_id.clone(), rec: rec.clone() };
        let mut dropped: Vec<String> = Vec::new();
        // 1.4.2 : partie du defi du jour : a part, la meilleure de chaque jour (pas dans les meilleures du stage)
        if lost_rush {
        } else if rec.daily.is_some() {
            // 1.5.1 : « Nouveau record » aussi au defi du jour : mieux que ses parties de ce jour-la
            let had = self.profile.daily_runs.iter().any(|r| r.day() == rec.day());
            let (kept, drop) = self.profile.add_daily(rec);
            dropped.extend(drop);
            self.last_score = Some((score, had && kept));
        } else {
            let players = rec.team.len().max(1);
            let first = self.profile.score_list(&w.map_id, players).first().map(|r| r.score);
            let had = first.is_some();
            self.rush_end = rush.then(|| crate::rush::End {
                score,
                replay: false,
                before: first,
                marks: self.run_marks.clone(),
            });
            let keys = |p: &Profile| p.score_list(&w.map_id, players).iter().filter_map(|r| r.replay.clone()).collect::<Vec<_>>();
            let before_keys = keys(&self.profile);
            let place = self.profile.add_score(&w.map_id, rec);
            let after_keys = keys(&self.profile);
            dropped.extend(before_keys.into_iter().filter(|k| !after_keys.contains(k)));
            self.last_score = Some((score, had && place == Some(0)));
        }
        if !self.checkpointing {
            let key = run.rec.replay.clone();
            if let (false, Some(k)) = (crate::runs::add(root, &self.profile, run, replay_text.as_deref(), &dropped), key) {
                self.profile.lose_replay(&k);
            }
            self.runs = None;
        }
        self.last_chars = chars::newly_unlocked(&self.content, &before, &self.profile);
        let new = self.reveal_secrets();
        self.last_chars.extend(new);
        self.last_trophies = crate::trophies::won(&self.content, &self.meta, &before, &self.profile);
        self.profile.new_chars.extend(self.last_chars.iter().cloned());
        self.profile.save(root);
        banked
    }

    /// Personnages secrets que le profil vient de reveler (tous les trophees) : visibles et debloques.
    pub(super) fn reveal_secrets(&mut self) -> Vec<String> {
        let hidden = |c: &sim::defs::Content| c.characters.iter().filter(|(_, d)| d.hidden).map(|(id, _)| id.clone()).collect::<Vec<_>>();
        let before = hidden(&self.content);
        crate::trophies::keep(&self.content, &self.meta, &mut self.profile);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        let after = hidden(&self.content);
        before.into_iter().filter(|id| !after.contains(id)).collect()
    }

    /// Equipement du joueur en fin de partie (classements, 1.2.1).
    pub(super) fn run_build(&self, rules: &Profile) -> crate::profile::Build {
        let w = &self.world;
        let c = &self.content;
        crate::profile::Build {
            weapons: w.weapons.iter().filter_map(|s| c.weapon_ids.get(s.id as usize).map(|id| (id.clone(), s.level.max(1)))).collect(),
            items: w.passives.iter().filter_map(|s| c.passive_ids.get(s.id as usize).map(|id| (id.clone(), s.level.max(1)))).collect(),
            relics: self.meta.active_relics(rules).into_iter().map(|k| self.meta.relics[k].id.clone()).collect(),
            skin: c.characters.get(&self.opts.character).map(|d| d.sprite.clone()).unwrap_or_default(),
        }
    }
}
