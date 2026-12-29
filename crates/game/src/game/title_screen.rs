//! Ecran titre : lignes, panneau, ambiance, etoiles et mises a jour.
use super::*;

impl Game {
    /// Menu de l'ecran titre (avec l'entree de mise a jour quand il y en a une).
    pub(super) fn title_items(&self) -> Vec<(TitleItem, String)> {
        let l = &self.lang;
        let mut v = vec![
            (TitleItem::Play, l.get("ui.play").to_string()),
            (TitleItem::Daily, match self.online.daily.get() {
                NetStatus::Done(d) if self.content.characters.contains_key(&d.character) => {
                    l.get("ui.daily_item").replace("{s}", &crate::chars::name(l, &d.character))
                }
                _ => l.get("ui.daily").to_string(),
            }),
            (TitleItem::Coop, l.get("ui.coop").to_string()),
            (TitleItem::Players, l.get("ui.player_item").replace("{s}", &self.profile.shown_name())),
            (TitleItem::Shop, self.news_label("ui.shop")),
            (TitleItem::Custom, self.news_label("ui.custom")),
            (TitleItem::Collection, l.get("ui.collection").to_string()),
            (TitleItem::Exploits, l.get("ui.exploits").to_string()),
            (TitleItem::Scores, l.get("ui.scores").to_string()),
            (TitleItem::Options, l.get("ui.options").to_string()),
            (TitleItem::About, l.get("ui.about").to_string()),
        ];
        let upd = match self.updater.status() {
            UpdateStatus::Available(r) => Some(l.get("ui.update.install").replace("{v}", &r.version)),
            UpdateStatus::Downloading { done, total, .. } => {
                let p = (done * 100).checked_div(total).map_or(0, |p| p.min(99));
                Some(l.get("ui.update.progress").replace("{p}", &p.to_string()))
            }
            UpdateStatus::Ready(_) => Some(l.get("ui.update.restart").to_string()),
            UpdateStatus::Failed(_) => Some(l.get("ui.update.failed").to_string()),
            _ => None,
        };
        if let Some(s) = upd {
            v.push((TitleItem::Update, s));
        }
        // dans le navigateur, on quitte en fermant l'onglet
        if cfg!(not(target_arch = "wasm32")) {
            v.push((TitleItem::Quit, l.get("ui.quit").to_string()));
        }
        v
    }

    /// Ecran titre sous l'orage : pluie, tonnerre apres chaque eclair, image sans filtre.
    /// En partie (et dans les options, pour juger du rendu), le filtre choisi par le joueur.
    /// Etoile du joueur local : musique baissee, jingle en pause hors du jeu, arc-en-ciel sur tout l'ecran
    /// (s'eteint sur la derniere seconde et demie, comme le jingle).
    pub(super) fn star_frame(&mut self, ctx: &mut Ctx, dt: f32) {
        let w = &self.world;
        let star = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).find(|p| p.slot == w.local).map_or(0.0, |p| p.star);
        let playing = matches!(self.state, State::Playing);
        let on = star > 0.0 && playing;
        if on != self.star_fx {
            self.star_fx = on;
            ctx.audio.pause_jingle(!on);
            if on {
                ctx.audio.duck_music(0.15, 0.3);
            } else if playing {
                // etoile finie (les menus baissent eux-memes la musique)
                ctx.audio.duck_music(1.0, 0.6);
            }
        }
        // la voix de Magikarp passe par le meme lecteur
        if star <= 0.0 && !self.star_fx && !matches!(self.state, State::Carp { .. } | State::WorldRec { .. } | State::Prestige { .. }) {
            ctx.audio.stop_jingle(0.2);
        }
        if on {
            self.star_hue = (self.star_hue + dt * std::f32::consts::TAU * 0.6) % std::f32::consts::TAU;
            // « Gay Star ! » : plus longue, aux couleurs plus vives
            let (time, gay) = (self.world.star_time(), self.world.map.cast);
            let fade_in = ((time - star) / 0.3).clamp(0.0, 1.0);
            ctx.rainbow = (self.star_hue, if gay { 0.9 } else { 0.65 } * fade_in * (star / 1.5).min(1.0));
        } else {
            ctx.rainbow = (0.0, 0.0);
        }
    }

    pub(super) fn title_ambience(&mut self, ctx: &mut Ctx) {
        // galerie : la musique seule, sans l'orage du titre
        if matches!(self.state, State::Gallery { .. }) {
            ctx.audio.stop_ambience(1.2);
            return;
        }
        // troisieme prestige : l'orage s'en va
        if let (State::Prestige { t }, Some(l)) = (&self.state, &self.prestige_fx) {
            if l.level == 3 && prestige::party(l.level, *t) {
                ctx.audio.stop_ambience(0.8);
                return;
            }
        }
        let scene = self.state.in_title();
        if scene {
            if let (Some(id), false) = (self.audio_cfg.menu_ambience.clone(), self.opts.uicheck) {
                if let Some(def) = self.audio_cfg.music_def(&id) {
                    let root = ctx.root.clone();
                    ctx.audio.play_ambience(&id, &def, &root, 1.5);
                }
            }
            if let Some((k, at)) = title::strike_before(self.menu_t) {
                if self.menu_t >= at + title::THUNDER_DELAY && self.thunder.is_none_or(|t| t < k) {
                    self.thunder = Some(k);
                    self.sfx_p(ctx, "storm_thunder", 0.8, 1.0);
                }
            }
        } else {
            let amb = if self.opts.uicheck || self.opts.bench.is_some() { None } else { self.world.map.ambience.clone() };
            match amb.and_then(|id| self.audio_cfg.music_def(&id).map(|d| (id, d))) {
                Some((id, def)) => {
                    let root = ctx.root.clone();
                    ctx.audio.play_ambience(&id, &def, &root, 2.0);
                }
                None => ctx.audio.stop_ambience(1.2),
            }
            // tonnerre des stages sous l'orage
            if self.world.map.weather == sim::defs::Weather::Rain && matches!(self.state, State::Playing) {
                if let Some((k, at)) = weather::strike_before(self.world.time) {
                    if self.world.time >= at + 0.35 && self.thunder.is_none_or(|t| t < k) {
                        self.thunder = Some(k);
                        self.sfx_p(ctx, "storm_thunder", 0.7, 1.0);
                    }
                }
            }
        }
        // le filtre choisi s'applique partout, ecran titre compris
        ctx.bezel = self.settings.bezel;
        let want = self.settings.video;
        // navigateur : le format suit aussi le passage en plein ecran et le retour
        let aspect = if cfg!(target_arch = "wasm32") { self.settings.format(ctx.page_window) } else { ctx.aspect };
        if ctx.video != want || ctx.aspect != aspect {
            ctx.set_video(want, aspect);
        }
    }

    /// Mises a jour automatiques : le telechargement part seul des qu'une version est trouvee.
    pub(super) fn poll_updates(&mut self) {
        // Android : jamais de navigateur ouvert sans que le joueur le demande (« Mise a jour » sur l'ecran titre)
        if self.update_started || self.settings.updates != UpdateMode::Auto || cfg!(target_os = "android") {
            return;
        }
        if let UpdateStatus::Available(r) = self.updater.status() {
            self.update_started = true;
            self.updater.download(r);
        }
    }

    /// 1.2.2 : fenetre d'une partie du panneau du titre (`i` : sa ligne dans l'onglet affiche).
    pub(super) fn title_row_view(&self, ctx: &Ctx, i: usize) -> Option<crate::buildview::BuildView> {
        if self.title_panel == 0 {
            let NetStatus::Done(d) = self.online.daily.get() else { return None };
            let e = d.scores.get(i)?;
            Some(self.with_scores_view(ctx, scores::DAILY, 0, 1, |v| scores::entry_view(v, e, Some(&d.seals))))
        } else {
            let NetStatus::Done(r) = self.online.records.get() else { return None };
            let rec = r.records.get(i)?;
            let mut v = self.with_scores_view(ctx, scores::WORLD, 0, rec.players, |v| scores::entry_view(v, &rec.entry(), None));
            v.detail = format!("{} - {}", crate::stages::stage_name(&self.lang, &rec.map), v.detail);
            // Boss Rush : son temps
            v.score = crate::rush::points(&rec.map, rec.score);
            Some(v)
        }
    }

    /// 1.2.2 : fenetre ouverte sur l'ecran titre : Revoir (replay du serveur) et Fermer.
    pub(super) fn title_window(&mut self, ctx: &mut Ctx, nav: &NavIn, sel: usize) -> State {
        let Some((mut v, k)) = self.build_view.take() else { return State::Title { sel } };
        match crate::buildview::input(nav, ctx.view, &mut v) {
            crate::buildview::Action::Close => {
                self.replay_wait = None;
                self.hub_toast.1 = 0.0;
                self.sfx(ctx, "confirm");
                return State::Title { sel };
            }
            crate::buildview::Action::Moved => self.sfx(ctx, "cursor"),
            crate::buildview::Action::Replay => {
                if let Some(replay::Source::Online(id)) = v.replay.clone() {
                    self.sfx(ctx, "confirm");
                    self.online.fetch_replay(&id);
                    self.replay_wait = Some((v.name.clone(), (BACK_TO_TITLE, sel, 0, 1)));
                    self.toast("ui.replay_loading");
                }
            }
            crate::buildview::Action::Publish | crate::buildview::Action::None => {}
        }
        self.build_view = Some((v, k));
        self.poll_replay(ctx);
        if self.watch.is_some() {
            return State::Playing;
        }
        State::Title { sel }
    }

    /// Lignes du panneau du titre (onglet choisi), ou le message a afficher a la place.
    pub(super) fn title_panel_rows(&self) -> (Vec<title::PanelRow>, String) {
        let l = &self.lang;
        let status = |busy: bool, failed: bool| {
            l.get(if busy { "ui.loading" } else if failed { "ui.net.offline" } else { "ui.title_empty" }).to_string()
        };
        if self.title_panel == 0 {
            match self.online.daily.get() {
                NetStatus::Done(d) => {
                    let rows: Vec<title::PanelRow> = d
                        .scores
                        .iter()
                        .take(title::PANEL_ROWS)
                        .map(|e| title::PanelRow {
                            name: format!("{}. {}", e.rank, shop::titled_name(e.title, &e.name)),
                            score: scores::fmt_score(e.score),
                            sub: scores::run_time(&self.lang, e.time, e.won),
                        })
                        .collect();
                    (rows, status(false, false))
                }
                s => (Vec::new(), status(matches!(s, NetStatus::Busy | NetStatus::Idle), true)),
            }
        } else {
            match self.online.records.get() {
                NetStatus::Done(r) => {
                    let rows = r
                        .records
                        .iter()
                        .take(title::PANEL_ROWS)
                        .map(|e| {
                            let mut sub = crate::stages::stage_name(l, &e.map);
                            if e.players > 1 {
                                sub = format!("{sub} - {}", l.get("ui.score_coop").replace("{n}", &e.players.to_string()));
                            }
                            title::PanelRow { name: shop::titled_name(e.title, &e.name), score: crate::rush::points(&e.map, e.score), sub }
                        })
                        .collect();
                    (rows, status(false, false))
                }
                s => (Vec::new(), status(matches!(s, NetStatus::Busy | NetStatus::Idle), true)),
            }
        }
    }

    /// Entree du menu titre choisie.
    pub(super) fn title_pick(&mut self, ctx: &mut Ctx, item: TitleItem, sel: usize) -> State {
        if item == TitleItem::Dlc && !self.dlc_open() {
            self.sfx(ctx, "error");
            self.title_note = (self.lang.get("ui.dlc_locked").to_string(), 4.0);
            return State::Title { sel };
        }
        self.dlc = item == TitleItem::Dlc;
        match item {
            TitleItem::Dlc => {
                self.sfx(ctx, "confirm");
                ctx.audio.stop_music(0.6);
                State::DlcTitle { t: 0.0, sel: 0 }
            }
            TitleItem::Play => {
                self.sfx(ctx, "confirm");
                self.char_select()
            }
            // salle deja rejointe : retour au salon
            TitleItem::Coop => {
                self.sfx(ctx, "confirm");
                if self.coop.is_some() {
                    State::Lobby { sel: 0 }
                } else {
                    State::Coop { sel: 0 }
                }
            }
            TitleItem::Players => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                self.slots = profiles::all_slots(&ctx.root);
                State::Players { sel: self.profile.slot }
            }
            TitleItem::Shop => {
                self.sfx(ctx, "confirm");
                self.saw(ctx, "shop.155");
                self.hub_toast.1 = 0.0;
                State::Shop { tab: 0, sel: hub::TABS_ROW }
            }
            TitleItem::Daily => match self.play_daily(ctx) {
                Ok(()) => std::mem::replace(&mut self.state, State::Playing),
                Err(key) => {
                    self.title_note = (self.lang.get(key.unwrap_or("ui.daily_loading")).to_string(), 4.0);
                    State::Title { sel }
                }
            },
            TitleItem::Scores => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                self.slots = profiles::all_slots(&ctx.root);
                let stage = self.score_ids.iter().position(|s| *s == self.world.map_id).unwrap_or(0);
                self.build_view = None;
                State::Scores { tab: scores::MINE, sel: hub::TABS_ROW, stage, players: 1 }
            }
            TitleItem::Collection => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Records { tab: 0, sel: hub::TABS_ROW, armed: false }
            }
            TitleItem::Custom => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                self.custom_from = None;
                self.custom_tab(ctx, crate::custom::STATS, hub::TABS_ROW)
            }
            TitleItem::Exploits => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Records { tab: records::TAB_TROPHIES, sel: hub::TABS_ROW, armed: false }
            }
            TitleItem::Options => {
                self.sfx(ctx, "confirm");
                self.settings.fullscreen = ctx.fullscreen;
                State::Options { sel: 0, from_title: true }
            }
            TitleItem::About => {
                self.sfx(ctx, "confirm");
                State::About { sel: 0, toast: 0.0 }
            }
            TitleItem::Update => {
                match self.updater.status() {
                    UpdateStatus::Available(r) => {
                        self.sfx(ctx, "confirm");
                        self.updater.download(r);
                    }
                    UpdateStatus::Ready(_) => {
                        // l'installateur remplace le jeu puis le relance
                        self.settings.save(&ctx.root);
                        if update::launch_pending(&ctx.root) {
                            ctx.quit();
                        } else {
                            self.sfx(ctx, "error");
                        }
                    }
                    UpdateStatus::Failed(_) => {
                        let ok = Links::open(&self.links.releases);
                        self.sfx(ctx, if ok { "confirm" } else { "error" });
                    }
                    _ => self.sfx(ctx, "error"),
                }
                State::Title { sel }
            }
            TitleItem::Quit => {
                ctx.quit();
                State::Title { sel }
            }
        }
    }
}
