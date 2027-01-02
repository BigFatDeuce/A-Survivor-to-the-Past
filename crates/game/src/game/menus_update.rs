//! Menus : passage d'un ecran a l'autre et choix du joueur, image par image.
use super::*;

impl Game {
    /// Logique des menus (temps reel).
    pub(super) fn update_menus(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32) {
        hub::set_cols(self.hub_cols(ctx.view));
        hub::set_wide(self.hub_wide());
        hub::set_split(self.hub_split(ctx.view));
        hub::set_side(self.hub_side());
        let view = ctx.view;
        self.hub_toast.1 = (self.hub_toast.1 - dt).max(0.0);
        self.title_note.1 = (self.title_note.1 - dt).max(0.0);
        self.online.set_me(&self.profile.name);
        // joueur d'avant les comptes par personnage (ou sauvegarde qui en vient) : ses parties passees comptent
        if !self.profile.char_log_past && self.watch.is_none() && !self.run_open {
            let runs = crate::runs::load(&ctx.root, &self.profile);
            crate::charstats::import(&mut self.profile, &runs);
        }
        let in_gallery = (matches!(self.state, State::Gallery { .. }) && self.beast.is_none() && self.card.is_none())
            || (matches!(self.state, State::Glade) && self.glade.as_ref().is_some_and(|g| matches!(g.step, crate::glade::Step::Walk)));
        let touch_pause = self.touch.update(&ctx.input, view, ctx.scale as f32, matches!(self.state, State::Playing), in_gallery, !self.world.player.auto_attack);
        let pause = ctx.input.action_pressed(&self.bindings, "pause") || touch_pause;
        self.poll_publish(ctx);
        self.poll_quest(ctx);
        self.poll_daily(ctx);
        if matches!(self.state, State::Title { .. }) && profiles::unsaved() {
            self.title_note = (self.lang.get("ui.save_failed").to_string(), 8.0);
        }
        self.sync_name(ctx, dt);
        self.tick_preview(ctx);
        self.tick_shuffle(ctx, nav.next_track);
        // replay : la partie regardee est finie : son ecran de fin, avec le menu du spectateur (`WATCH_END`) ; ses deblocages
        // sont ceux de celui qui jouait
        if self.watch.is_some() {
            if let State::Unlocks { next, .. } = &self.state {
                self.state = match next {
                    menus::AfterUnlock::Victory => State::Victory { t: 0.0, sel: 0 },
                    _ => State::Dead { t: 0.0, sel: 0 },
                };
            }
            if matches!(self.state, State::Dead { t: 0.0, .. } | State::Victory { t: 0.0, .. }) {
                self.watch_end();
                // essais : la suite est dans `update_watch`
                if self.opts.replay_in.is_some() {
                    self.state = State::Playing;
                }
            }
        }
        if self.watch.is_some() && matches!(self.state, State::Credits { .. } | State::Title { .. }) {
            self.exit_replay(ctx);
            return;
        }
        if !self.menu_state(ctx, nav, pause, dt) {
            return;
        }
        // 1.5.0 : premier combat d'un nouveau joueur : la Grande Fee lui offre des rubis, puis l'ecran de fin revient
        if self.gift_talk && matches!(self.state, State::Dead { .. } | State::Victory { t: 0.0.., .. }) {
            self.gift_talk = false;
            self.sfx(ctx, "fairy");
            let end = std::mem::replace(&mut self.state, State::Fairy { talk: fairy_tip::Talk::Gift, page: 0, t: 0.0, ask: None });
            self.after_talk = Some(end);
        }
        // 1.5.0 : la partie envoyee est un record du monde : sa scene, puis l'ecran revient (le chrono du Boss Rush d'abord)
        if !self.world_rec.is_empty() && self.watch.is_none() && self.daily_party.is_none() && self.build_view.is_none() {
            let wait = if self.rush_end.is_some() { crate::rush::LOCK + 0.8 } else { 0.8 };
            let quiet = match self.state {
                State::Victory { t, .. } => t > wait,
                State::Dead { t, .. } => t > 0.8,
                State::Title { .. } | State::DlcTitle { .. } | State::StageSelect { .. } | State::Scores { .. } => true,
                State::Glade => self.glade.as_ref().is_some_and(|g| matches!(g.step, crate::glade::Step::Walk)),
                _ => false,
            };
            if quiet {
                log::info!("record du monde : {:?}", self.world_rec[0]);
                ctx.audio.duck_music(0.25, 0.3);
                self.after_talk = Some(std::mem::replace(&mut self.state, State::WorldRec { t: 0.0 }));
            }
        }
        // generique vu : la fee felicite le joueur sur l'ecran titre
        if matches!(self.state, State::Title { .. } | State::DlcTitle { .. }) && self.menu_t > 0.8 && self.congrats.is_some() {
            let talk = self.congrats.take().unwrap_or(fairy_tip::Talk::Victory);
            self.sfx(ctx, "fairy");
            self.state = State::Fairy { talk, page: 0, t: 0.0, ask: None };
        }
        // sauvegarde d'avant la 1.5.0 : Magikarp offert, sans message (1.7.0 ; une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && self.profile.carp_due() && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.profile.take_carp();
            let new = self.reveal_secrets();
            self.profile.new_chars.extend(new);
            self.profile.save(&ctx.root);
        }
        // 1.6.1 : il tenait deja des records du monde : payes et enregistres ici, sans message (1.7.0) ; le serveur les raye ensuite
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && self.profile.champ_due() && !self.opts.uicheck && !self.opts.demo && (!self.opts.scripted || cloud::testing()) {
            self.ask_champions(ctx);
        }
        // 1.5.2 : nouveau joueur : la fee donne le code permanent de sa sauvegarde des que son nom est choisi (le temps de la reponse du serveur)
        if matches!(self.state, State::Title { .. } | State::Players { .. }) && self.words_due() && !self.opts.uicheck && !self.opts.demo && (!self.opts.scripted || cloud::testing()) {
            self.sfx(ctx, "fairy");
            self.profile.words_told = true;
            // pas d'introduction du titre derriere elle
            self.title_since = Some(ctx.real_time - title::DONE as f64);
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Words, page: 0, t: 0.0, ask: None };
        }
        // 1.5.2 : 5e stage ouvert (4e gagne), encore en Normal et sans Sceau : la fee, fiere, montre les difficultes (une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.proud_told && self.proud_due() && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.proud_told = true;
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Proud, page: 0, t: 0.0, ask: None };
        }
        // 5e stage gagne : la fee annonce le defi du jour (une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.daily_told && self.daily_open() && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.daily_told = true;
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Daily, page: 0, t: 0.0, ask: None };
        }
        // Arrghus vaincu : la fee explique la nouvelle fusion des bombes (une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.keg_told && self.profile.weapons.contains("powder_keg") && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.keg_told = true;
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Keg, page: 0, t: 0.0, ask: None };
        }
        // 7e stage gagne : la fee annonce le marchand ambulant (une fois par profil)
        if matches!(self.state, State::Title { .. })
            && self.menu_t > 0.8
            && !self.profile.merchant_told
            && self.merchant_open()
            && !self.opts.uicheck
            && !self.opts.demo
            && !self.opts.scripted
        {
            self.sfx(ctx, "fairy");
            self.profile.merchant_told = true;
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Roamer, page: 0, t: 0.0, ask: None };
        }
        // les douze stages gagnes : la fee annonce que la Triforce s'eveille (une fois par prestige ; 1.5.3 : pas un mot de la Triforce rouge)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.prestige_told && self.profile.prestige < profiles::PRESTIGE_MAX && self.prestige_ready() && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.prestige_told = true;
            self.profile.save_synced(&ctx.root);
            let talk = if self.profile.prestige == 0 { fairy_tip::Talk::Prestige } else { fairy_tip::Talk::PrestigeAgain };
            self.state = State::Fairy { talk, page: 0, t: 0.0, ask: None };
        }
        // apres deux defaites, une fee vient parler de la Boutique (une fois, l'ecran titre installe)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && fairy_tip::due(&self.profile) && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            // une seule fois par profil, meme si le jeu est quitte pendant qu'elle parle
            self.profile.fairy_tip = true;
            self.profile.save_synced(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Shop, page: 0, t: 0.0, ask: None };
        }
    }

    /// L'ecran en cours, une image. Faux : la suite est deja posee.
    pub(super) fn menu_state(&mut self, ctx: &mut Ctx, nav: &NavIn, pause: bool, dt: f32) -> bool {
        let view = ctx.view;
        let state = std::mem::replace(&mut self.state, State::Playing);
        self.state = match state {
            State::Playing if self.watch.is_some() => match self.update_watch(ctx, nav, pause) {
                Some(s) => s,
                None => return false,
            },
            State::Title { sel } if self.opts.replay_in.is_some() && self.watch.is_none() => {
                let rep = self.opts.replay_in.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| Replay::from_text(&t));
                match rep {
                    Some(rep) => {
                        // nom affiche : celui du fichier (captures)
                        let name = self.opts.replay_in.as_ref().and_then(|p| p.file_stem()).map_or("essai".into(), |s| s.to_string_lossy().into_owned());
                        self.start_replay(ctx, rep, name, (scores::WORLD, 0, 0, 1));
                        // captures : --menu replay, les dernieres secondes puis l'ecran de fin, comme pour un joueur
                        // --menu debut_replay : depuis la presentation du heros
                        if self.opts.menu.as_deref() == Some("debut_replay") {
                            self.opts.replay_in = None;
                        }
                        if self.opts.menu.as_deref() == Some("replay") {
                            self.opts.replay_in = None;
                            if let Some(w) = self.watch.as_mut() {
                                w.seek_to(w.rep.ticks().saturating_sub(60));
                            }
                        }
                    }
                    None => {
                        log::error!("replay : fichier illisible");
                        ctx.quit();
                    }
                }
                if self.watch.is_none() {
                    // replay refuse (autre version) : --verify ne rend rien, la partie reste a verifier
                    log::error!("replay : illisible par cette version");
                    ctx.quit();
                    State::Title { sel }
                } else {
                    return false;
                }
            }
            // 1.2.2 : fenetre d'une partie ouverte depuis le panneau
            State::Title { sel } if self.build_view.is_some() => self.title_window(ctx, nav, sel),
            // 1.3.3 : recompenses du defi affichees : un premier appui va au bout de la scene, le suivant la ferme (seule au bout de SHOW s)
            State::Title { sel } if self.daily_party.is_some() => {
                let press = nav.confirm || nav.back || nav.click;
                let mut sounds = Vec::new();
                if let Some((p, t0)) = &mut self.daily_party {
                    let t = (ctx.real_time - *t0) as f32;
                    sounds = p.sounds(t - dt, t);
                    if t > 0.4 && press && t < p.done() {
                        *t0 = ctx.real_time - p.done() as f64;
                    } else if (press && t >= p.done()) || t > crate::dailyparty::SHOW {
                        self.daily_party = None;
                        sounds = vec![("confirm", 1.0, 1.0)];
                    }
                }
                for (s, gain, pitch) in sounds {
                    self.sfx_scene(ctx, s, gain, pitch);
                }
                State::Title { sel }
            }
            State::Title { sel } => self.update_title(ctx, nav, sel),
            State::DlcTitle { t, sel } => self.update_dlc_title(ctx, nav, dt, t, sel),
            State::Modes { sel } => self.update_modes(ctx, nav, sel),
            State::Glade => match self.update_glade(ctx, nav, dt, pause) {
                Some(s) => s,
                None => return false,
            },
            State::QuestTaken { t } => match self.update_quest_taken(ctx, t + dt) {
                Some(s) => s,
                None => return false,
            },
            State::Changelog { mut scroll } => {
                let before = scroll;
                let done = crate::changelog::input(nav, view, &self.lang, ctx.atlas.font("main"), &mut scroll);
                if done {
                    self.sfx(ctx, "confirm");
                    State::Title { sel: self.title_items().len() }
                } else {
                    if scroll != before {
                        self.sfx(ctx, "cursor");
                    }
                    State::Changelog { scroll }
                }
            }
            State::CharSelect { page, sel } => self.update_char_select(ctx, nav, page, sel),
            State::Custom { tab, sel } => self.update_custom(ctx, nav, tab, sel),
            State::SetFind { sel, cur } => self.update_set_find(ctx, nav, sel, cur),
            State::AuraParty { t } => self.update_aura_party(ctx, nav, dt, t),
            State::SkinBuy { page, sel, skin, ans } => self.update_skin_buy(ctx, nav, page, sel, skin, ans),
            State::StageSelect { sel } => self.update_stage_select(ctx, nav, sel),
            State::DailyDress { t, who, pick, since, got, ask } => self.update_dress(ctx, nav, dt, (t, who, pick, since, got, ask)),
            State::Present { t, who } => match self.update_present(ctx, nav, dt, t, who) {
                Some(s) => s,
                None => return false,
            },
            State::DailyIntro { t, mut sel, mut held } => {
                if t == 0.0 {
                    self.sfx(ctx, "daily_open");
                }
                let t = t + dt;
                // detail des reliques : l'une apres l'autre, ou au choix (gauche / droite)
                let n = self.daily.as_ref().map_or(0, |d| d.rules.equipped.len()).max(1);
                if t >= daily_intro::SHOWN {
                    held += dt;
                }
                if nav.left || nav.right || held >= daily_intro::RELIC_HOLD {
                    sel = if nav.left { sel + n - 1 } else { sel + 1 } % n;
                    held = 0.0;
                }
                // essai des replays (--demo) : le resume se ferme seul
                if !(nav.confirm || nav.click || (self.opts.demo && t > 1.0)) {
                    State::DailyIntro { t, sel, held }
                } else if t < daily_intro::SHOWN {
                    // premier appui : tout s'affiche d'un coup
                    State::DailyIntro { t: daily_intro::SHOWN, sel, held }
                } else {
                    self.sfx(ctx, "confirm");
                    State::Playing
                }
            }
            State::Arrival { t } => {
                let t2 = t + dt;
                for s in crate::arrival::sounds(t, t2) {
                    self.sfx_scene(ctx, s, 1.0, 1.0);
                }
                if t2 >= crate::arrival::END || (t2 > crate::arrival::SKIP_AFTER && (nav.confirm || nav.click)) {
                    self.after_arrival.take().unwrap_or(State::Playing)
                } else {
                    State::Arrival { t: t2 }
                }
            }
            State::ChanceReveal { t } => {
                let t2 = t + dt;
                // tic du rouleau qui ralentit, puis chaque arret
                let (lands, tick) = self.chance().map_or(([false; 2], false), |(s, got)| {
                    let reels = daily_intro::chance_reels(s, got);
                    let at = [daily_intro::GOOD_LAND, daily_intro::BAD_LAND];
                    let lands = at.map(|l| t < l && t2 >= l);
                    let tick = reels.iter().zip(at).any(|((v, k), l)| t2 < l && t2 > l * 0.5 && daily_intro::reel(t, l, v.len(), *k) != daily_intro::reel(t2, l, v.len(), *k));
                    (lands, tick)
                });
                if lands[0] {
                    self.sfx(ctx, "relic");
                } else if lands[1] {
                    self.sfx(ctx, "equip");
                } else if tick {
                    self.sfx(ctx, "cursor");
                }
                if !(nav.confirm || nav.click) {
                    State::ChanceReveal { t: t2 }
                } else if t2 < daily_intro::CHANCE_SHOWN {
                    State::ChanceReveal { t: daily_intro::CHANCE_SHOWN }
                } else {
                    self.sfx(ctx, "confirm");
                    State::Playing
                }
            }
            State::Victory { t, sel } => match self.update_victory(ctx, nav, dt, t, sel) {
                Some(s) => s,
                None => return false,
            },
            State::Shop { tab, sel } => self.update_shop(ctx, nav, tab, sel, None, false).unwrap_or(State::Title { sel: TITLE_SHOP }),
            State::Prep { tab, sel, stats } => match self.update_shop(ctx, nav, tab, sel, stats, true) {
                Some(s) => s,
                // partie lancee : l'etat est deja celui de la partie
                None => return false,
            },
            State::Records { tab, sel, armed } => self.update_records(ctx, nav, tab, sel, armed),
            State::Words { sel, gift, shown } => self.update_words(ctx, nav, sel, gift, shown),
            State::Players { sel } => self.update_players(ctx, nav, sel),
            State::DeleteAsk { step, sel, t } => self.update_delete_ask(ctx, nav, dt, step, sel, t),
            State::NameEntry { purpose, text, sel } => self.update_name(ctx, nav, purpose, text, sel),
            State::CharFind { page, sel, cur } => self.update_char_find(ctx, nav, page, sel, cur),
            State::Avatars { sel, setup } => self.update_avatars(ctx, nav, sel, setup),
            State::Gallery { wing } => self.update_gallery(ctx, nav, wing, dt),
            State::Coop { sel } => self.update_coop_menu(ctx, nav, sel),
            State::Lobby { sel } => self.update_lobby(ctx, nav, sel),
            State::Scores { tab, sel, stage, players } => self.update_scores(ctx, nav, (tab, sel, stage), players),
            State::Controls { tab, sel, wait, from_title } => self.update_controls(ctx, nav, tab, sel, wait, from_title, dt),
            State::About { sel, toast } => self.update_about(ctx, nav, dt, sel, toast),
            State::Playing => {
                let lost_focus = !ctx.input.focused && self.opts.bench.is_none() && !self.opts.demo;
                if pause || lost_focus {
                    self.sfx(ctx, "pause");
                    ctx.audio.duck_music(0.35, 0.25);
                    State::Paused { sel: 0 }
                } else {
                    State::Playing
                }
            }
            State::Paused { sel } => match self.update_paused(ctx, nav, sel) {
                Some(s) => s,
                None => return false,
            },
            State::QuitAsk { item, sel } => match self.update_quit_ask(ctx, nav, item, sel) {
                Some(s) => s,
                None => return false,
            },
            State::Options { sel, from_title } => self.update_options(ctx, nav, sel, from_title),
            State::LevelUp { offers, sel, t } => match self.update_level_up(ctx, nav, dt, offers, sel, t) {
                Some(s) => s,
                None => return false,
            },
            State::Reward { offers, sel, t } => match self.update_reward(ctx, nav, dt, offers, sel, t) {
                Some(s) => s,
                None => return false,
            },
            State::Fortune { phase, sel, t } => match self.update_fortune(ctx, nav, phase, sel, t + dt, dt) {
                Some(s) => s,
                None => return false,
            },
            State::Witch { sel, t } => match self.update_witch(ctx, nav, sel, t + dt) {
                Some(s) => s,
                None => return false,
            },
            State::Morshu { sel, t } => match self.update_morshu(ctx, nav, sel, t + dt) {
                Some(s) => s,
                None => return false,
            },
            State::Merchant { sel, t, warn } => match self.update_merchant(ctx, nav, sel, t + dt, (warn - dt).max(0.0)) {
                Some(s) => s,
                None => return false,
            },
            State::Swap { t, slot, old, new } => match self.update_swap(ctx, t, t + dt, slot, old, new) {
                Some(s) => s,
                None => return false,
            },
            State::EvoChoice { options, big, sel, t } => self.update_evo_choice(ctx, nav, dt, options, big, sel, t),
            State::Unlocks { items, t, next } => match self.update_unlocks(ctx, nav, dt, items, t, next) {
                Some(s) => s,
                None => return false,
            },
            State::Chest { reward, big, t } => match self.update_chest(ctx, nav, dt, reward, big, t) {
                Some(s) => s,
                None => return false,
            },
            State::Dying(t) => {
                let t = t + dt;
                if t > 1.8 && !self.pending_unlocks.is_empty() {
                    State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: if self.quest.is_some() { menus::AfterUnlock::Glade } else { menus::AfterUnlock::Dead } }
                } else if t > 1.8 && self.quest.is_some() {
                    self.enter_glade(ctx);
                    return false;
                } else if t > 1.8 {
                    State::Dead { t: 0.0, sel: 0 }
                } else {
                    State::Dying(t)
                }
            }
            State::Dead { t, sel } => match self.update_dead(ctx, nav, dt, t, sel) {
                Some(s) => s,
                None => return false,
            },
            State::GanonDeath { t, pos } => {
                let t2 = t + dt;
                // dernier boss du DLC : la meme scene, a la facon de The Minish Cap
                let vaati = self.world.map.dlc > 0;
                let (sounds, struck, long) = if vaati { (&vaatiend::SFX[..], vaatiend::STRUCK, vaatiend::LONG) } else { (&ending::DEATH_SFX[..], 3.7, ending::DEATH) };
                if vaati && t < vaatiend::JINGLE && t2 >= vaatiend::JINGLE {
                    self.play_music(ctx, "mc_element", 0.0);
                }
                for &(at, s, g, r) in sounds {
                    if t < at && t2 >= at {
                        self.sfx_scene(ctx, s, g, r);
                    }
                }
                // Pyramid of WTF? : les memes effets, de toutes les couleurs
                let wtf = self.world.map.cast;
                let (k0, k1) = ((t * ending::BLASTS) as u32, (t2 * ending::BLASTS) as u32);
                if k1 != k0 && t2 < struck {
                    let at = pos + ending::blast_offset(k1);
                    self.juice.anim(self.vis.explosion, at, 0.5);
                    if wtf {
                        for j in 0..5 {
                            self.juice.debris(at, Vec2::ZERO, 2, crate::worldrec::rainbow(k1 as f32 * 0.13 + j as f32 * 0.2), 140.0, false);
                        }
                    } else if vaati {
                        self.juice.debris(at, Vec2::ZERO, 10, vaatiend::blast(k1).1, 140.0, true);
                    } else {
                        self.juice.debris(at, Vec2::ZERO, 10, if k1 % 2 == 0 { GOLD } else { WHITE }, 140.0, true);
                    }
                    self.juice.add_trauma(0.35, 1.0);
                }
                if t < struck && t2 >= struck {
                    self.juice.add_trauma(1.0, 1.0);
                    for k in 0..4 {
                        self.juice.ring(pos - Vec2::new(0.0, 16.0), 6.0 + k as f32 * 12.0, 120.0 + k as f32 * 70.0, 0.7 + k as f32 * 0.2, if wtf { crate::worldrec::rainbow(k as f32 * 0.25) } else if k % 2 == 0 { GOLD } else { WHITE });
                    }
                }
                if t2 >= long {
                    self.resume(ctx);
                    return false;
                }
                State::GanonDeath { t: t2, pos }
            }
            State::Chance { t, sel } => self.update_chance(ctx, nav, t, sel, dt),
            State::Offering { tier, t, before, price, sel } => {
                let t2 = t + dt;
                for (s, pitch) in offering::sounds(t, t2) {
                    self.sfx_scene(ctx, s, 1.0, pitch);
                }
                // pas de passage : un appui seulement une fois la scene finie
                if t2 > offering::READY && (nav.confirm || nav.click || nav.back) {
                    self.sfx(ctx, "confirm");
                    let m = self.menu_music();
                    self.play_music(ctx, &m, 0.8);
                    State::Shop { tab: shop::TAB_OFFERINGS, sel }
                } else {
                    State::Offering { tier, t: t2, before, price, sel }
                }
            }
            State::WorldRec { t } => {
                let rec = self.world_rec.front().cloned().unwrap_or_default();
                let tap = nav.confirm || nav.click || nav.back;
                let done = crate::worldrec::done(&rec);
                // appui pendant que les rubis arrivent : tous d'un coup
                let skip = tap && t > crate::worldrec::READY && t < done;
                if skip {
                    self.sfx_scene(ctx, "reward", 1.0, 1.0);
                }
                let t = if skip { done } else { t };
                for (s, g, r) in crate::worldrec::sounds(&rec, t, t + dt) {
                    self.sfx_scene(ctx, s, g, r);
                }
                // robot d'essai (--demo) : la scene se ferme seule
                if t >= done && !skip && (tap || (self.opts.demo && t > 6.0)) {
                    // un autre record attend (defi du jour et stage battus par la meme partie) : sa scene suit
                    self.world_rec.pop_front();
                    if let Some(g) = &mut self.glade {
                        // cet appui ne parle pas a l'arbre
                        g.held = true;
                    }
                    self.sfx(ctx, "confirm");
                    ctx.audio.duck_music(1.0, 0.6);
                    self.after_talk.take().unwrap_or(State::Title { sel: 0 })
                } else {
                    State::WorldRec { t: t + dt }
                }
            }
            State::PrestigeAsk { sel, t, sure } => self.update_prestige_ask(ctx, nav, dt, sel, t, sure),
            State::Shelter { sel } => self.update_shelter(ctx, nav, sel),
            State::ShelterScene { t } => self.update_shelter_scene(ctx, nav, dt, t),
            State::Prestige { t } => self.update_prestige(ctx, nav, dt, t),
            State::Carp { t, shop } => {
                let t2 = t + dt;
                if t == 0.0 {
                    ctx.audio.duck_music(0.12, 0.3);
                }
                for s in crate::carp::sounds(t, t2) {
                    self.sfx_scene(ctx, s, 1.0, 1.0);
                }
                if t < crate::carp::VOICE && t2 >= crate::carp::VOICE {
                    ctx.audio.play_jingle("magikarp");
                }
                if t2 > crate::carp::READY && (nav.confirm || nav.click || nav.back) {
                    ctx.audio.stop_jingle(0.3);
                    ctx.audio.duck_music(1.0, 0.6);
                    self.sfx(ctx, "confirm");
                    State::Shop { tab: shop::TAB_CHARS, sel: shop }
                } else {
                    State::Carp { t: t2, shop }
                }
            }
            State::Credits { t, scroll, wait } => self.update_credits(ctx, nav, dt, t, scroll, wait),
            State::Fairy { talk, page, t, ask } => match fairy_tip::update(ctx, &self.lang, talk, &self.fairy_fill(ctx), nav, dt, page, t, ask) {
                fairy_tip::Step::Stay { page, t, ask } => State::Fairy { talk, page, t, ask },
                fairy_tip::Step::Sfx(s, page, t, ask) => {
                    self.sfx(ctx, s);
                    State::Fairy { talk, page, t, ask }
                }
                fairy_tip::Step::Done if talk == fairy_tip::Talk::Merchant => {
                    self.sfx(ctx, "confirm");
                    State::Merchant { sel: 0, t: 0.0, warn: 0.0 }
                }
                fairy_tip::Step::Done => {
                    self.sfx(ctx, "fairy");
                    match talk {
                        fairy_tip::Talk::Shelter | fairy_tip::Talk::ShelterDark => State::Shelter { sel: 0 },
                        fairy_tip::Talk::Shop => State::Title { sel: TITLE_SHOP },
                        fairy_tip::Talk::Victory | fairy_tip::Talk::Minish | fairy_tip::Talk::Mojo(_) => self.home(),
                        fairy_tip::Talk::Daily => State::Title { sel: TITLE_DAILY },
                        fairy_tip::Talk::Prestige | fairy_tip::Talk::PrestigeAgain => State::Title { sel: title::TRIFORCE },
                        fairy_tip::Talk::Keg | fairy_tip::Talk::Roamer | fairy_tip::Talk::Proud => State::Title { sel: 0 },
                        // lu ou passe : le code l'attend, cache
                        fairy_tip::Talk::Words => State::Words { sel: 0, gift: true, shown: false },
                        fairy_tip::Talk::Gift => self.after_talk.take().unwrap_or(State::Title { sel: TITLE_SHOP }),
                        fairy_tip::Talk::Intro | fairy_tip::Talk::Merchant | fairy_tip::Talk::Helper => {
                            self.resume(ctx);
                            return false;
                        }
                    }
                }
            },
        };
        true
    }
}
