//! Dessin des ecrans hors partie : listes, cartes et bestiaire.
use super::*;

impl Game {
    pub(super) fn draw_hub(&self, ctx: &Ctx, list: &mut DrawList) {
        let lang = &self.lang;
        hub::set_luck(self.opts.map != stages::RUSH && matches!(self.state, State::Prep { .. }));
        hub::set_stats(matches!(self.state, State::Prep { .. }));
        let (title, tabs, tab, sel, rows, details, corner) = match self.state {
            State::Shop { tab, sel } => {
                let (r, mut d, map) = self.shop_rows(ctx, tab, &self.shop_query);
                // juke-box : musique ecoutee en extrait, le second appui l'achete
                if let (shop::TAB_JUKEBOX, Some((k, _))) = (tab, self.jukebox_try) {
                    let at = map.iter().position(|&i| i == k + 1);
                    if let (Some(line), Some(t)) = (at.and_then(|j| d.get_mut(j)), self.meta.jukebox.get(k)) {
                        *line = lang.get("ui.jukebox_confirm").replace("{n}", &t.cost.to_string());
                    }
                }
                let corner = Some((self.vis.icon_rupees, scores::fmt_score(self.profile.rupees)));
                // la garde-robe : son nom en titre, l'onglet Personnages allume
                let (title, at) = if tab == shop::TAB_WARDROBE { ("ui.tab.wardrobe", shop::TAB_CHARS) } else { ("ui.shop", tab) };
                (lang.get(title), &shop::TABS[shop::SHOP], at - shop::SHOP.start, sel, r, d, corner)
            }
            State::Prep { tab, sel, stats } => {
                let book = self.prep_book();
                let tab = if book.contains(&tab) { tab } else { book.start };
                // page Stats : le cadre commun, et le tableau des bonus a la place de l'onglet
                if let Some(cur) = stats {
                    let corner = Some((self.vis.icon_rupees, scores::fmt_score(self.profile.rupees)));
                    let tabs: Vec<String> = shop::TABS[book.clone()].iter().map(|k| lang.get(k).to_string()).collect();
                    let go = self.prep_go();
                    let go = hub::Go {
                        label: &go.0,
                        value: &go.1,
                        max: self.meta.is_max(&self.rules()),
                        luck: (lang.get("seal.luck.name"), self.meta.luck_on(&self.profile).is_some()),
                        stats: (lang.get("ui.stats"), true),
                    };
                    hub::set_detail(false);
                    hub::draw(list, ctx, "", corner, &tabs, hub::NO_TAB, &[], cur, "", lang.get("ui.back"), Some(go), None);
                    hub::set_detail(true);
                    let l = hub::layout(ctx.view, tabs.len(), 0, cur, true, None);
                    let top = l.tabs.first().map_or(44.0, |t| t.0.y + t.1.y + 6.0);
                    crate::statview::View { lang, rules: &self.content.rules, now: self.prep_bonus(), item: &[] }.page(list, ctx, top, l.back.0.y - 6.0);
                    return;
                }
                let (r, d) = shop::rows(&self.meta, &self.content, &self.profile, lang, &ctx.atlas, tab);
                let corner = Some((self.vis.icon_rupees, scores::fmt_score(self.profile.rupees)));
                (lang.get("ui.prep"), &shop::TABS[book.clone()], tab - book.start, sel, r, d, corner)
            }
            // auras : le cadre commun, puis leur grille
            State::Custom { tab: crate::custom::AURA, sel } => {
                hub::set_detail(false);
                let n = crate::aura::count(&self.profile);
                let hub_sel = if sel == hub::TABS_ROW { sel } else if sel >= n { 0 } else { hub::GO_ROW };
                let corner = Some((self.vis.icon_rupees, scores::fmt_score(self.profile.rupees)));
                hub::draw(list, ctx, lang.get("ui.custom"), corner, &self.custom_tabs(), crate::custom::AURA, &[], hub_sel, "", lang.get("ui.back"), None, None);
                hub::set_detail(true);
                let hero = self.ally_vis(&ctx.atlas, "link", "");
                let shadow = *ctx.atlas.frame(self.vis.shadow, 0.0);
                let given = |id: &str| crate::custom::given(&self.content, lang, &self.profile, crate::custom::AURA, id);
                crate::aura::draw(list, ctx, lang, &self.profile, &self.stage_ids, &hero, &shadow, sel, self.menu_t, given);
                return;
            }
            State::Custom { tab, sel } => {
                let (all, about) = self.custom_rows(&ctx.atlas, tab);
                // dans l'ordre de la recherche
                let map = self.custom_map(tab);
                let mut all: Vec<_> = all.into_iter().zip(about).map(Some).collect();
                let (rows, details): (Vec<_>, Vec<_>) = map.iter().filter_map(|&k| all[k].take()).unzip();
                let corner = Some((self.vis.icon_rupees, scores::fmt_score(self.profile.rupees)));
                let detail = if self.hub_toast.1 > 0.0 { &self.hub_toast.0 } else { details.get(sel).unwrap_or(&self.hub_toast.0) };
                let detail = if sel >= rows.len() && self.hub_toast.1 <= 0.0 { lang.get("ui.custom.about") } else { detail };
                // recherche en cours : ses bonus a la place du titre, sans toucher la bourse (le menu ne depasse pas 660 px)
                let title = if tab == crate::custom::STATS && !self.set_query.is_empty() {
                    let s = format!("{} : {}", lang.get("ui.find.stats"), crate::setfind::summary(lang, &self.set_query));
                    crate::worldboard::clip(ctx.atlas.font("main"), &s, (ctx.view.x.min(660.0) - 260.0) * 0.5)
                } else {
                    lang.get("ui.custom").to_string()
                };
                hub::draw(list, ctx, &title, corner, &self.custom_tabs(), tab, &rows, sel, detail, lang.get("ui.back"), None, None);
                if tab == crate::custom::STATS {
                    let back = hub::layout(ctx.view, crate::custom::TABS.len(), rows.len(), sel, false, None).back;
                    hub::draw_search(list, ctx, &self.news_label("ui.search"), hub::search_button(back), sel == hub::SEARCH_ROW);
                }
                if let Some(ans) = self.custom_ask {
                    let texts = ["ui.figurine_price", "ui.figurine_left", "ui.skin_no", "ui.custom.yes"].map(|k| lang.get(k));
                    self.custom_goods(&ctx.atlas, tab, map[sel]).draw(list, ctx, self.vis.icon_rupees, texts, self.meta.custom.price, self.profile.rupees, ans);
                }
                return;
            }
            State::Records { tab, sel, armed } => {
                let code = self.link_code(ctx);
                let (r, d) = records::rows(&self.content, &self.meta, &ctx.atlas, &self.vis, &self.profile, lang, tab, armed.then_some(sel), code, self.beast_book);
                let (range, title) = records::book(tab);
                (lang.get(title), &records::TABS[range.clone()], tab - range.start, sel, r, d, None)
            }
            // 1.4.1 : onglet Monde : le cadre (titre, onglets, Retour) puis sa grille ou son classement
            State::Scores { tab, sel, stage, players } if scores::is_board(tab) => {
                hub::set_detail(false);
                let hub_sel = match sel {
                    hub::TABS_ROW => hub::TABS_ROW,
                    crate::worldboard::BACK => 0,
                    _ => hub::GO_ROW,
                };
                let tabs: Vec<String> = scores::TABS.iter().map(|k| lang.get(k).to_string()).collect();
                hub::draw(list, ctx, lang.get("ui.scores"), None, &tabs, scores::shown_tab(tab), &[], hub_sel, "", lang.get("ui.back"), None, None);
                hub::set_detail(true);
                let mode = if players > 1 { lang.get("ui.score_coop").replace("{n}", &players.to_string()) } else { lang.get("ui.score_solo").to_string() };
                let t = self.menu_t;
                if tab == scores::STORY {
                    crate::worldboard::draw_story(list, ctx, sel, t);
                } else if self.world_open || tab == scores::TREE {
                    let (places, note) = self.with_scores_view(ctx, tab, stage, players, scores::world_places);
                    let name = self.score_ids.get(stage).map_or(String::new(), |id| crate::stages::stage_name(lang, id));
                    crate::worldboard::draw_stage(list, ctx, &name, &places, note.as_deref(), sel, self.world_top, &mode, t);
                } else {
                    let ids = &self.score_ids[self.board_range(tab)];
                    let bosses = self.world_bosses(&ctx.atlas, ids);
                    let tops = self.online.tops(players);
                    let cards = self.with_scores_view(ctx, tab, stage, players, |v| scores::world_cards(v, ids, &bosses, &tops));
                    crate::worldboard::draw_grid(list, ctx, &cards, sel, self.world_top, &mode, t);
                }
                return;
            }
            State::Scores { tab, sel, stage, players } => {
                let (r, mut d) = self.score_rows(ctx, tab, stage, players);
                // historique : seul le detail de la ligne choisie est ecrit
                if let (Some(x), Some(t)) = (d.get_mut(sel), self.with_scores_view(ctx, tab, stage, players, |v| scores::run_detail(v, tab, sel))) {
                    *x = t;
                }
                (lang.get("ui.scores"), &scores::TABS[..], scores::shown_tab(tab), sel, r, d, None)
            }
            State::Controls { tab, sel, wait, .. } => {
                let (r, d) = controls::rows(&ctx.input, lang, &self.bindings, tab, wait.map(|w| w.0));
                (lang.get("ui.controls"), &controls::TABS[..], tab, sel, r, d, None)
            }
            _ => return,
        };
        let tabs: Vec<String> = tabs.iter().map(|k| self.news_label(k)).collect();
        let go = matches!(self.state, State::Prep { .. }).then(|| self.prep_go());
        let luck_detail = shop::luck_detail(&self.meta, &self.profile, lang);
        let detail = if self.hub_toast.1 > 0.0 {
            self.hub_toast.0.as_str()
        } else if let (hub::GO_ROW, Some(g)) = (sel, &go) {
            g.2.as_str()
        } else if let (hub::GO_ROW, State::Records { .. }) = (sel, &self.state) {
            lang.get("ui.gallery_detail")
        } else if let (hub::LUCK_ROW, State::Prep { .. }) = (sel, &self.state) {
            luck_detail.as_str()
        } else if sel == hub::STATS_ROW {
            lang.get("ui.stats.desc")
        } else if let (hub::TABS_ROW, State::Scores { tab, .. }) = (sel, &self.state) {
            scores::TAB_ABOUT.get(*tab).map_or("", |k| lang.get(k))
        } else {
            details.get(sel).map(|s| s.as_str()).unwrap_or("")
        };
        let max = self.meta.is_max(&self.rules());
        let luck = (lang.get("seal.luck.name"), self.meta.luck_on(&self.profile).is_some());
        let visit = matches!(self.state, State::Records { tab: records::TAB_GALLERY, .. });
        let stats_label = self.news_label("ui.stats");
        let stats = (stats_label.as_str(), false);
        let go_btn = match &go {
            Some(g) => Some(hub::Go { label: &g.0, value: &g.1, max, luck, stats }),
            None => visit.then(|| hub::Go { label: lang.get("ui.gallery_visit"), value: "", max: false, luck, stats }),
        };
        let title = if matches!(self.state, State::Shop { .. }) && !self.shop_query.is_empty() {
            format!("{title} : {}", self.shop_query)
        } else {
            title.to_string()
        };
        let grid = match self.state {
            State::Prep { tab, .. } => shop::grid(&self.meta, &self.profile, lang, &ctx.atlas, tab),
            _ => None,
        };
        hub::draw(list, ctx, &title, corner, &tabs, tab, &rows, sel, detail, lang.get("ui.back"), go_btn, grid.as_ref());
        if matches!(self.state, State::Shop { .. }) {
            let back = hub::layout(ctx.view, tabs.len(), rows.len(), sel, false, None).back;
            hub::draw_search(list, ctx, lang.get("ui.search"), hub::search_button(back), sel == hub::SEARCH_ROW);
            if let State::Shop { tab, .. } = self.state {
                if shop::has_unowned_filter(tab) {
                    hub::draw_filter(list, ctx, lang.get("ui.unowned_only"), back, self.shop_unowned);
                } else if tab == shop::TAB_JUKEBOX && self.profile.shuffle {
                    hub::draw_side(list, ctx, &self.next_label(ctx), back, false);
                }
            }
        }
        if let (State::Shop { .. }, Some(cur)) = (&self.state, self.name_ask) {
            crate::namefx::draw(list, ctx, lang, &self.meta, &self.profile, cur);
        }
        if let (State::Records { tab: 0, .. }, Some((k, t0))) = (&self.state, self.beast) {
            self.draw_beast(ctx, list, k, (ctx.real_time - t0) as f32);
        }
        if let (State::Records { .. }, Some((ct, k, t0))) = (&self.state, self.card) {
            self.draw_card(ctx, list, ct, k, (ctx.real_time - t0) as f32);
        }
    }

    /// Onglets de la Personnalisation (`news_label`).
    fn custom_tabs(&self) -> Vec<String> {
        crate::custom::TABS.map(|key| self.news_label(key)).into()
    }

    /// Fiche d'une arme, d'une fusion, d'un objet ou d'un trophee : icone, description, caracteristiques
    /// au niveau 1 et au maximum (ou bonus par niveau, ou paliers), effets et fusions.
    pub(super) fn draw_card(&self, ctx: &Ctx, list: &mut DrawList, tab: usize, k: usize, t: f32) {
        use crate::card::Line;
        use engine::draw::Align;
        let atlas = &ctx.atlas;
        let (c, icon) = match tab {
            records::TAB_ITEMS => (crate::card::passive(&self.content, &self.lang, &self.profile, k), Some(self.vis.passives[k])),
            records::TAB_TROPHIES => {
                let icon = crate::trophies::families(&self.content, &self.meta, &self.profile).get(k).and_then(|f| atlas.find(f.icon, "0"));
                (crate::card::trophy(&self.content, &self.meta, &self.lang, &self.profile, k), icon.or_else(|| atlas.find("icon_crystal", "0")))
            }
            records::CARD_CHARS => {
                let id = chars::roster(&self.content).get(k).cloned().unwrap_or_default();
                let icon = self.content.characters.get(&id).and_then(|d| atlas.find(&d.sprite, "idle_down"));
                (crate::card::character(&self.content, &self.meta, &self.profile, &self.lang, &id), icon)
            }
            _ => (crate::card::weapon(&self.content, &self.lang, &self.profile, k), Some(self.vis.weapons[k].icon)),
        };
        let view = ctx.view;
        let main = atlas.font("main");
        let white = &self.vis.white;
        let lh = crate::hud::LINE;
        let stats = c.lines.iter().any(|l| matches!(l, Line::Stat(_, _, b) if !b.is_empty()));
        let rows = c.lines.len() + stats as usize;
        let hint = self.lang.get("card.hint");
        // fiche haute : elle s'elargit (moins de lignes de texte) tant qu'elle depasse de l'ecran ; puis le tableau se resserre
        let fit = |width: f32| {
            let inner = width - 24.0;
            let desc = crate::hud::wrap(main, &c.desc, inner, 1.0);
            let notes: Vec<String> = c.notes.iter().flat_map(|n| crate::hud::wrap(main, n, inner, 1.0)).collect();
            let h = 12.0 + 34.0 + lh + 4.0 + desc.len() as f32 * lh + 6.0 + rows as f32 * lh + 6.0 + notes.len() as f32 * lh + 4.0 + lh + 8.0;
            (width, inner, desc, notes, h)
        };
        let mut card = fit((view.x - 16.0).min(420.0).round());
        while card.4 > view.y - 8.0 && card.0 + 40.0 <= (view.x - 16.0).min(640.0) {
            card = fit(card.0 + 40.0);
        }
        let (width, inner, desc, notes, mut full) = card;
        // toujours trop haute : l'icone passe a gauche du titre (34 px de gagnes)
        let compact = full > view.y - 8.0;
        let head = if compact { 12.0 } else { 12.0 + 34.0 };
        if compact {
            full -= 34.0;
        }
        let row_h = (lh - ((full - (view.y - 8.0)) / rows.max(1) as f32).max(0.0).ceil()).max(13.0);
        let height = (full - rows as f32 * (lh - row_h)).min(view.y - 8.0).round();
        let size = Vec2::new(width, height);
        let pos = ((view - size) * 0.5).round();
        let u = (t / 0.15).min(1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.probe_layer();
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.85 * u]);
        list.probe_panel(pos, size, "fiche");
        list.rect(white, pos, size, [0.05, 0.035, 0.09, 0.97]);
        let edge = if c.fusion { [0.75, 0.55, 1.0, 0.9] } else { with_alpha(GOLD, 0.9) };
        crate::hud::frame_rect(list, white, pos, size, edge);
        crate::hud::frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), [1.0, 1.0, 1.0, 0.15]);
        let cx = (view.x * 0.5).round();
        // icone agrandie, qui flotte doucement
        if let Some(icon) = icon {
            let f = atlas.frame(icon, 0.0);
            let sc = if compact { 1.0 } else { (32.0 / f.w.max(f.h).max(1) as f32).floor().clamp(1.0, 3.0) };
            let bob = (t * 2.0).sin() * 1.5;
            let c = if compact { Vec2::new(pos.x + 22.0, pos.y + 18.0) } else { Vec2::new(cx, pos.y + 8.0 + 16.0 + bob) };
            let at = c + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * sc;
            list.frame(f, at.round(), &Params::default().scale(Vec2::splat(sc)));
        }
        let mut y = pos.y + head;
        let title = if c.fusion { crate::hud::hl_fusion(&c.title) } else { c.title.clone() };
        crate::hud::text(list, main, &title, Vec2::new(cx, y), 1.0, GOLD, Align::Center);
        y += lh + 4.0;
        let left = pos.x + 12.0;
        let right = pos.x + width - 12.0;
        let col = (pos.x + width * 0.7).round();
        for l in &desc {
            crate::hud::text(list, main, l, Vec2::new(left, y), 1.0, [0.86, 0.86, 0.94, 1.0], Align::Left);
            y += lh;
        }
        y += 6.0;
        if stats {
            let dim = [0.6, 0.6, 0.72, 1.0];
            crate::hud::text(list, main, self.lang.get("card.lv_first"), Vec2::new(col, y), 1.0, dim, Align::Right);
            crate::hud::text(list, main, self.lang.get("card.lv_max"), Vec2::new(right, y), 1.0, dim, Align::Right);
            y += row_h;
        }
        for (i, l) in c.lines.iter().enumerate() {
            // une ligne sur deux legerement eclairee (lecture du tableau)
            if i % 2 == 0 {
                list.rect(white, Vec2::new(left - 4.0, y - 1.0), Vec2::new(inner + 8.0, row_h), [1.0, 1.0, 1.0, 0.04]);
            }
            match l {
                Line::Stat(name, a, b) if b.is_empty() => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, a, Vec2::new(right, y), 1.0, [0.95, 0.95, 1.0, 1.0], Align::Right);
                }
                Line::Stat(name, a, b) => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, a, Vec2::new(col, y), 1.0, [0.95, 0.95, 1.0, 1.0], Align::Right);
                    crate::hud::text(list, main, b, Vec2::new(right, y), 1.0, if a == b { [0.95, 0.95, 1.0, 1.0] } else { crate::hub::GREEN }, Align::Right);
                }
                Line::Text(name, v) => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, v, Vec2::new(right, y), 1.0, [0.95, 0.85, 0.55, 1.0], Align::Right);
                }
            }
            y += row_h;
        }
        y += 6.0;
        for l in &notes {
            crate::hud::text(list, main, l, Vec2::new(left, y), 1.0, [0.8, 0.9, 1.0, 1.0], Align::Left);
            y += lh;
        }
        crate::hud::text(list, main, hint, Vec2::new(cx, pos.y + size.y - lh - 6.0), 1.0, [0.6, 0.6, 0.72, 1.0], Align::Center);
    }

    /// Fiche d'un ennemi du bestiaire : le sprite a sa taille reelle en partie (echelle comprise),
    /// anime, qui se tourne dans les quatre directions, dans un cadre.
    /// Chaine du Chain Chomp sur sa fiche et sa figurine (rien pour les autres) : derriere puis devant lui.
    fn still_leash(&self, k: usize, feet: Vec2, face: u8, sc: f32) -> impl Fn(&mut DrawList, &engine::assets::Atlas, bool) {
        let link = self.vis.chain_link;
        let links = (self.content.enemy_ids[k] == self.content.rules.cave.enemy).then(|| crate::cave::leash_still(feet, face, sc));
        move |list, atlas, front| {
            if let Some(l) = &links {
                crate::cave::draw_leash(list, atlas.frame(link, 0.0), l, (feet, face), front, sc, &Params::default());
            }
        }
    }

    pub(super) fn draw_beast(&self, ctx: &Ctx, list: &mut DrawList, k: usize, t: f32) {
        use sim::horde::{FACE_LEFT, FACE_RIGHT, FACE_UP};
        let atlas = &ctx.atlas;
        let view = ctx.view;
        let main = atlas.font("main");
        let white = &self.vis.white;
        let e = &self.content.enemies[k];
        let face = [FACE_DOWN, FACE_RIGHT, FACE_UP, FACE_LEFT][((t / 1.6) as usize) % 4];
        let (anim, flip) = self.vis.enemies[k].pick(face, 0.0, false);
        let f = atlas.frame(anim, t);
        // cadre fixe : la plus grande image de l'ennemi (toutes directions, toute l'animation)
        let (mut fw, mut fh, mut under, mut above) = (0u32, 0u32, 0.0f32, 0u32);
        for d in [FACE_DOWN, FACE_RIGHT, FACE_UP, FACE_LEFT] {
            let a = self.vis.enemies[k].pick(d, 0.0, false).0;
            for i in 0..12 {
                let g = atlas.frame(a, i as f32 * 0.09);
                fw = fw.max(g.w as u32);
                fh = fh.max(g.h as u32);
                above = above.max(g.py.max(0) as u32);
                under = under.max(g.h as f32 - g.py as f32);
            }
        }
        // 1.6.0 : agrandi d'un nombre entier de fois (jusqu'a 4) : les plus petits se voient aussi bien que les autres
        // (Chain Chomp : deux fois, sa chaine reste au-dessus du texte)
        let most = if self.content.enemy_ids[k] == self.content.rules.cave.enemy { 2.0 } else { 4.0 };
        let sc = e.scale.max(1.0).max((72.0 / fw.max(fh).max(1) as f32).round().min(most));
        // un volant depasse plus haut que son image : la place va jusqu'a ses pieds
        let fh = fh.max(above);
        // tres grand ennemi : reduit pour que ses lignes (traits, stats, achat, aide) ne passent pas dessus
        let n_traits = crate::card::enemy_traits(&self.content, &self.lang, k).len() as f32;
        let sc = sc.min(((view.y - 12.0 - 104.0 - n_traits * crate::hud::LINE) / fh.max(1) as f32).max(0.25));
        let (w, h) = (fw as f32 * sc, fh as f32 * sc);
        let name = self.lang.get(&format!("enemy.{}", self.content.enemy_ids[k])).to_string();
        // une couleur par sorte de nombre (la meme sur toutes les fiches) : PV, degats, vitesse
        use crate::hud::{tag, C_DAMAGE, C_HP, C_MOVE};
        let stats = format!(
            "{}  {}  {}",
            tag(C_HP, &format!("{} {}", self.lang.get("ui.beast_hp"), e.hp.round())),
            tag(C_DAMAGE, &format!("{} {}", self.lang.get("ui.beast_damage"), (e.damage / 10.0 * 2.0).round() / 2.0)),
            tag(C_MOVE, &format!("{} {}", self.lang.get("ui.beast_speed"), e.speed.round()))
        );
        let id = &self.content.enemy_ids[k];
        let owned = self.profile.figurines.contains(id);
        // achat en cours : la fenetre d'achat seule (figurine sur son socle, prix, boutons), sans la fiche
        if let Some(ans) = self.fig_ask {
            let l = &self.lang;
            let texts = [l.get("ui.figurine_title"), name.as_str(), l.get("ui.figurine_price"), l.get("ui.figurine_left"), l.get("ui.skin_no"), l.get("ui.figurine_yes")];
            let b = crate::figbuy::layout(view);
            // de face, sa marche animee : il avance vers nous. Taille d'apres cette seule marche (pas les autres
            // directions) : au-dessus des pieds, en dessous (arme), largeur ; agrandie d'un nombre entier de fois
            // (jusqu'a x3) si elle tient, sinon reduite ; le tout centre dans la scene, le socle sous les pieds.
            let (sp, side) = b.stage();
            let (walk, wflip) = self.vis.enemies[k].pick(FACE_DOWN, 0.0, false);
            let wf = atlas.frame(walk, ctx.real_time as f32);
            let frames: Vec<_> = (0..12).map(|i| atlas.frame(walk, i as f32 * 0.09)).collect();
            let up = frames.iter().map(|g| g.py as f32).fold(1.0, f32::max) + if e.flying { 12.0 } else { 0.0 };
            let down = frames.iter().map(|g| g.h as f32 - g.py as f32).fold(0.0, f32::max);
            let wide = frames.iter().map(|g| g.w as f32).fold(1.0, f32::max);
            // 8 px de plus sous les pieds : le socle
            let fit = ((side - 20.0) / (up + down)).min((side - 10.0) / wide);
            // Chain Chomp : un cran plus petit, pour que sa chaine tienne a cote de lui
            let chomp = *id == self.content.rules.cave.enemy;
            let z = if fit >= 1.0 { fit.floor().min(if chomp { 2.0 } else { 3.0 }) } else { fit };
            let foot = Vec2::new(sp.x + side * 0.5, sp.y + ((side - (up + down) * z - 8.0) * 0.5 + up * z).round());
            // Trinexx (en morceaux, plus bas) : socle au bas de la scene, large
            let trinexx = self.vis.trinexx.as_ref().is_some_and(|t| t.0 == k);
            let (foot, pw) = if trinexx { (b.foot(), side * 0.6) } else { (foot, wide * z * 0.8 + 12.0) };
            b.draw(list, ctx, self.vis.icon_rupees, texts, self.meta.figurine_cost(e, id), self.profile.rupees, ans, pw, foot);
            let sh = atlas.frame(self.vis.shadow, 0.0);
            list.frame(sh, foot, &Params::default().scale(Vec2::splat(z)).color([1.0, 1.0, 1.0, 0.55]));
            // volant : au-dessus de son ombre, qui flotte doucement
            let lift = if e.flying { ((10.0 + 2.0 * (ctx.real_time as f32 * 3.0).sin()) * z).round() } else { 0.0 };
            // Trinexx : ses morceaux (carapace, pattes, cous, tetes) comme en jeu, cous au repos
            if let Some((_, tx)) = self.vis.trinexx.as_ref().filter(|t| t.0 == k) {
                let z = (side - 14.0) / TRINEXX_SIZE;
                let prm = Params::default().scale(Vec2::splat(z));
                let mut pose = crate::trinexx::Pose::default();
                let rt = ctx.real_time as f32;
                crate::trinexx::draw(tx, &mut pose, list, atlas, e, 0, sim::horde::ST_MOVE, foot - Vec2::new(0.0, (TRINEXX_FEET * z).round()), foot + Vec2::new(0.0, 40.0), rt, &prm);
                return;
            }
            // point d'ancrage = pieds (l'arme qui depasse dessous passe devant le socle)
            let at = Vec2::new(foot.x, foot.y - 1.0 - lift);
            if chomp {
                crate::cave::draw_leash(list, atlas.frame(self.vis.chain_link, 0.0), &crate::cave::leash_coiled(at, z), (at, FACE_DOWN), false, z, &Params::default());
            }
            list.frame(wf, at, &Params::default().scale(Vec2::splat(z)).flip(wflip));
            return;
        }
        // figurine a acheter : A achete, la ligne d'aide ne dit plus « A : fermer »
        let hint = self.lang.get(if owned { "ui.beast_hint" } else { "ui.beast_hint_nav" });
        let fig = if owned {
            self.lang.get("ui.figurine_owned").to_string()
        } else {
            let cost = self.meta.figurine_cost(e, id);
            self.lang.get("ui.figurine_buy").replace("{n}", &crate::hud::hl_bad(&cost.to_string()))
        };
        // comportement et particularites (enemies.ron), une ligne chacun
        let traits = crate::card::enemy_traits(&self.content, &self.lang, k);
        let extra = traits.len() as f32 * crate::hud::LINE;
        // tres grand ennemi : reduit pour que ses lignes ne passent pas dessus
        let tw = [name.as_str(), stats.as_str(), hint, fig.as_str()].into_iter().chain(traits.iter().map(String::as_str)).map(|s| main.measure(s) as f32).fold(0.0, f32::max);
        let size = Vec2::new((w + 48.0).max(200.0).max(tw + 24.0), (h + 104.0 + extra).max(150.0 + extra)).min(view - Vec2::splat(12.0)).round();
        let pos = ((view - size) * 0.5).round();
        let u = (t / 0.15).min(1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.probe_layer();
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.85 * u]);
        list.probe_panel(pos, size, "fiche");
        list.rect(white, pos, size, [0.05, 0.035, 0.09, 0.97]);
        crate::hud::frame_rect(list, white, pos, size, with_alpha(GOLD, 0.9));
        crate::hud::frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), [1.0, 1.0, 1.0, 0.15]);
        let cx = (view.x * 0.5).round();
        crate::hud::text(list, main, &name, Vec2::new(cx, pos.y + 8.0), 1.0, if e.boss { rgb(255, 170, 170) } else { GOLD }, engine::draw::Align::Center);
        // sol : ombre, puis le sprite pose dessus ; figurine achetee : socle dore qui scintille
        // 1.5.2 : ce qui descend sous les pieds (pattes du Gardien) reste au-dessus des lignes, 26 px plus bas
        let floor = (pos.y + 26.0 + h + ((size.y - 104.0 - extra - h) * 0.5).max(0.0) - (under * sc - 20.0).max(0.0)).round();
        if owned {
            let pw = (w * 0.8 + 16.0).round();
            list.rect(white, Vec2::new(cx - pw * 0.5, floor - 2.0).round(), Vec2::new(pw, 5.0), rgb(240, 200, 80));
            list.rect(white, Vec2::new(cx - pw * 0.5 + 2.0, floor + 3.0).round(), Vec2::new(pw - 4.0, 4.0), rgb(170, 110, 30));
            list.rect(white, Vec2::new(cx - pw * 0.5, floor - 2.0).round(), Vec2::new(pw, 1.0), rgb(255, 240, 170));
            list.set(Space::Ui, Blend::Add);
            let rt = ctx.real_time as f32;
            for s in 0..6 {
                let ph = (rt * 0.5 + s as f32 / 6.0).fract();
                let x = cx + ((s as f32 * 2.1).sin() * pw * 0.45).round();
                list.rect(white, Vec2::new(x, floor - 4.0 - ph * (h + 10.0)).round(), Vec2::splat(1.0 + (s % 2) as f32), with_alpha(GOLD, 1.0 - ph));
            }
            // achat : eclat dore qui retombe
            let since = (ctx.real_time - self.beast_bought) as f32;
            if since < 0.6 {
                list.rect(white, pos, size, with_alpha(GOLD, 0.35 * (1.0 - since / 0.6)));
            }
            list.set(Space::Ui, Blend::Alpha);
        } else {
            let sh = atlas.frame(self.vis.shadow, 0.0);
            list.frame(sh, Vec2::new(cx, floor), &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, 0.55]));
        }
        let chain = self.still_leash(k, Vec2::new(cx, floor), face, sc);
        chain(list, atlas, false);
        list.frame(f, Vec2::new(cx, floor), &Params::default().scale(Vec2::splat(sc)).flip(flip));
        chain(list, atlas, true);
        // question d'achat ouverte : elle donne le nom et le prix, et cache le bas de la fiche
        // achat : « Nouvelle figurine ! » qui monte au-dessus du socle
        let since = (ctx.real_time - self.beast_bought) as f32;
        if owned && since < 1.6 {
            let a = (1.0 - (since - 1.1).max(0.0) / 0.5).clamp(0.0, 1.0);
            let y = (floor - h - 18.0 - since * 10.0).round();
            crate::hud::text(list, main, self.lang.get("ui.figurine_new"), Vec2::new(cx, y), 1.0, with_alpha(GOLD, a), engine::draw::Align::Center);
        }
        for (i, s) in traits.iter().enumerate() {
            let y = pos.y + size.y - 52.0 - extra + i as f32 * crate::hud::LINE;
            crate::hud::text(list, main, s, Vec2::new(cx, y), 1.0, [0.8, 0.9, 1.0, 1.0], engine::draw::Align::Center);
        }
        crate::hud::text(list, main, &stats, Vec2::new(cx, pos.y + size.y - 52.0), 1.0, [0.82, 0.82, 0.92, 1.0], engine::draw::Align::Center);
        if !owned {
            let tw = ((main.measure(&fig) as f32 + 16.0) * 0.5).round() * 2.0;
            let (tp, ts) = (Vec2::new((cx - tw * 0.5).round(), pos.y + size.y - 38.0), Vec2::new(tw.round(), 18.0));
            let beat = 0.55 + 0.35 * (ctx.real_time as f32 * 3.0).sin();
            list.rect(white, tp, ts, [0.09, 0.07, 0.015, 0.95]);
            crate::hud::frame_rect(list, white, tp, ts, with_alpha(GOLD, beat));
        }
        let fig_y = if owned { pos.y + size.y - 35.0 } else { crate::hud::mid_y(main, pos.y + size.y - 38.0, 18.0, 1.0) };
        crate::hud::text(list, main, &fig, Vec2::new(cx, fig_y), 1.0, if owned { GOLD } else { [0.95, 0.85, 0.55, 1.0] }, engine::draw::Align::Center);
        crate::hud::text(list, main, hint, Vec2::new(cx, pos.y + size.y - 18.0), 1.0, [0.6, 0.6, 0.72, 1.0], engine::draw::Align::Center);
    }
}
