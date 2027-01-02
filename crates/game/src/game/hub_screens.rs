//! Ecrans hors partie : boutiques, records, commandes, joueurs, noms, galerie, options.
use super::*;

impl Game {
    /// « Le Link bleu, ca te fera 500 rubis rouges. Tu le prends ? » (question d'achat d'une couleur).
    pub(super) fn skin_question(&self, id: &str, skin: usize) -> String {
        let def = &self.content.characters[id];
        let price = chars::skin_price(&self.meta, &self.profile, &def.skins[skin].0).unwrap_or(0);
        self.lang
            .get("ui.skin_ask")
            .replace("{c}", &crate::hud::hl(self.lang.get(&format!("skin.{}", def.skins[skin].1))))
            .replace("{n}", &crate::hud::hl(&chars::name(&self.lang, id)))
            .replace("{p}", &crate::hud::hl(&price.to_string()))
    }

    /// 1.4.1 : touches onglet precedent / suivant de l'appareil utilise (rien au tactile).
    pub(super) fn tab_keys(&self, ctx: &Ctx) -> Option<(String, String)> {
        let pad = ctx.input.last_device == Device::Gamepad;
        let first = |act: &str| {
            self.bindings
                .actions
                .get(act)?
                .iter()
                .find(|b| matches!(b, engine::input::Binding::Pad(_)) == pad)
                .map(|b| crate::controls::binding_name(&ctx.input, &self.lang, b))
        };
        if ctx.input.last_device == Device::Touch {
            return None;
        }
        Some((first("tab_prev")?, first("tab_next")?))
    }

    /// Touches citees par la fee : la premiere liee a chaque action, pour l'appareil utilise.
    pub(super) fn fairy_fill(&self, ctx: &Ctx) -> fairy_tip::Fill {
        let dev = ctx.input.last_device;
        let pad = dev == Device::Gamepad;
        let first = |act: &str| {
            self.bindings.actions.get(act).and_then(|v| v.iter().find(|b| matches!(b, engine::input::Binding::Pad(_)) == pad)).map(|b| crate::controls::binding_name(&ctx.input, &self.lang, b)).unwrap_or_else(|| "-".into())
        };
        let moves: Vec<String> = ["up", "left", "down", "right"].iter().map(|a| first(a)).collect();
        let mv = if pad {
            self.lang.get("fairy.move_pad").to_string()
        } else if moves.iter().all(|m| m.chars().count() == 1) {
            moves.concat()
        } else {
            moves.join("/")
        };
        let keys = vec![
            ("move", mv),
            ("attack", first("attack")),
            ("dash", first("dash")),
            ("auto", first("toggle_auto")),
            ("pause", first("pause")),
            ("zoom", first("zoom")),
            ("zoom_out", first("zoom_out")),
            ("name", self.profile.name.clone()),
            ("stage", self.daily_stage_name()),
            // marchand : l'arme de depart et son prix
            ("w", self.start_weapon_name()),
            ("n", crate::scores::fmt_score(crate::merchant::PRICE)),
            ("gift", crate::scores::fmt_score(fairy_tip::GIFT)),
        ];
        fairy_tip::Fill { touch: dev == Device::Touch, keys }
    }

    /// Applique un changement d'option.
    pub(super) fn change_option(&mut self, ctx: &mut Ctx, o: Opt, step: i32, set: Option<f32>) {
        let s = &mut self.settings;
        match o {
            Opt::Language => {
                let cur = LANGS.iter().position(|&c| c == s.lang).unwrap_or(0) as i32;
                let next = (cur + step).rem_euclid(LANGS.len() as i32) as usize;
                s.lang = LANGS[next].to_string();
                self.lang = Lang::load(&ctx.root, &s.lang);
            }
            Opt::Video => {
                let all = VideoFilter::ALL;
                let cur = all.iter().position(|&f| f == s.video).unwrap_or(0) as i32;
                s.video = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                ctx.set_video(s.video, ctx.aspect);
            }
            Opt::Aspect => {
                let a = menus::next_format(ctx.aspect, step, ctx.screen, ctx.page_window);
                if ctx.page_window {
                    s.page_aspect = Some(a);
                } else {
                    s.aspect = a;
                }
                ctx.set_video(s.video, a);
            }
            Opt::Bezel => {
                if engine::gfx::side_bars(ctx.screen, ctx.aspect) {
                    s.bezel = menus::next_bezel(s.bezel, step);
                }
            }
            Opt::Filter => {
                let all = AudioFilter::ALL;
                let cur = all.iter().position(|&f| f == s.filter).unwrap_or(0) as i32;
                s.filter = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                s.apply_audio(&mut ctx.audio);
            }
            Opt::Master | Opt::Music | Opt::Sfx => {
                let v = match o {
                    Opt::Master => &mut s.master,
                    Opt::Music => &mut s.music,
                    _ => &mut s.sfx,
                };
                *v = match set {
                    Some(x) => x,
                    None => ((*v * 10.0).round() + step as f32).clamp(0.0, 10.0) / 10.0,
                };
                s.apply_audio(&mut ctx.audio);
                ctx.audio.duck_music(0.35, 0.05);
            }
            Opt::Fullscreen => {
                s.fullscreen = !ctx.fullscreen;
                ctx.set_fullscreen(s.fullscreen);
            }
            Opt::Perf => {
                let order = crate::settings::PERF_ORDER;
                let k = order.iter().position(|&v| v == s.perf).unwrap_or(0) as i32;
                s.perf = order[(k + step).rem_euclid(order.len() as i32) as usize];
                ctx.perf = s.perf;
            }
            Opt::Shots => s.shots = (s.shots as i32 + step).rem_euclid(crate::settings::SHOT_STYLES as i32) as u8,
            Opt::Rumble => {
                s.rumble = !s.rumble;
                if s.rumble {
                    // un essai tout de suite, a la manette
                    ctx.input.vibrate(0.6, 0.25);
                }
            }
            Opt::Updates => {
                let all = UpdateMode::ALL;
                let cur = all.iter().position(|&m| m == s.updates).unwrap_or(0) as i32;
                s.updates = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                if s.updates != UpdateMode::Off {
                    self.updater.check();
                }
            }
            Opt::Controls | Opt::Save | Opt::Back => {}
        }
        self.sfx(ctx, "cursor");
    }

    /// Onglets des Preparatifs ; en coop, un invite n'a que les reliques (l'hote regle stage et defis).
    pub(super) fn prep_book(&self) -> std::ops::Range<usize> {
        // Boss Rush : memes regles pour tous, seulement les reliques
        if self.coop.as_ref().is_some_and(|s| !s.is_host()) || self.opts.map == stages::RUSH {
            shop::TAB_RELICS..shop::TAB_RELICS + 1
        } else {
            shop::PREP
        }
    }

    /// Grand bouton des Preparatifs : libelle, valeur (le stage) et texte d'aide. En coop, il met le
    /// joueur pret dans le salon ; l'invite ne connait pas le stage (choisi par l'hote).
    pub(super) fn prep_go(&self) -> (String, String, String) {
        let lang = &self.lang;
        let stage = stages::stage_name(lang, &self.opts.map);
        let who = chars::name(lang, &self.opts.character);
        let desc = lang.get("ui.prep_go_desc").replace("{c}", &crate::hud::hl(&who)).replace("{s}", &crate::hud::hl(&stage));
        match &self.coop {
            Some(s) if !s.is_host() => (lang.get("ui.coop.ready").to_string(), String::new(), lang.get("ui.coop.wait_host").to_string()),
            Some(_) => (lang.get("ui.coop.ready").to_string(), stage, desc),
            None => (lang.get("ui.prep_go").to_string(), stage, desc),
        }
    }

    /// 1.3.3 : cases par ligne des listes du hub : 3 dans le Recueil (bestiaire, armes, objets, fusions),
    /// 2 dans sa galerie, la Boutique et la Personnalisation, 1 ailleurs (classements, options, Preparatifs...).
    /// Petits ecrans (liste de moins de 540 px) : une seule colonne, les noms y tiennent a peine deja.
    pub(super) fn hub_cols(&self, view: Vec2) -> usize {
        // juke-box : ses noms sont courts, une colonne par jeu meme sur un petit ecran
        if matches!(self.state, State::Shop { tab: shop::TAB_JUKEBOX, .. }) && view.x - 32.0 >= 440.0 {
            return 2;
        }
        if view.x - 32.0 < 540.0 {
            return 1;
        }
        match self.state {
            // 1.5.1 : galerie : deux, les noms de ses ailes sont longs ; 1.5.5 : trophees et statistiques aussi
            State::Records { tab: records::TAB_GALLERY | records::TAB_TROPHIES | records::TAB_STATS, .. } => 2,
            State::Records { tab, .. } if tab < records::TAB_GALLERY => 3,
            // 1.4.1 : Hall of Fame en colonnes ; 1.4.2 : trois (Defi du jour, Legendes d'Hyrule, Chevaliers d'Hyrule)
            State::Scores { tab: scores::MEDALS, .. } => 3,
            State::Shop { .. } => 2,
            State::Custom { .. } => 2,
            _ => 1,
        }
    }

    /// Premiere case sur toute la largeur : « Aleatoire », en tete du juke-box, et la garde-robe, en tete des personnages.
    pub(super) fn hub_wide(&self) -> bool {
        matches!(self.state, State::Shop { tab: shop::TAB_JUKEBOX | shop::TAB_CHARS, .. }) && self.shop_query.is_empty()
    }

    /// Bestiaire : un bouton par liste, celui qui est allume.
    pub(super) fn hub_side(&self) -> Option<usize> {
        matches!(self.state, State::Records { tab: records::TAB_BESTIARY, .. }).then_some(self.beast_book)
    }

    /// Juke-box en deux colonnes : combien de musiques a gauche (A Link to the Past ; The Minish Cap a droite).
    pub(super) fn hub_split(&self, view: Vec2) -> Option<usize> {
        let on = matches!(self.state, State::Shop { tab: shop::TAB_JUKEBOX, .. }) && self.hub_cols(view) == 2;
        on.then(|| {
            let q = &self.shop_query;
            // « Aleatoire » trouve par une recherche n'est plus la case large : il passe a gauche
            let first = !q.is_empty() && crate::menus::hit(&format!("{} ", self.lang.get("ui.jukebox.random")), q);
            let tracks = self.meta.jukebox.iter().filter(|t| !t.right() && self.profile.prestige >= t.prestige);
            first as usize + tracks.filter(|t| q.is_empty() || crate::menus::hit(&format!("{} {}", shop::localized_track(&self.lang, &t.id), shop::track_title(&t.id)), q)).count()
        })
    }

    /// Boutique, ou Preparatifs (`prep`) : memes onglets ; les Preparatifs ont en plus le grand bouton
    /// « Partir ! » en haut (`hub::GO_ROW`) et la page Stats (`stats` : ouverte, avec son curseur ; l'onglet et `sel` attendent
    /// dessous). None : la partie vient d'etre lancee.
    pub(super) fn update_shop(&mut self, ctx: &mut Ctx, nav: &NavIn, tab: usize, mut sel: usize, mut stats: Option<usize>, prep: bool) -> Option<State> {
        hub::set_luck(self.opts.map != stages::RUSH);
        hub::set_stats(prep);
        let book = if prep { self.prep_book() } else { shop::SHOP };
        // la garde-robe s'ouvre depuis Personnages, dont l'onglet reste allume
        let wardrobe = !prep && tab == shop::TAB_WARDROBE;
        let mut tab = if wardrobe || book.contains(&tab) { tab } else { book.start };
        let ntabs = book.len();
        let make = |tab, sel| if prep { State::Prep { tab, sel, stats: None } } else { State::Shop { tab, sel } };
        // choix de l'effet du pseudo ouvert : il a toutes les touches
        if let Some(mut cur) = self.name_ask {
            let pick = crate::namefx::input(nav, ctx.view, self.profile.title as usize + 1, &mut cur);
            self.name_ask = Some(cur);
            match pick {
                crate::namefx::Pick::None => {}
                crate::namefx::Pick::Moved => self.sfx(ctx, "cursor"),
                crate::namefx::Pick::Close => {
                    self.name_ask = None;
                    self.sfx(ctx, "dialog_close");
                }
                crate::namefx::Pick::Wear(k) => {
                    self.name_ask = None;
                    if self.profile.worn_title() != k as u32 {
                        self.profile.wear_title(k as u32);
                        self.profile.save(&ctx.root);
                    }
                    self.sfx(ctx, "equip");
                }
            }
            return Some(make(tab, sel));
        }
        let q = if prep { String::new() } else { self.shop_query.clone() };
        let (rows, _, map) = self.shop_rows(ctx, tab, &q);
        let n = rows.len();
        // indice dans la liste complete de l'onglet
        let full = |k: usize| map.get(k).copied().unwrap_or(usize::MAX);
        let mut rel = if wardrobe { shop::TAB_CHARS } else { tab } - book.start;
        // nouveautes de la Grande Fee : vues avec l'onglet, puis chacune quand le curseur y passe
        if tab == shop::TAB_FAIRY {
            self.saw(ctx, "shop.fairy.155");
            if let Some(b) = self.meta.blessings.get(full(sel)) {
                self.saw(ctx, &shop::blessing_news(&b.id));
            }
        }
        if tab == shop::TAB_JUKEBOX {
            self.saw(ctx, "shop.jukebox.171");
        }
        if tab == shop::TAB_OFFERINGS || wardrobe {
            self.saw(ctx, if wardrobe { "shop.wardrobe" } else { "shop.offerings" });
        }
        // filtre « pas encore achetes » : sa touche ou un clic sur son bouton (a gauche de Retour)
        if !prep && shop::has_unowned_filter(tab) {
            let main = ctx.atlas.font("main");
            let label = hub::filter_label(ctx, self.lang.get("ui.unowned_only"));
            let (fp, fs) = hub::filter_button(hub::layout(ctx.view, ntabs, n, sel, false, None).back, hub::filter_width(main, &label));
            let m = nav.mouse;
            if nav.unowned || (nav.click && m.x >= fp.x && m.y >= fp.y && m.x < fp.x + fs.x && m.y < fp.y + fs.y) {
                self.shop_unowned = !self.shop_unowned;
                self.sfx(ctx, "confirm");
                return Some(make(tab, 0));
            }
        }
        // juke-box au hasard : bouton « Suivante » au meme endroit
        if tab == shop::TAB_JUKEBOX && self.profile.shuffle && nav.click {
            let w = hub::filter_width(ctx.atlas.font("main"), &self.next_label(ctx));
            let (p, s) = hub::filter_button(hub::layout(ctx.view, ntabs, n, sel, false, None).back, w);
            if hub::inside(nav.mouse, p, s) {
                self.next_music(ctx, super::jukebox::SKIP);
                self.sfx(ctx, "confirm");
                return Some(make(tab, sel));
            }
        }
        let search = if prep { None } else { hub::search_nav(nav, hub::search_button(hub::layout(ctx.view, ntabs, n, sel, false, None).back), &mut sel, n) };
        match search {
            Some(hub::Search::Open) => {
                self.sfx(ctx, "confirm");
                return Some(State::NameEntry { purpose: NamePurpose::Search(SearchIn::Shop { tab, sel }), text: String::new(), sel: 0 });
            }
            Some(hub::Search::Moved) => {
                self.sfx(ctx, "cursor");
                return Some(make(tab, sel));
            }
            Some(hub::Search::Stay) => return Some(make(tab, sel)),
            None => {}
        }
        let grid = shop::grid(&self.meta, &self.profile, &self.lang, &ctx.atlas, tab);
        let input = match &mut stats {
            Some(cur) => hub::input(nav, ctx.view, ntabs, hub::NO_TAB, 0, cur, prep, None),
            None => hub::input(nav, ctx.view, ntabs, rel, n, &mut sel, prep, grid.as_ref()),
        };
        match input {
            // page Stats : meme bouton, Retour ou un onglet la referment, le curseur de l'onglet n'a pas bouge
            hub::Input::Stats => {
                self.sfx(ctx, "confirm");
                return Some(State::Prep { tab, sel, stats: if stats.is_none() { Some(0) } else { None } });
            }
            hub::Input::Back | hub::Input::Tab(_) if stats.is_some() => {
                self.sfx(ctx, "confirm");
                return Some(match input {
                    hub::Input::Tab(k) if k != rel => make(book.start + k, 0),
                    _ => make(tab, sel),
                });
            }
            hub::Input::Left(_) | hub::Input::Right(_) if stats.is_some() => return Some(State::Prep { tab, sel, stats }),
            _ => {}
        }
        if let hub::Input::Left(_) | hub::Input::Right(_) = input {
            let dir = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
            rel = (rel as i32 + dir).rem_euclid(ntabs as i32) as usize;
            tab = book.start + rel;
            sel = 0;
            self.sfx(ctx, "cursor");
            return Some(make(tab, sel));
        }
        let carp = self.profile.chars_bought.contains(crate::carp::ID);
        match input {
            // recherche en cours : Retour la quitte
            hub::Input::Back if !self.shop_query.is_empty() && !prep => {
                self.sfx(ctx, "confirm");
                self.shop_query.clear();
                return Some(make(tab, 0));
            }
            hub::Input::Back if wardrobe => {
                self.sfx(ctx, "confirm");
                return Some(make(shop::TAB_CHARS, 0));
            }
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                return Some(if prep && self.coop.as_ref().is_some_and(|s| !s.is_host()) {
                    self.char_select()
                } else if prep && self.opts.map == crate::quest::FIRST {
                    State::Modes { sel: crate::modes::QUEST }
                } else if prep {
                    State::StageSelect { sel: self.select_ids().iter().position(|s| *s == self.opts.map).unwrap_or(0) }
                } else {
                    State::Title { sel: TITLE_SHOP }
                });
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != rel || wardrobe {
                    tab = book.start + k;
                    if ![hub::TABS_ROW, hub::GO_ROW, hub::LUCK_ROW, hub::STATS_ROW].contains(&sel) {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Luck => {
                if let Some(l) = &self.meta.luck {
                    if !self.profile.seals.remove(&l.id) {
                        self.profile.seals.insert(l.id.clone());
                    }
                    self.sfx(ctx, "equip");
                    self.hub_toast.1 = 0.0;
                    self.profile.save(&ctx.root);
                }
                *stats.as_mut().unwrap_or(&mut sel) = hub::LUCK_ROW;
            }
            hub::Input::Go if self.coop.is_some() => {
                self.sfx(ctx, "confirm");
                self.coop_set_ready();
                return Some(State::Lobby { sel: 0 });
            }
            hub::Input::Go => {
                self.sfx(ctx, "confirm");
                ctx.audio.stop_music(0.6);
                self.restart(ctx);
                return None;
            }
            // juke-box : une musique pas encore achetee s'ecoute d'abord en extrait ; un second appui l'achete
            // (ligne 0 : « Aleatoire », puis les musiques)
            hub::Input::Pick(k)
                if tab == shop::TAB_JUKEBOX
                    && (full(k) > 0 && self.meta.jukebox.get(full(k) - 1).is_some_and(|t| !shop::track_owned(t, &self.profile)))
                    && self.jukebox_try.map(|t| t.0 + 1) != Some(full(k)) =>
            {
                self.preview_track(ctx, full(k) - 1);
            }
            // premiere ligne des personnages : la garde-robe (toute, meme trouvee par une recherche)
            hub::Input::Pick(k) if tab == shop::TAB_CHARS && full(k) == 0 => {
                self.sfx(ctx, "confirm");
                self.shop_query.clear();
                return Some(make(shop::TAB_WARDROBE, 0));
            }
            // offrande deja achetee : choisir l'effet du pseudo
            hub::Input::Pick(k) if k < n && tab == shop::TAB_OFFERINGS && shop::owned_offering(&self.profile, full(k)).is_some() => {
                self.name_ask = shop::owned_offering(&self.profile, full(k)).map(|t| t as usize);
                self.sfx(ctx, "dialog_open");
            }
            hub::Input::Pick(k) if k < n => self.shop_act(ctx, tab, full(k), 0),
            _ => {}
        }
        if !carp && self.profile.chars_bought.contains(crate::carp::ID) {
            // son portrait devient celui du joueur, qui peut en changer ensuite
            self.profile.avatar = players::CARP_AVATAR;
            self.profile.save(&ctx.root);
            return Some(State::Carp { t: 0.0, shop: sel });
        }
        if let Some((tier, before, price)) = self.offering_next.take() {
            self.play_music(ctx, "great_fairys_fountain", 0.4);
            return Some(State::Offering { tier, t: 0.0, before, price, sel });
        }
        Some(if prep { State::Prep { tab, sel, stats } } else { State::Shop { tab, sel } })
    }

    /// Bonus du debut de la prochaine partie (page Stats) : personnage, boutique, offrandes, reliques, Sceaux et chance.
    pub(super) fn prep_bonus(&self) -> sim::upgrades::Bonus {
        let mut m = self.hero_mods();
        // invite en coop : les Sceaux de l'hote comptent, pas les siens
        if self.coop.as_ref().is_some_and(|s| !s.is_host()) {
            m.seal_growth = 0.0;
        }
        crate::custom::start_bonus(&self.content, &self.opts.character, &m)
    }

    pub(super) fn shop_act(&mut self, ctx: &mut Ctx, tab: usize, k: usize, dir: i32) {
        let (before, title) = (self.profile.rupees, self.profile.title);
        let outcome = shop::act(&self.meta, &self.content, &self.lang, &mut self.profile, tab, k, dir);
        // cadre dore achete : la scene de l'offrande (la sauvegarde est faite plus bas, comme tout achat)
        if matches!(outcome, shop::Outcome::Done) && tab == shop::TAB_OFFERINGS && self.profile.title > title && self.profile.title > 3 {
            self.offering_next = Some((self.profile.title - 3, before, before - self.profile.rupees));
        }
        if matches!(outcome, shop::Outcome::Done) {
            // un achat peut finir les trophees (garde-robe, figurines, personnages)
            let new = self.reveal_secrets();
            self.profile.new_chars.extend(new);
        }
        if matches!(outcome, shop::Outcome::Done | shop::Outcome::Selected) {
            match tab {
                // garde-robe : la tenue achetee (ou choisie) est portee tout de suite
                shop::TAB_WARDROBE => {
                    let w = shop::wardrobe_items(&self.meta, &self.content, &self.profile, &self.lang).get(k).map(|w| (w.character.clone(), w.sprite.clone()));
                    if let Some((ch, sprite)) = w {
                        if let Some(i) = self.content.characters.get(&ch).and_then(|d| d.skins.iter().position(|s| s.0 == sprite)) {
                            self.profile.skins.insert(ch, i);
                            chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                        }
                    }
                }
                // juke-box : la musique choisie passe aussitot (et devient celle de l'ecran titre)
                shop::TAB_JUKEBOX => self.jukebox_done(ctx, k),
                _ => {}
            }
        }
        match outcome {
            shop::Outcome::Done => {
                self.sfx(ctx, "buy");
                self.hub_toast.1 = 0.0;
                self.profile.save(&ctx.root);
            }
            shop::Outcome::Selected => {
                self.sfx(ctx, "equip");
                self.hub_toast.1 = 0.0;
                self.profile.save(&ctx.root);
            }
            shop::Outcome::Refused(key) => {
                self.sfx(ctx, "error");
                self.toast(key);
            }
            shop::Outcome::Nothing => {}
        }
    }

    pub(super) fn update_records(&mut self, ctx: &mut Ctx, nav: &NavIn, mut tab: usize, mut sel: usize, mut armed: bool) -> State {
        // fiche d'un ennemi ouverte : gauche / droite (ou haut / bas) pour passer au suivant,
        // A, Echap ou un clic pour fermer
        if let Some((k, _)) = self.beast {
            let id = self.content.enemy_ids[k].clone();
            let owned = self.profile.figurines.contains(&id);
            let cost = self.meta.figurine_cost(&self.content.enemies[k], &id);
            // achat toujours confirme (prix en rouge) ; « non » est choisi d'avance
            if let Some(mut ans) = self.fig_ask {
                let (pick, moved) = crate::figbuy::layout(ctx.view).input(nav, &mut ans);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                self.fig_ask = pick.is_none().then_some(ans);
                match pick {
                    Some(1) if self.profile.rupees >= cost => {
                        self.profile.rupees -= cost;
                        self.profile.figurines.insert(id);
                        let new = self.reveal_secrets();
                        self.profile.new_chars.extend(new);
                        self.profile.save(&ctx.root);
                        self.sfx(ctx, "buy");
                        self.beast = Some((k, ctx.real_time - 0.5));
                        self.beast_bought = ctx.real_time;
                    }
                    Some(1) => {
                        self.sfx(ctx, "error");
                        self.toast("ui.not_enough");
                    }
                    Some(_) => self.sfx(ctx, "dialog_close"),
                    None => {}
                }
                return State::Records { tab, sel, armed };
            }
            if (nav.confirm || nav.click) && !owned {
                // figurine : A (ou un clic) propose l'achat, Echap ferme la fiche
                if self.profile.rupees >= cost {
                    self.fig_ask = Some(0);
                    self.sfx(ctx, "dialog_open");
                } else {
                    self.sfx(ctx, "error");
                    self.toast("ui.not_enough");
                }
            } else if nav.back || nav.confirm || nav.click {
                self.beast = None;
                self.sfx(ctx, "confirm");
            } else if nav.left || nav.right || nav.up || nav.down {
                let all = records::bestiary_of(&self.content, &self.profile, records::book_of(&self.content, k));
                let mut known = all.clone();
                known.retain(|&e| records::beast_open(&self.profile, &self.content.enemy_ids[e]));
                if let Some(i) = known.iter().position(|&e| e == k) {
                    let d = if nav.left || nav.up { -1 } else { 1 };
                    let e = known[(i as i32 + d).rem_euclid(known.len() as i32) as usize];
                    self.beast = Some((e, ctx.real_time));
                    sel = all.iter().position(|&o| o == e).unwrap_or(sel);
                    self.sfx(ctx, "cursor");
                }
            }
            return State::Records { tab, sel, armed };
        }
        // fiche d'une arme, d'une fusion ou d'un objet : gauche / droite pour le suivant, A, Echap ou un clic ferme
        if let Some((ct, k, _)) = self.card {
            if nav.back || nav.confirm || nav.click {
                self.card = None;
                self.sfx(ctx, "confirm");
            } else if nav.left || nav.right || nav.up || nav.down {
                let (all, known) = records::card_items(&self.content, &self.meta, &self.profile, ct);
                if let Some(i) = known.iter().position(|&e| e == k) {
                    let d = if nav.left || nav.up { -1 } else { 1 };
                    let e = known[(i as i32 + d).rem_euclid(known.len() as i32) as usize];
                    self.card = Some((ct, e, ctx.real_time));
                    sel = all.iter().position(|&o| o == e).unwrap_or(sel);
                    self.sfx(ctx, "cursor");
                }
            }
            return State::Records { tab, sel, armed };
        }
        // Recueil, Exploits ou Sauvegarde : seulement les onglets de cet ecran
        let (range, _) = records::book(tab);
        let ntabs = range.len();
        let (rows, _) = records::rows(&self.content, &self.meta, &ctx.atlas, &self.vis, &self.profile, &self.lang, tab, armed.then_some(sel), self.link_code(ctx), self.beast_book);
        let n = rows.len();
        // galerie : son grand bouton en haut, sans « Tentez votre chance »
        hub::set_luck(false);
        let input = hub::input(nav, ctx.view, ntabs, tab - range.start, n, &mut sel, tab == records::TAB_GALLERY, None);
        if !matches!(input, hub::Input::None | hub::Input::Pick(_)) {
            armed = false;
        }
        match input {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                return match tab {
                    records::TAB_SAVE => State::Options { sel: menus::OPTIONS.iter().position(|o| *o == Opt::Save).unwrap_or(0), from_title: true },
                    t if t >= records::TAB_TROPHIES => State::Title { sel: TITLE_EXPLOITS },
                    _ => State::Title { sel: TITLE_COLLECTION },
                };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                let k = range.start + k;
                if k != tab {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Go => return self.visit_gallery(ctx, hub::GO_ROW),
            hub::Input::Side(k) => {
                sel = hub::SIDE_ROW;
                if self.beast_book != k {
                    self.beast_book = k;
                    // l'autre liste se montre depuis le haut
                    crate::menus::keep_scroll(crate::menus::List::Hub, 0, 1, 0);
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(_) | hub::Input::Right(_) => {
                let dir = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
                tab = range.start + ((tab - range.start) as i32 + dir).rem_euclid(ntabs as i32) as usize;
                sel = 0;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if tab == 0 => {
                let e = records::bestiary_of(&self.content, &self.profile, self.beast_book).get(k).copied();
                if let Some(e) = e.filter(|&e| records::beast_open(&self.profile, &self.content.enemy_ids[e])) {
                    self.beast = Some((e, ctx.real_time));
                    self.sfx(ctx, "confirm");
                } else {
                    self.sfx(ctx, "error");
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_GALLERY => return self.visit_gallery(ctx, k),
            hub::Input::Pick(k) if matches!(tab, records::TAB_WEAPONS | records::TAB_FUSIONS | records::TAB_ITEMS) => {
                let (all, known) = records::card_items(&self.content, &self.meta, &self.profile, tab);
                match all.get(k).filter(|e| known.contains(e)) {
                    Some(&e) => {
                        self.card = Some((tab, e, ctx.real_time));
                        self.sfx(ctx, "confirm");
                    }
                    None => self.sfx(ctx, "error"),
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_WORDS => {
                if let Some(s) = self.show_words() {
                    self.hub_toast.1 = 0.0;
                    self.sfx(ctx, "save_code");
                    return s;
                }
                if self.words_wanted {
                    self.sfx(ctx, "confirm");
                    self.toast("ui.cloud.busy");
                } else {
                    self.sfx(ctx, "error");
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_EXPORT => {
                armed = false;
                let code = self.profile.export_code();
                if clipboard::set(&code) {
                    self.sfx(ctx, "save_code");
                    self.toast("ui.exported");
                } else if storage::write(&ctx.root, CODE_FILE, &code).is_ok() {
                    self.sfx(ctx, "save_code");
                    self.toast("ui.exported_file");
                } else {
                    self.sfx(ctx, "error");
                    self.toast("ui.export_failed");
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_IMPORT => {
                if !armed {
                    armed = true;
                    self.sfx(ctx, "cursor");
                    self.toast("ui.import_warn");
                } else {
                    armed = false;
                    let pasted = clipboard::get();
                    // navigateur : boite de saisie ; Annuler n'importe rien (pas de repli sur un ancien code)
                    let web = cfg!(target_arch = "wasm32");
                    let cancelled = web && pasted.is_none();
                    let text = if web { pasted } else { pasted.filter(|t| t.trim().starts_with("ASTP")).or_else(|| storage::read(&ctx.root, CODE_FILE)) };
                    match text.and_then(|t| Profile::import_code(&t)) {
                        _ if cancelled => {}
                        Some(mut p) => {
                            // le code importe remplace le joueur actif (meme emplacement, meme lien en ligne :
                            // envoye au retour aux menus)
                            p.cloud = self.profile.cloud.clone().map(|c| profiles::CloudLink { dirty: true, ..c });
                            p.words = self.profile.words.clone();
                            if self.adopt_profile(ctx, p) {
                                self.sfx(ctx, "relic");
                                self.toast("ui.imported");
                            }
                        }
                        None => {
                            self.sfx(ctx, "error");
                            self.toast("ui.import_failed");
                        }
                    }
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_CLOUD => match self.profile.cloud.clone() {
                None => {
                    if self.cloud_create(false) {
                        self.sfx(ctx, "confirm");
                        self.toast("ui.cloud.busy");
                    } else {
                        self.sfx(ctx, "error");
                    }
                }
                Some(_) if !armed => {
                    armed = true;
                    self.sfx(ctx, "cursor");
                    self.toast("ui.cloud.off_warn");
                }
                Some(c) => {
                    armed = false;
                    if self.cloud_send(CloudOp::Delete, &c.id, &c.key, None) {
                        self.toast("ui.cloud.busy");
                    } else {
                        self.sfx(ctx, "error");
                    }
                }
            },
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_LINK => match self.profile.cloud.clone() {
                Some(c) if self.cloud_send(CloudOp::Code, &c.id, &c.key, None) => {
                    self.sfx(ctx, "confirm");
                    self.toast("ui.cloud.busy");
                }
                Some(_) => self.sfx(ctx, "error"),
                None => {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.need_on");
                }
            },
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_JOIN => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Link, text: String::new(), sel: 0 };
            }
            hub::Input::Pick(_) | hub::Input::None | hub::Input::Luck | hub::Input::Stats => {}
        }
        State::Records { tab, sel, armed }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_controls(
        &mut self,
        ctx: &mut Ctx,
        nav: &NavIn,
        mut tab: usize,
        mut sel: usize,
        wait: Option<(usize, f32)>,
        from_title: bool,
        dt: f32,
    ) -> State {
        if let Some((k, t)) = wait {
            let t = t - dt;
            let wait = match controls::read_new(&ctx.input, tab) {
                Some(Some(b)) => {
                    for (a, list) in controls::rebind(&self.bindings, controls::ACTIONS[k], tab, b) {
                        self.settings.bindings.insert(a, list);
                    }
                    self.bindings = self.settings.bindings(&self.base_bindings);
                    self.settings.save(&ctx.root);
                    self.sfx(ctx, "equip");
                    None
                }
                Some(None) => {
                    self.sfx(ctx, "cursor");
                    None
                }
                None if t <= 0.0 => None,
                None => Some((k, t)),
            };
            return State::Controls { tab, sel, wait, from_title };
        }
        let n = controls::RESET + 1;
        let mut wait = None;
        match hub::input(nav, ctx.view, controls::TABS.len(), tab, n, &mut sel, false, None) {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                let sel = menus::OPTIONS.iter().position(|o| *o == Opt::Controls).unwrap_or(0);
                return State::Options { sel, from_title };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != tab {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(_) | hub::Input::Right(_) => {
                tab = 1 - tab.min(1);
                sel = 0;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if k == controls::RESET => {
                for a in controls::ACTIONS {
                    self.settings.bindings.remove(a);
                }
                self.bindings = self.settings.bindings(&self.base_bindings);
                self.settings.save(&ctx.root);
                self.sfx(ctx, "equip");
                self.toast("ui.keys_reset");
            }
            hub::Input::Pick(k) => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                wait = Some((k, controls::WAIT));
            }
            hub::Input::None | hub::Input::Go | hub::Input::Luck | hub::Input::Stats | hub::Input::Side(_) => {}
        }
        State::Controls { tab, sel, wait, from_title }
    }

    /// Avatar propose a un nouveau joueur : le premier que personne n'a pris.
    pub(super) fn free_avatar(&self, slot: usize) -> usize {
        // sans Magikarp, qui se merite
        let n = players::CARP_AVATAR;
        let used: Vec<usize> = self.slots.iter().flatten().filter(|p| p.slot != slot).map(|p| p.avatar).collect();
        (0..n).map(|a| (a + slot * 4) % n).find(|a| !used.contains(a)).unwrap_or(0)
    }

    /// Change de joueur actif (le profil courant est enregistre d'abord).
    pub(super) fn switch_profile(&mut self, root: &std::path::Path, slot: usize) {
        self.profile.save(root);
        self.profile = Profile::load_slot(root, slot).unwrap_or_else(|| Profile::fresh(slot, profiles::DEFAULT_NAME, 0));
        #[cfg(feature = "test_unlock")]
        unlock_everything(&mut self.profile, &self.content, &self.meta);
        self.profile.recover_arms(&self.content, root);
        crate::trophies::recover(&self.content, &self.meta, &mut self.profile, root);
        profiles::set_active(root, slot);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        self.slots = profiles::all_slots(root);
    }

    pub(super) fn update_players(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> State {
        let root = ctx.root.clone();
        let active = self.profile.slot;
        let act = players::input(nav, ctx.view, active, &mut sel);
        match act {
            players::Action::Back => {
                self.sfx(ctx, "confirm");
                return State::Title { sel: TITLE_PLAYERS };
            }
            players::Action::Moved => self.sfx(ctx, "cursor"),
            players::Action::Avatar(d) => {
                let n = self.profile.avatars() as i32;
                self.profile.avatar = (self.profile.avatar as i32 + d).rem_euclid(n) as usize;
                self.profile.save(&root);
                self.sfx(ctx, "cursor");
            }
            players::Action::Pick(k) if k == active => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Rename, text: self.profile.name.clone(), sel: players::DONE };
            }
            players::Action::Pick(k) if self.slots.get(k).is_some_and(|s| s.is_some()) => {
                self.switch_profile(&root, k);
                self.sfx(ctx, "equip");
                let s = self.lang.get("ui.player_switched").replace("{s}", &self.profile.name);
                self.hub_toast = (s, 2.5);
            }
            players::Action::Pick(k) => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Create(k), text: String::new(), sel: 0 };
            }
            players::Action::Delete => {
                self.sfx(ctx, "low_hp");
                return State::DeleteAsk { step: 0, sel: 0, t: 0.0 };
            }
            players::Action::None => {}
        }
        State::Players { sel }
    }

    /// Suppression du joueur actif : question `step` (0 a 2). « Non » est choisi d'avance a chaque fois.
    pub(super) fn delete_window(&self, ctx: &Ctx, step: usize) -> prestige::Window {
        let l = &self.lang;
        let name = self.profile.shown_name();
        let cloud = self.profile.cloud.is_some();
        let yes = l.get(&format!("delete.yes.{}", step + 1));
        let title = if step < 2 { l.get("delete.title").replace("{s}", &name) } else { l.get("prestige.sure").to_string() };
        let mut lines = vec![l.get(match step {
            0 => "delete.1",
            1 if cloud => "delete.2.cloud",
            1 => "delete.2",
            _ => "delete.3",
        })
        .to_string()];
        let mut keep = String::new();
        if step == 1 && cloud && !self.profile.words.is_empty() {
            keep = l.get("delete.words").replace("{w}", &self.profile.words);
        }
        if step == 2 {
            lines.push(l.get("delete.name").replace("{s}", &name));
            lines.extend(self.prestige_stake().lines(l, &["rupees", "heroes", "stages", "trophies", "shop"]));
            lines.push(l.get("delete.runs").to_string());
            keep = l.get(if cloud { "delete.keep.cloud" } else { "delete.keep" }).to_string();
        }
        prestige::warning(ctx, &title, &lines, &keep, [l.get("delete.no"), yes])
    }

    /// Code de liaison encore valable de la sauvegarde du joueur actif.
    pub(super) fn link_code(&self, ctx: &Ctx) -> Option<&str> {
        let id = &self.profile.cloud.as_ref()?.id;
        self.cloud_code.as_ref().filter(|c| ctx.real_time < c.1 && c.2 == *id).map(|c| c.0.as_str())
    }

    /// Fenetre du code permanent : Copier, Fermer ; donnee par la fee (`gift`) : Afficher d'abord, Plus tard.
    pub(super) fn update_words(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, gift: bool, mut shown: bool) -> State {
        let (pick, moved) = crate::words::layout(ctx, &self.lang).input(nav, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(0) if !nav.back && !shown => {
                self.sfx(ctx, "save_code");
                shown = true;
            }
            Some(0) if !nav.back => {
                let ok = clipboard::set(&self.profile.words);
                self.sfx(ctx, if ok { "save_code" } else { "error" });
                self.toast(if ok { "ui.words.copied" } else { "ui.words.no_copy" });
            }
            Some(_) => {
                self.sfx(ctx, "dialog_close");
                self.hub_toast.1 = 0.0;
                if gift {
                    return State::Title { sel: 0 };
                }
                return State::Records { tab: records::TAB_SAVE, sel: records::SAVE_WORDS, armed: false };
            }
            None => {}
        }
        State::Words { sel, gift, shown }
    }

    pub(super) fn update_delete_ask(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, step: usize, mut sel: usize, t: f32) -> State {
        let w = self.delete_window(ctx, step);
        let t2 = t + dt;
        // les reponses se font attendre : seul Retour passe
        if t2 < w.ready() && !nav.back {
            return State::DeleteAsk { step, sel, t: t2 };
        }
        let (pick, moved) = w.input(nav, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(1) if step < 2 => {
                self.sfx(ctx, "low_hp");
                State::DeleteAsk { step: step + 1, sel: 0, t: 0.0 }
            }
            Some(1) => {
                self.delete_player(ctx);
                State::Players { sel: self.profile.slot }
            }
            Some(_) => {
                self.sfx(ctx, "dialog_close");
                State::Players { sel: players::DELETE }
            }
            None => State::DeleteAsk { step, sel, t: t2 },
        }
    }

    /// Le joueur actif est efface ; on passe au premier autre joueur (ou a un nouveau LINK).
    fn delete_player(&mut self, ctx: &mut Ctx) {
        let root = ctx.root.clone();
        let active = self.profile.slot;
        crate::runs::delete(&root, &self.profile, &self.slots);
        self.runs = None;
        profiles::delete_slot(&root, active);
        let next = (0..profiles::SLOTS).find(|&k| k != active && self.slots.get(k).is_some_and(|s| s.is_some()));
        self.profile = match next.and_then(|k| Profile::load_slot(&root, k)) {
            Some(p) => p,
            None => {
                let p = Profile::fresh(active, profiles::DEFAULT_NAME, 0);
                p.save_synced(&root);
                p
            }
        };
        self.profile.recover_arms(&self.content, &root);
        crate::trophies::recover(&self.content, &self.meta, &mut self.profile, &root);
        profiles::set_active(&root, self.profile.slot);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        self.slots = profiles::all_slots(&root);
        self.sfx(ctx, "confirm");
        self.toast("ui.player_deleted");
    }

    pub(super) fn update_name(&mut self, ctx: &mut Ctx, nav: &NavIn, purpose: NamePurpose, mut text: String, mut sel: usize) -> State {
        let act = players::name_input(ctx, nav, typed_len(&purpose), &mut text, &mut sel);
        match purpose {
            // code de salle : lettres sans ambiguite, en majuscules
            NamePurpose::Room => text = text.to_uppercase().chars().filter(|c| crate::coop::CODE_CHARS.contains(*c)).collect(),
            NamePurpose::Link => {
                // Ctrl+V : code copie depuis un autre appareil
                let ctrl = ctx.input.key(KeyCode::ControlLeft) || ctx.input.key(KeyCode::ControlRight);
                if cfg!(not(target_arch = "wasm32")) && ctrl && ctx.input.key_pressed(KeyCode::KeyV) {
                    text = clipboard::get().map(|t| t.chars().take(200).collect()).unwrap_or(text);
                }
                text = crate::words::tidy(&text);
            }
            _ => {}
        }
        match act {
            players::NameAction::Moved | players::NameAction::Typed => self.sfx(ctx, "cursor"),
            players::NameAction::Cancel => {
                self.sfx(ctx, "confirm");
                return match purpose {
                    NamePurpose::Create(k) => State::Players { sel: k },
                    NamePurpose::Rename => State::Players { sel: self.profile.slot },
                    NamePurpose::Room => State::Coop { sel: 1 },
                    NamePurpose::Link => State::Records { tab: records::TAB_SAVE, sel: records::SAVE_JOIN, armed: false },
                    NamePurpose::Search(SearchIn::Chars { page, sel }) => State::CharFind { page, sel, cur: 0 },
                    NamePurpose::Search(SearchIn::Shop { tab, sel }) => State::Shop { tab, sel },
                    NamePurpose::Search(SearchIn::Shelter) => State::Shelter { sel: 0 },
                    // creation du profil : obligatoire
                    NamePurpose::Setup => {
                        self.sfx(ctx, "error");
                        State::NameEntry { purpose, text, sel }
                    }
                };
            }
            players::NameAction::Done => {
                let name = text.trim().to_string();
                if let NamePurpose::Search(SearchIn::Chars { page, sel }) = purpose {
                    // nom (vide : aucun) rendu a la fenetre de recherche, sur « Voir »
                    self.sfx(ctx, "confirm");
                    self.char_draft.text = name;
                    let n = crate::charfind::layout(ctx.atlas.font("main"), &self.lang, ctx.view, crate::charfind::weapons(&self.content, &self.profile).len(), self.find_hides()).items.len();
                    return State::CharFind { page, sel, cur: n - 1 };
                }
                let bad = match purpose {
                    NamePurpose::Room => name.len() != crate::coop::CODE_LEN,
                    NamePurpose::Link => !crate::words::valid(&name),
                    _ => name.is_empty(),
                };
                if bad {
                    self.sfx(ctx, "error");
                    if matches!(purpose, NamePurpose::Link) && !name.is_empty() {
                        self.toast("ui.words.bad");
                    }
                } else if let NamePurpose::Search(from) = purpose {
                    if let Some(s) = self.search(ctx, from, &name) {
                        self.sfx(ctx, "confirm");
                        return s;
                    }
                    self.sfx(ctx, "error");
                    self.toast("ui.search_none");
                } else {
                    return self.name_done(ctx, purpose, name);
                }
            }
            players::NameAction::None => {}
        }
        State::NameEntry { purpose, text, sel }
    }

    /// Entre dans la galerie devant cette aile (`hub::GO_ROW` : a l'entree).
    fn visit_gallery(&mut self, ctx: &mut Ctx, wing: usize) -> State {
        self.gallery = Some(gallery::Room::new(&self.content, &self.meta, &self.profile, if wing == hub::GO_ROW { 0 } else { wing }));
        self.sfx(ctx, "confirm");
        self.play_music(ctx, GALLERY_MUSIC, 0.6);
        State::Gallery { wing }
    }

    /// Galerie : Link se promene ; A devant un socle ouvre sa fiche (celles de la Collection), Echap sort.
    pub(super) fn update_gallery(&mut self, ctx: &mut Ctx, nav: &NavIn, wing: usize, dt: f32) -> State {
        if self.beast.is_some() || self.card.is_some() {
            // fiche ouverte : memes commandes que dans la Collection (achat de figurine compris)
            let _ = self.update_records(ctx, nav, records::TAB_GALLERY, wing, false);
            return State::Gallery { wing };
        }
        let touch_back = std::mem::take(&mut self.touch.back);
        let tap = std::mem::take(&mut self.touch.tap);
        if nav.back || touch_back || self.gallery.is_none() {
            self.gallery = None;
            self.sfx(ctx, "confirm");
            let id = self.menu_music();
            self.play_music(ctx, &id, 0.6);
            return State::Records { tab: records::TAB_GALLERY, sel: wing, armed: false };
        }
        let input = self.read_input(ctx);
        let Some(room) = self.gallery.as_mut() else {
            return State::Gallery { wing };
        };
        // 1.4.1 : devant un socle, Espace (dash), le clic et l'attaque manuelle ouvrent sa fiche, sans dash
        let facing = room.near().is_some();
        let held = std::mem::replace(&mut room.attack_held, input.attack);
        let attack = input.attack && !held;
        if room.step(input.move_dir, dt, input.dash && !facing) {
            self.sfx(ctx, "dash");
        }
        let Some(room) = self.gallery.as_mut() else {
            return State::Gallery { wing };
        };
        let cry = gallery::cry(&self.content, &self.profile, room);
        let near = room.near();
        // tactile : un appui sur la moitie droite vaut A
        let confirm = nav.confirm || tap || (facing && (input.dash || attack || nav.click));
        let card = if confirm { near.and_then(|e| gallery::card_of(&self.content, &self.profile, room, e)) } else { None };
        if let Some(s) = cry {
            self.sfx_p(ctx, s, 0.5, 1.0);
        }
        if confirm {
            match card {
                Some((records::TAB_BESTIARY, k)) => {
                    self.beast = Some((k, ctx.real_time));
                    self.sfx(ctx, "confirm");
                }
                Some((tab, k)) => {
                    self.card = Some((tab, k, ctx.real_time));
                    self.sfx(ctx, "confirm");
                }
                None if near.is_some_and(|e| !matches!(e, gallery::Exhibit::Fairy)) => self.sfx(ctx, "error"),
                None => {}
            }
        }
        State::Gallery { wing }
    }

    /// Choix du portrait : A l'enregistre (creation du profil : le profil n'existe qu'a partir de la).
    pub(super) fn update_avatars(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, setup: bool) -> State {
        match players::avatar_input(nav, ctx.view, &mut sel, self.profile.avatars()) {
            players::AvatarAction::Moved => self.sfx(ctx, "cursor"),
            players::AvatarAction::Back if setup => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Setup, text: self.profile.name.clone(), sel: players::DONE };
            }
            players::AvatarAction::Back => {
                self.sfx(ctx, "confirm");
                return State::Players { sel: self.profile.slot };
            }
            players::AvatarAction::Pick => {
                self.profile.avatar = sel;
                self.profile.words_new |= setup;
                self.profile.save(&ctx.root);
                profiles::set_active(&ctx.root, self.profile.slot);
                self.slots = profiles::all_slots(&ctx.root);
                if setup {
                    self.sfx(ctx, "relic");
                    let s = self.lang.get("ui.player_created").replace("{s}", &self.profile.name);
                    self.hub_toast = (s, 2.5);
                    return State::Title { sel: 0 };
                }
                self.sfx(ctx, "equip");
                return State::Players { sel: self.profile.slot };
            }
            players::AvatarAction::None => {}
        }
        State::Avatars { sel, setup }
    }

    /// Affiche seulement les resultats : articles de l'onglet (un onglet sans
    /// resultat cede la place au premier qui en a). None : aucun resultat.
    pub(super) fn search(&mut self, ctx: &Ctx, from: SearchIn, q: &str) -> Option<State> {
        match from {
            // fenetre a part (`update_char_find`)
            SearchIn::Chars { page, sel } => Some(State::CharFind { page, sel, cur: 0 }),
            SearchIn::Shelter => {
                let before = std::mem::replace(&mut self.shelter.query, q.to_string());
                self.shelter.top = 0;
                if self.shelter.shown(&self.lang).is_empty() {
                    self.shelter.query = before;
                    return None;
                }
                Some(State::Shelter { sel: 0 })
            }
            SearchIn::Shop { tab, .. } => {
                let mut tabs = std::iter::once(tab).chain(shop::SHOP.chain([shop::TAB_WARDROBE]).filter(|&t| t != tab));
                let t = tabs.find(|&t| !self.shop_rows(ctx, t, q).2.is_empty())?;
                self.shop_query = q.to_string();
                Some(State::Shop { tab: t, sel: 0 })
            }
        }
    }

    /// Lignes d'un onglet de la Boutique, filtrees par la recherche, et leur indice dans la liste complete.
    pub(super) fn shop_rows(&self, ctx: &Ctx, tab: usize, q: &str) -> (Vec<hub::Row>, Vec<String>, Vec<usize>) {
        let (mut rows, mut details) = shop::rows(&self.meta, &self.content, &self.profile, &self.lang, &ctx.atlas, tab);
        if tab == shop::TAB_JUKEBOX && self.profile.shuffle {
            // celle qui passe, et la touche de la suivante
            if let Some(r) = self.meta.jukebox.iter().position(|t| t.id == self.shuffle.now).and_then(|k| rows.get_mut(k + 1)) {
                r.value = self.lang.get("ui.jukebox.now").to_string();
                r.value_color = Some(crate::hud::GOLD);
            }
            let key = match ctx.input.last_device {
                Device::Touch => None,
                Device::Gamepad => Some("R2"),
                _ => Some("M"),
            };
            if let Some(k) = key {
                details[0] = format!("{} {}", details[0], self.lang.get("ui.jukebox.next_key").replace("{k}", k));
            }
        }
        let hide_owned = self.shop_unowned && shop::has_unowned_filter(tab);
        let mut map: Vec<usize> = (0..rows.len())
            .filter(|&k| q.is_empty() || crate::menus::hit(&format!("{} {}", rows[k].label, rows[k].key), q))
            .filter(|&k| !hide_owned || !shop::owned_row(&rows[k]))
            .collect();
        if tab == shop::TAB_JUKEBOX {
            // toutes celles d'A Link to the Past (les cachees aussi), puis celles de The Minish Cap et des autres jeux (`hub_split`)
            map.sort_by_key(|&k| k > 0 && self.meta.jukebox[k - 1].right());
        }
        let rows = map.iter().map(|&k| std::mem::take(&mut rows[k])).collect();
        let details = map.iter().map(|&k| std::mem::take(&mut details[k])).collect();
        (rows, details, map)
    }

    pub(super) fn name_done(&mut self, ctx: &mut Ctx, purpose: NamePurpose, name: String) -> State {
        let root = ctx.root.clone();
        match purpose {
            // traitee par update_name
            NamePurpose::Search(SearchIn::Chars { page, sel }) => State::CharFind { page, sel, cur: 0 },
            NamePurpose::Search(SearchIn::Shop { tab, sel }) => State::Shop { tab, sel },
            NamePurpose::Search(SearchIn::Shelter) => State::Shelter { sel: 0 },
            NamePurpose::Create(k) => {
                self.profile.save(&root);
                let mut p = Profile::fresh(k, &name, self.free_avatar(k));
                p.words_new = true;
                p.save_synced(&root);
                self.profile = p;
                profiles::set_active(&root, k);
                chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                self.slots = profiles::all_slots(&root);
                self.sfx(ctx, "relic");
                let s = self.lang.get("ui.player_created").replace("{s}", &name);
                self.hub_toast = (s, 2.5);
                State::Players { sel: k }
            }
            NamePurpose::Rename => {
                let old = std::mem::replace(&mut self.profile.name, name.clone());
                self.profile.renamed(&old);
                // classements en ligne : le nouveau nom part au prochain ecran titre
                self.rename_wait = 0.0;
                self.profile.save(&root);
                self.slots = profiles::all_slots(&root);
                self.sfx(ctx, "equip");
                State::Avatars { sel: self.profile.avatar, setup: false }
            }
            NamePurpose::Setup => {
                self.profile.name = name;
                self.sfx(ctx, "confirm");
                State::Avatars { sel: self.profile.avatar, setup: true }
            }
            NamePurpose::Room => {
                self.sfx(ctx, "confirm");
                self.coop_open(&name);
                State::Lobby { sel: 0 }
            }
            NamePurpose::Link => {
                let words = crate::words::read(&name);
                let op = if words.is_some() { CloudOp::Recover } else { CloudOp::Join };
                if self.cloud_send(op, words.as_ref().unwrap_or(&name), "", None) {
                    self.sfx(ctx, "confirm");
                    self.toast("ui.cloud.busy");
                } else {
                    self.sfx(ctx, "error");
                }
                State::Records { tab: records::TAB_SAVE, sel: records::SAVE_JOIN, armed: false }
            }
        }
    }

    /// Valeurs affichees dans les Options.
    pub(super) fn opt_values(&self, ctx: &Ctx) -> OptValues<'_> {
        let code_idx = LANGS.iter().position(|&c| c == self.settings.lang).unwrap_or(0);
        OptValues {
            lang_name: &self.lang_names[code_idx],
            video: ctx.video,
            aspect: ctx.aspect,
            bezel: engine::gfx::side_bars(ctx.screen, ctx.aspect).then_some(self.settings.bezel),
            filter: self.settings.filter,
            master: self.settings.master,
            music: self.settings.music,
            sfx: self.settings.sfx,
            fullscreen: ctx.fullscreen,
            perf: self.settings.perf,
            shots: self.settings.shots,
            rumble: self.settings.rumble,
            updates: self.settings.updates,
            save: self.lang.get("ui.tab.save").to_string(),
        }
    }
}
