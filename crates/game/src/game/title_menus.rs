//! Menus de l'ecran titre : choix d'une ligne, personnages, stages, options, a propos, generique.
use super::*;

/// Temps entre deux appuis de suite sur la Triforce, au plus (s).
const TAP_GAP: f64 = 0.6;

impl Game {
    /// Ecran titre.
    pub(super) fn update_title(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> State {
        let view = ctx.view;
        let items = self.title_items();
        // panneau du haut a droite : defi du jour et records du monde, relus toutes les 5 minutes (les parties
        // sont verifiees tous les quarts d'heure), jamais pendant que le jeu est en arriere-plan
        if self.title_net && ctx.input.focused {
            self.online.refresh_daily(ctx.real_time);
        }
        let button = title::changelog_button(view, ctx.atlas.font("main"), self.lang.get("ui.changelog"));
        let shown = if self.settings.title_panel_closed {
            0
        } else {
            // lignes nouvelles (arrivee, autre onglet, record battu) : elles entrent en glissant
            let rows = self.title_panel_rows().0;
            let h = {
                use std::hash::{Hash, Hasher};
                let mut s = std::hash::DefaultHasher::new();
                self.title_panel.hash(&mut s);
                rows.iter().for_each(|r| (&r.name, &r.score, &r.sub).hash(&mut s));
                s.finish()
            };
            if h != self.panel_anim.0 {
                self.panel_anim = (h, ctx.real_time);
            }
            rows.len()
        };
        let tri = title::triforce_rect(view, ctx.atlas.font("main"), items.len());
        let (mut pick, moved) = title::input_title(nav, view, items.len(), &mut sel, button, tri, self.title_panel, shown);
        // fleches sur un onglet : il s'ouvre ; un survol (souris, doigt pose) ne change rien : sinon l'appui
        // qui suit voyait son onglet deja ouvert et repliait le panneau (deux appuis au tactile, 1.3.0)
        let arrows = nav.up || nav.down || nav.left || nav.right;
        if arrows && (sel == items.len() + 1 || sel == items.len() + 2) {
            self.title_panel = sel - items.len() - 1;
        }
        if self.menu_t < 0.5 {
            // pendant le fondu d'ouverture : pas de choix par un appui reste enfonce
            pick = None;
        }
        // 1.5.2 : nouveau joueur : la fee arrive avec son code permanent des la reponse du serveur ; deux secondes au plus
        if pick.is_some() && self.profile.words_new && !self.profile.words_told && self.online.cloud_busy() && self.menu_t < 2.0 {
            pick = None;
        }
        if pick.is_some() {
            log::info!("ecran titre : choix {:?} (confirmer {}, clic {})", pick, nav.confirm, nav.click);
        }
        if moved {
            self.sfx(ctx, "cursor");
        }
        let n_items = items.len();
        match pick.map(|k| items.get(k).map(|i| i.0)) {
            // 1.5.0 : Triforce : elle parle une fois le jeu termine ; avant, elle dort ; apres trois prestiges, elle scintille
            Some(None) if pick == Some(title::TRIFORCE) => {
                if self.prestige_ready() {
                    self.sfx(ctx, "arrive_burst");
                    self.play_music(ctx, prestige::voice_music(self.profile.prestige), 0.5);
                    State::PrestigeAsk { sel: 0, t: 0.0, sure: false }
                } else if self.tap_triforce(ctx) {
                    State::Title { sel }
                } else {
                    match self.profile.prestige {
                        0..profiles::PRESTIGE_MAX => self.sfx(ctx, "error"),
                        profiles::PRESTIGE_MAX => self.sfx(ctx, "arrive_twinkle"),
                        _ => self.sfx_p(ctx, "roll_rumble", 0.8, 0.6),
                    }
                    State::Title { sel }
                }
            }
            Some(None) if pick == Some(n_items) => {
                self.sfx(ctx, "confirm");
                State::Changelog { scroll: 0 }
            }
            // 1.2.2 : ligne du panneau : la fenetre de la partie (Revoir)
            Some(None) if pick.unwrap_or(0) >= n_items + 3 => {
                let i = pick.unwrap_or(0) - n_items - 3;
                if let Some(v) = self.title_row_view(ctx, i) {
                    self.sfx(ctx, "dialog_open");
                    self.build_view = Some((v, i));
                }
                State::Title { sel }
            }
            // onglet du panneau : l'onglet deja ouvert replie le panneau, l'autre l'ouvre sur lui
            Some(None) => {
                self.sfx(ctx, "cursor");
                let k = pick.unwrap_or(0).saturating_sub(n_items + 1);
                let close = !self.settings.title_panel_closed && k == self.title_panel;
                self.title_panel = k;
                self.settings.title_panel_closed = close;
                self.panel_anim.0 = 0;
                self.settings.save(&ctx.root);
                State::Title { sel }
            }
            Some(Some(item)) => self.title_pick(ctx, item, sel),
            None => State::Title { sel },
        }
    }

    /// Jeu termine (les douze stages gagnes) et encore un triangle a allumer ; 1.5.3 : Triforce entiere, tous les stages gagnes en
    /// Heros avec tous les Sceaux : elle respire de nouveau, sans que rien ne l'annonce.
    /// 1.5.3 : secret (a ne dire nulle part) : apres le prestige cache, deux appuis rapides sur la Triforce font passer l'ecran
    /// titre du menacant au dore, et retour.
    fn tap_triforce(&mut self, ctx: &mut Ctx) -> bool {
        let quick = ctx.real_time - self.tri_taps.1 < TAP_GAP;
        self.tri_taps = (if quick { self.tri_taps.0 + 1 } else { 1 }, ctx.real_time);
        if self.profile.prestige < profiles::PRESTIGE_DARK || self.tri_taps.0 < 2 {
            return false;
        }
        self.tri_taps.0 = 0;
        self.profile.flip_title();
        self.profile.save(&ctx.root);
        self.sfx(ctx, if self.profile.title_calm { "arrive_twinkle" } else { "arrive_burst" });
        let id = self.menu_music();
        self.play_music(ctx, &id, 0.8);
        true
    }

    pub(super) fn prestige_ready(&self) -> bool {
        !self.stage_ids.is_empty()
            && match self.profile.prestige {
                0..profiles::PRESTIGE_MAX => self.stage_ids.iter().all(|s| self.profile.won(s)),
                profiles::PRESTIGE_MAX => self.stage_ids.iter().all(|s| self.profile.sealed(s, &self.meta)),
                _ => false,
            }
    }

    /// Ce que le joueur perdrait, compte pour le dernier avertissement.
    pub(super) fn prestige_stake(&self) -> prestige::Stake {
        prestige::Stake {
            rupees: self.profile.rupees,
            heroes: self.content.characters.values().filter(|d| chars::unlocked(&self.content, d, &self.profile)).count(),
            stages: stages::tally(&self.content, &self.profile).iter().map(|t| t.0).sum(),
            trophies: crate::trophies::count(&crate::trophies::families(&self.content, &self.meta, &self.profile)).0.iter().sum(),
        }
    }

    /// Ce qu'un prestige lui prendrait : les personnages presents des le debut et celui des trophees restent.
    pub(super) fn prestige_loss(&self) -> prestige::Stake {
        prestige::Stake { heroes: crate::shelter::Shelter::new(&self.content, &self.profile).ids.len(), ..self.prestige_stake() }
    }

    /// La Triforce demande au joueur s'il veut tout recommencer, puis (`sure`) s'il en est vraiment certain.
    pub(super) fn update_prestige_ask(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, mut sel: usize, t: f32, sure: bool) -> State {
        let stake = sure.then(|| self.prestige_loss());
        let w = prestige::window(ctx, &self.lang, self.profile.prestige, stake.as_ref());
        let t2 = t + dt;
        if t2 < w.ready() {
            if nav.back {
                return self.leave_prestige_ask(ctx);
            }
            // appui pendant qu'elle parle : tout d'un coup
            if (nav.confirm || nav.click) && t2 > 0.5 && !sure {
                return State::PrestigeAsk { sel, t: w.ready(), sure };
            }
            if !sure && w.said(t) / 3 != w.said(t2) / 3 {
                // voix grave et incertaine
                let pitch = 0.45 + 0.25 * crate::worldrec::hash(w.said(t2) as u32);
                self.sfx_p(ctx, "text", 0.8, pitch);
            }
            return State::PrestigeAsk { sel, t: t2, sure };
        }
        let (pick, moved) = w.input(nav, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            // premier « oui » : dernier avertissement, le curseur revient sur « non »
            Some(1) if !sure => {
                self.sfx(ctx, "low_hp");
                State::PrestigeAsk { sel: 0, t: 0.0, sure: true }
            }
            // accepte : la fee s'interpose, le temps de sauver trois heros
            Some(1) => {
                self.shelter = crate::shelter::Shelter::new(&self.content, &self.profile);
                self.sfx(ctx, "fairy");
                self.play_music(ctx, "great_fairys_fountain", 0.6);
                let dark = self.profile.prestige >= profiles::PRESTIGE_MAX;
                State::Fairy { talk: if dark { fairy_tip::Talk::ShelterDark } else { fairy_tip::Talk::Shelter }, page: 0, t: 0.0, ask: None }
            }
            Some(_) => self.leave_prestige_ask(ctx),
            None => State::PrestigeAsk { sel, t: t2, sure },
        }
    }

    /// Choix des trois heros ; Retour : la derniere question, rien n'est encore perdu.
    pub(super) fn update_shelter(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> State {
        let ids = self.shelter.shown(&self.lang);
        let n = ids.len();
        let l = chars::grid_layout(ctx.view, n, self.shelter.top);
        let find = |g: &Game| State::NameEntry { purpose: NamePurpose::Search(SearchIn::Shelter), text: g.shelter.query.clone(), sel: 0 };
        match crate::aura::nav(nav, l.aura, &mut sel, n) {
            Some(hub::Search::Open) if self.shelter.full() => {
                self.sfx(ctx, "confirm");
                ctx.audio.duck_music(0.6, 0.3);
                return State::ShelterScene { t: 0.0 };
            }
            Some(hub::Search::Open) => {
                self.sfx(ctx, "error");
                return State::Shelter { sel };
            }
            Some(hub::Search::Moved) => {
                self.sfx(ctx, "cursor");
                return State::Shelter { sel };
            }
            Some(hub::Search::Stay) => return State::Shelter { sel },
            None => {}
        }
        match hub::search_nav(nav, l.search, &mut sel, n) {
            Some(hub::Search::Open) => {
                self.sfx(ctx, "confirm");
                return find(self);
            }
            Some(hub::Search::Moved) => {
                self.sfx(ctx, "cursor");
                return State::Shelter { sel };
            }
            Some(hub::Search::Stay) => return State::Shelter { sel },
            None => {}
        }
        let on_bar = nav.click && hub::inside(nav.mouse, l.tabs.0, l.tabs.1);
        if on_bar || (sel == n + 1 && nav.confirm) {
            self.sfx(ctx, "confirm");
            return find(self);
        }
        let (pick, moved, _) = chars::input_select(nav, ctx.view, n, &mut sel, &mut self.shelter.top, (0, &[]));
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(k) if k < n && !nav.back => match self.shelter.toggle(&ids[k]) {
                Some(put) => {
                    self.sfx(ctx, if put { "equip" } else { "dialog_close" });
                    // coffre plein : le curseur va sur Valider
                    if put && self.shelter.full() {
                        self.sfx(ctx, "relic");
                        return State::Shelter { sel: hub::AURA_ROW };
                    }
                    State::Shelter { sel: k }
                }
                None => {
                    self.sfx(ctx, "error");
                    State::Shelter { sel: k }
                }
            },
            None if !nav.back => State::Shelter { sel },
            // Retour pendant une recherche : toute la liste
            _ if !self.shelter.query.is_empty() => {
                self.sfx(ctx, "confirm");
                self.shelter.query.clear();
                self.shelter.top = 0;
                State::Shelter { sel: 0 }
            }
            _ => {
                self.sfx(ctx, "dialog_close");
                self.play_music(ctx, prestige::voice_music(self.profile.prestige), 0.8);
                State::PrestigeAsk { sel: 0, t: 0.0, sure: true }
            }
        }
    }

    /// Les trois heros entrent dans le coffre ; ensuite seulement, le prestige commence.
    pub(super) fn update_shelter_scene(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32) -> State {
        use crate::shelter;
        let t2 = t + dt;
        for (s, gain, pitch) in shelter::sounds(self.shelter.picked.len(), t, t2) {
            self.sfx_scene(ctx, s, gain, pitch);
        }
        if t2 > shelter::READY && t2 < shelter::END - 0.5 && (nav.confirm || nav.click || nav.back) {
            return State::ShelterScene { t: shelter::END - 0.5 };
        }
        if t2 < shelter::END {
            return State::ShelterScene { t: t2 };
        }
        ctx.audio.duck_music(1.0, 0.1);
        self.begin_prestige(ctx, true);
        State::Prestige { t: 0.0 }
    }

    pub(super) fn shelter_guests(&self, ctx: &Ctx) -> Vec<crate::shelter::Guest> {
        let guest = |id: &String| {
            let d = self.content.characters.get(id)?;
            Some(crate::shelter::Guest { run: crate::visuals::CharVis::new(&ctx.atlas, d).pick(sim::horde::FACE_RIGHT, true), name: chars::name(&self.lang, id) })
        };
        self.shelter.picked.iter().filter_map(guest).collect()
    }

    /// Captures et controle des ecrans : tous les personnages au joueur, `k` deja choisis.
    pub(super) fn show_shelter(&mut self, k: usize) {
        let ids = chars::roster(&self.content);
        let ids: Vec<String> = ids.into_iter().filter(|id| self.content.characters[id].unlock.is_some()).collect();
        let picked = ids.iter().step_by(37).take(k.min(crate::shelter::COUNT)).cloned().collect();
        self.shelter = crate::shelter::Shelter { ids, picked, ..Default::default() };
    }

    fn leave_prestige_ask(&mut self, ctx: &mut Ctx) -> State {
        self.sfx(ctx, "dialog_close");
        let id = self.menu_music();
        self.play_music(ctx, &id, 0.8);
        State::Title { sel: title::TRIFORCE }
    }

    /// Tout recommence des maintenant, avant la scene : le jeu ferme en plein milieu ne laisse rien a moitie fait.
    /// `save` : faux pour les captures.
    pub(super) fn begin_prestige(&mut self, ctx: &mut Ctx, save: bool) {
        let (p, s) = title::triforce_rect(ctx.view, ctx.atlas.font("main"), self.title_items().len());
        let mut heroes: Vec<_> = chars::roster(&self.content)
            .iter()
            .filter_map(|id| self.content.characters.get(id))
            .filter(|d| chars::unlocked(&self.content, d, &self.profile))
            .filter_map(|d| ctx.atlas.find(&d.sprite, "walk_down"))
            .collect();
        // une cinquantaine au plus, pris dans tout le roster
        let step = heroes.len().div_ceil(50).max(1);
        heroes = heroes.into_iter().step_by(step).collect();
        let level = (self.profile.prestige + 1).min(profiles::PRESTIGE_DARK);
        let stages = self.stage_ids.iter().filter(|s| self.profile.won(s)).count() as u32;
        crate::trophies::keep(&self.content, &self.meta, &mut self.profile);
        let trophies = self.prestige_stake().trophies;
        self.prestige_fx = Some(prestige::Lost { level, rupees: self.profile.rupees, stages, trophies, heroes, from: p + s * 0.5 });
        if save {
            self.profile.backup_prestige(&ctx.root);
        }
        self.profile.ascend(level);
        let content = &self.content;
        self.profile.shelter(&self.shelter.picked, |id| content.characters.get(id).is_some_and(|d| matches!(d.unlock, Some(sim::defs::UnlockDef::Shop(_)))));
        self.shelter = Default::default();
        if save {
            self.profile.save(&ctx.root);
        }
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        self.slots = profiles::all_slots(&ctx.root);
        self.char_query = Default::default();
        self.set_query.clear();
        self.shop_query.clear();
        ctx.audio.stop_music(0.6);
    }

    /// Scene de la remise a zero du temps ; a la fin, l'ecran titre se rejoue depuis son introduction.
    pub(super) fn update_prestige(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32) -> State {
        let t2 = t + dt;
        let level = self.prestige_fx.as_ref().map_or(1, |l| l.level);
        for (s, gain, pitch) in prestige::sounds(level, t, t2) {
            self.sfx_scene(ctx, s, gain, pitch);
        }
        let cross = |at: f32| t < at && t2 >= at;
        if cross(prestige::REWIND - 0.3) {
            ctx.audio.play_jingle("time_rewind");
        }
        if cross(prestige::MUSIC) {
            self.play_music(ctx, prestige::light_music(level), 0.0);
        }
        if level >= 3 && cross(prestige::PARTY) {
            self.play_music(ctx, prestige::party_music(level), 0.1);
        }
        if t2 < prestige::end(level) && !(t2 > prestige::ready(level) && (nav.confirm || nav.click || nav.back)) {
            return State::Prestige { t: t2 };
        }
        self.prestige_fx = None;
        // le monde repart du debut : introduction du logo, orage et musique
        self.title_since = None;
        self.champion_since = None;
        self.menu_t = 0.0;
        self.thunder = None;
        ctx.audio.stop_music(0.4);
        let id = self.menu_music();
        self.play_music(ctx, &id, 0.5);
        State::Title { sel: 0 }
    }

    /// Choix du personnage et de sa couleur.
    pub(super) fn update_char_select(&mut self, ctx: &mut Ctx, nav: &NavIn, mut page: usize, mut sel: usize) -> State {
        let view = ctx.view;
        let next = 'cs: {
            if !self.char_lock {
                let n = self.grid_ids(page).len();
                let l = chars::grid_layout(view, self.grid_shape(page), self.char_top);
                // a gauche de Retour : « Tous » quand on donne une aura, sinon le menu Personnalisation
                let side = self.fit.as_ref().is_none_or(|f| f.tab == crate::custom::AURA).then(|| crate::aura::nav(nav, l.aura, &mut sel, n)).flatten();
                match side {
                    Some(hub::Search::Open) if self.fit.is_none() => {
                        self.sfx(ctx, "confirm");
                        self.hub_toast.1 = 0.0;
                        self.custom_from = Some(page);
                        break 'cs self.custom_tab(ctx, crate::custom::STATS, hub::TABS_ROW);
                    }
                    Some(hub::Search::Open) => {
                        self.fit_all(ctx);
                        break 'cs State::CharSelect { page, sel: hub::AURA_ROW };
                    }
                    Some(hub::Search::Moved) => {
                        self.sfx(ctx, "cursor");
                        break 'cs State::CharSelect { page, sel };
                    }
                    Some(hub::Search::Stay) => break 'cs State::CharSelect { page, sel },
                    None => {}
                }
                match hub::search_nav(nav, l.search, &mut sel, n) {
                    Some(hub::Search::Open) => {
                        self.sfx(ctx, "confirm");
                        self.char_draft = self.char_query.clone();
                        break 'cs State::CharFind { page, sel, cur: 0 };
                    }
                    Some(hub::Search::Moved) => {
                        self.sfx(ctx, "cursor");
                        break 'cs State::CharSelect { page, sel };
                    }
                    Some(hub::Search::Stay) => break 'cs State::CharSelect { page, sel },
                    None => {}
                }
            }
            if chars::refresh_wanted(&self.content, &mut self.profile, crate::profile::today()) {
                chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                self.profile.save(&ctx.root);
            }
            let n0 = self.grid_ids(page).len();
            let was_tabs = sel == n0 + 1;
            let l = chars::grid_layout(view, self.grid_shape(page), self.char_top);
            let on = |(p, s): (Vec2, Vec2)| nav.click && nav.mouse.x >= p.x && nav.mouse.y >= p.y && nav.mouse.x < p.x + s.x && nav.mouse.y < p.y + s.y;
            // barre de la recherche en cours : elle se rouvre
            if !self.char_query.is_empty() && !self.char_lock && (on(l.tabs) || (was_tabs && nav.confirm)) {
                self.sfx(ctx, "confirm");
                self.char_draft = self.char_query.clone();
                break 'cs State::CharFind { page, sel, cur: 0 };
            }
            // favori : N, L2, ou l'etoile du portrait
            let pad = ctx.input.last_device == Device::Gamepad;
            let fav_pad = pad && nav.jump_back;
            if n0 > 0 && (on(chars::fav_button(&l)) || if pad { fav_pad } else { nav.unowned }) {
                let k = sel.min(n0 - 1);
                let id = self.grid_ids(page)[k].clone();
                let who = id.clone();
                if self.profile.fav_chars.remove(&id) {
                    self.sfx(ctx, "dialog_close");
                } else {
                    self.profile.fav_chars.insert(id);
                    self.sfx(ctx, "equip");
                }
                self.profile.save(&ctx.root);
                // liste des favoris : il vient de la quitter
                let left = self.grid_ids(page).len();
                if left < n0 {
                    self.char_lock = false;
                    self.skin_browse = None;
                    if left == 0 {
                        self.char_query = Default::default();
                    }
                    break 'cs State::CharSelect { page, sel: k.min(left.max(1) - 1) };
                }
                // Selection : il change de partie, le curseur le suit
                let sel = self.grid_ids(page).iter().position(|i| *i == who).filter(|_| sel < n0).unwrap_or(sel);
                break 'cs State::CharSelect { page, sel };
            }
            let (pick, moved, turn) = if self.char_lock {
                // choix de la couleur : la grille ne suit plus la souris ; clic sur le personnage ou le
                // portrait = valider, sur un autre personnage = le choisir
                let mut pick = nav.confirm.then_some(sel);
                if nav.click {
                    if let Some(k) = chars::lock_click(view, self.grid_shape(page), self.char_top, sel, nav.mouse) {
                        if k != sel {
                            self.char_lock = false;
                            self.skin_browse = None;
                            sel = k;
                        }
                        pick = Some(k);
                    }
                }
                (pick, false, 0)
            } else {
                let tabs = chars::tab_rects(ctx.atlas.font("main"), &self.lang, view);
                chars::input_select(nav, view, self.grid_shape(page), &mut sel, &mut self.char_top, (page, &tabs))
            };
            if moved {
                self.sfx(ctx, "cursor");
            }
            // L / R, Q / E : univers precedent / suivant, comme les onglets des autres menus
            let trigger = if nav.tab_next { 1 } else if nav.tab_prev { -1 } else { 0 };
            let turn = if trigger != 0 { trigger } else { turn };
            if turn != 0 {
                // autre univers : le curseur reste sur le choix de l'univers, ou revient au premier personnage
                // une recherche en cours est quittee
                if self.char_query.is_empty() {
                    page = (page as i32 + turn).rem_euclid(chars::PAGES as i32) as usize;
                }
                self.char_query = Default::default();
                let n = self.grid_ids(page).len();
                sel = if trigger != 0 && !was_tabs && n > 0 { 0 } else { n + 1 };
                self.char_top = 0;
                self.char_lock = false;
                self.sfx(ctx, "cursor");
            }
            let ids = self.grid_ids(page);
            let n = ids.len();
            // autre personnage : la couleur regardee (pas achetee) est oubliee
            if moved || turn != 0 {
                self.skin_browse = None;
            }
            // R, Y (ou clic sur une fleche du bouton des couleurs) : couleur du personnage ; pendant le
            // choix de la couleur, aussi gauche / droite
            let mut side = if nav.skin { 1 } else { 0 };
            if self.char_lock {
                side = if nav.left { -1 } else if nav.right { 1 } else { side };
            }
            // personnages ouverts pour leur donner quelque chose : leur couleur ne se change pas ici
            if self.fit.is_some() {
                side = 0;
            } else if nav.click {
                if let Some((bp, bs)) = chars::skin_button(ctx, &self.content, &self.profile, &ids, sel) {
                    let m = nav.mouse;
                    if m.x >= bp.x && m.y >= bp.y && m.x < bp.x + bs.x && m.y < bp.y + bs.y {
                        side = if m.x < bp.x + bs.x * 0.5 { -1 } else { 1 };
                    }
                }
            }
            if side != 0 && sel < n {
                let id = ids[sel].clone();
                let def = &self.content.characters[&id];
                // toutes les couleurs defilent ; une couleur achetee est portee aussitot, une autre
                // est seulement montree (grisee, avec son prix : A l'achete)
                let m = def.skins.len();
                if m > 1 && chars::unlocked(&self.content, def, &self.profile) {
                    let browse = self.skin_browse.as_ref().filter(|b| b.0 == id).map(|b| b.1);
                    let cur = chars::shown_skin(def, &self.profile, &id, &self.meta, browse);
                    let k = if side > 0 { (cur + 1) % m } else { (cur + m - 1) % m };
                    if chars::skin_price(&self.meta, &self.profile, &def.skins[k].0).is_some() {
                        self.skin_browse = Some((id, k));
                    } else {
                        self.skin_browse = None;
                        self.profile.skins.insert(id, k);
                        self.profile.save(&ctx.root);
                        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            if nav.back && self.char_lock {
                // retour a la grille
                self.sfx(ctx, "confirm");
                self.char_lock = false;
                self.skin_browse = None;
                State::CharSelect { page, sel }
            } else if !self.char_query.is_empty() && (nav.back || matches!(pick, Some(k) if k == n)) {
                // Retour pendant une recherche : la page du personnage choisi
                self.sfx(ctx, "confirm");
                let (page, sel) = ids.get(sel).and_then(|id| chars::locate(&self.content, id)).unwrap_or((page, 0));
                self.char_query = Default::default();
                self.char_top = 0;
                State::CharSelect { page, sel }
            } else if nav.back || matches!(pick, Some(k) if k >= n) {
                self.sfx(ctx, "confirm");
                self.char_lock = false;
                if let Some(f) = self.fit.take() {
                    State::Custom { tab: f.tab, sel: f.sel }
                } else if self.coop.is_some() {
                    State::Lobby { sel: 0 }
                } else if self.dlc {
                    self.home()
                } else {
                    State::Modes { sel: if std::mem::take(&mut self.quest_pick) { crate::modes::QUEST } else { crate::modes::PAST } }
                }
            } else {
                match pick {
                    Some(k) if self.fit.is_some() => {
                        self.fit_pick(ctx, &ids[k]);
                        State::CharSelect { page, sel: k }
                    }
                    // couleur regardee pas encore achetee : A propose de l'acheter (ou le dit trop chere)
                    Some(k) if self.skin_browse.as_ref().is_some_and(|b| b.0 == ids[k]) && (!nav.click || self.char_lock) => {
                        let skin = self.skin_browse.as_ref().map_or(0, |b| b.1);
                        let def = &self.content.characters[&ids[k]];
                        match chars::skin_price(&self.meta, &self.profile, &def.skins[skin].0) {
                            Some(p) if p > self.profile.rupees => {
                                self.sfx(ctx, "error");
                                State::CharSelect { page, sel }
                            }
                            Some(_) => {
                                self.sfx(ctx, "dialog_open");
                                State::SkinBuy { page, sel, skin, ans: 0 }
                            }
                            None => {
                                self.skin_browse = None;
                                State::CharSelect { page, sel }
                            }
                        }
                    }
                    // personnage a plusieurs couleurs, valide une premiere fois : choix de la couleur
                    Some(k) if !self.char_lock && self.content.characters[&ids[k]].skins.len() > 1 && chars::unlocked(&self.content, &self.content.characters[&ids[k]], &self.profile) => {
                        self.sfx(ctx, "confirm");
                        self.char_lock = true;
                        State::CharSelect { page, sel: k }
                    }
                    Some(k) if chars::unlocked(&self.content, &self.content.characters[&ids[k]], &self.profile) => {
                        self.sfx(ctx, "confirm");
                        self.char_lock = false;
                        self.skin_browse = None;
                        self.char_query = Default::default();
                        self.opts.character = ids[k].clone();
                        if self.profile.character != ids[k] {
                            self.profile.character = ids[k].clone();
                            self.profile.save(&ctx.root);
                        }
                        if self.quest_pick {
                            self.start_quest(ctx, &ids[k]);
                            break 'cs std::mem::replace(&mut self.state, State::Playing);
                        }
                        let map = self.opts.map.clone();
                        self.set_map(ctx, &map);
                        if self.coop.as_ref().is_some_and(|s| !s.is_host()) {
                            // coop : le stage est choisi par l'hote
                            State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW, stats: None }
                        } else {
                            self.stage_menu()
                        }
                    }
                    Some(_) => {
                        self.sfx(ctx, "error");
                        State::CharSelect { page, sel }
                    }
                    None => State::CharSelect { page, sel },
                }
            }
        };
        next
    }

    /// Fenetre de recherche : chaque case coche ou decoche un critere ; rien ne change dans la grille avant « Voir ».
    pub(super) fn update_char_find(&mut self, ctx: &mut Ctx, nav: &NavIn, page: usize, sel: usize, mut cur: usize) -> State {
        use crate::charfind::{self, Act, Item};
        fn flip<T: PartialEq>(v: &mut Vec<T>, x: T) {
            match v.iter().position(|y| *y == x) {
                Some(k) => {
                    v.remove(k);
                }
                None => v.push(x),
            }
        }
        let arms = charfind::weapons(&self.content, &self.profile);
        let hide = self.find_hides();
        let l = charfind::layout(ctx.atlas.font("main"), &self.lang, ctx.view, arms.len(), hide);
        let act = if nav.search { Act::Pick(Item::Name) } else { charfind::input(nav, &l, &mut cur) };
        let stay = State::CharFind { page, sel, cur };
        if nav.back {
            self.sfx(ctx, "dialog_close");
            return State::CharSelect { page, sel };
        }
        let f = &mut self.char_draft;
        let sound = match act {
            Act::None => return stay,
            Act::Moved => "cursor",
            Act::Drop(k) => match self.profile.char_presets.get_mut(k).filter(|p| !p.is_empty()) {
                Some(p) => {
                    *p = Default::default();
                    self.profile.save(&ctx.root);
                    "dialog_close"
                }
                None => "error",
            },
            Act::Pick(it) => match it {
                Item::Name => {
                    let text = f.text.clone();
                    self.sfx(ctx, "confirm");
                    return State::NameEntry { purpose: NamePurpose::Search(SearchIn::Chars { page, sel }), text, sel: 0 };
                }
                Item::Fav => {
                    f.fav = !f.fav;
                    "equip"
                }
                Item::Open => {
                    f.open = !f.open;
                    "equip"
                }
                Item::Stat(k) => {
                    flip(&mut f.stats, charfind::STATS[k].0);
                    "equip"
                }
                Item::Weapon(k) => {
                    flip(&mut f.weapons, arms[k].clone());
                    "equip"
                }
                Item::Preset(k) => {
                    let v = &mut self.profile.char_presets;
                    v.resize(v.len().max(charfind::PRESETS), Default::default());
                    if !v[k].is_empty() {
                        *f = v[k].clone().without(hide);
                        "equip"
                    } else if f.is_empty() {
                        "error"
                    } else {
                        v[k] = f.clone();
                        self.profile.save(&ctx.root);
                        "buy"
                    }
                }
                Item::Back => {
                    self.sfx(ctx, "dialog_close");
                    return State::CharSelect { page, sel };
                }
                Item::Clear => {
                    *f = Default::default();
                    "dialog_close"
                }
                Item::Show if f.find(&self.content, &self.meta, &self.lang, &self.profile).is_empty() => "error",
                Item::Show => {
                    self.char_query = f.clone();
                    self.char_top = 0;
                    self.char_lock = false;
                    self.skin_browse = None;
                    self.sfx(ctx, "confirm");
                    return State::CharSelect { page, sel: 0 };
                }
            },
        };
        self.sfx(ctx, sound);
        stay
    }

    /// Achat d'une couleur : question « Tu la prends ? ».
    pub(super) fn update_skin_buy(&mut self, ctx: &mut Ctx, nav: &NavIn, page: usize, sel: usize, skin: usize, mut ans: usize) -> State {
        let ids = self.grid_ids(page);
        let q = fairy_tip::question(ctx, &self.skin_question(&ids[sel], skin));
        let (pick, moved) = q.input(nav, &mut ans);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(1) => {
                let id = ids[sel].clone();
                let sprite = self.content.characters[&id].skins[skin].0.clone();
                match chars::skin_price(&self.meta, &self.profile, &sprite) {
                    Some(p) if p <= self.profile.rupees => {
                        self.profile.rupees -= p;
                        self.profile.wardrobe.insert(sprite);
                        self.profile.skins.insert(id, skin);
                        self.profile.save(&ctx.root);
                        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                        self.skin_browse = None;
                        self.sfx(ctx, "buy");
                    }
                    _ => self.sfx(ctx, "error"),
                }
                State::CharSelect { page, sel }
            }
            Some(_) => {
                self.sfx(ctx, "dialog_close");
                State::CharSelect { page, sel }
            }
            None => State::SkinBuy { page, sel, skin, ans },
        }
    }

    /// « Jouer » : les trois modes.
    pub(super) fn update_modes(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> State {
        use crate::modes::{self, BACK, MINISH, PAST};
        let (pick, moved) = modes::input(nav, ctx.view, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(BACK) => {
                self.sfx(ctx, "confirm");
                if self.coop.is_some() { self.char_select() } else { State::Title { sel: 0 } }
            }
            Some(k) if !self.modes_open()[k] => {
                self.sfx(ctx, "error");
                State::Modes { sel }
            }
            // coop : les stages de ce jeu, ou l'arbre Mojo tout de suite
            Some(k) if self.coop.is_some() => {
                self.sfx(ctx, "confirm");
                self.dlc = k == MINISH;
                if matches!(k, MINISH | PAST) {
                    return State::StageSelect { sel: stages::suggested(&self.select_ids(), &self.profile) };
                }
                self.set_map(ctx, crate::quest::FIRST);
                State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW, stats: None }
            }
            Some(MINISH) => {
                self.sfx(ctx, "confirm");
                self.dlc = true;
                ctx.audio.stop_music(0.6);
                State::DlcTitle { t: 0.0, sel: 0 }
            }
            Some(PAST) => {
                self.sfx(ctx, "confirm");
                self.char_select()
            }
            Some(_) => {
                self.sfx(ctx, "confirm");
                self.saw(ctx, "play.quest");
                self.open_quest(ctx)
            }
            None => State::Modes { sel },
        }
    }

    /// Apres le heros : les stages ; coop (1.7.0) : d'abord quel jeu, toutes les maps y sont ouvertes.
    fn stage_menu(&self) -> State {
        if self.coop.is_some() { State::Modes { sel: crate::modes::PAST } } else { State::StageSelect { sel: stages::suggested(&self.select_ids(), &self.profile) } }
    }

    pub(super) fn modes_open(&self) -> [bool; crate::modes::COUNT] {
        if self.coop.is_some() {
            return [true; crate::modes::COUNT];
        }
        [self.dlc_open(), true, crate::quest::open(&self.profile)]
    }

    pub(super) fn draw_modes(&self, ctx: &Ctx, list: &mut DrawList, sel: usize) {
        title::draw_backdrop_bare(list, ctx, &self.title_vis, self.menu_t);
        let l = &self.lang;
        let open = self.modes_open();
        let lines = [if open[0] { "mode.minish" } else { "ui.dlc_locked" }, "mode.past", if open[2] { "mode.quest" } else { "mode.quest_locked" }].map(|k| l.get(k).to_string());
        if self.coop.is_some() {
            let tree = format!("{} - {}", stages::stage_name(l, crate::quest::FIRST), l.get("mode.tree"));
            let [a, b, _] = lines;
            return crate::modes::draw(list, ctx, l, sel, open, &[a, b, tree], &Default::default(), false);
        }
        let q = self.profile.quest.as_ref();
        let status = [String::new(), String::new(), q.map(|q| l.get("mode.resume").replace("{n}", &q.game().to_string())).unwrap_or_default()];
        crate::modes::draw(list, ctx, l, sel, open, &lines, &status, self.profile.is_new("play.quest"));
    }

    /// Ecran titre des stages du DLC : son arrivee (n'importe quelle touche la passe), puis « PLAY » ou « Retour ».
    pub(super) fn update_dlc_title(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32, mut sel: usize) -> State {
        use crate::mctitle::{self as mc, DONE, FLASH, LOGO, SWORD};
        let skip = t < DONE && t > 0.3 && (nav.confirm || nav.click || nav.back);
        let now = if skip { DONE } else { t + dt };
        let past = |at: f32| t < at && now >= at;
        // elle attend aussi quand l'ecran s'ouvre deja en place (retour du choix du personnage)
        if now >= FLASH {
            self.play_music(ctx, "mc_title", 0.0);
        }
        if !skip {
            for (at, s) in [(mc::IRIS, "arrive_twinkle"), (1.5, "arrive_twinkle"), (FLASH - 0.4, "cave_light"), (SWORD, "swing_master"), (SWORD + 0.28, "toggle_auto"), (LOGO, "reward_twinkle")] {
                if past(at) {
                    self.sfx(ctx, s);
                }
            }
        }
        if t < DONE {
            return State::DlcTitle { t: now, sel };
        }
        let r = mc::rects(ctx.view, ctx.atlas.font("main"), self.lang.get("ui.back"));
        let (pick, moved) = mc::input(nav, &r, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(mc::BACK) => {
                self.sfx(ctx, "confirm");
                self.dlc = false;
                let id = self.menu_music();
                self.play_music(ctx, &id, 0.5);
                State::Modes { sel: crate::modes::MINISH }
            }
            Some(_) => {
                self.sfx(ctx, "arrive_burst");
                self.char_select()
            }
            None => State::DlcTitle { t: now, sel },
        }
    }

    /// Choix du stage.
    pub(super) fn update_stage_select(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize) -> State {
        let view = ctx.view;
        let ids = self.select_ids();
        let n = ids.len();
        // premiere visite apres la Pyramide : les rideaux s'ouvrent ; ensuite ils sont deja leves
        let open = self.stage_ids.get(stages::LAST).is_some_and(|s| self.profile.won(s));
        let free = self.coop.is_some();
        // retour : le heros ; coop : le choix du jeu
        let back = |g: &mut Self| if free { State::Modes { sel: if std::mem::take(&mut g.dlc) { crate::modes::MINISH } else { crate::modes::PAST } } } else { g.char_select() };
        if open && !free && !self.dlc && self.curtains_at.is_none() {
            let seen = std::mem::replace(&mut self.profile.curtains, true);
            self.curtains_at = Some(ctx.real_time - if seen { 60.0 } else { 0.0 });
            if !seen {
                self.sfx(ctx, "fortune_secret");
                self.profile.save(&ctx.root);
            }
        }
        let (pick, moved) = stages::input_select(nav, view, n, self.dlc, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        if nav.back {
            self.sfx(ctx, "confirm");
            back(self)
        } else {
            match pick {
                Some(k) if k >= n => {
                    self.sfx(ctx, "confirm");
                    back(self)
                }
                Some(k) if free || stages::unlocked(&ids, &self.profile, k) => {
                    // Preparatifs : reliques et defis, « Partir ! » deja selectionne
                    self.sfx(ctx, "confirm");
                    let id = ids[k].clone();
                    self.set_map(ctx, &id);
                    State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW, stats: None }
                }
                Some(_) => {
                    self.sfx(ctx, "error");
                    State::StageSelect { sel }
                }
                None => State::StageSelect { sel },
            }
        }
    }

    /// Ecran « A propos ».
    pub(super) fn update_about(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, mut sel: usize, toast: f32) -> State {
        let view = ctx.view;
        let toast = (toast - dt).max(0.0);
        let font = ctx.atlas.font("main");
        let (pick, moved) = title::input_about(nav, view, &self.lang, font, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        if nav.back {
            self.sfx(ctx, "confirm");
            State::Title { sel: TITLE_ABOUT }
        } else {
            match pick.map(|k| (k, title::about_url(&self.links, k))) {
                Some((title::ABOUT_CREDITS, _)) => {
                    self.sfx(ctx, "confirm");
                    self.credits = None;
                    self.credits_replay = true;
                    ctx.audio.stop_music(0.3);
                    self.play_music(ctx, "staff_roll", 0.0);
                    State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 }
                }
                Some((_, None)) => {
                    self.sfx(ctx, "confirm");
                    State::Title { sel: TITLE_ABOUT }
                }
                Some((_, Some(url))) => {
                    let ok = Links::open(url);
                    self.sfx(ctx, if ok { "confirm" } else { "error" });
                    State::About { sel, toast: if ok { 2.0 } else { 0.0 } }
                }
                None => State::About { sel, toast },
            }
        }
    }

    /// Options.
    pub(super) fn update_options(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, from_title: bool) -> State {
        let view = ctx.view;
        let main = ctx.atlas.font("main");
        let v = self.opt_values(ctx);
        let widths: Vec<Option<f32>> = menus::OPTIONS.iter().map(|&o| menus::opt_value(&self.lang, o, &v).map(|t| main.measure(&format!("◀ {t} ▶")) as f32)).collect();
        let (act, moved) = menus::input_options(nav, view, &mut sel, |o| menus::OPTIONS.iter().position(|&x| x == o).and_then(|k| widths[k]));
        if moved {
            self.sfx(ctx, "cursor");
        }
        match act {
            OptAction::Back => {
                self.settings.save(&ctx.root);
                self.sfx(ctx, "confirm");
                if from_title {
                    State::Title { sel: TITLE_OPTIONS }
                } else {
                    State::Paused { sel: 1 }
                }
            }
            OptAction::Step(Opt::Controls, _) => {
                self.sfx(ctx, "confirm");
                let tab = (ctx.input.last_device == Device::Gamepad) as usize;
                State::Controls { tab, sel: hub::TABS_ROW, wait: None, from_title }
            }
            // sauvegarde (export / import) : depuis l'ecran titre seulement (pas en pleine partie)
            OptAction::Step(Opt::Save, _) if from_title => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Records { tab: records::TAB_SAVE, sel: hub::TABS_ROW, armed: false }
            }
            OptAction::Step(Opt::Save, _) => {
                self.sfx(ctx, "error");
                State::Options { sel, from_title }
            }
            OptAction::Step(o, d) => {
                self.change_option(ctx, o, d, None);
                State::Options { sel, from_title }
            }
            OptAction::Set(o, v) => {
                self.change_option(ctx, o, 0, Some(v));
                State::Options { sel, from_title }
            }
            OptAction::None => State::Options { sel, from_title },
        }
    }

    /// Generique du dernier stage du DLC (pas celui revu depuis « A propos »).
    pub(super) fn minish_credits(&self) -> bool {
        self.world.map.dlc > 0 && !self.credits_replay
    }

    /// Generique de fin.
    pub(super) fn update_credits(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32, scroll: f32, wait: f32) -> State {
        if self.credits.as_ref().is_none_or(|c| c.0.stale(ctx)) {
            self.credits = Some((ending::Credits::new(ctx, &self.lang), chars::roster(&self.content)));
        }
        let stop = self.credits.as_ref().map_or(0.0, |c| c.0.stop);
        let t2 = t + dt;
        // 1.5.3 : au doigt, des boutons : tenus, ils font defiler ; les autres repondent au doigt leve
        let touch = ctx.input.last_device == Device::Touch;
        // (Avance rapide compte encore a la fin : le doigt qui la tenait se leve la, sans quitter)
        let pads = if touch { ending::pads(ctx.view, self.credits_replay, false) } else { vec![] };
        let held = ending::pad_speed(&pads, ctx.input.touches.iter().map(|p| p.pos / ctx.scale as f32));
        let tapped = nav.click.then(|| ending::pad_at(&pads, nav.mouse)).flatten();
        let speed = held.unwrap_or(if ctx.input.action(&self.bindings, "confirm") { 5.0 } else { 1.0 });
        let mut scroll = (scroll + dt * ending::SPEED * speed).clamp(0.0, stop);
        if (nav.back && t > 1.0) || (tapped == Some(ending::Pad::Skip) && scroll < stop) {
            scroll = stop;
        }
        let click = nav.click && !matches!(tapped, Some(ending::Pad::Rewind | ending::Pad::Fast));
        let wait = if scroll >= stop { wait + dt } else { 0.0 };
        if (tapped == Some(ending::Pad::Back) || (wait > 1.5 && (nav.confirm || click || nav.back))) && self.credits_replay {
            self.sfx(ctx, "confirm");
            self.credits_replay = false;
            self.credits = None;
            ctx.audio.stop_music(0.5);
            let m = self.menu_music();
            self.play_music(ctx, &m, 0.0);
            State::About { sel: title::ABOUT_CREDITS, toast: 0.0 }
        } else if wait > 1.5 && (nav.confirm || click || nav.back) {
            self.sfx(ctx, "confirm");
            self.congrats = Some(if self.minish_credits() { crate::fairy_tip::Talk::Minish } else { crate::fairy_tip::Talk::Victory });
            self.credits = None;
            ctx.audio.stop_music(0.5);
            self.play_music(ctx, "great_victory", 0.0);
            if self.pending_unlocks.is_empty() {
                State::Victory { t: self.victory_t0(), sel: 0 }
            } else {
                State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Victory }
            }
        } else {
            State::Credits { t: t2, scroll, wait }
        }
    }
}
