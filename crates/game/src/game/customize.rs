//! Menu Personnalisation : lots de statistiques, armes de depart et auras ; puis a qui les donner (grille des personnages).
use super::*;
use crate::custom::{self, Fit};

impl Game {
    /// Nom d'un menu, d'un onglet ou d'une ligne : en vert qui brille tant que le joueur n'a pas ouvert ce qu'une mise a jour y a
    /// ajoute (`profile::NEW_MENUS`), et pour ceux qui menent aux auras tant qu'une aura gagnee n'a pas ete vue.
    pub(super) fn news_label(&self, key: &str) -> String {
        let s = self.lang.get(key);
        let menu = match key {
            "ui.shop" => "shop.155",
            "ui.play" => "play.modes",
            "ui.master_quest" => "scores.quest",
            "ui.tab.fairy" => "shop.fairy.155",
            "ui.tab.offerings" => "shop.offerings",
            "ui.tab.jukebox" => "shop.jukebox.171",
            // tant que la garde-robe n'a pas ete ouverte a sa nouvelle place
            "ui.tab.characters" => "shop.wardrobe",
            // recherche par bonus : le menu, son onglet et le bouton
            "ui.custom" | "ui.custom.stats" | "ui.search" => "custom.search",
            _ => "",
        };
        let aura = matches!(key, "ui.custom" | "ui.auras") && crate::aura::news(&self.profile, &self.stage_ids);
        if aura || self.profile.is_new(menu) {
            crate::hud::hl_new(s)
        } else {
            s.to_string()
        }
    }

    /// Menu ouvert : son nom ne brille plus.
    pub(super) fn saw(&mut self, ctx: &Ctx, menu: &str) {
        if self.profile.saw(menu) {
            self.profile.save_synced(&ctx.root);
        }
    }

    /// Personnages de la page (ou trouves par la recherche en cours).
    pub(super) fn grid_ids(&self, page: usize) -> Vec<String> {
        chars::visible(&self.content, &self.meta, &self.lang, &self.profile, page, &self.char_query)
    }

    pub(super) fn grid_shape(&self, page: usize) -> chars::Shape {
        chars::shape(&self.content, &self.profile, page, &self.char_query, self.grid_ids(page).len())
    }

    /// Partie de la fenetre de recherche sans objet pendant qu'on donne des statistiques ou une arme.
    pub(super) fn find_hides(&self) -> Option<usize> {
        self.fit.as_ref().map(|f| f.tab)
    }

    /// Modificateurs du joueur pour sa partie : boutique, reliques, difficulte, Sceaux, et son personnage modifie (pas au defi
    /// du jour : le meme pour tous).
    pub(super) fn hero_mods(&self) -> sim::mods::RunMods {
        let mut m = self.meta.run_mods(&self.rules());
        if self.plain() {
            custom::dress(&self.content, &self.meta, &self.profile, &self.opts.character, &mut m);
        }
        m
    }

    /// Onglet ouvert. Auras : celles qu'il a gagnees sont vues ; tous les stages gagnes : la surprise de Gay Link d'abord, une
    /// seule fois.
    pub(super) fn custom_tab(&mut self, ctx: &mut Ctx, tab: usize, sel: usize) -> State {
        self.custom_ask = None;
        if tab == custom::AURA && crate::aura::news(&self.profile, &self.stage_ids) {
            let party = crate::aura::party_due(&self.profile, &self.stage_ids);
            self.profile.aura_party |= party;
            self.profile.auras_seen = crate::aura::owned(&self.profile, &self.stage_ids);
            self.profile.save(&ctx.root);
            if party {
                ctx.audio.duck_music(0.25, 0.3);
                return State::AuraParty { t: 0.0 };
            }
        }
        State::Custom { tab, sel }
    }

    /// Lignes montrees d'un onglet : leur rang dans la liste complete (Stats : la recherche en cours).
    pub(super) fn custom_map(&self, tab: usize) -> Vec<usize> {
        match tab {
            custom::STATS => crate::setfind::find(&self.meta, &self.set_query),
            _ => (0..custom::count(&self.content, &self.meta, tab)).collect(),
        }
    }

    /// Recherche d'un lot : chaque case coche ou decoche un bonus ; rien ne change dans la liste avant « Voir ».
    pub(super) fn update_set_find(&mut self, ctx: &mut Ctx, nav: &NavIn, sel: usize, mut cur: usize) -> State {
        use crate::charfind::{Act, Item, STATS};
        let l = crate::setfind::layout(ctx.atlas.font("main"), &self.lang, ctx.view);
        let act = if nav.back { Act::Pick(Item::Back) } else { crate::charfind::input(nav, &l, &mut cur) };
        let sound = match act {
            Act::Pick(Item::Back) => {
                self.sfx(ctx, "dialog_close");
                return State::Custom { tab: custom::STATS, sel };
            }
            Act::Pick(Item::Show) if !crate::setfind::find(&self.meta, &self.set_draft).is_empty() => {
                self.set_query = self.set_draft.clone();
                self.sfx(ctx, "confirm");
                return State::Custom { tab: custom::STATS, sel: 0 };
            }
            Act::Pick(Item::Clear) => {
                self.set_draft.clear();
                "dialog_close"
            }
            Act::Pick(Item::Stat(k)) => {
                let s = STATS[k].0;
                match self.set_draft.iter().position(|x| *x == s) {
                    Some(at) => {
                        self.set_draft.remove(at);
                    }
                    None => self.set_draft.push(s),
                }
                "equip"
            }
            Act::Moved => "cursor",
            Act::None => return State::SetFind { sel, cur },
            _ => "error",
        };
        self.sfx(ctx, sound);
        State::SetFind { sel, cur }
    }

    /// Deplacements dans l'onglet des auras : sa grille, et les onglets du cadre commun.
    fn aura_input(&self, ctx: &Ctx, nav: &NavIn, sel: &mut usize) -> hub::Input {
        let n = crate::aura::count(&self.profile);
        let from = *sel;
        let (pick, moved) = crate::aura::input(nav, ctx.view, n, sel);
        let tabs = hub::layout(ctx.view, custom::TABS.len(), 0, 0, false, None).tabs;
        let on_tab = nav.click && tabs.iter().any(|&(p, s)| hub::inside(nav.mouse, p, s));
        if nav.back || nav.tab_prev || nav.tab_next || on_tab || (from == hub::TABS_ROW && !moved && pick.is_none()) {
            return hub::input(nav, ctx.view, custom::TABS.len(), custom::AURA, 0, sel, false, None);
        }
        match pick {
            Some(k) if k >= n => hub::Input::Back,
            Some(k) => hub::Input::Pick(k),
            None if moved => hub::Input::Moved,
            None => hub::Input::None,
        }
    }

    pub(super) fn update_custom(&mut self, ctx: &mut Ctx, nav: &NavIn, tab: usize, mut sel: usize) -> State {
        let map = self.custom_map(tab);
        // fenetre d'achat ouverte : « acheter » est choisi d'avance
        if let Some(mut ans) = self.custom_ask {
            let (pick, moved) = self.custom_goods(&ctx.atlas, tab, map[sel]).layout(ctx).input(nav, &mut ans);
            if moved {
                self.sfx(ctx, "cursor");
            }
            self.custom_ask = pick.is_none().then_some(ans);
            match pick {
                Some(1) if custom::buy(&self.content, &self.meta, &mut self.profile, tab, map[sel]) => {
                    self.profile.save(&ctx.root);
                    let id = custom::item(&self.content, &self.meta, &self.profile, tab, map[sel]).map_or(String::new(), |i| i.id.to_string());
                    let next = self.fit_select(ctx, Fit { tab, id, sel });
                    self.sfx(ctx, "buy");
                    return next;
                }
                Some(_) => self.sfx(ctx, "dialog_close"),
                None => {}
            }
            return State::Custom { tab, sel };
        }
        let ntabs = custom::TABS.len();
        let input = if tab == custom::AURA {
            self.aura_input(ctx, nav, &mut sel)
        } else {
            let n = map.len();
            if tab == custom::STATS {
                let btn = hub::search_button(hub::layout(ctx.view, ntabs, n, sel, false, None).back);
                match hub::search_nav(nav, btn, &mut sel, n) {
                    Some(hub::Search::Open) => {
                        self.saw(ctx, "custom.search");
                        self.set_draft = self.set_query.clone();
                        self.sfx(ctx, "dialog_open");
                        return State::SetFind { sel, cur: 0 };
                    }
                    Some(hub::Search::Moved) => {
                        self.sfx(ctx, "cursor");
                        self.hub_toast.1 = 0.0;
                        return State::Custom { tab, sel };
                    }
                    Some(hub::Search::Stay) => return State::Custom { tab, sel },
                    None => {}
                }
            }
            hub::input(nav, ctx.view, ntabs, tab, n, &mut sel, false, None)
        };
        let k = match input {
            // recherche en cours : Retour la quitte
            hub::Input::Back if tab == custom::STATS && !self.set_query.is_empty() => {
                self.sfx(ctx, "confirm");
                self.set_query.clear();
                return State::Custom { tab, sel: 0 };
            }
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                self.set_query.clear();
                // ouvert depuis le choix du personnage : il y retourne
                return match self.custom_from.take() {
                    Some(page) => State::CharSelect { page, sel: hub::AURA_ROW },
                    None => State::Title { sel: TITLE_CUSTOM },
                };
            }
            hub::Input::Moved => {
                self.sfx(ctx, "cursor");
                self.hub_toast.1 = 0.0;
                return State::Custom { tab, sel };
            }
            hub::Input::Tab(k) if k == tab => return State::Custom { tab, sel },
            hub::Input::Tab(k) => {
                self.sfx(ctx, "cursor");
                return self.custom_tab(ctx, k, if sel == hub::TABS_ROW { sel } else { 0 });
            }
            hub::Input::Left(_) | hub::Input::Right(_) => {
                self.sfx(ctx, "cursor");
                let step = if matches!(input, hub::Input::Left(_)) { ntabs - 1 } else { 1 };
                return self.custom_tab(ctx, (tab + step) % ntabs, 0);
            }
            hub::Input::Pick(k) => k,
            _ => return State::Custom { tab, sel },
        };
        sel = k;
        if tab == custom::AURA {
            let aura = k.checked_sub(1);
            if aura.is_some_and(|a| !crate::aura::open(a, &self.profile, &self.stage_ids)) {
                self.sfx(ctx, "error");
                return State::Custom { tab, sel };
            }
            return self.fit_select(ctx, Fit { tab, id: aura.map_or("", crate::aura::id).to_string(), sel });
        }
        let Some((id, owned, boss)) = custom::item(&self.content, &self.meta, &self.profile, tab, map.get(k).copied().unwrap_or(usize::MAX)).map(|i| (i.id.to_string(), i.owned, i.boss.is_some())) else {
            return State::Custom { tab, sel };
        };
        if owned {
            return self.fit_select(ctx, Fit { tab, id, sel });
        }
        if boss {
            self.sfx(ctx, "error");
        } else if self.profile.rupees < self.meta.custom.price {
            self.sfx(ctx, "error");
            self.toast("ui.not_enough");
        } else {
            self.custom_ask = Some(1);
            self.hub_toast.1 = 0.0;
            self.sfx(ctx, "dialog_open");
        }
        State::Custom { tab, sel }
    }

    /// Lignes et textes de l'onglet (pas celui des auras).
    pub(super) fn custom_rows(&self, atlas: &engine::assets::Atlas, tab: usize) -> (Vec<hub::Row>, Vec<String>) {
        custom::rows(&self.content, &self.meta, (&self.vis, atlas), &self.profile, &self.lang, tab)
    }

    /// Ce que montre la fenetre d'achat.
    pub(super) fn custom_goods(&self, atlas: &engine::assets::Atlas, tab: usize, k: usize) -> crate::figbuy::Goods {
        custom::goods(&self.content, &self.meta, (&self.vis, atlas), &self.profile, &self.lang, tab, k)
    }

    /// A qui le donner : la grille des personnages, sur celui du joueur (aura : sur « Tous »).
    pub(super) fn fit_select(&mut self, ctx: &mut Ctx, fit: Fit) -> State {
        self.sfx(ctx, "confirm");
        self.hub_toast.1 = 0.0;
        let next = self.char_select();
        let all = fit.tab == custom::AURA;
        self.fit = Some(fit);
        match next {
            State::CharSelect { page, .. } if all => State::CharSelect { page, sel: hub::AURA_ROW },
            s => s,
        }
    }

    /// Grille ouverte pour donner quelque chose : ce personnage le prend ou le rend.
    pub(super) fn fit_pick(&mut self, ctx: &mut Ctx, char: &str) {
        let Some(fit) = self.fit.clone() else { return };
        let open = chars::unlocked(&self.content, &self.content.characters[char], &self.profile);
        let done = if open { custom::toggle(&self.content, &mut self.profile, &fit, char) } else { None };
        self.sfx(ctx, match done {
            Some(true) => "equip",
            Some(false) => "dialog_close",
            None => "error",
        });
        if done.is_some() {
            self.profile.save(&ctx.root);
        }
    }

    /// Aura donnee a tous les personnages.
    pub(super) fn fit_all(&mut self, ctx: &mut Ctx) {
        let Some(fit) = &self.fit else { return };
        custom::aura_for_all(&mut self.profile, &fit.id);
        self.profile.save(&ctx.root);
        self.sfx(ctx, "equip");
    }

    /// Captures et controle des ecrans : tout est achete, et donne a plusieurs personnages.
    pub(super) fn show_custom(&mut self) {
        let who: Vec<String> = chars::roster(&self.content).into_iter().filter(|c| chars::unlocked(&self.content, &self.content.characters[c], &self.profile)).collect();
        let p = &mut self.profile;
        p.stat_sets = self.meta.custom.stats.iter().map(|s| s.id.clone()).collect();
        p.start_weapons = custom::weapons(&self.content).into_iter().map(|w| self.content.weapon_ids[w].clone()).collect();
        for (k, c) in who.into_iter().enumerate() {
            p.char_stats.insert(c.clone(), self.meta.custom.stats[k % 2].id.clone());
            p.char_weapons.insert(c.clone(), if k % 2 == 0 { "bow" } else { "sword" }.into());
            p.auras.insert(c, if k % 2 == 0 { "blue" } else { "red" }.into());
        }
    }

    /// La surprise de Gay Link, puis l'onglet des auras.
    pub(super) fn update_aura_party(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32, t: f32) -> State {
        for (s, g, r) in crate::aura::party_sounds(t, t + dt) {
            self.sfx_p(ctx, s, g, r);
        }
        if t > crate::aura::PARTY_READY && (nav.confirm || nav.click || nav.back) {
            self.sfx(ctx, "confirm");
            ctx.audio.duck_music(1.0, 0.6);
            return State::Custom { tab: custom::AURA, sel: 0 };
        }
        State::AuraParty { t: t + dt }
    }
}
