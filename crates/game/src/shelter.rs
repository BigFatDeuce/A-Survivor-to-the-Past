//! 1.5.4 : juste avant un prestige, la fee (`Talk::Shelter`) met trois heros du joueur a l'abri dans un coffre du Royaume sacre,
//! ou le temps n'entre pas : il les choisit dans la grille (recherche par nom), ils sautent dans le coffre, la fee le scelle.
//! Ils restent debloques apres le prestige (`Profile::shelter`), jusqu'au suivant.
use crate::chars;
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::flourish::{comets, fling, motes};
use crate::menus::{spark};
use crate::profile::Profile;
use crate::title::{prestige_triforce, Tri};
use crate::worldrec::hash;
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::{Content, UnlockDef};
use std::f32::consts::{PI, TAU};

/// Heros sauves a chaque prestige.
pub const COUNT: usize = 3;

const SOFT: Color = rgb(210, 210, 236);
const PINK: Color = rgb(255, 210, 250);

#[derive(Default)]
pub struct Shelter {
    /// Heros du joueur que le prestige lui prendrait.
    pub ids: Vec<String>,
    pub query: String,
    pub picked: Vec<String>,
    /// Premiere ligne visible de la grille.
    pub top: usize,
}

impl Shelter {
    /// Ni ceux qui sont la des le debut, ni celui des trophees : ils restent de toute facon.
    pub fn new(content: &Content, p: &Profile) -> Shelter {
        let mut ids = chars::roster(content);
        ids.retain(|id| {
            let d = &content.characters[id];
            !matches!(d.unlock, None | Some(UnlockDef::AllTrophies)) && chars::unlocked(content, d, p)
        });
        Shelter { ids, ..Default::default() }
    }

    pub fn need(&self) -> usize {
        COUNT.min(self.ids.len())
    }

    pub fn full(&self) -> bool {
        self.picked.len() >= self.need()
    }

    pub fn shown(&self, lang: &Lang) -> Vec<String> {
        self.ids.iter().filter(|id| self.query.is_empty() || crate::menus::hit(&format!("{} {id} {}", crate::chars::name(lang, id), lang.english(&format!("char.{id}.name"))), &self.query)).cloned().collect()
    }

    /// Met un heros dans le coffre ou l'en retire ; `None` : le coffre est plein.
    pub fn toggle(&mut self, id: &str) -> Option<bool> {
        if let Some(k) = self.picked.iter().position(|x| x == id) {
            self.picked.remove(k);
            return Some(false);
        }
        if self.full() {
            return None;
        }
        self.picked.push(id.to_string());
        Some(true)
    }
}

fn night(list: &mut DrawList, white: &Frame, view: Vec2, a: f32) {
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.012, 0.004, 0.04, a]);
}

/// Etincelles roses qui tombent de la fee.
fn dust(list: &mut DrawList, white: &Frame, at: Vec2, rt: f32, n: usize) {
    list.set(Space::Ui, Blend::Add);
    for s in 0..n {
        let ph = (rt * 0.9 + s as f32 / n as f32).fract();
        let p = at + Vec2::new(((s as f32 * 2.3 + rt).sin() * 12.0).round(), (ph * 26.0).round());
        list.rect(white, p, Vec2::splat(2.0), with_alpha(PINK, (1.0 - ph) * 0.9));
    }
    list.set(Space::Ui, Blend::Alpha);
}

#[allow(clippy::too_many_arguments)]
fn put(list: &mut DrawList, ctx: &Ctx, sprite: &str, anim: &str, at: Vec2, sc: f32, t: f32, prm: Params) {
    if let Some(a) = ctx.atlas.find(sprite, anim) {
        list.frame(ctx.atlas.frame(a, t), at.round(), &prm.scale(Vec2::splat(sc)));
    }
}

/// Un heros de face, qui tient dans `room` pixels de haut.
#[allow(clippy::too_many_arguments)]
fn hero(list: &mut DrawList, ctx: &Ctx, content: &Content, id: &str, feet: Vec2, room: f32, want: f32, t: f32) {
    let Some(a) = content.characters.get(id).and_then(|d| ctx.atlas.find(&d.sprite, "walk_down")) else { return };
    let sc = chars::list_scale(chars::tallest(ctx.atlas.anim(a)), room, want);
    list.frame(ctx.atlas.frame(a, t), feet.round(), &Params::default().scale(Vec2::splat(sc)));
}

/// Choix des trois heros : `sel` : rang dans la grille, `n` Retour, `n + 1` la barre de recherche, `hub::AURA_ROW` Valider,
/// `hub::SEARCH_ROW` Rechercher (memes cases que le choix du personnage).
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, s: &Shelter, sel: usize) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let rt = ctx.real_time as f32;
    let ids = s.shown(lang);
    night(list, white, view, 0.72);
    let title = lang.get("ui.shelter.title");
    let big = main.measure(title) as f32 * 2.0 <= view.x - 28.0;
    text(list, main, title, Vec2::new(view.x * 0.5, if big { 3.0 } else { 9.0 }), if big { 2.0 } else { 1.0 }, PINK, Align::Center);
    let l = chars::grid_layout(view, ids.len(), chars::follow(view, ids.len(), sel, s.top));
    // barre : consigne, ou nom cherche
    let (tp, ts) = l.tabs;
    let on = sel == ids.len() + 1;
    list.rect(white, tp, ts, with_alpha(BACK, if on { 0.95 } else { 0.8 }));
    frame_rect(list, white, tp, ts, with_alpha(PINK, if on { 0.0 } else { 0.35 }));
    if on {
        crate::hub::focus_frame(list, ctx, tp, ts);
    }
    list.probe_panel(tp, ts, "consigne");
    let label = if s.query.is_empty() { lang.get("ui.shelter.help").to_string() } else { format!("{} : {} ({})", lang.get("ui.search"), s.query, ids.len()) };
    text(list, main, &crate::worldboard::clip(main, &label, ts.x - 16.0), Vec2::new(tp.x + ts.x * 0.5, mid_y(main, tp.y, ts.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    if let Some((x, top, h)) = chars::grid_bar(&l) {
        crate::hub::scrollbar(list, white, x, top, h, l.first / l.cols, l.fit, ids.len().div_ceil(l.cols));
    }
    for (j, &(p, sz)) in l.cells.iter().enumerate() {
        let k = l.first + j;
        let on = k == sel;
        let kept = s.picked.contains(&ids[k]);
        list.rect(white, p, sz, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
        if kept {
            list.rect(white, p, sz, with_alpha(PINK, 0.12 + 0.05 * (rt * 4.0).sin()));
        }
        frame_rect(list, white, p, sz, with_alpha(if kept { PINK } else { GOLD }, if kept { 0.95 } else if on { 0.0 } else { 0.22 }));
        if on {
            crate::hub::focus_frame(list, ctx, p, sz);
        }
        hero(list, ctx, content, &ids[k], p + Vec2::new(sz.x * 0.5, sz.y - 4.0), sz.y - 4.0, l.scale, if on || kept { rt } else { 0.0 });
        if kept {
            crate::hub::check(list, white, p + Vec2::new(sz.x - 12.0, 3.0), PINK);
        }
    }
    // Valider, Retour, Rechercher
    crate::aura::draw_button(list, ctx, lang.get("ui.shelter.go"), l.aura, sel == crate::hub::AURA_ROW, s.full());
    let (bp, bs) = l.back;
    let on = sel == ids.len();
    list.rect(white, bp, bs, with_alpha(BACK, if on { 0.95 } else { 0.8 }));
    if on {
        crate::hub::focus_frame(list, ctx, bp, bs);
    }
    list.probe_panel(bp, bs, "retour");
    text(list, main, lang.get("ui.back"), Vec2::new(bp.x + bs.x * 0.5, mid_y(main, bp.y, bs.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    crate::hub::draw_search(list, ctx, lang.get("ui.search"), l.search, sel == crate::hub::SEARCH_ROW);

    // panneau : le heros sous le curseur, puis le coffre et ses trois places
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.92));
    frame_rect(list, white, pp + Vec2::splat(2.0), ps - Vec2::splat(4.0), with_alpha(PINK, 0.7));
    list.probe_panel(pp, ps, "coffre");
    let cx = (pp.x + ps.x * 0.5).round();
    let w = ps.x - 24.0;
    // en bas : le coffre ouvert (s'il y a la place), les places au-dessus
    let slot = Vec2::new(((w - 12.0) / 6.0).min(30.0).floor() * 2.0, 54.0);
    let chest = if ps.y >= 250.0 { 58.0 } else { 0.0 };
    let sy = pp.y + ps.y - 12.0 - chest - slot.y;
    if chest > 0.0 {
        let at = Vec2::new(cx, pp.y + ps.y - 10.0);
        put(list, ctx, "chest_big", "open", at, 2.0, 0.0, Params::default());
        // plus il y a de heros, plus le coffre rayonne
        let k = s.picked.len() as f32;
        motes(list, ctx, at + Vec2::new(-28.0, -42.0), Vec2::new(56.0, 16.0), rt, 10 + 14 * k as u32, 10.0 + 3.0 * k, 0.9, |k| if k % 3 == 0 { GOLD } else { PINK });
        let f = at + Vec2::new(54.0, -30.0 + (rt * 2.6).sin() * 3.0);
        dust(list, white, f, rt, 5);
        put(list, ctx, "fairy", "0", f, 1.0, rt, Params::default());
    }
    let n = s.need();
    for k in 0..n {
        let p = Vec2::new((cx - (n as f32 * (slot.x + 6.0) - 6.0) * 0.5 + k as f32 * (slot.x + 6.0)).round(), sy);
        let id = s.picked.get(k);
        list.rect(white, p, slot, [0.05, 0.02, 0.09, 0.95]);
        frame_rect(list, white, p, slot, with_alpha(PINK, if id.is_some() { 0.95 } else { 0.35 + 0.15 * (rt * 3.0 + k as f32).sin() }));
        match id {
            Some(id) => hero(list, ctx, content, id, p + Vec2::new(slot.x * 0.5, slot.y - 4.0), slot.y - 6.0, 2.0, rt),
            None => {
                text(list, main, "?", Vec2::new(p.x + slot.x * 0.5, mid_y(main, p.y, slot.y, 2.0) - 1.0), 2.0, with_alpha(PINK, 0.35), Align::Center);
            }
        }
    }
    let count = lang.get("ui.shelter.count").replace("{a}", &s.picked.len().to_string()).replace("{b}", &n.to_string());
    let y = sy - crate::hud::LINE - 4.0;
    text(list, main, &count, Vec2::new(cx, y), 1.0, if s.full() { crate::hub::GREEN } else { PINK }, Align::Center);
    let Some(id) = ids.get(if sel < ids.len() { sel } else { 0 }) else {
        text(list, main, lang.get("ui.search_none"), Vec2::new(cx, pp.y + 14.0), 1.0, SOFT, Align::Center);
        return;
    };
    let (mut top, floor) = (pp.y + 12.0, y - 4.0);
    for line in wrap(main, &chars::name(lang, id), w, 1.0) {
        text(list, main, &line, Vec2::new(cx, top), 1.0, GOLD, Align::Center);
        top += crate::hud::LINE;
    }
    // le portrait d'abord, toujours : la description la plus complete qui lui laisse sa place, sinon il rapetisse, sinon elle s'efface
    let room = floor - top;
    let texts = chars::desc_variants(lang, &content.characters[id]).map(|d| wrap(main, &d, w, 1.0));
    let left = |d: &Vec<String>| room - 8.0 - d.len() as f32 * crate::hud::LINE;
    let desc = texts.iter().find(|d| left(d) >= 40.0).or_else(|| texts.iter().find(|d| left(d) >= 28.0)).cloned().unwrap_or_default();
    let tall = left(&desc).min(54.0);
    if tall >= 14.0 {
        hero(list, ctx, content, id, Vec2::new(cx, (top + tall + 4.0).round()), tall, 2.0, rt);
        top += tall + 8.0;
    }
    for line in desc {
        text(list, main, &line, Vec2::new(cx, top), 1.0, SOFT, Align::Center);
        top += crate::hud::LINE;
    }
}

// ---------------------------------------------------------------------------------------------
// Les trois heros sautent dans le coffre

/// Le coffre s'ouvre ; un heros part toutes les `EACH` secondes, court puis saute ; le coffre se ferme ; la fee le scelle.
const OPEN: f32 = 0.9;
const FIRST: f32 = 1.5;
const EACH: f32 = 1.25;
const RUN: f32 = 0.55;
const JUMP: f32 = 0.6;
const CLOSE: f32 = FIRST + EACH * COUNT as f32 + 0.35;
const SEAL: f32 = CLOSE + 0.7;
/// Un appui termine la scene a partir d'ici ; elle se termine seule a `END`.
pub const READY: f32 = SEAL + 1.4;
pub const END: f32 = SEAL + 4.6;

/// Un heros qui entre dans le coffre : sa course (de profil), son nom.
pub struct Guest {
    pub run: (AnimId, bool),
    pub name: String,
}

fn start(k: usize) -> f32 {
    FIRST + EACH * k as f32
}

/// Sons entre deux instants : (son, volume, hauteur).
pub fn sounds(n: usize, t0: f32, t1: f32) -> impl Iterator<Item = (&'static str, f32, f32)> {
    let each = (0..n).flat_map(|k| {
        let up = 1.0 + 0.2 * k as f32;
        [(start(k) + RUN, "roc_feather", 0.8, up), (start(k) + RUN + JUMP, "arrive_twinkle", 1.0, up), (start(k) + RUN + JUMP + 0.05, "relic", 0.7, up)]
    });
    [(OPEN, "chest_open", 1.0, 1.0), (CLOSE, "land", 1.0, 0.8), (SEAL - 0.3, "arrive_fairy", 0.9, 1.0), (SEAL + 0.5, "evolution", 1.0, 1.0), (SEAL + 0.6, "arrive_twinkle", 0.8, 1.3)]
        .into_iter()
        .chain(each)
        .filter(move |s| t0 <= s.0 && s.0 < t1)
        .map(|s| (s.1, s.2, s.3))
}

/// Le sceau se pose : 0 a 1.
fn sealed(t: f32) -> f32 {
    ((t - SEAL - 0.5) / 0.6).clamp(0.0, 1.0)
}

/// La fee : au-dessus du coffre, puis elle en fait le tour et le scelle ; vrai : elle est devant.
fn fairy_at(cx: f32, floor: f32, view: Vec2, t: f32, rt: f32) -> (Vec2, bool) {
    let v = ((t - CLOSE) / (SEAL + 0.5 - CLOSE)).clamp(0.0, 1.0);
    let deep = (v * TAU * 1.5).sin();
    let at = if v <= 0.0 { Vec2::new(cx + 118.0, floor - 96.0) } else { Vec2::new(cx + (v * TAU * 1.5).cos() * 118.0, floor + deep * 30.0 - 40.0 - 56.0 * (1.0 - v)) };
    let sway = Vec2::new((rt * 1.3).sin() * 3.0, (rt * 2.6).sin() * 4.0) + Vec2::new(view.x * 0.5, -80.0) * (1.0 - (t / 0.8).min(1.0)).powi(3);
    (at + sway, deep > -0.01)
}

/// Deux petites fees nouent un ruban d'or autour du coffre (centre `c`) : `front` : la moitie qui passe devant, sinon celle de derriere.
fn ribbon(list: &mut DrawList, ctx: &Ctx, c: Vec2, t: f32, rt: f32, front: bool) {
    let seal = sealed(t);
    if seal <= 0.0 {
        return;
    }
    let deep = |k: f32, t: f32| (t * 2.6 + k * PI).sin();
    let path = |k: f32, t: f32| c + Vec2::new((t * 2.6 + k * PI).cos() * (88.0 + 8.0 * (t * 1.7 + k).sin()), deep(k, t) * 24.0 + (t * 3.7 + k * 2.0).sin() * 9.0);
    let here = |k: f32, t: f32| (deep(k, t) >= 0.0) == front;
    list.set(Space::Ui, Blend::Add);
    for k in 0..2 {
        for g in 1..46 {
            let back = g as f32 * 0.022;
            if here(k as f32, t - back) {
                let q = path(k as f32, t - back) + Vec2::new(0.0, back * 14.0 + (hash(g + k * 60) - 0.5) * 5.0);
                spark(list, &ctx.atlas.white, q, if g < 16 { 3.0 } else { 2.0 }, with_alpha(if g % 5 == 0 { WHITE } else { GOLD }, seal * (1.0 - g as f32 / 46.0)));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    for k in 0..2 {
        if here(k as f32, t) {
            let (q, v) = (path(k as f32, t), path(k as f32, t + 0.02));
            put(list, ctx, "fairy_small", "0", q, 2.0, rt + k as f32 * 0.05, Params::default().flip(v.x > q.x).color(with_alpha(WHITE, seal)));
        }
    }
}

/// Par-dessus le decor du titre.
pub fn draw_scene(list: &mut DrawList, ctx: &Ctx, lang: &Lang, guests: &[Guest], t: f32) {
    let view = ctx.view;
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let rt = ctx.real_time as f32;
    let cx = (view.x * 0.5).round();
    let floor = (view.y * 0.70).round();
    // hors du temps : une nuit violette, ses etoiles, une clairiere eclairee sous le coffre
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    let dusk = (t / 0.6).min(1.0);
    let bands = 20;
    for k in 0..bands {
        let u = k as f32 / (bands - 1) as f32;
        let (y0, y1) = ((floor * k as f32 / bands as f32).round(), (floor * (k + 1) as f32 / bands as f32).round());
        list.rect(white, Vec2::new(0.0, y0), Vec2::new(view.x, y1 - y0), [0.008 + 0.060 * u * u, 0.004 + 0.022 * u * u, 0.030 + 0.115 * u * u, dusk]);
    }
    for k in 0..80u32 {
        let p = Vec2::new(hash(k * 3) * view.x, hash(k * 3 + 1) * floor * 0.9).round();
        let a = 0.2 + 0.5 * (t * (0.7 + hash(k)) + k as f32).sin().max(0.0);
        list.rect(white, p, Vec2::splat(if k % 9 == 0 { 2.0 } else { 1.0 }), [0.85, 0.75, 1.0, a * dusk]);
    }
    list.rect(white, Vec2::new(0.0, floor - 14.0), Vec2::new(view.x, view.y - floor + 14.0), [0.020, 0.010, 0.048, dusk]);
    for k in 0..24 {
        let u = 1.0 - k as f32 / 24.0;
        let s = Vec2::new(view.x * 0.9 * u, 62.0 * u);
        for j in 0..20 {
            // ellipse, en tranches
            let v = (j as f32 + 0.5) / 10.0 - 1.0;
            let w = s.x * (1.0 - v * v).sqrt();
            list.rect(white, Vec2::new(cx - w * 0.5, floor + 4.0 + v * s.y * 0.5).round(), Vec2::new(w, (s.y / 20.0).max(1.0)).round(), [0.30, 0.16, 0.50, 0.035 * dusk]);
        }
    }
    let mouth = Vec2::new(cx, floor - 56.0);
    let shut = t >= CLOSE;
    let inside = guests.iter().enumerate().filter(|(k, _)| t >= start(*k) + RUN + JUMP).count() as f32;
    let glow = if shut { (1.0 - (t - CLOSE) / 0.4).max(0.0) } else { ((t - OPEN) / 0.5).clamp(0.0, 1.0) };
    if glow > 0.0 {
        // l'air s'engouffre dans le coffre : un autre monde l'attend
        comets(list, ctx, mouth, 150.0 + 40.0 * inside, t - OPEN, 26 + 14 * inside as u32, 0.85 * glow, |k| [PINK, GOLD, WHITE][k as usize % 3]);
        // colonne de lumiere qui sort du coffre
        list.set(Space::Ui, Blend::Add);
        for k in 0..8 {
            let w = 84.0 - k as f32 * 9.0;
            list.rect(white, Vec2::new(cx - w * 0.5, 0.0).round(), Vec2::new(w, mouth.y), [0.5, 0.35, 0.6, (0.02 + 0.012 * inside) * glow]);
        }
        for k in 0..26u32 {
            let ph = (t * (0.35 + 0.3 * hash(k)) + hash(k + 40)).fract();
            let p = mouth + Vec2::new((hash(k + 80) - 0.5) * 90.0, -ph * mouth.y * 0.9);
            spark(list, white, p, 2.0, with_alpha(if k % 3 == 0 { GOLD } else { PINK }, (1.0 - ph) * glow));
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    // les heros attendent en file, avancent d'un rang, puis courent et sautent
    let spot = |k: f32| cx - 104.0 - 50.0 * k;
    let mut names = Vec::new();
    for (k, g) in guests.iter().enumerate().rev() {
        let v = t - start(k);
        if v >= RUN + JUMP {
            continue;
        }
        let gone = (0..k).map(|j| ((t - start(j) - 0.2) / 0.5).clamp(0.0, 1.0)).sum::<f32>();
        let x0 = spot(k as f32 - gone) - (1.0 - (t / 0.7).min(1.0)).powi(2) * 120.0;
        let take = cx - 74.0;
        let (at, sc, a) = if v < 0.0 {
            (Vec2::new(x0, floor), 3.0, 1.0)
        } else if v < RUN {
            (Vec2::new(x0 + (take - x0) * v / RUN, floor), 3.0, 1.0)
        } else {
            let u = (v - RUN) / JUMP;
            let y = floor + (mouth.y - floor) * u - (u * PI).sin() * 92.0;
            (Vec2::new(take + (cx - take) * u, y), 3.0 - 1.9 * u * u, 1.0 - ((u - 0.85) / 0.15).max(0.0))
        };
        let moving = v >= 0.0 || t < 0.7 || (gone.fract() > 0.0);
        let f = ctx.atlas.frame(g.run.0, if moving { t * 1.4 } else { 0.0 });
        // grands personnages : ils restent sous 84 px
        let sc = sc * (28.0 / chars::tallest(ctx.atlas.anim(g.run.0))).min(1.0);
        list.frame(f, at.round(), &Params::default().scale(Vec2::splat(sc)).flip(g.run.1).color([1.0, 1.0, 1.0, a]));
        if v >= 0.0 {
            names.push((k, v));
        }
    }
    // le ruban et la fee qui tournent autour du coffre : ceux qui sont de l'autre cote d'abord, le coffre les cache
    ribbon(list, ctx, Vec2::new(cx, floor - 30.0), t, rt, false);
    let (at, front) = fairy_at(cx, floor, view, t, rt);
    if !front {
        dust(list, white, at, rt, 9);
        put(list, ctx, "fairy", "0", at, 2.0, rt, Params::default());
    }
    put(list, ctx, "chest_big", if (OPEN..CLOSE).contains(&t) { "open" } else { "closed" }, Vec2::new(cx, floor + if shut && t < CLOSE + 0.08 { 3.0 } else { 0.0 }), 3.0, 0.0, Params::default());
    // chaque heros entre dans une bouffee de poussiere, trois coeurs s'en echappent
    for k in 0..guests.len() {
        let age = t - start(k) - RUN - JUMP;
        if (0.0..2.2).contains(&age) {
            fling(list, ctx, mouth, age, 46, Vec2::new(210.0, 230.0), k as u32 * 7 + 3, 1.0, |j| if j % 3 == 0 { WHITE } else if j % 3 == 1 { GOLD } else { PINK });
            put(list, ctx, "fx_poof", "0", mouth, 3.0, age, Params::default().flash([PINK[0], PINK[1], PINK[2]], 0.6).color(with_alpha(WHITE, if age < 0.4 { 0.9 } else { 0.0 })));
        }
        if (0.0..1.3).contains(&age) {
            for j in 0..3u32 {
                let r = |n: u32| hash(j * 5 + n + k as u32 * 40 + 11);
                let p = mouth + Vec2::new((r(0) - 0.5) * 90.0 + (age * 4.0 + r(1) * TAU).sin() * 5.0, -age * (34.0 + 34.0 * r(2)));
                put(list, ctx, "heart_small", "0", p, 2.0, 0.0, Params::default().color(with_alpha(WHITE, (1.3 - age).min(1.0))));
            }
        }
    }
    if front {
        dust(list, white, at, rt, 9);
        put(list, ctx, "fairy", "0", at, 2.0, rt, Params::default());
    }
    let seal = sealed(t);
    if seal > 0.0 {
        // sceau : la Triforce s'imprime sur le coffre, un anneau d'or se referme dessus
        let c = Vec2::new(cx, floor - 30.0);
        motes(list, ctx, c - Vec2::new(150.0, 60.0), Vec2::new(300.0, 100.0), t - SEAL, 50, 26.0, seal, |k| if k % 4 == 0 { PINK } else { GOLD });
        prestige_triforce(list, ctx, c, &Tri { n: 8, k: 1.0 + 1.6 * (1.0 - seal), lit: [1.0; 3], glow: 1.0 - seal, alpha: seal, ..Default::default() });
        ribbon(list, ctx, c, t, rt, true);
    }
    // textes : le nom de celui qui saute, sous le coffre ; puis le mot de la fee, en haut
    let ty = (view.y * 0.15).round();
    for (k, v) in names {
        let a = (v / 0.2).min(1.0);
        text(list, main, &guests[k].name, Vec2::new(cx, floor + 24.0), if main.measure(&guests[k].name) as f32 * 2.0 < view.x - 20.0 { 2.0 } else { 1.0 }, with_alpha(GOLD, a), Align::Center);
    }
    if seal > 0.0 {
        let w = (view.x - 40.0).min(460.0);
        for (i, l) in wrap(main, lang.get("ui.shelter.done"), w, 1.0).iter().enumerate() {
            text(list, main, l, Vec2::new((view.x * 0.5).round(), ty + i as f32 * crate::hud::LINE), 1.0, with_alpha(PINK, seal), Align::Center);
        }
    }
    let out = ((t - END + 0.5) / 0.5).clamp(0.0, 1.0);
    list.rect(white, Vec2::ZERO, view, [1.0, 0.9, 0.98, out * out]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Trois heros gardes au prestige, boutique comprise ; les autres reviennent comme a la premiere fois, ceux des statistiques
    /// apres une partie jouee ; le personnage des trophees reste.
    #[test]
    fn three_heroes_cross_the_prestige() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut c = crate::content::load_content(&root);
        let meta = crate::meta::Meta::load(&root);
        let mut p = Profile::fresh(0, "ZELDA", 0);
        p.stages = c.maps.keys().map(|m| (m.clone(), crate::profile::StageRecord { wins: 1, ..Default::default() })).collect();
        (p.totals.kills, p.totals.bosses, p.totals.best_level, p.totals.runs) = (1_000_000, 10_000, 99, 80);
        let shop = chars::for_sale(&c, true)[0].0.clone();
        p.chars_bought.insert(shop.clone());
        p.trophies_done = true;
        chars::apply_skins(&mut c, &p, &meta);
        let secret: Vec<String> = c.characters.iter().filter(|(_, d)| d.unlock == Some(UnlockDef::AllTrophies)).map(|(id, _)| id.clone()).collect();
        assert!(!secret.is_empty());
        let mut s = Shelter::new(&c, &p);
        assert!(s.ids.contains(&shop) && secret.iter().all(|id| !s.ids.contains(id)));
        let by = |want: fn(&UnlockDef) -> bool| s.ids.iter().find(|id| c.characters[*id].unlock.as_ref().is_some_and(want)).unwrap().clone();
        let (win, kills) = (by(|u| matches!(u, UnlockDef::Win(_))), by(|u| matches!(u, UnlockDef::Kills(_))));
        assert_eq!((s.toggle(&shop), s.toggle(&win), s.full()), (Some(true), Some(true), false));
        let other = s.ids.iter().find(|id| ![&shop, &win, &kills].contains(id)).unwrap().clone();
        assert_eq!((s.toggle(&kills), s.toggle(&other), s.toggle(&kills)), (Some(true), None, Some(false)));
        assert_eq!(s.toggle(&kills), Some(true));
        let open = |p: &Profile| -> Vec<String> { c.characters.iter().filter(|(_, d)| d.unlock.is_some() && chars::unlocked(&c, d, p)).map(|(id, _)| id.clone()).collect() };
        p.ascend(1);
        p.shelter(&s.picked, |id| matches!(c.characters[id].unlock, Some(UnlockDef::Shop(_))));
        let mut want: Vec<String> = s.picked.iter().chain(&secret).cloned().collect();
        want.sort();
        let mut got = open(&p);
        got.sort();
        assert_eq!(got, want);
        assert!(p.chars_bought.contains(&shop));
        // une partie jouee : ceux des statistiques reviennent, pas ceux des stages
        p.totals.runs += 1;
        let after = open(&p);
        let stat = |id: &String| matches!(c.characters[id].unlock, Some(UnlockDef::Kills(_) | UnlockDef::Bosses(_) | UnlockDef::Level(_)));
        assert!(c.characters.keys().filter(|id| stat(id)).all(|id| after.contains(id)));
        assert!(c.characters.iter().filter(|(id, d)| **id != win && matches!(d.unlock, Some(UnlockDef::Win(_)))).all(|(id, _)| !after.contains(id)));
        // prestige suivant : d'autres heros prennent leur place
        p.ascend(2);
        assert!(p.saved_chars.is_empty() && p.trophies_done);
    }
}
