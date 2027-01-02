//! Marchand d'armes (1.3.0) : au depart de chaque partie, 15 s au plus, il propose six autres armes de
//! depart (tirees au hasard, jamais celle du joueur) pour 10 000 rubis rouges ; trois a gauche, trois a
//! droite, et un bouton pour partir sans rien acheter. L'echange : le heros jette son arme (elle rebondit
//! et disparait), le marchand lui lance la nouvelle, il la brandit.
use crate::hub::{focus_frame, RED, SOFT};
use crate::hud::{frame_rect, mid_y, text, wrap, GOLD};
use crate::menus::NavIn;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{with_alpha, Align, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

pub const PRICE: u64 = 10_000;
/// Armes proposees : trois par colonne.
pub const OFFERS: usize = 6;

/// `OFFERS` armes tirees du lot (graine de la partie melangee au tirage propre a la partie).
pub fn pick(mut pool: Vec<u16>, seed: u64) -> Vec<u16> {
    let mut rng = sim::rng::Rng::new(seed);
    let mut out = Vec::new();
    while out.len() < OFFERS && !pool.is_empty() {
        out.push(pool.swap_remove(rng.below(pool.len() as u32) as usize));
    }
    out
}
const ROWS: usize = 3;
/// Bouton « partir sans rien acheter ».
pub const LEAVE: usize = OFFERS;

pub struct Lay {
    pub panel: (Vec2, Vec2),
    /// Lignes de l'en-tete (haut, hauteur) : titre (x2), explication (2 lignes), rubis.
    pub head: [(f32, f32); 3],
    /// Cases : colonne de gauche (0, 1, 2) puis de droite (3, 4, 5).
    pub cells: [(Vec2, Vec2); OFFERS],
    pub leave: (Vec2, Vec2),
}

/// Mise en page : chaque ligne sous la precedente, d'apres la hauteur de la police.
pub fn layout(view: Vec2, line_h: f32) -> Lay {
    let w = (view.x - 32.0).min(560.0);
    let h = (view.y - 16.0).min(300.0);
    let p = Vec2::new(((view.x - w) * 0.5).round(), ((view.y - h) * 0.5).round());
    let title = (p.y + 8.0, line_h * 2.0);
    let sub = (title.0 + title.1 + 4.0, line_h * 2.0);
    let have = (sub.0 + sub.1 + 2.0, line_h);
    let leave = (Vec2::new((p.x + w * 0.5 - 90.0).round(), p.y + h - 30.0), Vec2::new(180.0, 22.0));
    let top = have.0 + have.1 + 8.0;
    let gap = 6.0;
    let ch = ((leave.0.y - 8.0 - top - gap * (ROWS - 1) as f32) / ROWS as f32).floor();
    let cw = ((w - 32.0 - 12.0) / 2.0).floor();
    let cells = std::array::from_fn(|k| {
        let (col, row) = ((k / ROWS) as f32, (k % ROWS) as f32);
        (Vec2::new(p.x + 16.0 + col * (cw + 12.0), top + row * (ch + gap)), Vec2::new(cw, ch))
    });
    Lay { panel: (p, Vec2::new(w, h)), head: [title, sub, have], cells, leave }
}

/// Clavier, manette, souris, toucher : `sel` suit le curseur ; Some(case) quand une case est validee.
pub fn input(nav: &NavIn, view: Vec2, line_h: f32, sel: &mut usize) -> (Option<usize>, bool) {
    let l = layout(view, line_h);
    let before = *sel;
    if *sel == LEAVE {
        if nav.up {
            *sel = ROWS - 1;
        }
    } else {
        let (col, row) = (*sel / ROWS, *sel % ROWS);
        if nav.up && row > 0 {
            *sel -= 1;
        }
        if nav.down {
            *sel = if row + 1 < ROWS { *sel + 1 } else { LEAVE };
        }
        if nav.left && col == 1 {
            *sel -= ROWS;
        }
        if nav.right && col == 0 {
            *sel += ROWS;
        }
    }
    if let Some(d) = nav.digit.filter(|&d| (1..=OFFERS).contains(&d)) {
        *sel = d - 1;
    }
    let inside = |m: Vec2, (p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    let hit = |m: Vec2| l.cells.iter().position(|&c| inside(m, c)).or(inside(m, l.leave).then_some(LEAVE));
    if let Some(k) = nav.hover.and_then(hit) {
        *sel = k;
    }
    let moved = *sel != before;
    if nav.back {
        return (Some(LEAVE), moved);
    }
    if nav.confirm || (nav.click && hit(nav.mouse).is_some()) {
        return (Some(*sel), moved);
    }
    (None, moved)
}

pub struct Offer<'a> {
    pub icon: Option<AnimId>,
    pub name: &'a str,
    pub desc: &'a str,
}

pub struct View<'a> {
    pub title: &'a str,
    pub sub: &'a str,
    pub have: &'a str,
    pub leave: &'a str,
    pub poor_msg: &'a str,
    pub offers: &'a [Offer<'a>],
    pub poor: bool,
    /// Message « pas assez de rubis » : temps restant.
    pub warn: f32,
    pub merchant: Option<AnimId>,
    pub sel: usize,
    pub t: f32,
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, v: &View) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let lh = crate::hud::LINE;
    let l = layout(view, lh);
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.6]);
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, [0.05, 0.035, 0.09, 0.97]);
    frame_rect(list, white, pp, ps, GOLD);
    list.probe_panel(pp, ps, "marchand");
    let cx = (pp.x + ps.x * 0.5).round();
    // titre, avec le marchand de chaque cote
    let tw = text(list, main, v.title, Vec2::new(cx, mid_y(main, l.head[0].0, l.head[0].1, 2.0)), 2.0, GOLD, Align::Center);
    if let Some(m) = v.merchant {
        let f = ctx.atlas.frame(m, v.t);
        for side in [-1.0f32, 1.0] {
            let at = Vec2::new(cx + side * (tw * 0.5 + 18.0), l.head[0].0 + l.head[0].1);
            list.frame(f, at.round(), &Params::default().flip(side > 0.0));
        }
    }
    let mut y = l.head[1].0;
    for line in wrap(main, v.sub, ps.x - 32.0, 1.0).into_iter().take(2) {
        text(list, main, &line, Vec2::new(cx, mid_y(main, y, lh, 1.0)), 1.0, SOFT, Align::Center);
        y += lh;
    }
    let warn = v.warn > 0.0;
    let (have, c) = if warn { (v.poor_msg, with_alpha(RED, v.warn.min(1.0))) } else { (v.have, if v.poor { RED } else { WHITE }) };
    text(list, main, have, Vec2::new(cx, mid_y(main, l.head[2].0, l.head[2].1, 1.0)), 1.0, c, Align::Center);
    // six armes : icone agrandie a gauche, nom puis description sur les lignes qui tiennent
    for (k, (&(cp, cs), o)) in l.cells.iter().zip(v.offers).enumerate() {
        list.rect(white, cp, cs, [0.1, 0.08, 0.16, 0.95]);
        list.probe_panel(cp, cs, "arme");
        if k == v.sel {
            focus_frame(list, ctx, cp, cs);
        } else {
            frame_rect(list, white, cp, cs, with_alpha(SOFT, 0.5));
        }
        if let Some(i) = o.icon {
            let at = Vec2::new(cp.x + 22.0, cp.y + cs.y * 0.5);
            list.frame(ctx.atlas.frame(i, 0.0), at.round(), &Params::default().scale(Vec2::splat(2.0)));
            list.probe_block(at - Vec2::splat(16.0), Vec2::splat(32.0), "icone de l'arme");
        }
        let tx = cp.x + 44.0;
        let tw = cs.x - 50.0;
        let lines = ((cs.y - 6.0 - lh) / lh).floor().max(0.0) as usize;
        // place des « ... » gardee : une ligne coupee ne deborde pas de la case
        let desc = wrap(main, o.desc, tw - main.measure("...") as f32, 1.0);
        let shown = desc.len().min(lines);
        // nom et description centres ensemble dans la case
        let top = (cp.y + (cs.y - lh * (1 + shown) as f32) * 0.5).floor();
        let name_c = if k == v.sel { GOLD } else { WHITE };
        text(list, main, o.name, Vec2::new(tx, mid_y(main, top, lh, 1.0)), 1.0, name_c, Align::Left);
        for (r, line) in desc.iter().take(shown).enumerate() {
            let mut s = line.clone();
            if r + 1 == shown && desc.len() > shown {
                s.push_str("...");
            }
            text(list, main, &s, Vec2::new(tx, mid_y(main, top + lh * (r + 1) as f32, lh, 1.0)), 1.0, SOFT, Align::Left);
        }
    }
    let (bp, bs) = l.leave;
    list.rect(white, bp, bs, [0.1, 0.08, 0.16, 0.95]);
    list.probe_panel(bp, bs, "bouton");
    if v.sel == LEAVE {
        focus_frame(list, ctx, bp, bs);
    } else {
        frame_rect(list, white, bp, bs, with_alpha(SOFT, 0.6));
    }
    let c = if v.sel == LEAVE { GOLD } else { WHITE };
    text(list, main, v.leave, Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, c, Align::Center);
}

/// Echange : jet de l'ancienne arme, rebond, pouf ; lancer de la nouvelle ; le heros la brandit.
const THROW: f32 = 0.7;
const POOF: f32 = 0.95;
const TOSS: (f32, f32) = (1.25, 1.75);
pub const SWAP_END: f32 = 3.3;
pub const SWAP_SOUNDS: [(f32, &str); 5] = [(0.05, "swap_throw"), (THROW, "swap_tink"), (POOF, "swap_poof"), (TOSS.0, "swap_toss"), (TOSS.1, "swap_get")];

pub fn swap_sounds(t: f32, t2: f32) -> impl Iterator<Item = &'static str> {
    SWAP_SOUNDS.into_iter().filter(move |&(at, _)| t < at && t2 >= at).map(|(_, s)| s)
}

pub struct Swap {
    pub t: f32,
    /// Heros et marchand a l'ecran (pixels d'interface), zoom de la vue.
    pub hero: Vec2,
    pub merchant: Vec2,
    pub zoom: f32,
    pub old: Option<AnimId>,
    pub new: Option<AnimId>,
    pub poof: AnimId,
    pub twinkle: Option<AnimId>,
}

fn arc(a: Vec2, b: Vec2, k: f32, peak: f32) -> Vec2 {
    a.lerp(b, k) - Vec2::new(0.0, (k * std::f32::consts::PI).sin() * peak)
}

pub fn draw_swap(list: &mut DrawList, ctx: &Ctx, s: &Swap) {
    let atlas = &ctx.atlas;
    let z = s.zoom.max(1.0).round();
    // armes en grand : on doit les voir voler
    let k2 = Vec2::splat(2.0 * z);
    let t = s.t;
    let head = s.hero - Vec2::new(0.0, 34.0 * z);
    // dos au marchand : l'ancienne arme part de l'autre cote
    let side = if s.merchant.x >= s.hero.x { -1.0 } else { 1.0 };
    let ground = s.hero + Vec2::new(side * 80.0 * z, 4.0 * z);
    list.set(Space::Ui, Blend::Alpha);
    if let Some(i) = s.old {
        let f = atlas.frame(i, 0.0);
        if t < THROW {
            let k = t / THROW;
            let p = arc(head, ground, k, 40.0 * z);
            list.frame(f, p.round(), &Params::default().scale(k2).rot(side * k * 9.0));
        } else if t < POOF {
            // petit rebond, puis l'arme reste a plat
            let k = (t - THROW) / (POOF - THROW);
            let p = arc(ground, ground + Vec2::new(side * 10.0 * z, 0.0), k, 8.0 * z);
            list.frame(f, p.round(), &Params::default().scale(k2).rot(side * 1.6));
        }
    }
    if (POOF..POOF + 0.35).contains(&t) {
        let p = ground + Vec2::new(side * 10.0 * z, -4.0 * z);
        list.frame(atlas.frame(s.poof, t - POOF), p.round(), &Params::default().scale(Vec2::splat(z)));
    }
    if let Some(i) = s.new {
        let f = atlas.frame(i, 0.0);
        if (TOSS.0..TOSS.1).contains(&t) {
            let k = (t - TOSS.0) / (TOSS.1 - TOSS.0);
            let from = s.merchant - Vec2::new(0.0, 20.0 * z);
            let p = arc(from, head, k, 50.0 * z);
            list.frame(f, p.round(), &Params::default().scale(k2).rot(-side * k * 12.0));
        } else if t >= TOSS.1 {
            // brandie au-dessus de la tete, comme un objet trouve dans un coffre
            let k = ((t - TOSS.1) / 0.25).min(1.0);
            let fade = 1.0 - ((t - (SWAP_END - 0.3)) / 0.3).clamp(0.0, 1.0);
            let p = head - Vec2::new(0.0, 4.0 * z * k);
            list.frame(f, p.round(), &Params::default().scale(k2).color(with_alpha(WHITE, fade)).flash([1.0, 1.0, 1.0], (1.0 - k) * 0.8));
            if let Some(tw) = s.twinkle {
                list.set(Space::Ui, Blend::Add);
                list.frame(atlas.frame(tw, ((t - TOSS.1) * 1.2) % 0.79), p.round(), &Params::default().scale(Vec2::splat(z)).color(with_alpha(WHITE, fade)));
                list.set(Space::Ui, Blend::Alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// 1.3.1 : meme graine de partie, autre tirage : d'autres armes (avant : toujours les memes)
    #[test]
    fn offers_change_with_salt() {
        let pool: Vec<u16> = (0..20).collect();
        let a = super::pick(pool.clone(), 0x5eed ^ 1);
        assert_eq!(a, super::pick(pool.clone(), 0x5eed ^ 1));
        let differ = (2..12u64).filter(|s| super::pick(pool.clone(), 0x5eed ^ s) != a).count();
        assert!(differ >= 9, "{differ}");
        assert_eq!(a.len(), super::OFFERS);
    }

    use super::*;

    // 1.3.0 : manette et tactile sur la grille du marchand (6 armes et Partir)
    #[test]
    fn grid_pad_and_touch() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            let l = layout(v, 12.0);
            let mut rects = l.cells.to_vec();
            rects.push(l.leave);
            crate::menus::pad_touch::check("marchand", &rects, |nav, sel| input(nav, v, 12.0, sel).0);
        }
    }

    fn nav() -> NavIn {
        NavIn::default()
    }

    #[test]
    fn grid_moves_by_column_and_reaches_leave() {
        let view = Vec2::new(640.0, 360.0);
        let mut sel = 0;
        for (k, want) in [(0, 1), (0, 2), (0, LEAVE), (1, 2), (2, 5), (3, 2)] {
            let mut n = nav();
            match k {
                0 => n.down = true,
                1 => n.up = true,
                2 => n.right = true,
                _ => n.left = true,
            }
            input(&n, view, 12.0, &mut sel);
            assert_eq!(sel, want);
        }
        let mut n = nav();
        n.back = true;
        assert_eq!(input(&n, view, 12.0, &mut sel).0, Some(LEAVE));
    }

    #[test]
    fn grid_fits_and_never_overlaps() {
        for view in [Vec2::new(480.0, 360.0), Vec2::new(568.0, 320.0), Vec2::new(640.0, 360.0), Vec2::new(800.0, 480.0)] {
            for lh in [10.0, 12.0] {
                let l = layout(view, lh);
                let (p, s) = l.panel;
                assert!(l.head.windows(2).all(|w| w[1].0 >= w[0].0 + w[0].1), "{:?}", l.head);
                let last = l.head[2].0 + l.head[2].1;
                for (k, &(cp, cs)) in l.cells.iter().enumerate() {
                    assert!(cp.y >= last && cp.y + cs.y <= l.leave.0.y && cp.x >= p.x && cp.x + cs.x <= p.x + s.x);
                    // nom et au moins une ligne de description
                    assert!(cs.y >= lh * 2.0 + 6.0, "{view} {k} {cs}");
                }
                assert!(l.leave.0.y + l.leave.1.y <= p.y + s.y);
            }
        }
    }

    #[test]
    fn click_on_a_weapon_buys_it() {
        let view = Vec2::new(640.0, 360.0);
        let l = layout(view, 12.0);
        let mut n = nav();
        let m = l.cells[4].0 + l.cells[4].1 * 0.5;
        n.hover = Some(m);
        n.mouse = m;
        n.click = true;
        let mut sel = 0;
        assert_eq!(input(&n, view, 12.0, &mut sel).0, Some(4));
    }

    #[test]
    fn swap_sounds_apart() {
        assert!(SWAP_SOUNDS.windows(2).all(|w| w[1].0 - w[0].0 >= 0.25));
        assert!(SWAP_SOUNDS.iter().all(|&(at, _)| at < SWAP_END));
    }
}
