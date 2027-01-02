//! Master Quest en jeu : la clairiere de l'arbre Mojo (`glade`) entre deux stages, et ce que chaque stage laisse a la quete (`quest`).
use super::*;
use crate::fairy_tip::{Mojo, Talk};
use crate::glade::{self, Glade, Step};
use crate::quest;

const REST_MUSIC: &str = "inside_deku_tree";
const DEAD_MUSIC: &str = "deku_tree";

impl Game {
    /// Partie normale : ni defi du jour, ni Master Quest (pas de relique a trouver, de record de stage, d'avis de recherche...).
    pub(super) fn plain(&self) -> bool {
        self.daily.is_none() && self.quest.is_none()
    }

    /// Bouton Master Quest : la quete en cours, sinon le choix du heros (la grille des personnages, puis `start_quest`).
    pub(super) fn open_quest(&mut self, ctx: &mut Ctx) -> State {
        if self.profile.quest.is_some() {
            self.enter_glade(ctx);
            return std::mem::replace(&mut self.state, State::Playing);
        }
        self.quest_pick = true;
        self.char_select()
    }

    /// Heros choisi : une nouvelle quete commence.
    pub(super) fn start_quest(&mut self, ctx: &mut Ctx, character: &str) {
        let seed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 | 1);
        self.quest_pick = false;
        self.profile.character = character.to_string();
        // des le premier jour : un prestige ne referme pas le mode
        self.profile.quest_open = true;
        self.profile.quest = Some(quest::Run { seen: self.profile.quest_bag.clone(), ..quest::Run::new(character, seed) });
        self.enter_glade(ctx);
    }

    /// « Quitter ? » pendant un stage de la quete : ce que cela coute.
    pub(super) fn quest_quit_ask(&self) -> Option<&'static str> {
        self.quest.as_ref()?;
        Some(if self.profile.quest.as_ref().is_some_and(|q| q.retried) { "glade.quit_lost" } else { "glade.quit_once" })
    }

    /// Regles de la quete en cours, heros et armes : `world` porte ce que l'arbre va fusionner et montrer.
    fn ready_quest(&mut self, ctx: &Ctx) {
        let Some(q) = self.profile.quest.clone() else { return };
        let weapons = self.content.weapon_ids.iter().zip(&self.content.weapons).filter(|(_, w)| w.unlock.is_some()).map(|(id, _)| id.clone()).collect();
        // toutes les armes a debloquer sont proposees, comme au defi du jour
        self.quest = Some(Profile { weapons, ..quest::rules(&self.meta, &self.profile, &q.relics) });
        self.daily = None;
        self.chance_roll = None;
        self.dlc = false;
        if self.content.characters.contains_key(&q.character) {
            self.opts.character = q.character.clone();
        }
        // pendant que le heros se repose : un stage quelconque, seulement pour son dessin
        let map = self.stage_ids.first().cloned().unwrap_or_default();
        self.set_map(ctx, &map);
        self.world = Self::make_world(&self.content, &self.opts);
        self.apply_mods();
        self.fallback = None;
    }

    /// Essai --demo --menu quest_auto (serveur local) : le robot valide tout ce que dit l'arbre et marche vers la sortie.
    fn demo_glade(&mut self, nav: &NavIn) -> NavIn {
        let beat = self.menu_t.rem_euclid(0.4) < 0.02;
        let walk = self.glade.as_ref().is_some_and(|g| matches!(g.step, Step::Walk));
        let ask = self.glade.as_ref().is_some_and(|g| g.dead && g.gate.is_none());
        // reliques : de la premiere case, haut mene au bouton
        let up = self.glade.as_ref().is_some_and(|g| matches!(g.step, Step::Relics { sel: 0, .. }));
        NavIn { up, confirm: beat && !up && (!walk || ask), ..*nav }
    }

    fn demo_walk(&self) -> PlayerInput {
        let Some(g) = &self.glade else { return PlayerInput::default() };
        let to = if g.gate.is_some() { glade::WAY_OUT } else { Vec2::new(0.0, -20.0) };
        PlayerInput { move_dir: (to - g.hero).normalize_or_zero(), ..Default::default() }
    }

    /// Le heros (re)vient devant l'arbre : apres le menu, un stage gagne, ou sa mort.
    pub(super) fn enter_glade(&mut self, ctx: &mut Ctx) {
        // jeu ferme (ou stage quitte) en pleine partie : elle recommence une seule fois, ensuite c'est une mort
        let back = self.profile.quest.as_mut().and_then(quest::Run::came_back);
        if back == Some(false) {
            self.fall_quest(ctx);
        }
        let cut = back == Some(true);
        // il sort du premier stage : son score, et s'il bat ses autres
        let score = self.last_score.filter(|_| self.world.map_id == quest::FIRST && self.world.mods.quest.is_some()).map(|(n, best)| {
            let s = format!("{} : {}", stages::stage_name(&self.lang, quest::FIRST), crate::scores::fmt_score(n));
            if best { format!("{s} - {}", self.lang.get("ui.new_record")) } else { s }
        });
        // ce que le stage vient de lui donner
        let fresh = self.world.mods.quest.is_some();
        let relics = self.relics_line();
        let trophies = crate::trophies::line(&self.lang, &self.last_trophies, 3);
        self.last_relics.clear();
        self.last_trophies.clear();
        let news: Vec<String> = [relics, trophies].into_iter().flatten().filter(|_| fresh).collect();
        self.ready_quest(ctx);
        let Some(q) = &self.profile.quest else {
            self.state = self.home();
            return;
        };
        let mut g = Glade::new(q.dead, false);
        g.from = q.stage.as_ref().filter(|_| cut).or(q.total.stages.last()).or(q.total.fell.as_ref()).map(|s| stages::stage_name(&self.lang, s)).unwrap_or_default();
        if q.dead {
            g.from = q.total.fell.as_ref().map(|s| stages::stage_name(&self.lang, s)).unwrap_or_default();
        }
        g.prize = quest::prize(q.wins);
        g.score = score;
        g.news = news;
        self.after_arrive = if q.dead {
            None
        } else if cut {
            Some(Mojo::Retry)
        } else if !q.ready {
            Some(Mojo::Intro)
        } else if q.wins == 0 {
            Some(Mojo::Open)
        } else if q.owed {
            Some(if self.world.tree_fusions().is_empty() { Mojo::Gift } else { Mojo::Fuse })
        } else {
            Some(Mojo::Next)
        };
        let music = if q.dead { DEAD_MUSIC } else { REST_MUSIC };
        self.glade = Some(g);
        self.state = State::Glade;
        self.juice.clear();
        self.hud = Hud::new();
        self.thunder = None;
        self.suppress = true;
        self.profile.save(&ctx.root);
        ctx.audio.stop_ambience(0.5);
        ctx.audio.duck_music(1.0, 0.2);
        self.play_music(ctx, music, 0.8);
        self.sfx(ctx, if self.profile.quest.as_ref().is_some_and(|q| q.dead) { "cave_land" } else { "cave_light" });
    }

    /// Ce que disent les textes de l'arbre.
    pub(super) fn mojo_fill(&self, ctx: &Ctx) -> fairy_tip::Fill {
        let mut f = self.fairy_fill(ctx);
        let (Some(q), Some(g)) = (&self.profile.quest, &self.glade) else { return f };
        // texte de remplissage : `{stage}`, `{n}`... d'abord ceux de la quete
        let more = ((quest::power(q.game()) - 1.0) * 100.0).round() as u64;
        let mut keys = vec![
            ("hero", chars::name(&self.lang, &q.character)),
            ("stage", g.from.clone()),
            ("n", q.game().to_string()),
            ("wins", glade::wins_line(&self.lang, q.wins)),
            ("prize", scores::fmt_score(g.prize)),
            ("more", more.to_string()),
            ("games", (sim::quest::GUEST_FROM - 1).to_string()),
            ("last", stages::stage_name(&self.lang, sim::quest::goal(u32::MAX))),
        ];
        keys.append(&mut f.keys);
        f.keys = keys;
        f
    }

    /// L'arbre se tait : la suite.
    fn mojo_done(&mut self, ctx: &mut Ctx, said: Mojo) -> Step {
        match said {
            Mojo::Intro => Step::Relics { sel: 0, warn: None },
            Mojo::Fuse => match self.world.tree_fusions() {
                options if !options.is_empty() => {
                    self.sfx(ctx, "fusion_offer");
                    Step::Fuse { options, sel: 0, t: 0.0 }
                }
                _ => Step::Walk,
            },
            Mojo::Gift => {
                let offers = self.profile.quest.as_ref().map(|q| q.gifts(&self.world)).unwrap_or_default();
                Step::Gift { offers, sel: 0, t: 0.0 }
            }
            Mojo::Fallen => Step::Stats(0.0),
            Mojo::Bye => {
                if let Some(g) = self.glade.as_mut().filter(|g| g.gate.is_none()) {
                    g.gate = Some(0.0);
                    self.sfx(ctx, "portal_open");
                    // la musique de sa mort s'eteint avec l'apparition du halo
                    ctx.audio.duck_music(0.45, 1.5);
                }
                Step::Walk
            }
            Mojo::Open | Mojo::Next | Mojo::Retry => {
                if let Some(g) = self.glade.as_mut().filter(|g| g.open.is_none()) {
                    g.open = Some(0.0);
                    self.sfx(ctx, "cave_open");
                }
                Step::Walk
            }
        }
    }

    /// Fusion ou bonus choisi : garde dans la quete, l'arbre ne doit plus rien.
    fn mojo_gave(&mut self, ctx: &mut Ctx, fused: Option<u16>, gift: Option<(sim::defs::Stat, f32)>) -> Step {
        let name = fused.and_then(|w| self.content.weapon_ids.get(w as usize).cloned());
        if let Some(q) = &mut self.profile.quest {
            q.owed = false;
            if let Some(id) = name {
                q.carry = Some(self.world.carry());
                q.total.fusions.push(id);
            }
            if let Some(b) = gift {
                q.extra.push(b);
                q.total.gifts += 1;
            }
        }
        if let Some(b) = gift {
            self.world.add_run_stats(&[b]);
        }
        self.profile.save(&ctx.root);
        self.sfx(ctx, if fused.is_some() { "confirm" } else { "pick_big" });
        self.juice.flash([1.0, 0.95, 0.8, 0.45], 0.35);
        Step::Talk { talk: Talk::Mojo(Mojo::Next), page: 0, t: 0.0, ask: None }
    }

    pub(super) fn update_glade(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, pause: bool) -> Option<State> {
        let nav = &if self.opts.demo { self.demo_glade(nav) } else { *nav };
        let Some(mut g) = self.glade.take() else {
            return Some(self.home());
        };
        for t in [&mut g.open, &mut g.gate].into_iter().flatten() {
            *t += dt;
        }
        let step = std::mem::replace(&mut g.step, Step::Walk);
        // la suite peut changer la clairiere (bouche, halo) : elle est rangee d'abord
        self.glade = Some(g);
        let next = match step {
            Step::Arrive(t) if t + dt < glade::ARRIVE => Step::Arrive(t + dt),
            Step::Arrive(_) => match self.after_arrive.take() {
                Some(m) => Step::Talk { talk: Talk::Mojo(m), page: 0, t: 0.0, ask: None },
                None => Step::Walk,
            },
            Step::Talk { talk, page, t, ask } => match fairy_tip::update(ctx, &self.lang, talk, &self.mojo_fill(ctx), nav, dt, page, t, ask) {
                fairy_tip::Step::Stay { page, t, ask } => Step::Talk { talk, page, t, ask },
                fairy_tip::Step::Sfx(s, page, t, ask) => {
                    self.sfx(ctx, s);
                    Step::Talk { talk, page, t, ask }
                }
                fairy_tip::Step::Done => {
                    self.sfx(ctx, "confirm");
                    match talk {
                        Talk::Mojo(m) => self.mojo_done(ctx, m),
                        _ => Step::Walk,
                    }
                }
            },
            Step::Relics { mut sel, mut warn } => {
                let order = self.meta.relic_order();
                match glade::relics_input(nav, ctx.view, &self.meta, &mut sel) {
                    glade::Choice::None => Step::Relics { sel, warn },
                    glade::Choice::Moved => {
                        self.sfx(ctx, "cursor");
                        warn = None;
                        Step::Relics { sel, warn }
                    }
                    glade::Choice::Toggle(k) => {
                        warn = self.toggle_quest_relic(order[k]);
                        self.sfx(ctx, if warn.is_some() { "error" } else { "equip" });
                        Step::Relics { sel, warn }
                    }
                    glade::Choice::Done => {
                        if let Some(q) = &mut self.profile.quest {
                            q.ready = true;
                        }
                        self.ready_quest(ctx);
                        self.profile.save(&ctx.root);
                        self.sfx(ctx, "relic");
                        Step::Talk { talk: Talk::Mojo(Mojo::Open), page: 0, t: 0.0, ask: None }
                    }
                }
            }
            Step::Fuse { options, mut sel, t } => {
                let (pick, moved) = glade::fuse_input(nav, ctx.view, options.len(), &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick.and_then(|k| options.get(k).copied()) {
                    Some((slot, into)) if self.world.tree_fuse(slot, into) => self.mojo_gave(ctx, Some(into), None),
                    _ => Step::Fuse { options, sel, t: t + dt },
                }
            }
            Step::Gift { offers, mut sel, t } => {
                let (pick, moved) = menus::input_levelup(nav, ctx.view, offers.len(), &mut sel, menus::LEVELUP_LOCK);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick.and_then(|k| offers.get(k).copied()) {
                    Some(b) => self.mojo_gave(ctx, None, Some(b)),
                    None => Step::Gift { offers, sel, t: t + dt },
                }
            }
            Step::Stats(t) => {
                let press = nav.confirm || nav.click || nav.back;
                if press && glade::stats_done(t) {
                    self.sfx(ctx, "confirm");
                    Step::Talk { talk: Talk::Mojo(Mojo::Bye), page: 0, t: 0.0, ask: None }
                } else {
                    Step::Stats(if press { t.max(3.0) } else { t + dt })
                }
            }
            Step::Quit { mut sel } => {
                let (pick, moved) = fairy_tip::question(ctx, self.lang.get("glade.quit_ask")).input(nav, &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    Some(1) => {
                        self.sfx(ctx, "confirm");
                        self.quit_to_title(ctx);
                        return None;
                    }
                    Some(_) => {
                        self.sfx(ctx, "dialog_close");
                        Step::Walk
                    }
                    None => Step::Quit { sel },
                }
            }
            Step::Enter(t) if t + dt < glade::ENTER => Step::Enter(t + dt),
            Step::Enter(_) => {
                self.next_quest_stage(ctx);
                return None;
            }
            Step::Leave(t) if t + dt < glade::LEAVE => Step::Leave(t + dt),
            Step::Leave(_) => {
                // tout est deja garde dans les classements : la quete est finie
                self.profile.quest = None;
                self.quit_to_title(ctx);
                return None;
            }
            Step::Walk => self.walk_glade(ctx, nav, dt, pause),
        };
        if let Some(g) = &mut self.glade {
            g.step = next;
        }
        Some(State::Glade)
    }

    fn walk_glade(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, pause: bool) -> Step {
        let touch_back = std::mem::take(&mut self.touch.back);
        let tap = std::mem::take(&mut self.touch.tap);
        let input = if self.opts.demo { self.demo_walk() } else { self.read_input(ctx) };
        self.suppress = false;
        let dead = self.profile.quest.as_ref().is_some_and(|q| q.dead);
        let Some(g) = self.glade.as_mut() else { return Step::Walk };
        if nav.back || touch_back || pause {
            g.stop();
            self.sfx(ctx, "dialog_open");
            return Step::Quit { sel: 0 };
        }
        // Valider, Attaque, Dash ou un clic parlent a l'arbre ; tactile, comme a la galerie : un appui a droite (a gauche : le manche)
        let act = nav.confirm || tap || (nav.click && !self.touch.active) || input.attack || input.dash;
        let press = g.press(act);
        if press && g.near_tree() && g.gate.is_none() {
            g.stop();
            g.face = FACE_UP;
            self.sfx(ctx, "dialog_open");
            let m = if dead {
                Mojo::Fallen
            } else if self.profile.quest.as_ref().is_some_and(|q| q.wins == 0) {
                Mojo::Open
            } else {
                Mojo::Next
            };
            return Step::Talk { talk: Talk::Mojo(m), page: 0, t: 0.0, ask: None };
        }
        if g.walk(input.move_dir, dt) {
            g.stop();
            let out = dead;
            self.sfx(ctx, "cave_fall");
            ctx.audio.stop_music(1.2);
            return if out { Step::Leave(0.0) } else { Step::Enter(0.0) };
        }
        Step::Walk
    }

    /// Relique cochee ou decochee ; rend le refus (emplacements ou rang pleins).
    fn toggle_quest_relic(&mut self, k: usize) -> Option<&'static str> {
        let id = self.meta.relics.get(k)?.id.clone();
        let p = self.quest_relics();
        let on = p.equipped.contains(&id);
        if !on {
            if let Some(no) = self.meta.equip_refusal(&p, &id) {
                return Some(no);
            }
        }
        let q = self.profile.quest.as_mut()?;
        if on { q.relics.retain(|r| *r != id) } else { q.relics.push(id) }
        None
    }

    /// Profil de la planche des reliques : toutes a lui, celles choisies equipees.
    pub(super) fn quest_relics(&self) -> Profile {
        let worn = self.profile.quest.as_ref().map(|q| q.relics.clone()).unwrap_or_default();
        Profile { relics: self.meta.relics.iter().map(|r| r.id.clone()).collect(), ..quest::rules(&self.meta, &self.profile, &worn) }
    }

    /// Le passage : le stage tire au sort (ou celui d'une partie coupee), avec le heros tel qu'il est.
    fn next_quest_stage(&mut self, ctx: &mut Ctx) {
        let all = quest::stages(&self.content);
        let Some(q) = &mut self.profile.quest else { return };
        let map = match &q.stage {
            Some(s) if all.contains(s) || s == quest::FIRST => s.clone(),
            _ => q.draw_stage(&all),
        };
        (q.stage, q.started) = (Some(map.clone()), true);
        // le sac sert aussi aux quetes suivantes
        self.profile.quest_bag = q.seen.clone();
        // enregistre avant la partie : fermer le jeu ne retire pas un autre stage
        self.profile.save(&ctx.root);
        self.glade = None;
        if self.opts.demo {
            // robot : chaque stage compte pour de vrai ; il n'est invincible que pour les trois premiers
            log::info!("quete : stage {} ({map})", self.profile.quest.as_ref().map_or(0, |q| q.game()));
            self.opts.replay_out = Some((ctx.root.join("quete.json"), u64::MAX));
            self.opts.god = self.profile.quest.as_ref().is_some_and(|q| q.wins < 3);
        }
        self.set_map(ctx, &map);
        self.restart(ctx);
    }

    /// Fin d'un stage de la quete (gagne ou perdu) : ce qu'il laisse. Abandon : rien, `enter_glade` en decide.
    /// `replay` : son enregistrement, garde a la place de celui de la partie d'avant.
    pub(super) fn commit_quest(&mut self, root: &std::path::Path, won: bool, banked: u64, replay: Option<&str>) {
        let w = &self.world;
        if self.checkpointing || (!won && w.player.alive) {
            return;
        }
        let kept = replay.and_then(|t| {
            let key = replay::key_of(t);
            crate::runs::keep_replay(root, &self.profile, &key, t).then(|| (key, title::VERSION.to_string()))
        });
        let base = self.hero_mods().stats.len();
        let guest = w.guest_won as u32;
        let damage: f64 = w.damage_by_weapon().iter().map(|d| d.1).sum();
        let Some(q) = &mut self.profile.quest else { return };
        let before = std::mem::replace(&mut q.replay, kept);
        let t = &mut q.total;
        t.kills += w.player.kills as u64;
        t.time += w.time as f64;
        t.bosses += self.run_bosses;
        t.guests += guest;
        t.elites += self.run_elites;
        t.chests += self.run_chests;
        t.rupees += w.player.rupees as u64;
        t.red += banked;
        t.damage += damage;
        t.combo += w.player.combo;
        t.level = t.level.max(w.player.level);
        if won {
            let p = q.win(w, base);
            self.profile.rupees += p;
            self.profile.totals.banked += p;
        } else {
            q.carry = Some(w.carry());
            self.end_quest(root);
        }
        self.drop_quest_replays(root, before.into_iter().collect());
    }

    /// Replays qu'aucune quete de ce joueur ne montre plus : effaces.
    fn drop_quest_replays(&self, root: &std::path::Path, gone: Vec<(String, String)>) {
        let used = |k: &String| self.profile.quests.iter().filter_map(|q| q.replay.as_ref()).chain(self.profile.quest.iter().filter_map(|q| q.replay.as_ref())).any(|r| r.0 == *k);
        let mut gone: Vec<String> = gone.into_iter().map(|r| r.0).filter(|k| !used(k)).collect();
        if !gone.is_empty() {
            // premier stage : les Classements et l'historique montrent le meme
            let shown = crate::runs::shown(root, &self.profile);
            gone.retain(|k| !shown.contains(k));
        }
        crate::runs::drop_replays(root, self.profile.slot, gone);
    }

    /// Mort (en jeu, ou deuxieme partie coupee).
    fn fall_quest(&mut self, ctx: &Ctx) {
        self.end_quest(&ctx.root);
        self.profile.save(&ctx.root);
    }

    fn end_quest(&mut self, root: &std::path::Path) {
        let Some(q) = &mut self.profile.quest else { return };
        q.die();
        let done = quest::Done::of(q, profiles::now());
        let last = done.replay.clone();
        self.profile.add_quest(done);
        // seule la meilleure quete se montre et s'envoie : les autres rendent leur place
        let mut gone: Vec<_> = self.profile.quests.iter_mut().skip(1).filter_map(|q| q.replay.take()).collect();
        if let Some(q) = &mut self.profile.quest {
            q.replay = None;
        }
        gone.extend(last);
        self.drop_quest_replays(root, gone);
    }

    /// Stage gagne : la lumiere emporte le heros, puis la clairiere (`next` : apres les deblocages).
    pub(super) fn quest_taken(&mut self, ctx: &mut Ctx) {
        self.sfx(ctx, "cave_rise");
        self.state = State::QuestTaken { t: 0.0 };
    }

    pub(super) fn update_quest_taken(&mut self, ctx: &mut Ctx, t: f32) -> Option<State> {
        if t < glade::TAKEN {
            return Some(State::QuestTaken { t });
        }
        if !self.pending_unlocks.is_empty() {
            return Some(State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Glade });
        }
        self.enter_glade(ctx);
        None
    }

    /// Essais et captures : une quete en cours ou finie et la clairiere a l'etape `what` (profil en memoire).
    pub(super) fn quest_sample(&mut self, ctx: &Ctx, what: &str) -> State {
        let c = self.content.clone();
        let fresh = what.starts_with("intro") || what == "reliques" || what == "ouverte";
        let dead = matches!(what, "chute" | "morte" | "bilan" | "mort_0" | "mort_1" | "adieu");
        let hero = if what == "intro_0" { self.opts.character.clone() } else { "link".into() };
        let mut q = quest::Run::new(&hero, 7);
        q.relics = self.meta.relic_order().iter().step_by(9).take(3).map(|&k| self.meta.relics[k].id.clone()).collect();
        if !fresh {
            let all = quest::stages(&c);
            (q.ready, q.wins, q.dead, q.owed) = (true, 7, dead, !dead);
            let arms: Vec<usize> = (0..c.weapons.len()).filter(|&k| !c.weapons[k].evolved && c.weapons[k].evolution.is_some()).take(6).collect();
            let level = |k: usize| c.weapons[k].max_level();
            q.carry = Some(sim::quest::Carry {
                level: 96,
                weapons: arms.iter().map(|&k| (c.weapon_ids[k].clone(), level(k), Default::default())).collect(),
                passives: arms.iter().filter_map(|&k| c.weapons[k].evolution.as_ref()).map(|e| (e.passive.clone(), c.passives[c.passive_index(&e.passive).unwrap_or(0) as usize].max_level())).collect(),
                ..Default::default()
            });
            q.total = quest::Totals {
                kills: 148_236, time: 7_642.0, bosses: 41, guests: 2, elites: 63, chests: 88, rupees: 412_905, red: 4_750_000, damage: 98_765_432.0, combo: 207_530, level: 96,
                fusions: vec![String::new(); 6], gifts: 1, stages: all[..7].to_vec(), fell: dead.then(|| all[14].clone()),
            };
        }
        self.profile.quest = Some(q.clone());
        self.ready_quest(ctx);
        // les essais ne passent pas par `apply_mods`
        let base = self.hero_mods();
        self.world.set_mods(q.mods(base));
        let mut g = Glade::new(dead, matches!(what, "ouverte" | "suite"));
        (g.from, g.prize) = (stages::stage_name(&self.lang, if dead { "mc_wind_palace" } else { "mc_dark_castle" }), quest::prize(q.wins));
        g.score = (what == "walk").then(|| format!("{} : 9 876 543 - {}", stages::stage_name(&self.lang, quest::FIRST), self.lang.get("ui.new_record")));
        if what == "walk" {
            self.last_relics = ["element_fire", "pendant_courage"].map(String::from).to_vec();
            self.last_trophies = vec![("quest", 1), ("characters", 0), ("master_sword", 2)];
            g.news = [self.relics_line(), crate::trophies::line(&self.lang, &self.last_trophies, 3)].into_iter().flatten().collect();
        }
        let talk = |m, page| Step::Talk { talk: Talk::Mojo(m), page, t: 30.0, ask: None };
        let page = what.rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(0);
        g.step = match what {
            _ if what.starts_with("intro") => talk(Mojo::Intro, page),
            _ if what.starts_with("fusion_") => talk(Mojo::Fuse, page),
            _ if what.starts_with("bonus_") => talk(Mojo::Gift, page),
            _ if what.starts_with("mort_") => talk(Mojo::Fallen, page),
            "suite" => talk(Mojo::Next, 0),
            "coupee" => talk(Mojo::Retry, 0),
            "adieu" => talk(Mojo::Bye, 0),
            "reliques" => Step::Relics { sel: 4, warn: None },
            "fusion" => Step::Fuse { options: self.world.tree_fusions(), sel: 0, t: 9.0 },
            "fusion5" => Step::Fuse { options: self.world.tree_fusions().into_iter().take(5).collect(), sel: 4, t: 9.0 },
            "bonus" => Step::Gift { offers: q.gifts(&self.world), sel: 1, t: 9.0 },
            "bilan" => Step::Stats(9.0),
            "quitter" => Step::Quit { sel: 0 },
            "chute" => Step::Leave(0.0),
            _ => Step::Walk,
        };
        if matches!(what, "morte" | "chute") {
            g.gate = Some(3.0);
        }
        if what == "chute" {
            g.hero = glade::WAY_OUT + Vec2::new(-9.0, 7.0);
        }
        self.glade = Some(g);
        State::Glade
    }

    /// Classement d'essai (captures, controle des ecrans) : une quete du joueur et six du monde.
    pub(super) fn sample_quests(&mut self) {
        let c = &self.content;
        let all = quest::stages(c);
        let mine = quest::Done {
            character: "link".into(),
            seed: 7,
            wins: 12,
            time: 11_412.0,
            kills: 214_873,
            level: 148,
            stages: all[..12].to_vec(),
            fell: Some("mc_wind_ruins".into()),
            weapons: c.weapon_ids.iter().take(6).map(|w| (w.clone(), 8)).collect(),
            items: c.passive_ids.iter().take(6).map(|w| (w.clone(), 5)).collect(),
            relics: self.meta.relics.iter().take(5).map(|r| r.id.clone()).collect(),
            ..Default::default()
        };
        let runs = ["Ravio", "Tingle", "WWWWWWWWWWWW", "Saria", "Malon", "Kokiri"].iter().zip(1u32..).map(|(n, k)| online::QuestEntry {
            rank: k,
            name: n.to_string(),
            title: 4 + (k % 3) * 16,
            character: c.characters.keys().nth(k as usize).cloned().unwrap_or_default(),
            wins: 31 - k * 4,
            time: 29_000.0 - k as f64 * 3_700.0,
            kills: 912_000 / k as u64,
            level: 320 - k * 30,
            fell: Some(all[k as usize * 2].clone()),
            build: Some(mine.build()),
            version: title::VERSION.into(),
            replay: Some(String::new()),
        });
        self.online.quests.set(NetStatus::Done(online::QuestBoard { runs: runs.collect(), me: None }));
        self.profile.quests = vec![mine];
    }

    /// La clairiere, et la fenetre ouverte par-dessus.
    pub(super) fn draw_glade(&self, ctx: &Ctx, list: &mut DrawList) {
        let (Some(g), Some(q)) = (&self.glade, &self.profile.quest) else { return };
        let (lang, white) = (&self.lang, &self.vis.white);
        let aura = crate::custom::aura(&self.profile, &q.character);
        glade::draw(list, ctx, &self.vis, lang, g, q, aura);
        match &g.step {
            Step::Talk { talk, page, t, ask } => fairy_tip::draw(list, ctx, lang, *talk, &self.mojo_fill(ctx), white, *page, *t, *ask),
            Step::Relics { sel, warn } => {
                let p = self.quest_relics();
                let hero = self.profile.quest.as_ref().map_or("link", |q| &q.character);
                // sans la relique visee : la planche montre ce qu'elle change, prise ou non
                let mut rest = p.clone();
                if let Some(&k) = self.meta.relic_order().get(*sel) {
                    rest.equipped.retain(|r| *r != self.meta.relics[k].id);
                }
                let now = crate::custom::start_bonus(&self.content, hero, &self.meta.run_mods(&rest));
                glade::draw_relics(list, ctx, lang, &self.meta, &p, &self.content.rules, now, *sel, *warn);
            }
            Step::Fuse { options, sel, t } => glade::draw_fuse(list, ctx, &self.world, &self.vis, lang, options, *sel, *t),
            Step::Gift { offers, sel, t } => {
                let info = |&(s, v): &(sim::defs::Stat, f32)| reward::info(&self.world, &self.vis, &ctx.atlas, lang, &self.meta, Reward::Blessing(s, v));
                let infos: Vec<_> = offers.iter().map(|o| menus::OfferInfo { desc: lang.get("glade.gift_sub").into(), tag: String::new(), ..info(o) }).collect();
                let green = rgb(150, 230, 130);
                menus::draw_cards_themed(list, ctx, &self.world, &self.vis, lang, (lang.get("glade.gift"), lang.get("glade.gift_pick"), green), &infos, *sel, *t + menus::LEVELUP_LOCK, green, &vec![green; infos.len()]);
            }
            Step::Stats(t) => {
                let gear: Vec<_> = q.carry.iter().flat_map(|c| &c.weapons).filter_map(|x| self.content.weapon_index(&x.0)).map(|k| self.vis.weapons[k as usize].icon).collect();
                glade::draw_stats(list, ctx, lang, q, &chars::name(lang, &q.character), &gear, *t);
            }
            Step::Quit { sel } => fairy_tip::question(ctx, lang.get("glade.quit_ask")).draw(list, ctx, white, [lang.get("glade.quit_no"), lang.get("glade.quit_yes")], *sel),
            _ => {}
        }
        if matches!(g.step, Step::Walk) {
            self.touch.draw(list, ctx, lang, false, true);
        }
    }
}
