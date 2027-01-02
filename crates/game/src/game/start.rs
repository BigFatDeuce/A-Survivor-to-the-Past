//! Lancement du jeu : chargement, options de la ligne de commande et ecrans demandes par `--menu` (essais, captures).
use super::*;

impl Game {
    pub fn new(ctx: &mut Ctx, opts: Options) -> Game {
        let content = load_content(&ctx.root);
        let audio_cfg = AudioConfig::load(&ctx.root);
        for (name, r) in &audio_cfg.sfx {
            ctx.audio.set_rule(
                name,
                engine::audio::SfxRule {
                    max_voices: r.max_voices,
                    min_interval: r.min_interval,
                    volume: r.volume,
                    pitch_jitter: r.pitch_jitter,
                },
            );
        }
        let settings = Settings::load(&ctx.root);
        let updater = Updater::new(&ctx.root, opts.update_source.clone());
        settings.apply_audio(&mut ctx.audio);
        ctx.perf = settings.perf;
        let base_bindings = load_bindings(&ctx.root);
        let bindings = settings.bindings(&base_bindings);
        let lang = Lang::load(&ctx.root, opts.lang.as_deref().unwrap_or(&settings.lang));
        let lang_names = LANGS.iter().map(|c| Lang::name_of(&ctx.root, c)).collect();
        let ch = content.characters.get(&opts.character).unwrap_or_else(|| panic!("personnage {}", opts.character));
        let map = content.maps.get(&opts.map).unwrap_or_else(|| panic!("carte {}", opts.map));
        let world = Self::make_world(&content, &opts);
        let vis = Vis::new(&ctx.atlas, &content, ch, map);
        let mut g = Game {
            debug: opts.bench.is_some(),
            opts,
            content,
            audio_cfg,
            world,
            vis,
            juice: Juice::new(),
            hud: Hud::new(),
            director: Director::new(),
            state: State::Playing,
            settings,
            base_bindings,
            bindings,
            lang,
            lang_names,
            nav: Nav::new(),
            cam: None,
            frame_dt: 0.0,
            rupee_chain: 0,
            star_fx: false,
            star_hue: 0.0,
            rupee_chain_t: 0.0,
            cucco: Vec::new(),
            low_hp_t: 0.0,
            ghost_t: 0.0,
            dust_t: 0.0,
            // 1.4.0 : graine d'horloge (fixe, elle donnait les memes tirages a chaque lancement du jeu)
            rng: Rng::new(web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(99, |d| d.as_nanos() as u64)),
            sort: Vec::with_capacity(8192),
            behind: Vec::new(),
            bench_angle: 0.0,
            demo_mv: Vec2::ZERO,
            coop_press: (false, false),
            report_t: 0.0,
            events: Vec::with_capacity(1024),
            tick_area_hits: 0,
            mass_fx_cd: 0.0,
            suppress: false,
            touch: crate::touch::Touch::default(),
            zoom: 1.0,
            skin_browse: None,
            fallback: None,
            view_zoom: 1.0,
            zoom_wheel: 0.0,
            boss_music: false,
            guest_veil: 0.0,
            kammy_gaze: Default::default(),
            ending_run: false,
            congrats: None,
            credits: None,
            credits_replay: false,
            offering_next: None,
            chance_roll: None,
            after_arrival: None,
            helper_talk: false,
            gift_talk: false,
            after_talk: None,
            title_vis: TitleVis::new(ctx),
            mc_title: crate::mctitle::McTitle::new(ctx),
            vaati_end: crate::vaatiend::VaatiEnd::new(ctx),
            title_since: None,
            tri_taps: (0, 0.0),
            prestige_fx: None,
            champion_since: None,
            weather_vis: WeatherVis::new(&ctx.atlas),
            prop_buf: Vec::new(),
            links: Links::load(&ctx.root),
            menu_t: 0.0,
            hide_cursor: false,
            char_turn: (0, 0, 0.0),
            updater,
            update_started: false,
            thunder: None,
            profile: Profile::load(&ctx.root),
            stage_ids: Vec::new(),
            score_ids: Vec::new(),
            world_open: false,
            runs: None,
            world_top: 0,
            run_open: false,
            run_kills: Vec::new(),
            run_bosses: 0,
            run_elites: 0,
            run_chests: 0,
            last_banked: 0,
            caught: None,
            last_unlocked: None,
            last_modes: Vec::new(),
            last_trophies: Vec::new(),
            last_relics: Vec::new(),
            run_relics: Vec::new(),
            last_chars: Vec::new(),
            run_new_weapons: Vec::new(),
            witch_offer: Vec::new(),
            merchant_offer: Vec::new(),
            fortune_played: [0; 2],
            run_bank_mult: 1.0,
            npc_met: None,
            drink: None,
            checkpoint_at: 0.0,
            checkpointing: false,
            was_focused: true,
            pending_unlocks: Vec::new(),
            meta: Meta::load(&ctx.root),
            hub_toast: (String::new(), 0.0),
            beast: None,
            trinexx: Default::default(),
            leash: Default::default(),
            boss_parts: Default::default(),
            beast_bought: f64::MIN,
            fig_ask: None,
            name_ask: None,
            revive_fx: None,
            reward_fx: None,
            land_squash: 0.0,
            hammer_fx: None,
            merchant_salt: 0,
            witch_visits: 0,
            shot_hit: Vec::new(),
            online: Online::default(),
            cloud_code: None,
            words_wanted: false,
            cloud_slot: 0,
            words_tried: false,
            cloud_dirty: None,
            cloud_fails: 0,
            cloud_checked: None,
            cloud_id: String::new(),
            cloud_retry: 0.0,
            cloud_sent: None,
            last_score: None,
            run_marks: Vec::new(),
            rush_end: None,
            daily_run: None,
            daily_slot: 0,
            publish_slot: 0,
            world_rec: Default::default(),
            curtains_up: false,
            last_aura: None,
            curtains_at: None,
            dlc: false,
            beast_book: records::MAIN,
            last_parts: None,
            slots: Vec::new(),
            publishing: None,
            auto_publish: None,
            jukebox_try: None,
            jukebox_playing: false,
            shuffle: Default::default(),
            music_since: 0.0,
            card: None,
            gallery: None,
            quest: None,
            glade: None,
            after_arrive: None,
            quest_pick: false,
            coop: None,
            coop_ready: false,
            coop_rules: None,
            coop_seals: Vec::new(),
            daily: None,
            title_note: (String::new(), 0.0),
            daily_party: None,
            shelter: Default::default(),
            rename_wait: 0.0,
            rename_name: String::new(),
            rename_old: Vec::new(),
            rename_title: 0,
            claim_asked: String::new(),
            claim_at: f64::INFINITY,
            champ_asked: String::new(),
            quest_sending: None,
            quest_retry: 0.0,
            coop_rerolls: 0,
            others_vis: Vec::new(),
            coop_names: Vec::new(),
            coop_prestige: Vec::new(),
            coop_auras: Vec::new(),
            coop_chars: String::new(),
            proj_ends: Vec::new(),
            char_top: 0,
            char_query: Default::default(),
            char_draft: Default::default(),
            set_query: Vec::new(),
            set_draft: Vec::new(),
            fit: None,
            custom_ask: None,
            custom_from: None,
            shop_query: String::new(),
            shop_unowned: false,
            char_lock: false,
            title_panel: 0,
            panel_anim: (0, 0.0),
            title_net: true,
            build_view: None,
            rec: None,
            rec_view: Vec2::ZERO,
            run_rng: Rng::new(1),
            watch: None,
            watch_back: None,
            replay_wait: None,
            ahead: None,
            racing: false,
            seek_test: 0,
            #[cfg(feature = "banc")]
            live: None,
            #[cfg(feature = "banc")]
            live_out: 0.0,
        };
        #[cfg(feature = "test_unlock")]
        unlock_everything(&mut g.profile, &g.content, &g.meta);
        g.shot_hit = g
            .vis
            .shots
            .iter()
            .map(|&(a, _)| {
                let f = ctx.atlas.frame(a, 0.0);
                0.5 * f.w.min(f.h) as f32
            })
            .collect();
        g.world.shot_hit = g.shot_hit.clone();
        #[cfg(feature = "banc")]
        if let Some(text) = g.opts.banc.take() {
            let (setup, view) = crate::lab::live::first(&text);
            g.live = Some(g.bench_load(ctx, setup, view));
            return g;
        }
        g.stage_ids = stages::stage_ids(&g.content);
        g.score_ids = g.stage_ids.iter().cloned().chain(stages::dlc_ids(&g.content)).chain([crate::quest::FIRST.to_string()]).collect();
        g.meta.complete_wardrobe(&g.content);
        g.slots = profiles::all_slots(&ctx.root);
        g.run_kills = vec![0; g.content.enemies.len()];
        if let Some(v) = g.opts.video {
            g.settings.video = v;
        }
        // essais (demo, charge, depart avance) : directement en partie, sinon ecran titre
        // couleurs choisies (profil, ou --skin pour les essais) : sprite du personnage
        g.profile.recover_arms(&g.content, &ctx.root);
        crate::trophies::recover(&g.content, &g.meta, &mut g.profile, &ctx.root);
        let mut skins = g.profile.clone();
        if let Some(k) = g.opts.skin {
            skins.skins.insert(g.opts.character.clone(), k);
            // essai d'une couleur : portee meme sans l'avoir achetee (profil copie, pas enregistre)
            if let Some(s) = g.content.characters.get(&g.opts.character).and_then(|d| d.skins.get(k)) {
                skins.wardrobe.insert(s.0.clone());
            }
        }
        chars::apply_skins(&mut g.content, &skins, &g.meta);
        let map = g.opts.map.clone();
        g.set_map(ctx, &map);
        g.step_vis(ctx);
        g.hud.relics = g.relic_icons(&ctx.atlas);
        if g.opts.give.iter().any(|i| i == "relics") {
            // captures : trois reliques dans le HUD, sans toucher au profil
            g.hud.relics = g.meta.relics.iter().take(3).filter_map(|r| ctx.atlas.find(&r.icon, "0")).collect();
        }
        if let Some(gear) = &g.opts.gear {
            g.hud.relics = g.meta.relics.iter().filter(|r| gear.relics.contains(&r.id)).filter_map(|r| ctx.atlas.find(&r.icon, "0")).collect();
        }
        let o = &g.opts;
        // essai --replay-in : par l'ecran titre (le replay s'y lance), meme avec --give
        let direct = (o.play || o.demo || o.bench.is_some() || o.start_time > 0.0 || !o.give.is_empty()) && o.replay_in.is_none();
        // premier lancement (aucun joueur enregistre) : nom et portrait avant tout le reste
        let first_run = !direct && g.opts.menu.is_none() && !g.opts.uicheck && !g.opts.scripted && g.opts.replay_in.is_none() && profiles::all_slots(&ctx.root).iter().all(Option::is_none);
        #[cfg(feature = "test_unlock")]
        {
            seed_carp_players(&ctx.root);
            g.slots = profiles::all_slots(&ctx.root);
        }
        if g.opts.menu.as_deref().is_some_and(|m| m.starts_with("replay_")) {
            g.sample_watch();
        }
        g.state = match g.opts.menu.as_deref() {
            None if first_run => State::NameEntry { purpose: NamePurpose::Setup, text: String::new(), sel: 0 },
            Some("setup") => State::NameEntry { purpose: NamePurpose::Setup, text: String::new(), sel: 0 },
            // 1.4.2 : curseur sur le portrait de l'ecran titre
            Some("title_avatar") => State::Title { sel: title::TRIFORCE },
            // robot qui joue une quete entiere (`demo_glade`)
            Some("quest_auto") => {
                if g.profile.quest.is_none() {
                    g.start_quest(ctx, "link");
                } else {
                    g.enter_glade(ctx);
                }
                std::mem::replace(&mut g.state, State::Playing)
            }
            Some(m) if m.starts_with("clairiere_") => {
                let what = m[10..].to_string();
                g.quest_sample(ctx, &what)
            }
            Some(m @ ("modes" | "modes_minish" | "modes_quest")) => State::Modes { sel: match m { "modes" => crate::modes::PAST, "modes_minish" => crate::modes::MINISH, _ => crate::modes::QUEST } },
            // ecran titre des stages du DLC : son arrivee, ou deja en place
            Some(m @ ("dlc_title" | "dlc_play")) => {
                g.dlc = true;
                State::DlcTitle { t: if m == "dlc_title" { 0.0 } else { crate::mctitle::DONE }, sel: 0 }
            }
            Some("avatars") => State::Avatars { sel: g.profile.avatar, setup: false },
            // essais avec --demo : --menu coop_auto cree une salle, coop_auto_<CODE> la rejoint (pret d'office)
            Some(m) if m.starts_with("coop_auto") => {
                let room = m.strip_prefix("coop_auto_").unwrap_or("new").to_owned();
                g.coop_open(&room);
                g.coop_ready = true;
                State::Lobby { sel: 0 }
            }
            // --menu coop_menu, coop_salon, coop_partie... : ecrans de la coop avec une salle factice
            Some(m) if m.starts_with("coop_") => {
                let m = m.to_owned();
                let _ = g.coop_screen(ctx, &m);
                match m.as_str() {
                    "coop_menu" => State::Coop { sel: 0 },
                    // choix en pleine partie, protege (_expose : plus protege)
                    m if m.starts_with("coop_partie_choix") => State::LevelUp { offers: g.world.roll_offers(), sel: 0, t: 1.0 },
                    m if m.starts_with("coop_partie") => State::Playing,
                    "coop_modes" => State::Modes { sel: crate::modes::QUEST },
                    "coop_stages" | "coop_stages_dlc" => {
                        g.dlc = m.ends_with("_dlc");
                        State::StageSelect { sel: 4 }
                    }
                    _ => State::Lobby { sel: 1 },
                }
            }
            // --menu gallery (aile des armes), gallery_<aile>, gallery_trophy_<n> (fiche du trophee n) ou
            // gallery_char_<id> (fiche d'un personnage)
            Some(m) if m.starts_with("gallery") => {
                let trophy = m.strip_prefix("gallery_trophy_").and_then(|k| k.parse().ok()).map(|k| (records::TAB_TROPHIES, k));
                let ch = m.strip_prefix("gallery_char_").and_then(|id| chars::roster(&g.content).iter().position(|r| r == id)).map(|k| (records::CARD_CHARS, k));
                let card = trophy.or(ch);
                let wing = if card.is_some() { 0 } else { m.strip_prefix("gallery_").and_then(|k| k.parse().ok()).unwrap_or(1) };
                g.card = card.map(|(t, k)| (t, k, ctx.real_time - 10.0));
                g.gallery = Some(gallery::Room::new(&g.content, &g.meta, &g.profile, wing));
                State::Gallery { wing }
            }
            Some("title") => State::Title { sel: 0 },
            // logo du champion, avec les cristaux (captures)
            Some("champion") => State::Title { sel: 0 },
            Some("about") => State::About { sel: 0, toast: 0.0 },
            Some("pause") => State::Paused { sel: 1 },
            Some("quit_restart") => State::QuitAsk { item: 2, sel: 0 },
            Some("quit_title") => State::QuitAsk { item: 3, sel: 0 },
            // tirage du Sceau du hasard : arrete, ou en train de tourner
            Some(m @ ("chance_reveal" | "chance_reveal_spin")) => {
                g.profile.seals.insert("luck".into());
                State::ChanceReveal { t: if m == "chance_reveal" { 9.0 } else { 0.9 } }
            }
            // 1.3.0 : roulette du Sceau du hasard (profil en memoire) : chance_roll:<relances deja faites>
            Some(m) if m.starts_with("chance_roll") => {
                g.profile.seals.insert("luck".into());
                let draw = g.chance().map(|c| c.1);
                let mut roll = crate::chance_roll::Roll::new(draw.expect("tirage"));
                roll.spins = m[11..].trim_start_matches(':').parse().unwrap_or(0);
                g.chance_roll = Some(roll);
                State::Chance { t: 0.0, sel: crate::chance_roll::PLAY }
            }
            // reliques gagnees en partie, montrees dans la pause
            Some("pause_relics") => {
                // deux reliques a malus (en rouge) parmi elles
                g.run_relics = g.meta.relics.iter().take(4).map(|r| r.id.clone()).chain(["red_mail".into(), "golden_sword".into()]).collect();
                State::Paused { sel: 1 }
            }
            // les six aux plus longues listes de bonus : celles qu'on peut equiper ensemble, ou (_all) sans cette limite
            Some(m @ ("pause_relics_max" | "pause_relics_all")) => {
                g.run_relics = crate::meta::longest_relics(&g.meta.relics, 6, m == "pause_relics_max");
                State::Paused { sel: 1 }
            }
            Some("options") => State::Options { sel: 1, from_title: false },
            Some("title_options") => State::Options { sel: 1, from_title: true },
            Some("gameover") => State::Dead { t: 1.0, sel: 0 },
            Some("stages") => State::StageSelect { sel: 0 },
            Some("dlc") => {
                g.dlc = true;
                State::StageSelect { sel: 0 }
            }
            Some("dlc_chars") => {
                g.dlc = true;
                g.char_select()
            }
            // captures : stages_<k> (stages caches fermes), stages_open_<k> (leves), stages_lift_<k> (ils se levent)
            Some(m) if m.starts_with("stages_") => {
                let k = m.rsplit('_').next().and_then(|k| k.parse().ok()).unwrap_or(0);
                if !m.starts_with("stages_open") && !m.starts_with("stages_lift") {
                    g.profile.stages.remove(&g.stage_ids[stages::LAST]);
                } else {
                    g.profile.stages.entry(g.stage_ids[stages::LAST].clone()).or_default().wins = 1;
                    g.profile.curtains = m.starts_with("stages_open");
                }
                State::StageSelect { sel: k }
            }
            // auras_prestige<n>_<k> : apres n prestiges
            Some(m) if m.starts_with("auras_prestige") => {
                let mut v = m["auras_prestige".len()..].split('_').filter_map(|x| x.parse::<usize>().ok());
                g.profile.prestige = v.next().unwrap_or(1) as u32;
                g.profile.aura_party = true;
                let sel = v.next().unwrap_or(50);
                g.profile.aura = sel.checked_sub(1).map_or("", crate::aura::id).to_string();
                State::Custom { tab: crate::custom::AURA, sel }
            }
            // captures : auras (debut), auras_<k> (tout gagne, curseur sur k, portee), auras_party (la surprise)
            Some("auras") => {
                for s in g.stage_ids.iter().take(4) {
                    g.profile.stages.entry(s.clone()).or_default().wins = 1;
                }
                for s in g.stage_ids.iter().skip(4) {
                    g.profile.stages.remove(s);
                }
                g.profile.aura = "red".into();
                State::Custom { tab: crate::custom::AURA, sel: 3 }
            }
            Some(m) if m.starts_with("auras_") => {
                for s in &g.stage_ids {
                    g.profile.stages.entry(s.clone()).or_default().wins = 1;
                }
                let k = m[6..].parse().ok();
                g.profile.aura_party = true;
                g.profile.aura = k.and_then(|k: usize| k.checked_sub(1)).map(|k| crate::aura::id(k).to_string()).unwrap_or_default();
                match k {
                    Some(sel) => State::Custom { tab: crate::custom::AURA, sel },
                    None => State::AuraParty { t: 0.0 },
                }
            }
            // 1.5.1 : Personnalisation : custom_<onglet>_<ligne> ; custom_who_<onglet>_<ligne> : a qui le donner ;
            // custom_buy_<onglet>_<ligne> : fenetre d'achat
            Some("custom_find") => State::SetFind { sel: 0, cur: 0 },
            Some(m) if m.starts_with("custom") => {
                let mut v = m.split('_').filter_map(|k| k.parse::<usize>().ok());
                let (tab, sel) = (v.next().unwrap_or(0).min(crate::custom::AURA), v.next().unwrap_or(0));
                let who = m.contains("who");
                g.profile.rupees = 250_000;
                g.custom_ask = m.contains("buy").then_some(1);
                if g.custom_ask.is_none() {
                    g.show_custom();
                }
                if who {
                    let id = match tab {
                        crate::custom::AURA => sel.checked_sub(1).map_or("", crate::aura::id).to_string(),
                        _ => crate::custom::item(&g.content, &g.meta, &g.profile, tab, sel).map(|i| i.id.to_string()).unwrap_or_default(),
                    };
                    let s = g.char_select();
                    g.fit = Some(crate::custom::Fit { tab, id, sel });
                    s
                } else {
                    State::Custom { tab, sel }
                }
            }
            // avec --map mc_dark_castle : la mort de Vaati (captures)
            Some("ganon_wtf" | "vaati") => State::GanonDeath { t: 0.0, pos: g.world.player.pos + Vec2::new(0.0, -40.0) },
            Some("chars") => g.char_select(),
            // 1.4.0 : page des personnages recherches, avec l'affiche (captures)
            Some("chars_find") => State::CharFind { page: 0, sel: 0, cur: 0 },
            Some("chars_wanted") => State::CharSelect { page: chars::PICK_PAGE, sel: 0 },
            // "chars_page_2" : cette page (captures)
            Some(m) if m.starts_with("chars_page_") => State::CharSelect { page: m[11..].parse().unwrap_or(1).min(chars::PAGES - 1), sel: 0 },
            // couleurs toutes achetees (profil en memoire seulement, pas enregistre) : bouton des couleurs
            Some("chars_skins") => {
                let all: Vec<String> = g.meta.wardrobe.iter().map(|w| w.sprite.clone()).collect();
                g.profile.wardrobe.extend(all);
                g.char_select()
            }
            // 1.4.0 : scene du tampon « Capture » (capture_<personnage>), figee 1 s apres le coup de tampon
            Some(m) if m.starts_with("capture_") => {
                g.caught = Some(m["capture_".len()..].to_string());
                State::Victory { t: -chars::CAPTURE_LEN, sel: 0 }
            }
            // Boss Rush : rush_end (sans record), rush_record
            // replay_rush, replay_dead, replay_victory : les memes ecrans a la fin d'un replay
            Some(m @ ("rush_end" | "rush_record" | "replay_rush")) => {
                let end = crate::rush::score(1267.46);
                let before = match m {
                    "rush_end" => crate::rush::score(1251.0),
                    _ => crate::rush::score(1302.5),
                };
                crate::damage::sample(&mut g.world, true);
                g.rush_end = Some(crate::rush::End { score: end, before: Some(before), replay: m == "replay_rush", marks: (0..12).map(|k| 104.0 + 105.7 * k as f32).collect() });
                State::Victory { t: 0.0, sel: 0 }
            }
            Some("dead" | "replay_dead") => {
                g.last_trophies = vec![("captured", 0), ("elites", 1)];
                crate::damage::sample(&mut g.world, true);
                g.last_score = Some((748_250, true));
                g.last_parts = Some(crate::profile::ScoreParts { kills: 41_200, time: 9_000, bosses: 60_000, combo: 12_360, mult: 2.5, flat: true, rupees: 34_560, fusions: 10_000, mid: 72_000, mid_fight: 18.4, ..Default::default() });
                State::Dead { t: 3.0, sel: 0 }
            }
            Some("victory" | "replay_victory") => {
                g.last_unlocked = Some("mc_minish_woods".into());
                g.last_modes = vec!["ui.minish_name"];
                g.last_trophies = vec![("minish", 0)];
                crate::damage::sample(&mut g.world, true);
                g.world.final_at = Some((570.0, 0));
                g.world.final_down = Some(572.0);
                g.last_score = Some((3_049_095, true));
                g.last_parts = Some(crate::profile::ScoreParts { kills: 98_400, time: 9_000, bosses: 60_000, combo: 42_310, mult: 2.5, flat: true, rupees: 34_560, fusions: 10_000, mid: 72_000, mid_fight: 18.4, won: 100_000, fast: 100, clean: 250_000, fight: 2.0, down: 572.0, ..Default::default() });
                State::Victory { t: 3.0, sel: 0 }
            }
            // fiche de la Collection (captures) : card_<arme ou objet>, beast_<ennemi>, buy_<ennemi> (question
            // d'achat de sa figurine)
            Some(m) if m.starts_with("card_") || m.starts_with("beast_") || m.starts_with("buy_") => {
                let (kind, id) = m.split_once('_').unwrap_or_default();
                let c = &g.content;
                let at = ctx.real_time - 10.0;
                g.fig_ask = (kind == "buy").then_some(0);
                let tab = if kind == "beast" || kind == "buy" {
                    g.beast = c.enemy_index(id).map(|k| (k as usize, at));
                    g.beast_book = g.beast.map_or(records::MAIN, |(k, _)| records::book_of(c, k));
                    records::TAB_BESTIARY
                } else if let Some(k) = c.weapon_index(id) {
                    let tab = if c.weapons[k as usize].evolved { records::TAB_FUSIONS } else { records::TAB_WEAPONS };
                    g.card = Some((tab, k as usize, at));
                    tab
                } else {
                    g.card = c.passive_index(id).map(|k| (records::TAB_ITEMS, k as usize, at));
                    records::TAB_ITEMS
                };
                State::Records { tab, sel: 1, armed: false }
            }
            Some("levelup") => State::LevelUp { offers: g.world.roll_offers(), sel: 0, t: 1.0 },
            // fusion proposee (et fusion ultime) au milieu de choix ordinaires (captures)
            Some(m @ ("levelup_fusion" | "levelup_ultimate" | "levelup_keg")) => {
                let c = g.world.content.clone();
                let into = match m {
                    "levelup_ultimate" => "master_sword",
                    "levelup_keg" => "powder_keg",
                    _ => "combat_sword",
                };
                let mut offers: Vec<Offer> = c.weapon_index(into).map(Offer::Evolve).into_iter().collect();
                let extra: &[&str] = if m == "levelup_keg" { &["bomb_bag", "lamp"] } else { &["quiver", "lamp"] };
                offers.extend(extra.iter().filter_map(|id| c.passive_index(id)).map(Offer::NewPassive));
                State::LevelUp { offers, sel: 1, t: 1.0 }
            }
            // 1.1.4, captures : objet de fusion vise par deux armes possedees (epee et bombes), puis deja pris
            Some(m @ ("levelup_share" | "levelup_taken" | "levelup_prio")) => {
                let c = g.world.content.clone();
                g.world.locked_weapons.clear();
                g.profile.weapons.extend(c.weapon_ids.iter().cloned());
                let mut offers = Vec::new();
                let own = |g: &mut Game, id: &str| {
                    if let Some(k) = c.weapon_index(id) {
                        if g.world.weapon_level(k).is_none() {
                            g.world.add_weapon(k);
                        }
                        g.world.apply_offer(Offer::UpgradeWeapon(k));
                    }
                };
                if m == "levelup_prio" {
                    // epee et Bouclier miroir en main : la Master Sword passe avant l'Epee du chevalier
                    own(&mut g, "sword");
                    if let Some(p) = c.passive_index("mirror_shield") {
                        g.world.apply_offer(Offer::NewPassive(p));
                    }
                    offers.extend(c.passive_index("heart_container").map(Offer::NewPassive));
                    offers.extend(c.weapon_index("sword").map(Offer::UpgradeWeapon));
                    offers.extend(c.passive_index("lamp").map(Offer::NewPassive));
                } else if m == "levelup_share" {
                    own(&mut g, "sword");
                    own(&mut g, "bombs");
                    offers.extend(c.passive_index("mirror_shield").map(Offer::NewPassive));
                    offers.extend(["bombs", "sword"].iter().filter_map(|id| c.weapon_index(id)).map(Offer::UpgradeWeapon));
                } else {
                    own(&mut g, "sword");
                    own(&mut g, "super_bomb");
                    own(&mut g, "slingshot");
                    g.world.used_partners.extend(c.passive_index("mirror_shield"));
                    offers.extend(c.weapon_index("sword").map(Offer::UpgradeWeapon));
                    offers.extend(c.weapon_index("bow").map(Offer::NewWeapon));
                    offers.extend(c.passive_index("heart_container").map(Offer::NewPassive));
                }
                State::LevelUp { offers, sel: 0, t: 1.0 }
            }
            // 1.5.1 : objets a choisir, curseur sur le 1er, le 2e ou le 3e : bonus et maximums a cote des cartes (captures)
            Some(m @ ("levelup_items" | "levelup_items2" | "levelup_items3")) => {
                let c = g.world.content.clone();
                let offers = ["power_glove", "pegasus_boots", "half_magic"].iter().filter_map(|id| c.passive_index(id)).map(Offer::NewPassive).collect();
                State::LevelUp { offers, sel: m[13..].parse::<usize>().map_or(0, |k| k - 1), t: 1.0 }
            }
            // tout est au maximum : soin ou rubis (captures)
            Some("levelup_full") => State::LevelUp { offers: vec![Offer::Heal, Offer::Rupees], sel: 1, t: 1.0 },
            // tout est au maximum : coffre, seul et avec une fusion (captures)
            Some(m @ ("chest_full" | "chest_full_evo")) => {
                let c = &g.world.content;
                let evolution = if m == "chest_full_evo" { c.weapon_index("bow").zip(c.weapon_index("silver_bow")) } else { None };
                let upgrades = vec![Offer::Rupees; 3];
                State::Chest { reward: ChestReward { evolution, upgrades }, big: true, t: 6.5 }
            }
            // objets dont un partenaire de fusion n'est pas encore debloque : « ??? » (captures)
            Some("levelup_locked") => {
                let c = g.world.content.clone();
                let offers = ["quiver", "lamp", "pegasus_boots"].iter().filter_map(|id| c.passive_index(id)).map(Offer::NewPassive).collect();
                State::LevelUp { offers, sel: 0, t: 1.0 }
            }
            // deblocages de fin de partie : 3 personnages et 2 armes (captures)
            Some("fairy") => State::Fairy { talk: fairy_tip::Talk::Shop, page: 0, t: 3.0, ask: None },
            Some("fairy_skip") => State::Fairy { talk: fairy_tip::Talk::Shop, page: 1, t: 3.0, ask: Some(0) },
            // fairy_<discours>[:page], page comptee a partir de 1 (captures)
            Some(m) if m.starts_with("fairy_") && m != "fairy_skip" => {
                let (name, page) = m[6..].split_once(':').unwrap_or((&m[6..], "1"));
                let talk = match name {
                    "win" => fairy_tip::Talk::Victory,
                    "win_minish" => fairy_tip::Talk::Minish,
                    "intro" => fairy_tip::Talk::Intro,
                    "daily" => fairy_tip::Talk::Daily,
                    "keg" => fairy_tip::Talk::Keg,
                    "roamer" => fairy_tip::Talk::Roamer,
                    "prestige" => fairy_tip::Talk::Prestige,
                    "prestige_again" => fairy_tip::Talk::PrestigeAgain,
                    "helper" => fairy_tip::Talk::Helper,
                    "gift" => fairy_tip::Talk::Gift,
                    "words" => fairy_tip::Talk::Words,
                    "proud" => fairy_tip::Talk::Proud,
                    "shelter" => fairy_tip::Talk::Shelter,
                    "shelter_dark" => fairy_tip::Talk::ShelterDark,
                    _ => fairy_tip::Talk::Shop,
                };
                let page = page.parse::<usize>().unwrap_or(1).clamp(1, talk.pages()) - 1;
                State::Fairy { talk, page, t: 30.0, ask: None }
            }
            // Magikarp offert ou achete (captures)
            // record du monde : worldrec, worldrec_wtf, worldrec_rush
            Some(m) if m.starts_with("worldrec") => {
                let map = match m {
                    "worldrec_wtf" => stages::WTF,
                    "worldrec_rush" => stages::RUSH,
                    _ => "lost_woods",
                };
                let score = if map == stages::RUSH { crate::rush::score(1267.46) } else { 3_749_288 };
                let rec = g.world_record(map, score, "Ravio".into(), m.ends_with("daily"));
                // worldrec_first : premier record du stage ; worldrec_own : le sien, sans rubis, comme au defi du jour
                let rupees = if m.ends_with("own") || m.ends_with("daily") { 0 } else if m.ends_with("first") { crate::online::FIRST_PRIZE } else { crate::online::RECORD_PRIZE };
                g.world_rec.push_back(crate::worldrec::Rec { rupees, ..rec });
                g.after_talk = Some(State::Title { sel: 0 });
                State::WorldRec { t: 0.0 }
            }
            // Triforce du menu : eteinte, qui respire (`eveil`), un, deux ou trois triangles, rouge (4) ; sa fenetre ; la remise a zero
            Some(m) if m.starts_with("prestige") => {
                g.profile.prestige = m[m.len() - 1..].parse().unwrap_or(0u32).min(profiles::PRESTIGE_DARK);
                if m.starts_with("prestige_eveil") {
                    let r = crate::profile::StageRecord { wins: 1, best_time: 600.0, best_difficulty: 3, sealed: true, ..Default::default() };
                    g.profile.stages = g.stage_ids.iter().map(|s| (s.clone(), r.clone())).collect();
                }
                g.profile.prestige_told = true;
                g.profile.title_calm = m.starts_with("prestige_calme");
                if m.starts_with("prestige_scene") {
                    g.begin_prestige(ctx, false);
                    State::Prestige { t: 0.0 }
                } else if m.starts_with("prestige_ask") || m.starts_with("prestige_sure") {
                    State::PrestigeAsk { sel: 0, t: 0.0, sure: m.starts_with("prestige_sure") }
                } else {
                    let on = m.starts_with("prestige_eveil") || g.profile.prestige > 3;
                    State::Title { sel: if on { 0 } else { title::TRIFORCE } }
                }
            }
            // 1.5.4 : heros a sauver avant un prestige (shelter_<choisis>), et leur entree dans le coffre (captures)
            Some(m) if m.starts_with("shelter") => {
                let (scene, n) = (m == "shelter_scene", m.strip_prefix("shelter_").and_then(|n| n.parse().ok()).unwrap_or(3));
                let who = m.strip_prefix("shelter_").unwrap_or("").to_string();
                g.show_shelter(n);
                // shelter_celebi : curseur sur ce heros
                let sel = g.shelter.ids.iter().position(|id| *id == who).unwrap_or(0);
                if scene { State::ShelterScene { t: 0.0 } } else { State::Shelter { sel } }
            }
            Some("carp") => State::Carp { t: 0.0, shop: 0 },
            Some("credits") => State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 },
            // plus loin dans le rouleau : credits_4000 (captures)
            Some(m) if m.strip_prefix("credits_").is_some_and(|n| n.parse::<f32>().is_ok()) => State::Credits { t: 8.0, scroll: m[8..].parse().unwrap_or(0.0), wait: 0.0 },
            // au doigt : en cours de route, puis arrete a la fin (captures)
            Some(m @ ("credits_touch" | "credits_touch_end")) => {
                ctx.input.last_device = Device::Touch;
                g.credits_replay = true;
                State::Credits { t: 0.0, scroll: if m == "credits_touch" { 400.0 } else { 1e6 }, wait: 0.0 }
            }
            // scene de l'offrande d'un cadre dore, palier 1 a 5 (captures)
            Some(m) if m.starts_with("offering") => {
                let tier = m[8..].parse().unwrap_or(1u32).clamp(1, 5);
                let price = g.meta.titles.get(tier as usize + 2).map_or(0, |t| t.cost);
                g.profile.title = tier + 3;
                State::Offering { tier, t: 0.0, before: price + 284_350, price, sel: 0 }
            }
            // les cinq cadres aux offrandes (captures ; profil en memoire seulement)
            Some("frames") => {
                g.profile.title = 3 + 5;
                State::Shop { tab: shop::TAB_OFFERINGS, sel: g.shop_rows(ctx, shop::TAB_OFFERINGS, "").2.len() - 1 }
            }
            // choix de l'effet du pseudo, tous achetes
            Some("name_fx") => {
                g.profile.title = 8;
                g.profile.title_worn = Some(3);
                g.name_ask = Some(6);
                State::Shop { tab: shop::TAB_OFFERINGS, sel: g.shop_rows(ctx, shop::TAB_OFFERINGS, "").2.len() - 3 }
            }
            Some("shop_search") => State::Shop { tab: shop::TAB_FAIRY, sel: hub::SEARCH_ROW },
            // tout le roster d'un coup : plusieurs pages (captures)
            Some("unlocks_all") => State::Unlocks { items: chars::roster(&g.content).into_iter().map(menus::Unlock::Char).collect(), t: 0.0, next: menus::AfterUnlock::Title },
            Some(m @ ("unlocks" | "unlocks_keg")) => {
                let mut items: Vec<menus::Unlock> = ["sheik", "mario", "vivi"].iter().map(|s| menus::Unlock::Char(s.to_string())).collect();
                let weapons: &[&str] = if m == "unlocks_keg" { &["slingshot", "powder_keg"] } else { &["slingshot", "ocarina"] };
                items.extend(weapons.iter().filter_map(|id| g.content.weapon_index(id)).map(menus::Unlock::Weapon));
                State::Unlocks { items, t: 0.0, next: menus::AfterUnlock::Title }
            }
            // fusion : arc et carquois au maximum, le coffre fait evoluer l'arc (captures)
            Some("evolution") => {
                let c = g.world.content.clone();
                if let (Some(bow), Some(q)) = (c.weapon_index("bow"), c.passive_index("quiver")) {
                    g.world.add_weapon(bow);
                    while g.world.weapon_level(bow).unwrap_or(99) < c.weapons[bow as usize].max_level() {
                        g.world.apply_offer(Offer::UpgradeWeapon(bow));
                    }
                    g.world.apply_offer(Offer::NewPassive(q));
                    while g.world.passive_level(q).unwrap_or(99) < c.passives[q as usize].max_level() {
                        g.world.apply_offer(Offer::UpgradePassive(q));
                    }
                }
                let reward = g.world.open_chest(false);
                State::Chest { reward, big: false, t: 0.0 }
            }
            // 1.6.0 : ouvertures de coffres : petit, de boss, de boss avec une fusion (captures)
            Some(m @ ("chest_small" | "chest_small2" | "chest_small3" | "chest_boss" | "chest_boss_evo")) => {
                let c = g.world.content.clone();
                for id in ["sword", "bow", "boomerang"] {
                    if let Some(k) = c.weapon_index(id) {
                        g.world.add_weapon(k);
                    }
                }
                for id in ["quiver", "power_glove", "pegasus_boots"] {
                    if let Some(k) = c.passive_index(id) {
                        g.world.apply_offer(Offer::NewPassive(k));
                    }
                }
                let big = m.starts_with("chest_boss");
                let mut reward = g.world.open_chest(m != "chest_small");
                if m == "chest_small2" {
                    reward.upgrades.truncate(2);
                }
                if m == "chest_boss_evo" {
                    reward.evolution = c.weapon_index("bow").zip(c.weapon_index("silver_bow"));
                }
                State::Chest { reward, big, t: 0.0 }
            }
            // choix d'evolution : arc et lance-pierre partagent le carquois (captures)
            Some("evochoice") => {
                let pairs: Vec<(u16, u16)> = [("bow", "silver_bow"), ("slingshot", "hyper_slingshot")]
                    .iter()
                    .filter_map(|(a, b)| Some((g.world.content.weapon_index(a)?, g.world.content.weapon_index(b)?)))
                    .collect();
                let mut options = Vec::new();
                for (from, into) in pairs {
                    g.world.add_weapon(from);
                    options.push((g.world.weapons.len() - 1, into));
                }
                State::EvoChoice { options, big: false, sel: 0, t: 1.0 }
            }
            // PNJ de passage (captures) : diseuse, ses coffres, son quitte ou double, sorciere
            Some("fortune") => {
                g.world.player.red = 1840;
                State::Fortune { phase: crate::fortune::Phase::Menu, sel: 1, t: 0.0 }
            }
            // chests:0 a chests:2 : la mise
            Some(m @ ("chests" | "chests:0" | "chests:1" | "chests:2")) => State::Fortune { phase: crate::fortune::Phase::Opened { stake: crate::fortune::STAKES[m.strip_prefix("chests:").and_then(|k| k.parse().ok()).unwrap_or(0usize)], mults: [1, 3, 0], pick: 1 }, sel: 1, t: 0.0 },
            Some(m @ ("double" | "double_lose")) => {
                g.world.player.red = 1840;
                State::Fortune { phase: crate::fortune::Phase::Double { win: m == "double" }, sel: 0, t: 0.0 }
            }
            // 1.3.1 : perte aux coffres et au quitte ou double, choix de la mise (captures)
            Some("chests_lose") => State::Fortune { phase: crate::fortune::Phase::Opened { stake: 500, mults: [1, 3, 0], pick: 2 }, sel: 2, t: 0.0 },
            Some("stake") => State::Fortune { phase: crate::fortune::Phase::Stake, sel: 1, t: 0.0 },
            Some("witch") => {
                g.world.player.rupees = 260;
                g.witch_offer = crate::witch::roll(&mut Rng::new(99), 1.0, 1.0, 200.0);
                g.world.add_npc(sim::npc::NpcKind::Witch, g.world.player.pos + Vec2::new(40.0, 0.0));
                State::Witch { sel: 0, t: 0.0 }
            }
            Some("morshu") => {
                g.world.morshu_offer = sim::npc::MORSHU_GOODS[1..4].to_vec();
                g.world.add_npc(sim::npc::NpcKind::Morshu, g.world.player.pos + Vec2::new(40.0, 0.0));
                State::Morshu { sel: 0, t: 0.0 }
            }
            Some("morshu_la") => {
                g.world.morshu_offer = sim::npc::MORSHU_GOODS[1..4].to_vec();
                g.world.add_npc(sim::npc::NpcKind::Morshu, g.world.player.pos + Vec2::new(-50.0, -10.0));
                State::Playing
            }
            Some("npcs") => {
                g.world.add_npc(sim::npc::NpcKind::Witch, g.world.player.pos + Vec2::new(-50.0, -10.0));
                g.world.add_npc(sim::npc::NpcKind::Fortune, g.world.player.pos + Vec2::new(50.0, -10.0));
                State::Playing
            }
            // butin de champion avec au moins une relique (captures)
            Some("reward" | "reward_malus") => {
                let mut offers = reward::roll(&g.world, &g.meta, &g.profile, &[], true, &mut Rng::new(99));
                if !offers.iter().any(|o| matches!(o, Reward::Relic(_))) && !g.meta.relics.is_empty() {
                    offers[0] = Reward::Relic(0);
                }
                // --menu reward_malus : une relique a malus (en rouge)
                if let (Some("reward_malus"), Some(k)) = (g.opts.menu.as_deref(), g.meta.relics.iter().position(|r| r.id == "golden_sword")) {
                    offers[0] = Reward::Relic(k);
                }
                State::Reward { offers, sel: 1, t: 1.0 }
            }
            // captures : tirs ennemis poses autour du joueur
            Some("shots") => {
                let at = g.world.player.pos;
                let id = |n: &str| g.world.shot_sprites.iter().position(|s| s == n).unwrap_or(0) as u16;
                let rows = [
                    ("shot_lanmola_rock", 10, 62.0, 0.0), ("shot_arrow", 6, 92.0, 0.3), ("shot_octorok_rock", 6, 92.0, 0.8),
                    ("shot_spear", 5, 118.0, 0.2), ("shot_blind", 5, 118.0, 0.8), ("shot_fire_bat", 4, 142.0, 0.1), ("shot_kholdstare_ice", 4, 142.0, 0.9),
                ];
                let mut out = Vec::new();
                for (n, count, r, off) in rows {
                    for k in 0..count {
                        let d = Vec2::from_angle(off + k as f32 * TAU / count as f32);
                        let p = at + d * Vec2::new(r * 1.25, r * 0.8);
                        out.push(sim::arsenal::EnemyShot { pos: p, prev: p, vel: d * 0.01, radius: 1.0, life: 99.0, sprite: id(n), boss: true, ..Default::default() });
                    }
                }
                g.world.shots.extend(out);
                g.world.player.xp_next = 1.0e9;
                State::Playing
            }
            // 1.5.3 : objets rares hors champ et leurs fleches (captures, avec --zoom 3) ; le dernier est hors de la zone
            Some("item_arrows") => {
                use sim::pickups::PickupKind as P;
                let me = g.world.player.pos;
                for (k, v, x, y) in [(P::Magnet, 0, 250.0, -60.0), (P::Fairy, 0, -240.0, 30.0), (P::Arrows, 0, -260.0, 34.0), (P::Fairy, 0, -40.0, 40.0), (P::Fairy, 10, 40.0, 40.0), (P::Star, 0, 60.0, 150.0), (P::Shield, 0, -90.0, -170.0), (P::Puff, 0, 376.0, 90.0), (P::Medallion, 0, 230.0, 140.0), (P::Hammer, 0, -500.0, -120.0)] {
                    g.world.pickups.spawn(k, v, me + Vec2::new(x, y), Vec2::ZERO, 0.0);
                }
                State::Playing
            }
            Some("shop") => State::Shop { tab: 0, sel: 0 },
            // onglets de la boutique et fiche du bestiaire (captures)
            Some("prep") => State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW, stats: None },
            // 1.5.1 : page Stats, et le curseur sur son bouton (captures)
            Some("prep_stats") => State::Prep { tab: shop::TAB_RELICS, sel: 0, stats: Some(0) },
            Some("prep_stats_button") => State::Prep { tab: shop::TAB_RELICS, sel: hub::STATS_ROW, stats: None },
            // 1.3.3 : recompenses du defi du jour (captures) : daily_party_1 a 3 (podium), daily_party_0 (participation)
            Some(m) if m.starts_with("daily_party") => {
                let podium = m[m.len() - 1..].parse().ok().filter(|&r| r > 0).or((m == "daily_party").then_some(1));
                let who = g.content.characters.keys().find(|k| k.as_str() == "zelda").cloned().unwrap_or_else(|| g.opts.character.clone());
                let p = g.party(ctx, [100_000, 1_000_000, 500_000, 250_000][podium.unwrap_or(0).min(3) as usize], podium, &who);
                g.daily_party = Some((p, ctx.real_time));
                State::Title { sel: 0 }
            }
            Some("prep_seals") => State::Prep { tab: shop::TAB_CHALLENGES, sel: g.meta.difficulties.len(), stats: None },
            // 1.3.3 : effet du maximum (Heros et tous les Sceaux) sur « Partir ! » (captures)
            Some("prep_max") => {
                g.profile.difficulty = g.meta.difficulties.len() - 1;
                g.profile.seals = g.meta.seals.iter().map(|s| s.id.clone()).collect();
                State::Prep { tab: shop::TAB_CHALLENGES, sel: g.meta.difficulties.len() - 1, stats: None }
            }
            // Sceau du hasard selectionne, page de l'Avis de recherche (captures)
            Some("chance") => {
                g.profile.seals.insert("luck".into());
                State::Prep { tab: shop::TAB_CHALLENGES, sel: hub::LUCK_ROW, stats: None }
            }
            Some("wanted") => {
                chars::refresh_wanted(&g.content, &mut g.profile, crate::profile::today());
                chars::apply_skins(&mut g.content, &g.profile, &g.meta);
                State::CharSelect { page: chars::PICK_PAGE, sel: 0 }
            }
            Some(m) if m.starts_with("prep") => State::Prep { tab: shop::PREP.start + m[4..].parse::<usize>().unwrap_or(0).min(shop::PREP.len() - 1), sel: 0, stats: None },
            // juke-box au hasard ; "jukebox_1" : le curseur sur cette ligne
            Some(m) if m.starts_with("jukebox") => {
                let sel = m[7..].trim_start_matches('_').parse().unwrap_or(0);
                g.random_music();
                State::Shop { tab: shop::TAB_JUKEBOX, sel }
            }
            Some(m) if m.starts_with("shop") => State::Shop { tab: m[4..].parse::<usize>().unwrap_or(0).min(shop::TAB_WARDROBE), sel: 1 },
            Some(m) if m.starts_with("beast") => {
                let k = m[5..].parse().unwrap_or(0);
                g.beast = Some((k, 0.0));
                State::Records { tab: 0, sel: 0, armed: false }
            }
            Some(m) if m.starts_with("bestiary_mc") || m.starts_with("bestiary_tree") => {
                g.beast_book = if m.starts_with("bestiary_mc") { records::MINISH } else { records::TREE };
                State::Records { tab: 0, sel: m.split(':').nth(1).and_then(|k| k.parse().ok()).unwrap_or(hub::SIDE_ROW), armed: false }
            }
            // records_<onglet>[:<ligne>] : la Collection et le Profil, a cet onglet
            Some(m) if m.starts_with("records_") => State::Records { tab: m["records_".len()..].split(':').next().and_then(|k| k.parse().ok()).unwrap_or(0), sel: m.split(':').nth(1).and_then(|k| k.parse().ok()).unwrap_or(0), armed: false },
            Some("profile") => State::Records { tab: 0, sel: 0, armed: false },
            Some("trophies") => State::Records { tab: records::TAB_TROPHIES, sel: 0, armed: false },
            // trophees_<rang> : liste descendue jusqu'a ce trophee (captures)
            Some(m) if m.starts_with("trophies_") => State::Records { tab: records::TAB_TROPHIES, sel: m["trophies_".len()..].parse().unwrap_or(0), armed: false },
            Some("save") => State::Records { tab: records::TAB_SAVE, sel: records::SAVE_CLOUD, armed: false },
            // code permanent : sa ligne, sa fenetre, sa saisie
            Some("save_words") => State::Records { tab: records::TAB_SAVE, sel: records::SAVE_WORDS, armed: false },
            Some(m) if m == "words" || m == "words_gift" => {
                g.profile.words = "KAKARIKO MOUNTAIN CHAMPION HOOKSHOT UMBRELLA".into();
                State::Words { sel: 0, gift: m != "words", shown: m == "words" }
            }
            Some("typed_words") => State::NameEntry { purpose: NamePurpose::Link, text: "ZELDA OCARINA BOTTEL MOON HOO".into(), sel: 4 },
            // fiche du bestiaire ouverte (captures) : le plus grand boss, pour tester le cadre
            Some("beast") => {
                g.beast = g.content.enemy_ids.iter().position(|e| e == "trinexx").map(|k| (k, 0.0));
                State::Records { tab: 0, sel: 0, armed: false }
            }
            Some("players") => State::Players { sel: 0 },
            // suppression du joueur : question 1, 2 ou 3
            Some(m) if m.starts_with("delete") => State::DeleteAsk { step: m[6..].parse().unwrap_or(1usize).clamp(1, 3) - 1, sel: 0, t: 0.0 },
            Some("name") => State::NameEntry { purpose: NamePurpose::Rename, text: "DooS".into(), sel: 19 },
            Some("scores") => State::Scores { tab: 0, sel: 0, stage: 0, players: 1 },
            // 1.4.2 : « Mes parties », entree des defis du jour (apres le dernier stage)
            Some("scores_daily") => State::Scores { tab: scores::MINE, sel: 0, stage: g.score_ids.len(), players: 1 },
            // 1.5.3 : toutes les parties (apres les defis du jour)
            Some("scores_all") => State::Scores { tab: scores::MINE, sel: 3, stage: g.score_ids.len() + 1, players: 1 },
            // explication de l'onglet N (curseur sur les onglets)
            Some(m) if m.starts_with("scores_tab") => State::Scores { tab: m[10..].parse().unwrap_or(0), sel: hub::TABS_ROW, stage: 0, players: 1 },
            Some("scores_world") => State::Scores { tab: scores::WORLD, sel: 0, stage: 0, players: 1 },
            // 1.4.1 : grille des stages (3 premiers d'essai), puis le classement ouvert du 2e stage (en ligne)
            Some(m @ ("world_grid" | "dlc_grid")) => {
                let names = ["Azukari", "Holy C", "JEREY34", "Zelda + Link", "Ganondorf123"];
                let stages = g
                    .score_ids
                    .iter()
                    .enumerate()
                    .map(|(k, id)| {
                        let k = if k < g.stage_ids.len() { k } else { k - g.stage_ids.len() };
                        let list = (0..3)
                            .filter(|j| k + j < 13)
                            .map(|j| online::TopEntry {
                                title: ((j as u32) % 4) << 4,
                                rank: j as u32 + 1,
                                name: names[(k + j) % names.len()].into(),
                                score: 4_277_258 / (j as u64 + 1) / (k as u64 + 1),
                            })
                            .collect();
                        (id.clone(), list)
                    })
                    .collect();
                g.online.set_tops(1, online::Tops { stages });
                State::Scores { tab: if m == "world_grid" { scores::WORLD } else { scores::DLC }, sel: crate::worldboard::FIRST + 4, stage: 0, players: 1 }
            }
            Some(m) if m.starts_with("world_stage") || m == "dlc_stage" || m == "tree_stage" => {
                g.world_open = true;
                let (tab, stage) = if m == "tree_stage" { (scores::TREE, g.score_ids.len() - 1) } else if m == "dlc_stage" { (scores::DLC, g.score_ids.len() - 2) } else { (scores::WORLD, 1) };
                // captures : podium d'essai, avec cadres dores et prestiges
                if m != "world_stage" {
                    let who = [("Zelda123", 0x48, "link"), ("Kokiri_Forever", 0x17, "zspr_whitemage"), ("Ravio", 0x24, "ashe"), ("Tingle", 0x46, "zelda"), ("Malon", 0x02, "link")];
                    let line = |(k, &(name, title, character)): (usize, &(&str, u32, &str))| serde_json::json!({"rank": k + 1, "name": name, "score": 9_837_440 / (k + 1), "character": character, "title": title, "won": true, "time": 594.0, "kills": 12_000});
                    let b = serde_json::json!({"scores": who.iter().enumerate().map(line).collect::<Vec<_>>()});
                    g.online.force(&g.score_ids[stage], 1, online::Status::Done(serde_json::from_value(b).expect("podium d'essai")));
                }
                State::Scores { tab, sel: crate::worldboard::FIRST, stage, players: 1 }
            }
            // 1.2.1 : Nouveautes, et fenetre d'une partie avec un equipement d'exemple (captures)
            Some("changelog") => State::Changelog { scroll: 0 },
            // panneau du titre rempli : top 5 du jour, puis derniers records (captures)
            Some("title_daily") | Some("title_records") => {
                g.title_net = false;
                let daily = serde_json::json!({"day": 1, "map": "hyrule_castle", "character": "link", "seed": 1, "scores": [
                    {"rank": 1, "name": "Ravio", "score": 3749288, "time": 547.0, "title": 72},
                    {"rank": 2, "name": "Tingle", "score": 2105440, "time": 600.0, "title": 6},
                    {"rank": 3, "name": "Saria", "score": 982310, "time": 498.0, "title": 4},
                    {"rank": 4, "name": "Kokiri_Forever", "score": 455020, "time": 311.0},
                    {"rank": 5, "name": "Malon", "score": 200460, "time": 195.0}]});
                let rec = serde_json::json!({"records": [
                    {"name": "Ravio", "map": "pyramid", "score": 3749288, "title": 8},
                    {"name": "Tingle", "map": "thieves_town", "score": 2105440, "title": 6},
                    {"name": "LINK + ZELDA", "map": "lost_woods", "score": 1544000, "players": 2},
                    {"name": "Saria", "map": "death_mountain", "score": 982310, "title": 4},
                    {"name": "Kokiri_Forever", "map": "hyrule_castle", "score": 455020}]});
                g.online.daily.set(online::Status::Done(serde_json::from_value(daily).expect("defi d'essai")));
                g.online.records.set(online::Status::Done(serde_json::from_value(rec).expect("records d'essai")));
                g.title_panel = (g.opts.menu.as_deref() == Some("title_records")) as usize;
                State::Title { sel: 0 }
            }
            Some("build") => {
                let c = &g.content;
                let build = crate::profile::Build {
                    weapons: ["sword", "bombs", "great_flight", "boomerang", "powder_keg", "flute"].iter().filter(|id| c.weapon_index(id).is_some()).map(|id| (id.to_string(), 8)).collect(),
                    items: c.passive_ids.iter().take(6).map(|id| (id.clone(), 5)).collect(),
                    relics: g.meta.relics.iter().take(5).map(|r| r.id.clone()).collect(),
                    skin: String::new(),
                };
                let seals: Vec<String> = g.meta.seals.iter().map(|s| s.id.clone()).collect();
                g.build_view = Some((
                    crate::buildview::BuildView {
                        name: shop::titled_name(4, "Ravio"),
                        score: "3 749 288".into(),
                        points: 3_749_288,
                        character: "skull_kid".into(),
                        detail: "Skull Kid - 9:07 - Héros".into(),
                        seals: crate::buildview::seals_text(&g.lang, Some(&seals)),
                        parts: Some(crate::profile::ScoreParts {
                            kills: 105_650,
                            time: 10_000,
                            bosses: 100_000,
                            won: 100_000,
                            fast: 84,
                            clean: 250_000,
                            mult: 8.75,
                            flat: true,
                            rupees: 124_560,
                            fusions: 25_000,
                            combo: 42_400,
                            mid: 92_000,
                            mid_fight: 5.62,
                            guest: 25_000,
                            down: 582.35,
                            fight: 12.35,
                        }),
                        marks: Vec::new(),
                        rows: Vec::new(),
                        time: 591.0,
                        kills: (10_565, Some(10_498)),
                        build: Some(build),
                        publish: true,
                        replay: Some(replay::Source::Local(String::new())),
                        sel: 0,
                    },
                    0,
                ));
                State::Scores { tab: scores::MINE, sel: 3, stage: 0, players: 1 }
            }
            Some("daily") => State::Scores { tab: scores::DAILY, sel: 0, stage: 0, players: 1 },
            // classement du jour d'essai : sans cadre puis cadres I a V, ligne N choisie (captures du detail)
            Some(m) if m.starts_with("daily_board") => {
                let scores: Vec<_> = (0..6u32)
                    .map(|k| serde_json::json!({"rank": k + 1, "name": format!("Hylia{k}"), "score": 900000 - k * 1000, "time": 540.0, "kills": 9000, "character": "skull_kid", "difficulty": 3, "won": true, "title": if k == 0 { 0 } else { k + 3 }}))
                    .collect();
                let daily = serde_json::json!({"day": 1, "map": "hyrule_castle", "character": "skull_kid", "seed": 1, "ends": 3600, "seals": ["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine"], "scores": scores});
                g.online.daily.set(online::Status::Done(serde_json::from_value(daily).expect("defi d'essai")));
                State::Scores { tab: scores::DAILY, sel: m[11..].trim_start_matches(':').parse().unwrap_or(1), stage: 0, players: 1 }
            }
            Some("quests") => {
                g.sample_quests();
                State::Scores { tab: scores::QUEST, sel: 0, stage: 0, players: 1 }
            }
            Some("story") => State::Scores { tab: scores::STORY, sel: crate::worldboard::FIRST, stage: 0, players: 1 },
            Some("medals") => State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 },
            // 1.3.3 : historique des podiums du defi du jour (lu sur le serveur, ASTP_SERVER pour un serveur local)
            Some("history") => State::Scores { tab: scores::HISTORY, sel: 1, stage: 0, players: 1 },
            Some("legends") => State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 },
            // 1.3.0 : Legendes d'essai, le joueur classe 140e (hors de la liste) : sa ligne en tete
            Some("legends_me") => {
                let medal = |rank: u32, name: &str, gold| online::Medal { rank, name: name.into(), gold, silver: 1, bronze: 2, played: 0, title: 0 };
                let legends: Vec<_> = (1..=8u32).map(|k| medal(k, &format!("Hylia{k}"), 20 - k)).collect();
                let coop: Vec<_> = (1..=5u32).map(|k| medal(k, &format!("Knight{k}"), 9 - k)).collect();
                let me = Some(medal(140, &g.profile.name, 0));
                let l = online::Legends { solo: legends, solo_me: me, coop, coop_me: None };
                g.online.legends.set(online::Status::Done(l));
                State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 }
            }
            // depart reel d'un defi du jour d'essai : arrivee du heros, puis le resume qui s'ouvre (1.3.0)
            Some("daily_start") => {
                let daily = serde_json::json!({"day": 1, "map": "hyrule_field", "character": "link", "seed": 7, "ends": 3600, "seals": ["seal_might", "seal_fury", "seal_famine"], "scores": []});
                let d: online::Daily = serde_json::from_value(daily).expect("defi d'essai");
                if g.start_daily(ctx, &d) {
                    std::mem::replace(&mut g.state, State::Playing)
                } else {
                    State::Playing
                }
            }
            // 1.4.2 : essai de bout en bout : le defi du jour du serveur (ASTP_DAILY : reponse de /api/daily),
            // joue par --demo --replay-out puis envoye comme une vraie partie
            Some("daily_json") => {
                let d: Option<online::Daily> = std::env::var("ASTP_DAILY").ok().and_then(|j| serde_json::from_str(&j).ok());
                match d {
                    Some(d) if g.start_daily(ctx, &d) => std::mem::replace(&mut g.state, State::Playing),
                    _ => {
                        log::error!("ASTP_DAILY : defi illisible ou inconnu de ce jeu");
                        State::Playing
                    }
                }
            }
            // resume du defi du jour (trois Sceaux, reliques de la graine 7), tout affiche
            Some("daily_intro") => {
                let mut rules = Profile::new();
                rules.difficulty = DAILY_DIFFICULTY;
                rules.seals = ["seal_might", "seal_fury", "seal_famine"].map(String::from).into();
                rules.equipped = g.meta.daily_relics(7);
                g.daily = Some(DailyRun { day: 0, rules });
                State::DailyIntro { t: 9.0, sel: 0, held: 0.0 }
            }
            // garde-robe avant le defi : `dress:<personnage>:<tenue>` ; presentation d'un replay : `present:<personnage>`, tout personnalise
            Some(m) if m.starts_with("dress") => {
                let mut a = m.split(':').skip(1);
                let who = a.next().unwrap_or("link_fsa").to_string();
                State::DailyDress { t: 0.0, who, pick: a.next().and_then(|k| k.parse().ok()).unwrap_or(0), since: 0.0, got: a.next().map(|_| 0.0), ask: None }
            }
            Some(m) if m.starts_with("present") => {
                let who = m.split(':').nth(1).unwrap_or("link").to_string();
                g.sample_present(&who, 0);
                State::Present { t: 0.0, who: 0 }
            }
            Some("controls") => State::Controls { tab: 0, sel: 0, wait: None, from_title: true },
            // annonce d'arme debloquee et case d'arme evoluee qui brille, en jeu (captures)
            Some(m @ ("toast" | "toast_keg")) => {
                let wid = if m == "toast_keg" { "powder_keg" } else { "slingshot" };
                if let Some(k) = g.content.weapon_index(wid) {
                    let (title, sub) = if m == "toast_keg" { ("ui.ultimate_unlocked", menus::ultimate_sub_key(&g.lang, wid)) } else { ("ui.weapon_unlocked", "ui.weapon_unlocked_sub".to_string()) };
                    g.hud.toasts.push(crate::hud::Toast {
                        icon: g.vis.weapons[k as usize].icon,
                        title: g.lang.get(title).to_string(),
                        name: g.lang.get(&format!("weapon.{wid}.name")).to_string(),
                        sub: g.lang.get(&sub).to_string(),
                        t: 0.0,
                        life: 60.0,
                    });
                }
                g.hud.evo_flash = g.world.weapons.first().map(|w| (w.id, 60.0));
                State::Playing
            }
            // boss a bouclier et gros compteurs (captures du haut de l'ecran)
            // jauge de combo a tant de secondes
            Some(m) if m.starts_with("combo:") => {
                super::uicheck_screens::combo_test(&mut g.world, m[6..].parse().unwrap_or(0.0));
                State::Playing
            }
            Some("boss_hud") => {
                super::uicheck_screens::boss_test(&mut g.world, 2, 12_345);
                State::Playing
            }
            // annonce en jeu (captures : centrage selon la taille de l'ecran)
            Some("banner") => {
                let s = g.lang.get("ui.thief_spawned").to_string();
                g.hud.banner(&s, THIEF, 60.0);
                State::Playing
            }
            // caverne du Mad Batter, quand le bonus est donne, et avant : le monstre dort, puis prend peur (captures)
            Some(m @ ("cave_gift" | "cave_room" | "cave_scare")) => {
                use sim::cave::{place, Cave, CaveStep};
                let gift = g.world.cave_gift();
                let place = place(g.world.map.den());
                let (step, hero) = match m {
                    "cave_gift" => (CaveStep::Gift, place.slab),
                    "cave_room" => (CaveStep::Room, place.slab + Vec2::new(0.0, 60.0)),
                    _ => (CaveStep::Scare, place.slab + Vec2::new(0.0, 30.0)),
                };
                g.world.cave = Some(Cave { pos: g.world.player.pos, step, t: 0.0, hero, prev: hero, face: 0, walk_t: 0.0, moving: false, gift, place });
                State::Playing
            }
            // ecran de resurrection (fee, ou allie en coop)
            Some(m @ ("revive" | "revive_ally")) => {
                let fairy = m == "revive";
                let s = g.lang.get(if fairy { "ui.fairy_revive" } else { "ui.coop.revived_me" }).to_string();
                g.revive_fx = Some((0.0, fairy, s));
                State::Playing
            }
            // recueil, onglet des armes, sur le lance-pierre (indice du mini-boss s'il est verrouille)
            Some("armory") => State::Records { tab: records::TAB_WEAPONS, sel: 0, armed: false },
            Some(m) if m.starts_with("fusions") => State::Records { tab: records::TAB_FUSIONS, sel: m[7..].trim_start_matches(':').parse().unwrap_or(0), armed: false },
            _ if direct => State::Playing,
            _ => State::Title { sel: 0 },
        };
        if g.state.in_title() && !g.opts.uicheck && g.settings.updates != UpdateMode::Off {
            g.updater.check();
        }
        // --menu title_update : le bouton d'une nouvelle version (captures)
        if g.opts.menu.as_deref() == Some("title_update") {
            g.updater.force_status(UpdateStatus::Available(update::Release::sample("1.6.0")));
        }
        if g.state.in_title() {
            g.menu_t = if g.opts.menu.is_some() { 1.0 } else { 0.0 };
            let id = g.menu_music();
            g.play_music(ctx, &id, 0.5);
            if g.profile.shuffle {
                // le prochain lancement en prendra une autre
                g.settings.last_track = id;
                g.settings.save(&ctx.root);
            }
        } else if g.daily.is_none() {
            // defi du jour d'essai : deja lance par `start_daily` (un second `apply_mods` decalerait le hasard du replay)
            g.start_music(ctx);
            g.run_open = true;
            g.apply_mods();
            g.test_mods();
            g.run_rng = Rng::new(g.opts.seed ^ 0x5eed_7a11);
            g.start_recording();
        }
        g
    }
}
