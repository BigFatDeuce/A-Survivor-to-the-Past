//! Par-dessus le monde : zoom, fleches et reperes hors champ, resurrection, menus en jeu, curseur.
use super::world_draw::special_look;
use super::*;

/// Visibilite de la fleche d'un objet a `off` du heros : pleine dans la vue la plus large, elle s'eteint jusqu'a `ITEM_ZONE` fois
/// cette vue, et rien au-dela.
fn item_zone(off: Vec2, view: Vec2) -> f32 {
    let far = (off.abs() / (view * 0.5 / ZOOMS[0])).max_element();
    ((ITEM_ZONE - far) / 0.05).clamp(0.0, 1.0)
}

const ITEM_ZONE: f32 = 1.2;

impl Game {
    /// Fleche d'indication (sprite de la police d'A Link to the Past) au bord de l'ecran, tournee d'un
    /// quart de tour vers la direction dominante (pixels nets), teintee, qui avance et recule un peu.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn edge_arrow(&self, ctx: &Ctx, list: &mut DrawList, over: &[(Vec2, Vec2)], c: Vec2, d: Vec2, color: Color, blink: bool) {
        let card = if d.x.abs() >= d.y.abs() { Vec2::new(d.x.signum(), 0.0) } else { Vec2::new(0.0, d.y.signum()) };
        let rot = card.y.atan2(card.x);
        let push = (3.0 * (ctx.real_time as f32 * 5.0).sin().abs()).round();
        let at = (c + card * push).round();
        let a = if blink && (ctx.real_time * 3.0).fract() >= 0.65 { 0.65 } else { 1.0 };
        let a = a * Self::ui_veil(over, at);
        let pr = Params { rot, ..Default::default() };
        // contour sombre puis fleche agrandie et teintee : visible sur tous les decors
        for o in [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0)] {
            list.frame(ctx.atlas.frame(self.vis.ui_arrow, 0.0), at + o * 2.0, &pr.scale(Vec2::splat(2.0)).color([0.0, 0.0, 0.0, 0.7 * a]));
        }
        list.frame(ctx.atlas.frame(self.vis.ui_arrow, 0.0), at, &pr.scale(Vec2::splat(2.0)).color(with_alpha(color, a)));
    }

    /// Point du monde -> pixels d'interface (camera au centre, zoom compris).
    pub(crate) fn to_ui(&self, p: Vec2, cam: Vec2, view: Vec2) -> Vec2 {
        (p - cam) * self.view_zoom + view * 0.5
    }

    /// Zoom en partie : la touche Zoom (E / R, Options > Commandes) rapproche, Q / L eloigne, la loupe
    /// tactile passe au niveau suivant (en boucle), la molette rapproche ou eloigne ; la vue glisse vers
    /// le niveau choisi (garde dans les reglages).
    pub(super) fn update_zoom(&mut self, ctx: &mut Ctx, dt: f32) {
        let n = ZOOMS.len() as u8;
        let tap = std::mem::take(&mut self.touch.zoom);
        let mut level = self.settings.zoom.min(n - 1);
        if matches!(self.state, State::Playing) {
            if tap {
                level = (level + 1) % n;
            }
            if ctx.input.action_pressed(&self.bindings, "zoom") {
                level = (level + 1).min(n - 1);
            }
            if ctx.input.action_pressed(&self.bindings, "zoom_out") {
                level = level.saturating_sub(1);
            }
            // le glisser tactile emule aussi la molette (menus) : seule la vraie molette zoome
            if ctx.input.last_device == Device::Mouse {
                self.zoom_wheel += ctx.input.wheel();
                if self.zoom_wheel.abs() >= 1.0 {
                    level = if self.zoom_wheel > 0.0 { (level + 1).min(n - 1) } else { level.saturating_sub(1) };
                    self.zoom_wheel = 0.0;
                }
            }
        } else {
            self.zoom_wheel = 0.0;
        }
        if level != self.settings.zoom {
            self.settings.zoom = level;
            self.settings.save(&ctx.root);
        }
        let target = ZOOMS[level as usize];
        self.zoom += (target - self.zoom) * (1.0 - (-dt * 10.0).exp());
        let tile = 16.0 * ctx.scale as f32;
        self.view_zoom = (self.zoom * tile).round() / tile;
    }

    /// Point du bord de l'ecran vers une cible hors champ (None si elle est visible). Les fleches passent
    /// par-dessus l'interface, en transparence (`ui_veil`).
    pub(super) fn edge_point(view: Vec2, ui: Vec2) -> Option<(Vec2, Vec2)> {
        if ui.x >= 0.0 && ui.y >= 0.0 && ui.x <= view.x && ui.y <= view.y {
            return None;
        }
        let m = 22.0;
        let c = Vec2::new(ui.x.clamp(m, view.x - m), ui.y.clamp(m, view.y - m));
        Some((c, (ui - c).normalize_or_zero()))
    }

    /// Rectangles (min, max) des elements d'interface dessines depuis l'instance `from` (HUD).
    pub(super) fn ui_rects(list: &DrawList, from: usize) -> Vec<(Vec2, Vec2)> {
        list.instances[from..]
            .iter()
            .filter(|i| i.color[3] >= 0.25)
            .map(|i| {
                let size = Vec2::new(i.uv[2] * i.scale[0], i.uv[3] * i.scale[1]).abs();
                let min = Vec2::from(i.pos) - Vec2::from(i.pivot) * Vec2::from(i.scale).abs();
                (min, min + size)
            })
            .filter(|(a, b)| b.x > a.x && b.y > a.y)
            .collect()
    }

    /// Opacite d'une fleche centree en `c` : transparente quand elle passe sur un element d'interface.
    pub(super) fn ui_veil(over: &[(Vec2, Vec2)], c: Vec2) -> f32 {
        let (lo, hi) = (c - Vec2::splat(9.0), c + Vec2::splat(9.0));
        if over.iter().any(|(a, b)| lo.x < b.x && hi.x > a.x && lo.y < b.y && hi.y > a.y) {
            0.35
        } else {
            1.0
        }
    }

    /// Fleche vers la porte de sortie quand elle est hors champ.
    pub(super) fn draw_portal_arrow(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let Some(at) = self.world.portal else { return };
        let Some((c, d)) = Self::edge_point(ctx.view, self.to_ui(at, cam, ctx.view)) else { return };
        let white = self.vis.white;
        let v = Self::ui_veil(over, c);
        list.set(Space::Ui, Blend::Alpha);
        let pulse = 0.7 + 0.3 * (ctx.real_time as f32 * 5.0).sin();
        list.rect(&white, (c - Vec2::splat(4.0)).round(), Vec2::splat(8.0), [0.55, 1.0, 0.6, 0.8 * pulse * v]);
        for s in 0..5 {
            let q = c + d * (8.0 + s as f32);
            let ww = (5 - s) as f32;
            list.rect(&white, (q - Vec2::splat(ww * 0.5)).round(), Vec2::splat(ww), [0.75, 1.0, 0.75, 0.95 * v]);
        }
    }

    /// Fleches au bord de l'ecran vers ce qui est hors champ : champion, Pikit voleur, Bob-omb, coffres.
    pub(super) fn draw_chest_markers(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let view = ctx.view;
        let pk = &self.world.pickups;
        list.set(Space::Ui, Blend::Alpha);
        let h = &self.world.horde;
        let font = ctx.atlas.font("main");
        let blink = (ctx.real_time * 3.0).fract() < 0.65;
        if let (Some(e), Some(cp)) = (self.world.encounter.as_ref(), self.world.champion_pos()) {
            let ui = self.to_ui(cp, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, CHAMPION, true),
                None if !e.engaged => {
                    let s = format!("{}s", e.t.ceil() as i32);
                    crate::hud::text(list, font, &s, ui + Vec2::new(0.0, 11.0 * self.view_zoom - 3.0), 1.0, with_alpha(CHAMPION, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
                None => {}
            }
        }
        if let (Some(th), Some(tp)) = (self.world.thief.as_ref(), self.world.thief_pos()) {
            let ui = self.to_ui(tp, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, THIEF, true),
                None => {
                    let s = match th.stolen {
                        0 => format!("{}s", th.t.ceil() as i32),
                        n => format!("{}s  -{n}", th.t.ceil() as i32),
                    };
                    crate::hud::text(list, font, &s, ui + Vec2::new(0.0, 11.0 * self.view_zoom - 3.0), 1.0, with_alpha(THIEF, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
            }
        }
        if let Some(bk) = self.world.bomb_kind {
            for i in 0..h.len() {
                if h.kind[i] == bk {
                    if let Some((c, d)) = Self::edge_point(view, self.to_ui(h.pos[i], cam, view)) {
                        self.edge_arrow(ctx, list, over, c, d, rgb(255, 140, 90), true);
                    }
                }
            }
        }
        // caverne du Mad Batter (secondes avant sa fermeture), puis le Chain Chomp qui en est sorti
        if let Some(c) = &self.world.cave {
            let ui = self.to_ui(c.pos, cam, view);
            let hue = crate::cave::tint(self.world.map.den());
            match Self::edge_point(view, ui) {
                Some((p, d)) => self.edge_arrow(ctx, list, over, p, d, hue, true),
                None => {
                    let s = format!("{}s", self.world.cave_left().ceil() as i32);
                    let off = Vec2::new(0.0, 18.0 * self.view_zoom);
                    crate::hud::text(list, font, &s, ui + off, 1.0, with_alpha(hue, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
            }
        }
        if let Some((c, d)) = self.world.chomp_pos().and_then(|p| Self::edge_point(view, self.to_ui(p, cam, view))) {
            self.edge_arrow(ctx, list, over, c, d, crate::cave::CHOMP, true);
        }
        // mini-boss : fleche ; en vue, secondes avant son depart
        if let Some(p) = self.world.guest_seen(1.0).filter(|_| self.world.guest.is_some_and(|k| k.phase != sim::guest::Phase::Leave)) {
            let ui = self.to_ui(p, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, crate::guests::color(self.world.guest_def.who, ctx.real_time as f32), true),
                None => {
                    let col = crate::guests::color(self.world.guest_def.who, ctx.real_time as f32);
                    let s = format!("{}s", self.world.guest_left().max(0.0).ceil() as i32);
                    let ground = self.world.guest_pos().map_or(ui, |g| self.to_ui(g, cam, view));
                    let low = if self.world.guest_def.who == sim::guest::Who::Guardian { 26.0 } else { 12.0 };
                    let off = Vec2::new(0.0, low * self.view_zoom - 3.0);
                    crate::hud::text(list, font, &s, ground + off, 1.0, with_alpha(col, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
            }
        }
        // Hyu : fleche, puis secondes avant son depart
        if let Some(p) = self.world.hyu_pos() {
            let ui = self.to_ui(p, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, HYU, true),
                None => {
                    // Boss Rush : il ne part pas, pas de compte a rebours
                    if let Some(left) = self.world.hyu_left() {
                        let s = format!("{}s", left.ceil() as i32);
                        let off = Vec2::new(0.0, 12.0 * self.view_zoom - 3.0);
                        crate::hud::text(list, font, &s, ui + off, 1.0, with_alpha(HYU, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                    }
                }
            }
        }
        for i in 0..pk.len() {
            if pk.kind[i].is_chest() {
                if let Some((c, d)) = Self::edge_point(view, self.to_ui(pk.pos[i], cam, view)) {
                    self.edge_arrow(ctx, list, over, c, d, GOLD, false);
                }
            }
        }
    }

    /// 1.5.3 : objets rares hors champ (surtout quand le joueur a zoome) : une pastille au bord de l'ecran, avec le dessin et la
    /// couleur de l'objet, et une pointe vers lui (pas la petite fee du Grand Envol, qui ne vaut qu'un coeur). Seulement pres du heros (`item_zone`), en fondu a la limite.
    pub(super) fn draw_item_markers(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let (view, white, pk) = (ctx.view, &self.vis.white, &self.world.pickups);
        list.set(Space::Ui, Blend::Alpha);
        let mut placed: Vec<Vec2> = Vec::new();
        for i in (0..pk.len()).filter(|&i| pk.kind[i].is_special() && pk.value[i] == 0) {
            let near = item_zone(pk.pos[i] - self.world.player.pos, view);
            let Some((mut c, _)) = Self::edge_point(view, self.to_ui(pk.pos[i], cam, view)).filter(|_| near > 0.0) else { continue };
            c = c.round();
            // deux objets du meme cote : cote a cote le long du bord
            let side = c.x <= 22.0 || c.x >= view.x - 22.0;
            let step = if side { Vec2::new(0.0, if c.y < view.y * 0.5 { 26.0 } else { -26.0 }) } else { Vec2::new(if c.x < view.x * 0.5 { 26.0 } else { -26.0 }, 0.0) };
            while placed.iter().any(|q| (*q - c).abs().max_element() < 26.0) {
                c += step;
            }
            placed.push(c);
            let (anim, col) = special_look(&self.vis, pk.kind[i]);
            let a = near * Self::ui_veil(over, c);
            let d = self.to_ui(pk.pos[i], cam, view) - c;
            let d = if d.x.abs() >= d.y.abs() { Vec2::new(d.x.signum(), 0.0) } else { Vec2::new(0.0, d.y.signum()) };
            // pointe : avance et recule un peu, comme les autres fleches
            let push = (2.0 * (ctx.real_time as f32 * 5.0).sin().abs()).round();
            for (grow, color) in [(1.0, [0.0, 0.0, 0.0, 0.85 * a]), (0.0, [col[0], col[1], col[2], a])] {
                for s in 0..(6 + grow as i32) {
                    let (from, half) = (10.0 + push + s as f32, 6.0 - s as f32 + grow);
                    let (p, q) = (c + d * from - d.perp().abs() * half, c + d * (from + 1.0) + d.perp().abs() * half);
                    list.rect(white, p.min(q), (q - p).abs(), color);
                }
            }
            crate::touch::disc(list, white, c, 12.0, [0.0, 0.0, 0.0, 0.85 * a]);
            crate::touch::disc(list, white, c, 11.0, [col[0], col[1], col[2], a]);
            crate::touch::disc(list, white, c, 9.0, [0.09, 0.07, 0.16, a]);
            let f = ctx.atlas.frame(anim, self.world.time);
            let k = (14.0 / f.w.max(f.h) as f32).min(1.0);
            let pr = Params::default().scale(Vec2::splat(k)).color([1.0, 1.0, 1.0, a]);
            let (lo, hi) = Self::frame_box(f, &pr);
            list.frame(f, (c - (lo + hi) * 0.5).round(), &pr);
        }
    }

    /// Boite (min, max) d'un dessin pose en (0, 0).
    fn frame_box(f: &assetkit::meta::Frame, p: &Params) -> (Vec2, Vec2) {
        let i = engine::draw::instance(f, Vec2::ZERO, p);
        let size = Vec2::new(i.uv[2] * i.scale[0], i.uv[3] * i.scale[1]).abs();
        let min = Vec2::from(i.pos) - Vec2::from(i.pivot) * Vec2::from(i.scale).abs();
        (min, min + size)
    }

    /// Resurrection (fee, ou allie en coop) : voile sombre, la fee (ou un coeur) tourne au centre
    /// dans un halo, des lueurs la rejoignent, etincelles qui montent, texte en grand. `t` : 0 -> `REVIVE_FX`.
    pub(super) fn draw_revive(&self, ctx: &Ctx, list: &mut DrawList, t: f32, fairy: bool, msg: &str) {
        use crate::fortune::{disc, h, ring};
        let view = ctx.view;
        let white = &self.vis.white;
        let c = (view * 0.5 - Vec2::new(0.0, 16.0)).round();
        let col = if fairy { rgb(255, 170, 230) } else { rgb(150, 240, 150) };
        // entree et sortie en fondu
        let a = (t / 0.2).min(1.0) * ((REVIVE_FX - t) / 0.35).clamp(0.0, 1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.rect(white, Vec2::ZERO, view, [0.06, 0.02, 0.1, 0.6 * a]);
        list.set(Space::Ui, Blend::Add);
        let pulse = 0.5 + 0.5 * (t * 9.0).sin();
        for (r, al) in [(70.0, 0.1), (48.0, 0.16), (30.0, 0.26)] {
            disc(list, &self.vis, c, r * (0.9 + 0.1 * pulse), with_alpha(col, al * a));
        }
        // la vie revient : des lueurs le rejoignent, coeurs ou feuilles s'envolent
        crate::flourish::comets(list, ctx, c, view.x * 0.42, t + 0.6, 80, a, |k| if k % 3 == 0 { WHITE } else { col });
        crate::flourish::fall(list, ctx, if fairy { "heart_small" } else { "fx_bush_break" }, view.y, t + 1.5, if fairy { 26 } else { 9 }, -120.0, if fairy { 3.0 } else { 2.0 }, 0.9 * a);
        list.set(Space::Ui, Blend::Add);
        // ondes qui partent du centre, une toutes les 0,5 s
        for k in 0..4 {
            let q = (t - k as f32 * 0.5) / 0.9;
            if (0.0..1.0).contains(&q) {
                ring(list, &self.vis, c, 10.0 + 170.0 * q, with_alpha(col, 0.7 * (1.0 - q) * a));
            }
        }
        // etincelles qui montent sur tout l'ecran
        for i in 0..60u32 {
            let x = h(i) * view.x;
            let sp = 40.0 + 80.0 * h(i + 99);
            let y = view.y - ((t * sp + h(i + 7) * view.y) % (view.y + 20.0));
            let tw = 0.5 + 0.5 * (t * 8.0 + i as f32).sin();
            list.rect(white, Vec2::new(x, y).round(), Vec2::splat(2.0), with_alpha(col, 0.8 * tw * a));
        }
        list.set(Space::Ui, Blend::Alpha);
        // la fee tourne autour du centre en laissant une trainee ; un coeur qui bat pour un allie
        let rt = ctx.real_time as f32;
        if fairy {
            let f = ctx.atlas.frame(self.vis.specials[1], rt);
            let at = |dt: f32| {
                let ang = (t - dt) * 4.0;
                c + Vec2::new(ang.cos() * 44.0, ang.sin() * 16.0)
            };
            list.set(Space::Ui, Blend::Add);
            for j in 1..16 {
                list.rect(white, at(j as f32 * 0.03).round(), Vec2::splat(3.0), with_alpha(col, a * (1.0 - j as f32 / 16.0)));
            }
            list.set(Space::Ui, Blend::Alpha);
            list.frame(f, at(0.0).round(), &Params::default().scale(Vec2::splat(3.0)).color([1.0, 1.0, 1.0, a]));
        } else {
            let f = ctx.atlas.frame(self.vis.heart_small, 0.0);
            let s = if pulse > 0.7 { 6.0 } else { 5.0 };
            list.frame(f, c, &Params::default().scale(Vec2::splat(s)).color([1.0, 1.0, 1.0, a]));
        }
        let main = ctx.atlas.font("main");
        let size = crate::hud::title_scale(main, msg, view.x, 3.0);
        crate::hud::text(list, main, msg, Vec2::new(view.x * 0.5, c.y + 56.0), size, with_alpha(col, a), engine::draw::Align::Center);
    }

    /// Fin d'un replay : qui jouait, sous le menu.
    fn draw_watched(&self, ctx: &Ctx, list: &mut DrawList) {
        if let Some(b) = &self.watch_back {
            let s = format!("{} {}", self.lang.get("ui.replay"), b.name);
            crate::hud::text(list, ctx.atlas.font("main"), &s, Vec2::new(ctx.view.x * 0.5, ctx.view.y - 18.0), 1.0, GOLD, engine::draw::Align::Center);
        }
    }

    /// Ecran de victoire (Boss Rush : son chrono), avec les degats de chaque arme.
    fn draw_end(&self, ctx: &Ctx, list: &mut DrawList, t: f32, sel: usize, items: &[&str], notes: &[String]) {
        let (view, lang) = (ctx.view, &self.lang);
        if let Some(e) = &self.rush_end {
            let bosses: Vec<_> = self.content.maps[stages::RUSH].rush.iter().map(|s| self.boss_parts(&ctx.atlas, &s.boss.enemy)).collect();
            crate::rush::draw(list, ctx, lang, e, &bosses, t, sel, items, notes);
            if t > crate::rush::LOCK {
                let y = stages::victory_y(view, items.len(), 0) - 2.0;
                crate::damage::draw(list, ctx, &self.world, &self.vis, lang, crate::damage::corner, y, 2, 1.0);
            }
        } else {
            let banked = self.watch.is_none().then_some(self.last_banked);
            stages::draw_victory(list, ctx, &self.world, lang, t, sel, items, banked, self.last_score, self.last_parts.as_ref(), notes);
            crate::damage::draw(list, ctx, &self.world, &self.vis, lang, crate::damage::side, (view.y * 0.16).round() + 56.0, 1, (t / 0.6).min(1.0));
        }
        self.draw_watched(ctx, list);
    }

    /// Reliques gagnees par la partie, pour les ecrans de fin et la clairiere de l'arbre Mojo.
    pub(super) fn relics_line(&self) -> Option<String> {
        let relics: Vec<String> = self.last_relics.iter().map(|id| crate::hud::hl(self.lang.get(&format!("relic.{id}.name")))).collect();
        let key = if relics.len() > 1 { "ui.relics_found" } else { "ui.relic_found" };
        (!relics.is_empty()).then(|| self.lang.get(key).replace("{s}", &relics.join(", ")))
    }

    /// Fond des menus qui menent a une partie : l'ecran titre du jeu ou, depuis le DLC, la foret de The Minish Cap.
    fn draw_menu_back(&self, ctx: &Ctx, list: &mut DrawList) {
        if self.dlc {
            crate::mctitle::draw_still(list, ctx, &self.mc_title);
        } else {
            title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
        }
    }

    pub(super) fn draw_overlays(&self, ctx: &Ctx, list: &mut DrawList) {
        let view = ctx.view;
        let white = &self.vis.white;
        list.set(Space::Ui, Blend::Alpha);
        if let Some((t, fairy, msg)) = &self.revive_fx {
            self.draw_revive(ctx, list, *t, *fairy, msg);
            list.set(Space::Ui, Blend::Alpha);
        }
        let (c, t, d) = self.juice.flash;
        if t > 0.0 {
            list.rect(white, Vec2::ZERO, view, with_alpha(c, t / d));
        }
        let lang = &self.lang;
        match &self.state {
            State::Title { .. } | State::DlcTitle { .. } | State::Modes { .. } | State::Glade | State::About { .. } | State::Changelog { .. } => {}
            State::GanonDeath { t, pos } => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let at = self.to_ui(*pos - Vec2::new(0.0, 16.0), cam, ctx.view);
                if self.world.map.dlc > 0 {
                    vaatiend::draw(list, ctx, lang, &self.vaati_end, at, *t);
                } else {
                    ending::draw_death(list, ctx, lang, &self.vis.white, at, *t, self.world.map.cast);
                }
            }
            State::Credits { .. } | State::Offering { .. } | State::Carp { .. } | State::WorldRec { .. } | State::Prestige { .. } => {}
            State::Arrival { t } => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let at = self.to_ui(self.world.player.pos, cam, ctx.view);
                // arme vraiment portee : la sienne, celle que le joueur lui a donnee, ou celle du stage
                let first = self.world.weapons.first().map(|s| s.id as usize);
                let weapon = first.map(|i| lang.get(&format!("weapon.{}.name", self.content.weapon_ids[i])).to_string()).unwrap_or_default();
                let weapon_icon = first.and_then(|i| ctx.atlas.find(&self.content.weapons[i].icon, "0"));
                let v = crate::arrival::View {
                    t: *t,
                    at,
                    zoom: self.view_zoom,
                    stage: &stages::stage_name(lang, &self.world.map_id),
                    hero: &chars::name(lang, &self.opts.character),
                    weapon: &weapon,
                    weapon_icon,
                };
                crate::arrival::draw(list, ctx, &self.vis.white, &v);
            }
            State::Chance { t, sel } => {
                if let (Some(roll), Some((seal, draw))) = (&self.chance_roll, self.chance()) {
                    let v = crate::chance_roll::View {
                        lang,
                        icon: ctx.atlas.find(&seal.icon, "0"),
                        rupee: Some(self.vis.icon_rupees),
                        good: &seal.good,
                        bad: &seal.bad,
                        draw,
                        rules: &self.content.rules,
                        base: self.bonus_without(&draw),
                        roll,
                        rupees: self.profile.rupees,
                        t: *t,
                        sel: *sel,
                    };
                    crate::chance_roll::draw(list, ctx, &self.vis.white, &v);
                }
            }
            State::Fairy { talk, page, t, ask } => {
                let white = self.vis.white;
                fairy_tip::draw(list, ctx, lang, *talk, &self.fairy_fill(ctx), &white, *page, *t, *ask);
            }
            State::Paused { sel } => {
                let top = self.hud.left_bottom(ctx.view, &self.world) + 4.0;
                menus::draw_pause(list, ctx, &self.vis, lang, *sel, &self.world, top, &self.profile.evolutions, self.fallback, &self.active_relics());
            }
            State::QuitAsk { item, sel } => menus::draw_quit_ask(list, ctx, &self.vis, lang, *item, *sel, self.quest_quit_ask()),
            State::QuestTaken { t } => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let foot = self.to_ui(self.world.player.pos, cam, ctx.view);
                crate::glade::draw_taken(list, ctx, &self.vis, foot, *t, self.view_zoom);
            }
            State::Options { sel, .. } => menus::draw_options(list, ctx, &self.vis, lang, *sel, &self.opt_values(ctx)),
            State::LevelUp { offers, sel, t } => menus::draw_levelup(list, ctx, &self.world, &self.vis, lang, offers, *sel, *t),
            State::Chest { reward, big, t } => crate::chest::draw(list, ctx, &self.world, &self.vis, lang, reward, *big, *t),
            State::EvoChoice { options, sel, t, .. } => menus::draw_evo_choice(list, ctx, &self.world, &self.vis, lang, None, options, *sel, *t),
            State::Unlocks { items, t, .. } => menus::draw_unlocks(list, ctx, &self.content, &self.vis, lang, items, *t),
            State::Reward { offers, sel, t } => {
                let infos: Vec<_> = offers.iter().map(|&o| reward::info(&self.world, &self.vis, &ctx.atlas, lang, &self.meta, o)).collect();
                // chaque genre de butin a sa couleur : benediction (bleu ciel), special (orange) ; la
                // relique a deja son or (gardee apres la partie)
                let themes: Vec<_> = offers
                    .iter()
                    .map(|o| match o {
                        reward::Reward::Blessing(..) => rgb(120, 200, 255),
                        reward::Reward::Boost { .. } => rgb(255, 150, 60),
                        reward::Reward::Relic(_) => CHAMPION,
                    })
                    .collect();
                menus::draw_cards_themed(list, ctx, &self.world, &self.vis, lang, (lang.get("ui.reward.title"), lang.get("ui.reward.sub"), CHAMPION), &infos, *sel, *t, CHAMPION, &themes);
            }
            State::Fortune { phase, sel, t } => self.draw_fortune(ctx, list, phase, *sel, *t),
            State::Witch { sel, t } => self.draw_witch(ctx, list, *sel, *t),
            State::Morshu { sel, t } => self.draw_morshu(ctx, list, *sel, *t),
            State::Merchant { sel, t, warn } => self.draw_merchant(ctx, list, *sel, *t, *warn),
            State::Swap { t, old, new, .. } => self.draw_swap(ctx, list, *t, *old, *new),
            State::Dying(t) => {
                let a = (t / 1.8).min(1.0) * 0.55;
                list.rect(white, Vec2::ZERO, view, [0.25, 0.0, 0.0, a]);
            }
            State::ChanceReveal { t } => {
                if let Some((s, got)) = self.chance() {
                    daily_intro::draw_chance(list, ctx, lang, s, got, *t);
                }
            }
            State::DailyIntro { t, sel, .. } => {
                if let Some(d) = &self.daily {
                    daily_intro::draw(list, ctx, lang, &self.content, &self.meta, &d.rules, &self.opts.character, &self.world.map_id, *t, *sel);
                }
            }
            State::Present { t, who } => {
                if let Some((card, more)) = self.present_card(ctx, *who) {
                    present::draw_card(list, ctx, lang, &card, lang.get(if more { "ui.continue" } else { "ui.present.go" }), *t);
                }
            }
            State::Dead { t, sel } => {
                let items = if self.watch.is_some() { &menus::WATCH_END } else { &menus::DEAD_ITEMS };
                let banked = self.watch.is_none().then_some(self.last_banked);
                let trophies = if self.watch.is_some() { &[] } else { self.last_trophies.as_slice() };
                menus::draw_dead(list, ctx, &self.world, &self.vis, lang, *t, *sel, self.last_score, trophies, self.last_parts.as_ref(), banked, items);
                crate::damage::draw(list, ctx, &self.world, &self.vis, lang, crate::damage::side, (view.y * 0.16).round() + 52.0, 1, 1.0);
                self.draw_watched(ctx, list);
            }
            State::Victory { t, .. } if *t < 0.0 => {
                if let Some(id) = &self.caught {
                    chars::draw_capture(list, ctx, lang, &self.content, id, *t + chars::CAPTURE_LEN);
                }
            }
            State::Victory { t, sel } => {
                let items = self.victory_items();
                let mut notes = Vec::new();
                if self.watch.is_some() {
                    return self.draw_end(ctx, list, *t, *sel, &items, &notes);
                }
                if self.curtains_up {
                    notes.push(lang.get("ui.curtains").to_string());
                }
                if let Some(id) = &self.last_unlocked {
                    notes.push(lang.get("ui.new_stage").replace("{s}", &crate::hud::hl_new(&stages::stage_name(lang, id))));
                }
                if let Some(k) = self.last_aura {
                    notes.push(lang.get("ui.new_aura").replace("{s}", &crate::hud::hl_new(&crate::aura::name(lang, k))));
                }
                notes.extend(self.last_modes.iter().map(|k| lang.get("ui.new_mode").replace("{s}", &crate::hud::hl_new(lang.get(k)))));
                // une ligne par sorte de deblocage : la liste reste courte meme apres une grosse partie
                notes.extend(self.relics_line());
                let mut new_chars: Vec<String> = self.last_chars.iter().take(5).map(|id| crate::hud::hl_new(&chars::name(lang, id))).collect();
                if self.last_chars.len() > 5 {
                    new_chars.push(format!("+{}", self.last_chars.len() - 5));
                }
                if !new_chars.is_empty() {
                    let key = if new_chars.len() > 1 { "ui.new_characters" } else { "ui.new_character" };
                    notes.push(lang.get(key).replace("{s}", &new_chars.join(", ")));
                }
                notes.extend(crate::trophies::line(lang, &self.last_trophies, 4));
                self.draw_end(ctx, list, *t, *sel, &items, &notes);
            }
            State::CharSelect { .. }
            | State::CharFind { .. }
            | State::SetFind { .. }
            | State::Custom { .. }
            | State::AuraParty { .. }
            | State::SkinBuy { .. }
            | State::DailyDress { .. }
            | State::StageSelect { .. }
            | State::Shop { .. }
            | State::Prep { .. }
            | State::Records { .. }
            | State::Players { .. }
            | State::DeleteAsk { .. }
            | State::Words { .. }
            | State::NameEntry { .. }
            | State::Avatars { .. }
            | State::PrestigeAsk { .. }
            | State::Shelter { .. }
            | State::ShelterScene { .. }
            | State::Gallery { .. }
            | State::Coop { .. }
            | State::Lobby { .. }
            | State::Scores { .. } => {}
            State::Controls { .. } => self.draw_hub(ctx, list),
            State::Playing => {
                match (&self.watch, &self.watch_back) {
                    (Some(w), Some(b)) => crate::replayui::draw(list, ctx, lang, white, w, &b.name),
                    _ => self.touch.draw(list, ctx, lang, self.world.player.auto_attack, false),
                }
                let p = &self.world.player;
                if p.alive && p.hp < p.max_hp * 0.3 {
                    let beat = 0.5 + 0.5 * (ctx.real_time as f32 * 6.0).sin();
                    let a = 0.16 + 0.14 * beat;
                    for k in 0..6 {
                        let th = 3.0;
                        let o = k as f32 * th;
                        let c = [0.85, 0.05, 0.05, a * (1.0 - k as f32 / 6.0)];
                        list.rect(white, Vec2::new(o, o), Vec2::new(view.x - 2.0 * o, th), c);
                        list.rect(white, Vec2::new(o, view.y - o - th), Vec2::new(view.x - 2.0 * o, th), c);
                        list.rect(white, Vec2::new(o, o + th), Vec2::new(th, view.y - 2.0 * o - 2.0 * th), c);
                        list.rect(white, Vec2::new(view.x - o - th, o + th), Vec2::new(th, view.y - 2.0 * o - 2.0 * th), c);
                    }
                }
            }
        }
        if self.debug {
            let fr = ctx.atlas.font("main");
            let s = &ctx.stats;
            let w = &self.world;
            let lines = [
                format!("{:.0} ips  image {:.2} ms", s.fps, s.frame_ms),
                format!("sim {:.2} ms  dessin {:.2} ms  rendu {:.2} ms", s.tick_ms, s.draw_ms, s.render_ms),
                format!("ennemis {}  objets {}  sprites {}", w.horde.len(), w.pickups.len(), s.instances),
                format!("projectiles {}  zones {}  tirs {}", w.projectiles.len(), w.zones.len(), w.shots.len()),
                format!("ralentis {} accordes, {} refuses", self.director.stats.0, self.director.stats.1),
                format!("x{}  vue {}x{}  {}", ctx.scale, view.x as u32, view.y as u32, if ctx.vsync { "synchro" } else { "libre" }),
                ctx.gpu.clone(),
            ];
            let y0 = view.y - 14.0 * lines.len() as f32 - 30.0;
            list.rect(white, Vec2::new(view.x - 260.0, y0 - 3.0), Vec2::new(256.0, 14.0 * lines.len() as f32 + 4.0), [0.0, 0.0, 0.0, 0.55]);
            for (k, l) in lines.iter().enumerate() {
                list.text(fr, l, Vec2::new(view.x - 256.0, y0 + k as f32 * 14.0), rgb(200, 255, 200), engine::draw::Align::Left);
            }
        }
    }

    /// Curseur de la souris : l'Epee de legende, pointe en haut a gauche (point actif). Cache quand on
    /// joue au clavier ou a la manette.
    pub(super) fn draw_cursor(&self, ctx: &Ctx, list: &mut DrawList) {
        let i = &ctx.input;
        if i.last_device != Device::Mouse || !i.mouse_inside || !i.focused || self.hide_cursor {
            return;
        }
        let m = ctx.mouse_ui().round();
        list.set(Space::Ui, Blend::Alpha);
        let t = ctx.real_time as f32;
        let f = ctx.atlas.frame(self.vis.cursor, t);
        // ombre puis epee
        list.frame(f, m + Vec2::new(1.0, 1.0), &Params::default().color([0.0, 0.0, 0.0, 0.45]));
        list.frame(f, m, &Params::default());
    }

    /// Champion vaincu : colonne de lumiere sur le cadavre, etincelles qui tournent en montant, anneau qui
    /// se resserre (meme hors champ : rien a l'ecran ne la montre alors).
    pub(super) fn draw_reward_fx(&self, list: &mut DrawList) {
        let Some((pos, t, _)) = self.reward_fx else { return };
        let white = &self.vis.white;
        let u = (t / REWARD_FX).clamp(0.0, 1.0);
        // monte vite, tient, puis s'efface juste avant le menu
        let a = (u / 0.15).min(1.0) * (1.0 - ((u - 0.75) / 0.25).clamp(0.0, 1.0));
        list.set(Space::World, Blend::Add);
        let h = 120.0 * (u / 0.25).min(1.0);
        for (w, k) in [(18.0f32, 0.18), (10.0, 0.3), (4.0, 0.6)] {
            list.rect(white, (pos - Vec2::new(w * 0.5, h)).round(), Vec2::new(w, h), with_alpha(CHAMPION, k * a));
        }
        // anneau qui se resserre sur le cadavre
        let r = 48.0 * (1.0 - u) + 6.0;
        for s in 0..16 {
            let ang = s as f32 / 16.0 * std::f32::consts::TAU + t * 2.0;
            let q = pos + Vec2::new(ang.cos() * r, ang.sin() * r * 0.5);
            list.rect(white, (q - Vec2::splat(1.5)).round(), Vec2::splat(3.0), with_alpha(CHAMPION, 0.8 * a));
        }
        // etincelles en spirale qui montent le long de la colonne
        for s in 0..8 {
            let k = s as f32 / 8.0;
            let v = (u * 1.6 + k).fract();
            let ang = k * std::f32::consts::TAU + t * 6.0;
            let q = pos + Vec2::new(ang.cos() * (14.0 - 8.0 * v), -v * 90.0 + ang.sin() * 4.0);
            list.rect(white, (q - Vec2::splat(1.5)).round(), Vec2::splat(3.0), with_alpha(WHITE, 0.95 * a * (1.0 - v)));
            list.rect(white, (q - Vec2::splat(3.0)).round(), Vec2::splat(6.0), with_alpha(CHAMPION, 0.35 * a * (1.0 - v)));
        }
        list.set(Space::World, Blend::Alpha);
    }

    pub(super) fn draw_scene(&mut self, ctx: &Ctx, alpha: f32, list: &mut DrawList) -> Frame {
        if let State::Offering { tier, t, before, price, .. } = self.state {
            let title = self.meta.titles.get(tier as usize + 2).map(|x| self.lang.get(&format!("title.{}", x.id)).to_string()).unwrap_or_default();
            let name = shop::titled_name(tier + 3 + (self.profile.prestige << 4), &self.profile.name);
            offering::draw(list, ctx, &self.lang, &self.vis.white, &name, &title, tier, t, before, price);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if let (State::WorldRec { t }, Some(r)) = (&self.state, self.world_rec.front()) {
            let hero = self.content.characters.get(&self.opts.character).and_then(|d| ctx.atlas.find(&d.sprite, "walk_down"));
            crate::worldrec::draw(list, ctx, &self.lang, r, hero, *t);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if let (State::Prestige { t }, Some(lost)) = (&self.state, &self.prestige_fx) {
            let (back, logo) = prestige::clock(*t);
            if prestige::backdrop(lost.level, *t) {
                (self.title_vis.intro, self.title_vis.champion) = (logo, None);
                let since = prestige::party(lost.level, *t).then_some(*t - prestige::PARTY);
                // quatrieme : la lune de sang au lieu du soleil
                (self.title_vis.sun, self.title_vis.gloom) = if lost.level > 3 { (None, since) } else { (since, None) };
                self.title_vis.dark = false;
                title::draw_backdrop(list, ctx, &self.title_vis, back);
                (self.title_vis.sun, self.title_vis.gloom) = (None, None);
            }
            prestige::draw(list, ctx, &self.lang, &self.vis.white, lost, &self.profile.shown_name(), title::logo_at(ctx.view), *t);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if let State::Carp { t, .. } = self.state {
            let price = chars::for_sale(&self.content, true).into_iter().find(|c| c.0 == crate::carp::ID).map_or(0, |c| c.1);
            let stats = self.content.characters.get(crate::carp::ID).map(|d| chars::stats_line(&self.lang, d)).unwrap_or_default();
            crate::carp::draw(list, ctx, &self.lang, &self.vis.white, t, price, &stats);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if let (State::Credits { t, scroll, wait }, Some((c, roster))) = (&self.state, &self.credits) {
            let done = *wait > 1.5;
            let pads = (ctx.input.last_device == Device::Touch).then(|| ending::pads(ctx.view, self.credits_replay, *scroll >= c.stop));
            ending::draw_credits(list, ctx, &self.lang, &self.content, roster, (&self.title_vis, self.minish_credits().then_some(&self.mc_title)), c, *t, *scroll, done, pads.as_deref());
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if self.state.in_title() {
            // introduction d'ALttP sur le logo : une fois par lancement, des que l'ecran titre est la
            if matches!(self.state, State::Title { .. }) && !self.opts.uicheck {
                self.title_since.get_or_insert(ctx.real_time);
            }
            self.title_vis.intro = self.title_since.map_or(title::DONE, |s| (ctx.real_time - s) as f32);
            // dernier stage (Ganon) gagne par ce joueur : les sept cristaux tournent autour
            let last = self.stage_ids.get(stages::LAST).and_then(|id| self.profile.stages.get(id));
            let champion = last.is_some_and(|r| r.wins > 0) || self.opts.menu.as_deref() == Some("champion");
            self.champion_since = champion.then(|| self.champion_since.unwrap_or(ctx.real_time));
            self.title_vis.champion = self.champion_since.map(|s| (ctx.real_time - s) as f32);
            self.title_vis.dark = self.profile.dark_title();
            let white = self.vis.white;
            match &self.state {
                State::Changelog { scroll } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    crate::changelog::draw(list, ctx, &self.lang, &white, *scroll, self.menu_t);
                }
                State::About { sel, toast } => {
                    title::draw_about(list, ctx, &self.title_vis, &self.lang, &white, &self.links, *sel, self.menu_t, *toast)
                }
                State::DlcTitle { t, sel } if *t >= crate::mctitle::IRIS => {
                    crate::mctitle::draw(list, ctx, &self.mc_title, &self.vis, self.lang.get("ui.back"), *sel, *t);
                }
                // la carte de The Minish Cap vient d'etre choisie : l'image se referme sur elle
                State::DlcTitle { t, .. } => {
                    self.draw_modes(ctx, list, crate::modes::MINISH);
                    crate::mctitle::draw_leave(list, &self.vis, ctx.view, crate::modes::card(ctx.view, crate::modes::MINISH), *t);
                }
                State::Modes { sel } => self.draw_modes(ctx, list, *sel),
                State::Glade => self.draw_glade(ctx, list),
                State::Title { sel } => {
                    let items = self.title_items();
                    let locked: Vec<TitleItem> = [(TitleItem::Daily, self.daily_open())].into_iter().filter(|x| !x.1).map(|x| x.0).collect();
                    let (rows, msg) = self.title_panel_rows();
                    let labels = [self.lang.get("ui.title_tab_daily"), self.lang.get("ui.title_tab_records")];
                    let age = (ctx.real_time - self.panel_anim.1) as f32;
                    // ecran titre calme : la Triforce est doree, comme apres le troisieme prestige
                    let tri = self.profile.prestige.min(if self.profile.title_calm { profiles::PRESTIGE_MAX } else { profiles::PRESTIGE_DARK });
                    let pv = title::PanelView { tab: self.title_panel, open: !self.settings.title_panel_closed, labels, rows: &rows, msg: &msg, age };
                    // recompenses du defi : elles couvrent l'ecran, le menu dessous ne se dessine que pendant les fondus
                    let covered = self.daily_party.as_ref().is_some_and(|p| (0.4..crate::dailyparty::SHOW - 0.5).contains(&((ctx.real_time - p.1) as f32)));
                    if !covered {
                        title::draw_title(list, ctx, &self.title_vis, &self.lang, &white, &items, *sel, (tri, self.prestige_ready()), self.menu_t, &locked, Some(&pv));
                    }
                    if self.title_note.1 > 0.0 {
                        title::draw_note(list, ctx, &white, &self.title_note.0, self.title_note.1);
                    }
                    if let Some((p, t0)) = &self.daily_party {
                        let l = &self.lang;
                        let line = match p.podium {
                            Some(r @ 1..=3) => l.get(&format!("ui.daily_party_{r}")),
                            _ => l.get("ui.daily_party_thanks"),
                        };
                        let hint = l.get("ui.daily_party_hint");
                        crate::dailyparty::draw(list, ctx, self.vis.icon_rupees, self.vis.shadow, p, [l.get("ui.daily_party_title"), line, hint], (ctx.real_time - t0) as f32);
                    }
                    if let Some((v, _)) = &self.build_view {
                        crate::buildview::draw(list, ctx, &self.lang, &self.content, &self.meta, &white, v, self.menu_t);
                        if self.hub_toast.1 > 0.0 {
                            crate::buildview::draw_note(list, ctx, &white, v, &self.hub_toast.0);
                        }
                    }
                }
                State::PrestigeAsk { sel, t, sure } => {
                    // decor seul : la fenetre a avale le menu
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let stake = sure.then(|| self.prestige_loss());
                    let w = prestige::window(ctx, &self.lang, self.profile.prestige, stake.as_ref());
                    let (p, s) = title::triforce_rect(ctx.view, ctx.atlas.font("main"), self.title_items().len());
                    prestige::draw_window(list, ctx, &white, &w, p + s * 0.5, self.profile.prestige, *sel, *t);
                }
                State::Shelter { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    crate::shelter::draw(list, ctx, &self.lang, &self.content, &self.shelter, *sel);
                }
                State::ShelterScene { t } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    crate::shelter::draw_scene(list, ctx, &self.lang, &self.shelter_guests(ctx), *t);
                }
                State::DeleteAsk { step, sel, t } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let (p, s) = players::layout(ctx.view).delete;
                    prestige::draw_window(list, ctx, &white, &self.delete_window(ctx, *step), p + s * 0.5, 0, *sel, *t);
                }
                State::Words { sel, shown, .. } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let copied = (self.hub_toast.1 > 0.0).then_some(self.hub_toast.0.as_str());
                    crate::words::draw(list, ctx, &self.lang, &self.profile.words, *shown, &self.profile.shown_name(), *sel, copied);
                }
                State::Fairy { talk, page, t, ask } => {
                    // decor seul : le menu revient a la fin
                    self.draw_menu_back(ctx, list);
                    fairy_tip::draw(list, ctx, &self.lang, *talk, &self.fairy_fill(ctx), &white, *page, *t, *ask);
                }
                State::Shop { .. } | State::Prep { .. } | State::Custom { .. } | State::Records { .. } | State::Controls { .. } | State::Scores { .. } => {
                    self.draw_menu_back(ctx, list);
                    self.draw_hub(ctx, list);
                    if let (State::Scores { .. }, Some((v, _))) = (&self.state, &self.build_view) {
                        crate::buildview::draw(list, ctx, &self.lang, &self.content, &self.meta, &white, v, self.menu_t);
                        if self.hub_toast.1 > 0.0 {
                            crate::buildview::draw_note(list, ctx, &white, v, &self.hub_toast.0);
                        }
                    }
                }
                State::Players { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let views: Vec<Option<players::SlotView>> = (0..profiles::SLOTS)
                        .map(|k| {
                            if k == self.profile.slot {
                                Some(players::SlotView::of(&self.content, &self.profile))
                            } else {
                                self.slots.get(k).and_then(|s| s.as_ref()).map(|p| players::SlotView::of(&self.content, p))
                            }
                        })
                        .collect();
                    let toast = if self.hub_toast.1 > 0.0 { self.hub_toast.0.as_str() } else { "" };
                    players::draw(list, ctx, &self.lang, &views, self.profile.slot, *sel, toast, self.menu_t);
                }
                State::Gallery { .. } => {
                    if let Some(room) = &self.gallery {
                        let id = if self.profile.character.is_empty() { &self.opts.character } else { &self.profile.character };
                        let skin = self.content.characters.get(id).map_or("", |d| d.sprite.as_str());
                        let hero = self.ally_vis(&ctx.atlas, id, skin);
                        let aura = crate::custom::aura(&self.profile, id);
                        gallery::draw(list, ctx, room, &self.content, &self.meta, &self.vis, &self.profile, &self.lang, (&hero, aura), self.menu_t);
                    }
                    // tactile : joystick, Esquive et Retour (1.3.1 : on restait bloque dans la galerie)
                    if self.beast.is_none() && self.card.is_none() {
                        self.touch.draw(list, ctx, &self.lang, false, true);
                    }
                    if let Some((k, t0)) = self.beast {
                        self.draw_beast(ctx, list, k, (ctx.real_time - t0) as f32);
                    }
                    if let Some((ct, k, t0)) = self.card {
                        self.draw_card(ctx, list, ct, k, (ctx.real_time - t0) as f32);
                    }
                }
                State::Coop { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_coop_menu(ctx, list, *sel);
                }
                State::Lobby { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_lobby(ctx, list, *sel);
                }
                State::Avatars { sel, .. } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    players::draw_avatars(list, ctx, &self.lang, &self.profile.shown_name(), *sel, self.profile.avatars(), self.menu_t);
                }
                State::NameEntry { purpose, text, sel } => {
                    self.draw_menu_back(ctx, list);
                    let (key, avatar) = match purpose {
                        NamePurpose::Create(k) => ("ui.name_new", self.free_avatar(*k)),
                        NamePurpose::Rename => ("ui.name_rename", self.profile.avatar),
                        NamePurpose::Setup => ("ui.name_setup", self.profile.avatar),
                        NamePurpose::Room => ("ui.coop.code", self.profile.avatar),
                        NamePurpose::Link => ("ui.cloud_join", self.profile.avatar),
                        NamePurpose::Search(_) => ("ui.search", self.profile.avatar),
                    };
                    let pad = ctx.input.last_device == Device::Gamepad;
                    let hint = match (purpose, pad) {
                        (NamePurpose::Setup, false) => "ui.name_hint_setup",
                        (NamePurpose::Setup, true) => "ui.name_hint_setup_pad",
                        (NamePurpose::Room, false) => "ui.coop.code_hint",
                        (NamePurpose::Room, true) => "ui.coop.code_hint_pad",
                        (NamePurpose::Link, _) if self.hub_toast.1 > 0.0 => "ui.words.bad",
                        (NamePurpose::Link, false) => "ui.cloud.code_hint",
                        (NamePurpose::Link, true) => "ui.name_hint_pad",
                        (NamePurpose::Search(_), _) if self.hub_toast.1 > 0.0 => "ui.search_none",
                        (NamePurpose::Search(_), false) => "ui.search_hint",
                        (_, false) => "ui.name_hint",
                        (_, true) => "ui.name_hint_pad",
                    };
                    players::draw_name(
                        list,
                        ctx,
                        &self.lang,
                        (self.lang.get(key), hint),
                        text,
                        (*sel, typed_len(purpose)),
                        Some(avatar),
                        self.menu_t,
                    );
                }
                State::CharSelect { page, sel } => {
                    self.draw_menu_back(ctx, list);
                    let ids = self.grid_ids(*page);
                    let browse = self.skin_browse.as_ref().filter(|b| ids.get(*sel) == Some(&b.0)).map(|b| b.1);
                    chars::draw_select(
                        list,
                        ctx,
                        &self.lang,
                        &self.content,
                        &self.meta,
                        &self.profile,
                        (*page, *sel, self.char_top, self.char_lock),
                        (self.menu_t, self.menu_t - self.char_turn.2),
                        browse,
                        &self.char_query,
                        self.tab_keys(ctx),
                        self.fit.as_ref(),
                        &self.news_label("ui.custom"),
                    );
                }
                State::CharFind { cur, .. } => {
                    self.draw_menu_back(ctx, list);
                    crate::charfind::draw(list, ctx, &self.lang, &self.content, &self.meta, &self.profile, &self.char_draft, *cur, self.menu_t, self.find_hides());
                }
                State::SetFind { cur, .. } => {
                    self.draw_menu_back(ctx, list);
                    let rows = self.custom_rows(&ctx.atlas, crate::custom::STATS).0;
                    crate::setfind::draw(list, ctx, &self.lang, &self.meta, &rows, &self.set_draft, *cur);
                }
                State::AuraParty { t } => crate::aura::draw_party(list, ctx, &self.lang, *t),
                State::SkinBuy { page, sel, skin, ans } => {
                    self.draw_menu_back(ctx, list);
                    chars::draw_select(
                        list,
                        ctx,
                        &self.lang,
                        &self.content,
                        &self.meta,
                        &self.profile,
                        (*page, *sel, self.char_top, true),
                        (self.menu_t, self.menu_t - self.char_turn.2),
                        Some(*skin),
                        &self.char_query,
                        self.tab_keys(ctx),
                        self.fit.as_ref(),
                        &self.news_label("ui.custom"),
                    );
                    let ids = self.grid_ids(*page);
                    let q = fairy_tip::question(ctx, &self.skin_question(&ids[*sel], *skin));
                    q.draw(list, ctx, &white, [self.lang.get("ui.skin_no"), self.lang.get("ui.skin_yes")], *ans);
                }
                State::DailyDress { t, who, pick, since, got, ask } => {
                    self.draw_menu_back(ctx, list);
                    present::draw_dress(list, ctx, &self.lang, &self.dress(who), self.vis.icon_rupees, *pick, *t, *since, *got);
                    if let Some(ans) = ask {
                        let q = fairy_tip::question(ctx, &self.skin_question(who, *pick));
                        q.draw(list, ctx, &white, [self.lang.get("ui.skin_no"), self.lang.get("ui.skin_yes")], *ans);
                    }
                }
                State::StageSelect { sel } => {
                    self.draw_menu_back(ctx, list);
                    let ids = self.select_ids();
                    let bosses = self.world_bosses(&ctx.atlas, &ids);
                    stages::draw_select(list, ctx, &self.lang, &self.content, &self.profile, &ids, &bosses, *sel, self.menu_t, if self.coop.is_some() { 60.0 } else { self.curtains_at.map_or(0.0, |s| (ctx.real_time - s) as f32) }, self.coop.is_some());
                }
                _ => {
                    // options ouvertes depuis le titre : le decor reste visible dessous
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_overlays(ctx, list);
                }
            }
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        let w = &self.world;
        let pp = w.player.prev.lerp(w.player.pos, alpha) - Vec2::new(0.0, 8.0);
        // mort de Ganon : la camera glisse sur lui, puis revient au joueur
        let (target, k) = match self.state {
            State::GanonDeath { t, pos } if t < if self.world.map.dlc > 0 { vaatiend::LEAVE } else { ending::DEATH - 1.4 } => (pos - Vec2::new(0.0, 16.0), 5.0),
            State::GanonDeath { .. } => (pp, 4.0),
            _ => (pp, 12.0),
        };
        let cam = match self.cam {
            None => target,
            Some(c) => c + (target - c) * (1.0 - (-self.frame_dt * k).exp()),
        };
        self.cam = Some(cam);
        let cam_shaken = cam + self.juice.shake;
        // coop : projectiles et zones des allies dessines avec ceux du joueur, le temps du dessin
        let own = (self.world.projectiles.len(), self.world.zones.len());
        self.proj_ends.clear();
        self.proj_ends.push(own.0);
        for k in 0..self.world.others.len() {
            let (p, z) = (self.world.others[k].projectiles.clone(), self.world.others[k].zones.clone());
            self.world.projectiles.extend(p);
            self.world.zones.extend(z);
            self.proj_ends.push(self.world.projectiles.len());
        }
        let veil = self.world.guest.is_some_and(|k| k.phase != sim::guest::Phase::Leave) as u8 as f32;
        self.guest_veil += (veil - self.guest_veil).clamp(-self.frame_dt / crate::kammy::FADE, self.frame_dt / crate::kammy::FADE);
        self.kammy_gaze.follow(&self.world);
        self.draw_world(ctx, alpha, list, cam_shaken);
        self.world.projectiles.truncate(own.0);
        self.world.zones.truncate(own.1);
        self.juice.draw_over(list, &ctx.atlas, &self.vis.white);
        self.draw_reward_fx(list);
        self.draw_stage_fx(ctx, alpha, list, cam_shaken);
        let hero = &self.world.player;
        self.juice.draw_numbers(list, &ctx.atlas, hero.prev.lerp(hero.pos, alpha));
        self.draw_ally_tags(ctx, list, cam_shaken, alpha);
        // caverne du Mad Batter : la salle couvre le stage, sous l'interface
        let in_cave = self.world.in_cave();
        if let (true, Some(c)) = (in_cave, &self.world.cave) {
            let hero = self.to_ui(self.world.player.pos, cam_shaken, ctx.view);
            crate::cave::draw(list, ctx, &self.vis, &self.lang, c, alpha, hero);
        }
        let mult = self.coop_rules.map_or_else(|| self.meta.bank_mult(&self.rules()), |r| r.bank);
        // quitte ou double : le compteur garde l'ancienne banque jusqu'au resultat (surprise)
        let shown = match self.state {
            State::Fortune { phase: crate::fortune::Phase::Double { win }, t, .. } if t < crate::fortune::DOUBLE_GAZE => self.run_bank_mult / if win { 2.0 } else { 0.5 },
            _ => self.run_bank_mult,
        };
        self.hud.banked = (bank_amount(&self.world.player, false, mult) as f32 * shown).round() as u64;
        self.hud.busy = !matches!(self.state, State::Playing | State::Dying(_));
        self.hud.replay = self.watch.is_some();
        self.hud.combo.on = self.combo_on();
        self.hud.combo.lite = self.juice.lite;
        self.hud.paused = matches!(self.state, State::Paused { .. } | State::QuitAsk { .. });
        // deblocages compris : leur liste prend elle aussi le milieu de l'ecran
        self.hud.cards =
            matches!(self.state, State::LevelUp { .. } | State::EvoChoice { .. } | State::Reward { .. } | State::Witch { .. } | State::Morshu { .. } | State::Unlocks { .. });
        let hud_from = list.instances.len();
        // resume du defi du jour : pas encore de partie a suivre, son titre prend le haut de l'ecran
        if !matches!(self.state, State::DailyIntro { .. } | State::Present { .. } | State::ChanceReveal { .. } | State::Chance { .. } | State::Arrival { .. } | State::QuestTaken { .. }) {
            self.hud.draw(list, ctx, &self.world, &self.vis, &self.lang, &self.bindings);
        }
        // fleches vers ce qui est hors champ : par-dessus l'interface, transparentes sur ses elements
        let over = Self::ui_rects(list, hud_from);
        if !in_cave {
            self.draw_item_markers(ctx, list, cam_shaken, &over);
            self.draw_chest_markers(ctx, list, cam_shaken, &over);
            self.draw_portal_arrow(ctx, list, cam_shaken, &over);
            self.draw_npc_markers(ctx, list, cam_shaken, &over);
        }
        self.draw_coop_overlay(ctx, list);
        self.draw_overlays(ctx, list);
        self.draw_choice_timer(ctx, list);
        Frame { camera: cam_shaken, zoom: self.view_zoom, clear: [0.0, 0.0, 0.0] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.5.3 : fleche des objets : tout l'ecran le plus large et 20 % de plus, rien au-dela.
    #[test]
    fn item_arrow_zone() {
        let v = Vec2::new(640.0, 360.0);
        assert_eq!([item_zone(Vec2::new(300.0, 0.0), v), item_zone(Vec2::new(-360.0, 100.0), v), item_zone(Vec2::new(0.0, 206.0), v)], [1.0; 3]);
        assert_eq!([item_zone(Vec2::new(385.0, 0.0), v), item_zone(Vec2::new(0.0, -217.0), v)], [0.0; 2]);
    }
}
