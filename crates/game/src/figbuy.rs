//! 1.3.3 : fenetre d'achat d'une figurine (Collection, Galerie) : titre, prix avec le rubis, rubis qui
//! resteront, deux boutons ; la figurine sur son socle dore en haut (la fiche est cachee pendant l'achat), (Non merci / Acheter). Remplace la question de la fee, trop sobre pour un achat.
//! 1.5.1 : la meme pour un achat de la Personnalisation (`Goods`) : son dessin, son nom et ses statistiques en haut.
use crate::hud::{frame_rect, mid_y, text, wrap, GOLD, LINE};
use crate::scores::fmt_score as fmt_thousands;
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Params};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

pub struct Buy {
    pub pos: Vec2,
    pub size: Vec2,
    /// Non merci, Acheter.
    pub btn: [(Vec2, Vec2); 2],
}

pub fn layout(view: Vec2) -> Buy {
    sized(view, 340.0, 260.0)
}

pub fn sized(view: Vec2, w: f32, h: f32) -> Buy {
    let size = Vec2::new((view.x - 24.0).min(w).round(), (view.y - 16.0).min(h).round());
    let pos = ((view - size) * 0.5).round();
    let bw = ((size.x - 36.0) * 0.5).floor();
    let y = pos.y + size.y - 34.0;
    Buy { pos, size, btn: [(Vec2::new(pos.x + 12.0, y), Vec2::new(bw, 22.0)), (Vec2::new(pos.x + size.x - 12.0 - bw, y), Vec2::new(bw, 22.0))] }
}

fn inside(m: Vec2, (p, s): (Vec2, Vec2)) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

impl Buy {
    /// Scene carree sous le titre (coin, cote) ; la figurine marche vers nous, pieds a 14 px du bas.
    pub fn stage(&self) -> (Vec2, f32) {
        let side = (self.size.y - 28.0 - 112.0).max(24.0);
        (Vec2::new(self.pos.x + (self.size.x - side) * 0.5, self.pos.y + 26.0).round(), side)
    }

    pub fn foot(&self) -> Vec2 {
        let (sp, side) = self.stage();
        Vec2::new(sp.x + side * 0.5, sp.y + side - 14.0).round()
    }

    /// Bouton choisi (`sel`, 0 non, 1 acheter) deplace ; Some(k) quand il est valide, Some(0) pour Retour.
    pub fn input(&self, nav: &NavIn, sel: &mut usize) -> (Option<usize>, bool) {
        let mut moved = false;
        if let Some(k) = nav.hover.and_then(|m| (0..2).find(|&k| inside(m, self.btn[k]))) {
            moved = *sel != k;
            *sel = k;
        }
        if nav.up || nav.down || nav.left || nav.right {
            *sel = 1 - *sel;
            moved = true;
        }
        if nav.back {
            return (Some(0), moved);
        }
        if nav.click {
            // clic hors des boutons : rien (la fenetre reste ouverte)
            return ((0..2).find(|&k| inside(nav.mouse, self.btn[k])), moved);
        }
        (nav.confirm.then_some(*sel), moved)
    }

    /// `pw`, `foot` : largeur du socle (celle de la figurine) et son milieu (sous les pieds). `texts` : titre, nom de l'ennemi, « Prix », « Il vous restera », non, acheter.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, list: &mut DrawList, ctx: &Ctx, rupee: AnimId, texts: [&str; 6], cost: u64, wallet: u64, sel: usize, pw: f32, foot: Vec2) {
        let white = &ctx.atlas.white;
        let t = ctx.real_time as f32;
        self.panel(list, ctx, &format!("{} : {}", texts[0], texts[1]));
        // scene : ciel sombre en degrade, sol dont les bandes defilent vers nous (la figurine avance, dessinee
        // ensuite par l'appelant), cadre dore ; socle dore sous ses pieds
        let (sp, side) = self.stage();
        let horizon = (side * 0.45).round();
        for k in 0..6 {
            let h = (horizon / 6.0).ceil();
            list.rect(white, sp + Vec2::new(0.0, k as f32 * h), Vec2::new(side, h.min(horizon - k as f32 * h)), [0.02 + 0.012 * k as f32, 0.02 + 0.008 * k as f32, 0.07 + 0.012 * k as f32, 1.0]);
        }
        list.rect(white, sp + Vec2::new(0.0, horizon), Vec2::new(side, side - horizon), [0.06, 0.045, 0.03, 1.0]);
        let ground = side - horizon;
        for k in 0..5 {
            // bandes plus espacees pres de nous (perspective), qui descendent en boucle
            let f = ((k as f32 + t * 0.9) / 5.0).fract();
            let y = sp.y + horizon + (f * f * ground).floor();
            list.rect(white, Vec2::new(sp.x, y), Vec2::new(side, 1.0 + (f * 2.0).floor()), [0.16, 0.12, 0.06, 0.35 + 0.5 * f]);
        }
        list.rect(white, sp + Vec2::new(0.0, horizon), Vec2::new(side, 1.0), with_alpha(GOLD, 0.35));
        let pw = pw.clamp(24.0, side - 8.0).round();
        list.rect(white, Vec2::new(foot.x - pw * 0.5, foot.y - 2.0), Vec2::new(pw, 5.0), rgb(240, 200, 80));
        list.rect(white, Vec2::new(foot.x - pw * 0.5 + 2.0, foot.y + 3.0), Vec2::new(pw - 4.0, 4.0), rgb(170, 110, 30));
        list.rect(white, Vec2::new(foot.x - pw * 0.5, foot.y - 2.0), Vec2::new(pw, 1.0), rgb(255, 240, 170));
        frame_rect(list, white, sp - Vec2::splat(1.0), Vec2::splat(side + 2.0), with_alpha(GOLD, 0.9));
        self.ticket(list, ctx, rupee, [texts[2], texts[3], texts[4], texts[5]], cost, wallet, sel);
    }

    /// Fond, cadre dore et bandeau du titre.
    pub fn panel(&self, list: &mut DrawList, ctx: &Ctx, title: &str) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        let (p, s) = (self.pos, self.size);
        list.set(Space::Ui, Blend::Alpha);
        list.probe_layer();
        list.rect(white, Vec2::ZERO, ctx.view, [0.0, 0.0, 0.0, 0.85]);
        list.rect(white, p, s, [0.05, 0.035, 0.09, 0.98]);
        frame_rect(list, white, p, s, with_alpha(GOLD, 0.95));
        frame_rect(list, white, p + Vec2::splat(2.0), s - Vec2::splat(4.0), with_alpha(GOLD, 0.25));
        list.probe_panel(p, s, "achat");
        list.rect(white, p + Vec2::splat(3.0), Vec2::new(s.x - 6.0, 18.0), with_alpha(GOLD, 0.16));
        text(list, main, title, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y + 3.0, 18.0, 1.0)), 1.0, GOLD, Align::Center);
    }

    /// Bas de la fenetre : prix (rubis, montant) puis ce qui restera, un trait entre les deux comme sur un ticket ; les deux
    /// boutons. `texts` : « Prix », « Il vous restera », non, acheter.
    #[allow(clippy::too_many_arguments)]
    fn ticket(&self, list: &mut DrawList, ctx: &Ctx, rupee: AnimId, texts: [&str; 4], cost: u64, wallet: u64, sel: usize) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        let (p, s) = (self.pos, self.size);
        let row = |list: &mut DrawList, y: f32, label: &str, n: u64, c| {
            text(list, main, label, Vec2::new(p.x + 18.0, mid_y(main, y, 16.0, 1.0)), 1.0, rgb(200, 200, 225), Align::Left);
            let w = text(list, main, &fmt_thousands(n), Vec2::new(p.x + s.x - 18.0, mid_y(main, y, 16.0, 1.0)), 1.0, c, Align::Right);
            list.frame(ctx.atlas.frame(rupee, 0.0), Vec2::new(p.x + s.x - 18.0 - w - 9.0, y + 8.0).round(), &Params::default());
        };
        let y0 = p.y + s.y - TICKET;
        row(list, y0, texts[0], cost, rgb(255, 120, 110));
        list.rect(white, Vec2::new(p.x + 18.0, y0 + 19.0), Vec2::new(s.x - 36.0, 1.0), [1.0, 1.0, 1.0, 0.18]);
        row(list, y0 + 23.0, texts[1], wallet.saturating_sub(cost), rgb(228, 228, 244));
        self.buttons(list, ctx, [texts[2], texts[3]], sel);
    }

    /// Les deux boutons du bas.
    pub fn buttons(&self, list: &mut DrawList, ctx: &Ctx, texts: [&str; 2], sel: usize) {
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        let t = ctx.real_time as f32;
        for (k, &(bp, bs)) in self.btn.iter().enumerate() {
            let on = k == sel;
            let buy = k == 1;
            let fill = match (buy, on) {
                (true, true) => [0.12 + 0.04 * (t * 5.0).sin(), 0.09, 0.015, 1.0],
                (true, false) => [0.07, 0.05, 0.01, 1.0],
                (false, true) => [0.05, 0.05, 0.1, 1.0],
                (false, false) => [0.03, 0.03, 0.06, 1.0],
            };
            list.rect(white, bp, bs, fill);
            frame_rect(list, white, bp, bs, if on { GOLD } else { with_alpha(GOLD, 0.35) });
            list.probe_panel(bp, bs, "bouton d'achat");
            let ink = if on { GOLD } else { rgb(170, 170, 195) };
            text(list, main, texts[k], Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, ink, Align::Center);
        }
    }
}

/// Hauteur du bas de la fenetre : prix, reste et boutons.
const TICKET: f32 = 94.0;

/// Achat de la Personnalisation : un lot de statistiques ou une arme de depart.
pub struct Goods {
    pub title: String,
    pub name: String,
    pub icon: Option<AnimId>,
    pub about: String,
    /// Statistique et sa valeur ; plus de six : sur deux colonnes, dans une fenetre plus large.
    pub stats: Vec<(String, String)>,
}

impl Goods {
    fn cols(&self) -> usize {
        if self.stats.len() > 6 { 2 } else { 1 }
    }

    fn lines(&self, ctx: &Ctx) -> Vec<String> {
        let w = (ctx.view.x - 24.0).min(self.width());
        if self.about.is_empty() { Vec::new() } else { wrap(ctx.atlas.font("main"), &self.about, w - 36.0 - ICON - 10.0, 1.0) }
    }

    fn width(&self) -> f32 {
        if self.cols() == 2 { 460.0 } else { 340.0 }
    }

    fn head(&self, lines: usize) -> f32 {
        ICON.max(LINE * (lines + 1) as f32)
    }

    fn rows(&self) -> usize {
        self.stats.len().div_ceil(self.cols())
    }

    pub fn layout(&self, ctx: &Ctx) -> Buy {
        sized(ctx.view, self.width(), 30.0 + self.head(self.lines(ctx).len()) + 8.0 + LINE * self.rows() as f32 + 10.0 + TICKET)
    }

    /// `texts` : « Prix », « Il vous restera », non, acheter.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, list: &mut DrawList, ctx: &Ctx, rupee: AnimId, texts: [&str; 4], cost: u64, wallet: u64, sel: usize) {
        let b = self.layout(ctx);
        let white = &ctx.atlas.white;
        let main = ctx.atlas.font("main");
        b.panel(list, ctx, &self.title);
        let (x, y) = (b.pos.x + 18.0, b.pos.y + 30.0);
        // son dessin, agrandi d'un nombre entier de fois, dans un cadre
        let at = Vec2::new(x, y);
        list.rect(white, at, Vec2::splat(ICON), [0.0, 0.0, 0.0, 0.45]);
        frame_rect(list, white, at, Vec2::splat(ICON), with_alpha(GOLD, 0.6));
        if let Some(a) = self.icon {
            let f = ctx.atlas.frame(a, ctx.real_time as f32);
            let big = (f.w.max(f.h) as f32).max(1.0);
            let fit = (ICON - 6.0) / big;
            let z = if fit >= 1.0 { fit.floor() } else { fit };
            let c = at + Vec2::splat(ICON * 0.5) + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * z;
            list.frame(f, c.round(), &Params::default().scale(Vec2::splat(z)));
        }
        let tx = x + ICON + 10.0;
        let lines = self.lines(ctx);
        // seul : a mi-hauteur du cadre
        let ty = if lines.is_empty() { mid_y(main, y, ICON, 1.0) } else { y };
        text(list, main, &self.name, Vec2::new(tx, ty), 1.0, rgb(255, 255, 255), Align::Left);
        for (k, l) in lines.iter().enumerate() {
            text(list, main, l, Vec2::new(tx, y + LINE * (k + 1) as f32), 1.0, rgb(200, 200, 225), Align::Left);
        }
        let top = y + self.head(lines.len()) + 8.0;
        let (n, rows) = (self.cols(), self.rows());
        let gap = 18.0;
        let cw = ((b.size.x - 36.0 - gap * (n - 1) as f32) / n as f32).floor();
        for r in (0..rows).step_by(2) {
            list.rect(white, Vec2::new(x - 4.0, top + LINE * r as f32), Vec2::new(b.size.x - 28.0, LINE), [1.0, 1.0, 1.0, 0.05]);
        }
        for (k, (name, value)) in self.stats.iter().enumerate() {
            let (cx, cy) = (x + (k / rows) as f32 * (cw + gap), mid_y(main, top + LINE * (k % rows) as f32, LINE, 1.0));
            text(list, main, name, Vec2::new(cx, cy), 1.0, rgb(214, 214, 236), Align::Left);
            text(list, main, value, Vec2::new(cx + cw, cy), 1.0, rgb(242, 242, 255), Align::Right);
        }
        b.ticket(list, ctx, rupee, texts, cost, wallet, sel);
    }
}

/// Cadre du dessin de ce qu'on achete.
const ICON: f32 = 40.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// Boutons dans la fenetre, sous le ticket, sans se toucher, a toutes les tailles d'ecran.
    #[test]
    fn buttons_fit() {
        for view in [Vec2::new(320.0, 240.0), Vec2::new(480.0, 270.0), Vec2::new(1280.0, 720.0)] {
            let b = layout(view);
            assert!(b.pos.x >= 0.0 && b.pos.y >= 0.0 && b.pos.x + b.size.x <= view.x);
            let [(p0, s0), (p1, s1)] = b.btn;
            assert!(p0.x + s0.x < p1.x && p1.x + s1.x <= b.pos.x + b.size.x - 8.0);
            assert!(p0.y >= b.pos.y + 72.0 && p0.y + s0.y <= b.pos.y + b.size.y - 8.0);
        }
    }
}
