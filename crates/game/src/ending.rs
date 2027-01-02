//! Fin du jeu (1.0) : premiere victoire sur Ganon. Mort epique (plein ecran, partie figee), puis au
//! portail de sortie le generique (les personnages du jeu courent de droite a gauche en bas de
//! l'ecran), et la fee felicite le joueur au retour sur l'ecran titre (`fairy_tip::Talk::Victory`).
use crate::flourish;
use crate::hub::SOFT;
use crate::hud::{text, wrap, GOLD};
use crate::lang::Lang;
use crate::title::{self, TitleVis, Tri};
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::Content;
use std::f32::consts::TAU;

/// Duree de la mort de Ganon (s), et debut du blanc total.
pub const DEATH: f32 = 6.0;
const WHITE_AT: f32 = 3.7;
/// Explosions par seconde autour de Ganon, jusqu'au blanc.
pub const BLASTS: f32 = 7.0;

/// Sons de la mort de Ganon : (instant, son, volume, hauteur).
pub const DEATH_SFX: [(f32, &str, f32, f32); 17] = [
    (0.0, "boss_die", 1.0, 0.8),
    (0.0, "quake", 1.0, 1.0),
    (0.05, "screen_rumble", 1.0, 0.9),
    (0.4, "explosion", 0.9, 0.9),
    (0.75, "explosion", 0.9, 1.1),
    (1.05, "bomb", 0.9, 0.8),
    (1.4, "explosion", 0.9, 1.0),
    (1.7, "explosion", 1.0, 0.85),
    (2.0, "bomb", 0.9, 1.2),
    (2.3, "bombos", 1.0, 1.0),
    (2.7, "explosion", 1.0, 0.75),
    (3.0, "explosion", 1.0, 1.0),
    (3.3, "ether", 0.9, 0.9),
    (3.6, "storm_thunder", 1.0, 1.0),
    (3.7, "screen_clear", 1.0, 0.8),
    (3.75, "boss_die", 1.0, 0.6),
    (4.6, "victory", 0.8, 1.0),
];

/// Nombre pseudo-aleatoire stable dans [0, 1).
fn hash(x: u32) -> f32 {
    let mut v = x.wrapping_mul(2_654_435_761) ^ 0x9e37_79b9;
    v ^= v >> 15;
    v = v.wrapping_mul(2_246_822_519);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65536.0
}

/// Decalage (monde) de la k-ieme explosion autour de Ganon : de plus en plus large.
pub fn blast_offset(k: u32) -> Vec2 {
    let a = hash(k * 2) * TAU;
    let r = 8.0 + hash(k * 2 + 1) * (18.0 + k as f32 * 2.5);
    Vec2::new(a.cos() * r, a.sin() * r * 0.7 - 16.0)
}

pub(crate) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Plein ecran pendant la mort de Ganon (`at` : Ganon, en pixels d'interface) : voile rouge sombre,
/// lueur qui enfle, eclairs, explosions et chauves-souris de feu (1.5.4 : plus de rayons), blanc total, puis « Ganon est vaincu ! ». `wtf` (Pyramid of WTF?) :
/// la meme scene, de toutes les couleurs.
pub fn draw_death(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, at: Vec2, t: f32, wtf: bool) {
    use crate::worldrec::rainbow;
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    let veil = smooth(0.0, 1.0, t) * (1.0 - smooth(WHITE_AT, WHITE_AT + 0.4, t));
    let dark = if wtf { with_alpha(rainbow(t * 0.4), 0.3 * veil) } else { [0.22, 0.0, 0.06, 0.5 * veil] };
    list.rect(white, Vec2::ZERO, view, dark);
    // la lumiere le ronge : lueur qui enfle, eclairs qui claquent, explosions ca et la, ses chauves-souris de feu s'enfuient
    let grow = smooth(0.2, 3.2, t);
    let fade = (1.0 - smooth(WHITE_AT + 0.2, WHITE_AT + 0.6, t)) * smooth(0.05, 0.4, t);
    let tint = |k: u32| if wtf { rainbow(k as f32 * 0.137 + t * 0.3) } else { [GOLD, rgb(255, 250, 235), rgb(255, 120, 60)][k as usize % 3] };
    flourish::halo(list, ctx, at, Vec2::new(60.0 + view.x * 0.5 * grow, 50.0 + view.y * 0.5 * grow), tint(0), (0.35 + 0.35 * grow) * fade);
    flourish::arcs(list, ctx, at, 14.0, 60.0 + view.x * 0.34 * grow, t + 3.0, 8 + (34.0 * grow) as u32, fade, tint);
    flourish::comets(list, ctx, at, view.x * 0.55, t, (90.0 * grow) as u32, fade, tint);
    flourish::fling(list, ctx, at, t, 120, Vec2::new(420.0, 320.0), 3, fade, tint);
    flourish::sprinkle(list, ctx, "fx_explosion", at - Vec2::new(70.0, 62.0), Vec2::new(140.0, 104.0), t, 8 + (10.0 * grow) as u32, 1.0 + (grow * 1.4).floor(), fade);
    if let Some(b) = ctx.atlas.find("shot_fire_bat", "0") {
        for k in 0..16u32 {
            let r = |j: u32| hash(k * 41 + j + 7);
            let age = t - 0.4 - 2.4 * r(0);
            if age > 0.0 {
                let way = Vec2::from_angle(r(1) * TAU) * Vec2::new(1.0, 0.7) * (50.0 + 90.0 * r(2)) * age;
                let p = at + way + Vec2::new((age * (3.0 + 3.0 * r(3))).sin() * 16.0, (age * (4.0 + 3.0 * r(4)) + r(5) * TAU).sin() * 12.0);
                let mut c = if wtf { rainbow(r(6)) } else { [1.0; 4] };
                c[3] = (age * 4.0).min(1.0) * fade;
                list.frame(ctx.atlas.frame(b, age + r(6)), p.round(), &Params::default().scale(Vec2::splat(if r(6) < 0.4 { 2.0 } else { 1.0 })).color(c));
            }
        }
    }
    // eclair blanc au coup final, blanc total, retour
    let first = 1.0 - smooth(0.0, 0.25, t);
    let out = smooth(WHITE_AT - 0.3, WHITE_AT, t) * (1.0 - smooth(WHITE_AT + 0.5, DEATH - 0.3, t));
    let a = first.max(out);
    if a > 0.0 && wtf {
        // bandes de l'arc-en-ciel qui defilent en biais, a la place du blanc
        let w = (view.x / 64.0).ceil();
        for k in 0..64 {
            let c = rainbow(k as f32 / 64.0 - t * 0.5);
            let c = [0.25 + 0.75 * c[0], 0.25 + 0.75 * c[1], 0.25 + 0.75 * c[2], a];
            list.rect(white, Vec2::new(k as f32 * w, 0.0), Vec2::new(w, view.y), c);
        }
    } else if a > 0.0 {
        list.rect(white, Vec2::ZERO, view, [1.0, 1.0, 1.0, a]);
    }
    // titre
    let ta = smooth(WHITE_AT + 0.4, WHITE_AT + 0.8, t) * (1.0 - smooth(DEATH - 0.5, DEATH, t));
    if ta > 0.0 {
        // sous la rangee des reliques du HUD, meme en 4:3
        let y = (view.y * 0.34).round();
        if wtf {
            crate::worldrec::rainbow_text(list, main, lang.get("ending.ganon_down"), Vec2::new((view.x * 0.5).round(), y), 3.0, t, ta);
        } else {
            text(list, main, lang.get("ending.ganon_down"), Vec2::new((view.x * 0.5).round(), y), 3.0, with_alpha(GOLD, ta), Align::Center);
        }
    }
}

/// Une ligne du generique (position dans le rouleau).
struct Line {
    y: f32,
    x: f32,
    text: String,
    scale: f32,
    color: Color,
    /// Titre de section : un filet dore et un triangle de chaque cote.
    head: bool,
}

/// Generique : `data/credits.ron` (titres traduits, noms), mis en page pour une largeur de vue.
pub struct Credits {
    lines: Vec<Line>,
    /// 1.6.0 : apres les stages du DLC, un dessin de The Minish Cap entre deux sections (haut dans le rouleau, numero).
    /// Defilement ou le message de fin est au centre de l'ecran (le rouleau s'y arrete).
    pub stop: f32,
    width: f32,
    /// Milieu de la Triforce, au-dessus du mot de l'auteur.
    tri: f32,
}

/// Sections du fichier : (cle du titre, noms, colonnes).
type Sections = Vec<(String, Vec<String>, usize)>;

/// Vitesse du rouleau (pixels d'interface par seconde).
pub const SPEED: f32 = 26.0;
/// Milieu du logo, au-dessus des lignes.
const LOGO_Y: f32 = -24.0;
/// Hauteur reservee en bas au defile des personnages.
fn parade_h(view: Vec2) -> f32 {
    (view.y * 0.3).round()
}

impl Credits {
    pub fn new(ctx: &Ctx, lang: &Lang) -> Credits {
        let view = ctx.view;
        let main = ctx.atlas.font("main");
        let sections: Sections = engine::vfs::read_string(&ctx.root.join("data/credits.ron"))
            .and_then(|t| ron::from_str(&t).map_err(|e| log::warn!("credits.ron : {e}")).ok())
            .unwrap_or_default();
        let mut lines = Vec::new();
        let cx = (view.x * 0.5).round();
        // sous le logo, qui sort de derriere l'herbe et se forme en montant
        let mut y = LOGO_Y + 84.0;
        let mut heads = Vec::new();
        let mut push = |y: f32, x: f32, s: &str, scale: f32, color: Color| lines.push(Line { y, x, text: s.to_string(), scale, color, head: false });
        push(y, cx, "A Survivor to the Past", 3.0, GOLD);
        y += 54.0;
        push(y, cx, lang.get("credits.by"), 1.0, SOFT);
        y += 16.0;
        push(y, cx, "Deuce (Holy C)", 2.0, WHITE);
        y += 64.0;
        for (key, names, cols) in &sections {
            heads.push(y);
            push(y, cx, lang.get(key), 1.0, GOLD);
            y += 22.0;
            let cols = (*cols).clamp(1, 3);
            let col_w = (view.x - 40.0).min(420.0) / cols as f32;
            let x0 = cx - col_w * cols as f32 * 0.5 + col_w * 0.5;
            let owners = cols == 1 && names.iter().any(|n| n.starts_with("# "));
            for (i, n) in names.iter().enumerate() {
                // une colonne : « # Ayant droit » en titre, puis une ligne par oeuvre (personnages), coupee a la largeur
                if owners && n.starts_with("# ") {
                    y += if i == 0 { 0.0 } else { 10.0 };
                    push(y, cx, &n[2..], 1.0, GOLD);
                    y += crate::hud::LINE;
                    continue;
                }
                if owners {
                    for l in wrap(main, n, col_w, 1.0) {
                        push(y, cx, &l, 1.0, SOFT);
                        y += crate::hud::LINE;
                    }
                    continue;
                }
                let c = i % cols;
                push(y, (x0 + col_w * c as f32).round(), n, 1.0, WHITE);
                if c + 1 == cols || i + 1 == names.len() {
                    y += 15.0;
                }
            }
            y += 40.0;
        }
        // mot de l'auteur, centre a l'arret du rouleau
        y += 30.0;
        let top = y;
        let tri = y + 21.0;
        y += 58.0;
        for l in wrap(main, lang.get("credits.thanks"), (view.x - 48.0).min(400.0), 1.0) {
            push(y, cx, &l, 1.0, WHITE);
            y += crate::hud::LINE;
        }
        y += 10.0;
        push(y, cx, lang.get("credits.sign"), 1.0, GOLD);
        y += 40.0;
        push(y, cx, lang.get("credits.end"), 2.0, GOLD);
        y += 24.0;
        let area = view.y - parade_h(view);
        // ligne a l'ecran = zone + 8 - defilement + y : le message de fin s'arrete au milieu de la zone
        let stop = ((top + y) * 0.5 + area * 0.5 + 8.0).max(0.0);
        for l in &mut lines {
            l.head = heads.contains(&l.y);
        }
        Credits { lines, stop, width: view.x, tri }
    }

    /// Mise en page faite pour une autre largeur (fenetre redimensionnee).
    pub fn stale(&self, ctx: &Ctx) -> bool {
        self.width != ctx.view.x
    }
}

/// 1.5.3 : boutons du generique au doigt, sur le defile des personnages, dans le style de la galerie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pad {
    /// Retour a « A propos » (generique revu depuis le menu seulement).
    Back,
    /// Tenus : le rouleau recule, avance vite.
    Rewind,
    Fast,
    /// Au message de fin, puis « Continuer ».
    Skip,
}

const PAD_R: f32 = 20.0;
/// Fond plein : les personnages passent derriere sans gener la lecture.
const PAD_BACK: Color = rgb(4, 6, 14);

/// Boutons montres et leur centre ; `replay` : generique revu depuis le menu ; `end` : rouleau arrete.
pub fn pads(view: Vec2, replay: bool, end: bool) -> Vec<(Pad, Vec2)> {
    let y = view.y - 52.0;
    let x = view.x - 46.0;
    [(Pad::Back, Vec2::new(46.0, y)), (Pad::Rewind, Vec2::new(x - 108.0, y)), (Pad::Fast, Vec2::new(x - 54.0, y)), (Pad::Skip, Vec2::new(x, y))]
        .into_iter()
        .filter(|(p, _)| match p {
            Pad::Back => replay,
            Pad::Fast => !end,
            _ => true,
        })
        .collect()
}

/// Bouton sous le doigt (marge de 6 pixels, comme en partie).
pub fn pad_at(pads: &[(Pad, Vec2)], p: Vec2) -> Option<Pad> {
    pads.iter().find(|(_, c)| p.distance(*c) <= PAD_R + 6.0).map(|(b, _)| *b)
}

/// Vitesse du rouleau avec les boutons tenus : x5 en avant, x5 en arriere, sinon None.
pub fn pad_speed(pads: &[(Pad, Vec2)], fingers: impl Iterator<Item = Vec2>) -> Option<f32> {
    fingers.filter_map(|p| pad_at(pads, p)).find_map(|b| match b {
        Pad::Fast => Some(5.0),
        Pad::Rewind => Some(-5.0),
        _ => None,
    })
}

/// Triangle plein de 9 pixels de haut, pointe a droite (`dir` 1) ou a gauche (-1), a partir de `at` (base, milieu).
fn wedge(list: &mut DrawList, white: &Frame, at: Vec2, dir: f32, color: Color) {
    for i in 0..5 {
        let h = 9.0 - i as f32 * 2.0;
        let x = if dir > 0.0 { at.x + i as f32 } else { at.x - 1.0 - i as f32 };
        list.rect(white, Vec2::new(x, at.y - 4.0 + i as f32), Vec2::new(1.0, h), color);
    }
}

pub fn draw_pads(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, pads: &[(Pad, Vec2)], end: bool) {
    let main = ctx.atlas.font("main");
    let ink = with_alpha(WHITE, 0.95);
    for &(b, c) in pads {
        let c = c.round();
        let on = ctx.input.touches.iter().any(|t| pad_at(&[(b, c)], t.pos / ctx.scale as f32).is_some());
        crate::touch::disc(list, white, c, PAD_R, if on { rgb(26, 24, 44) } else { PAD_BACK });
        crate::touch::ring(list, white, c, PAD_R, with_alpha(if on { GOLD } else { WHITE }, if on { 1.0 } else { 0.75 }));
        let label = match b {
            Pad::Back => {
                wedge(list, white, c + Vec2::new(-1.0, 0.0), -1.0, ink);
                list.rect(white, c + Vec2::new(-1.0, -1.0), Vec2::new(7.0, 3.0), ink);
                "ui.back"
            }
            Pad::Rewind => {
                for x in [0.0, 6.0] {
                    wedge(list, white, c + Vec2::new(x, 0.0), -1.0, ink);
                }
                continue;
            }
            Pad::Fast => {
                for x in [-6.0, 0.0] {
                    wedge(list, white, c + Vec2::new(x, 0.0), 1.0, ink);
                }
                continue;
            }
            Pad::Skip => {
                wedge(list, white, c + Vec2::new(if end { -2.0 } else { -4.0 }, 0.0), 1.0, ink);
                if !end {
                    list.rect(white, c + Vec2::new(2.0, -4.0), Vec2::new(2.0, 9.0), ink);
                }
                if end { "ui.continue" } else { "ui.skip" }
            }
        };
        // fond sous le mot : les personnages passent derriere
        let s = lang.get(label);
        let w = main.measure(s) as f32;
        let y = c.y + PAD_R + 4.0;
        list.rect(white, Vec2::new((c.x - w * 0.5).round() - 4.0, y), Vec2::new(w + 8.0, 16.0), PAD_BACK);
        text(list, main, s, Vec2::new(c.x, crate::hud::mid_y(main, y, 16.0, 1.0)), 1.0, WHITE, Align::Center);
    }
}

/// Melange de deux couleurs.
fn mix(a: [f32; 3], b: [f32; 3], u: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

/// Astre (lune, soleil) : disque en pixels du decor, coupe a l'horizon.
fn orb(list: &mut DrawList, white: &Frame, c: Vec2, r: i32, k: f32, horizon: f32, col: Color) {
    for y in -r..r {
        let h = y as f32 + 0.5;
        let half = ((r * r) as f32 - h * h).max(0.0).sqrt().round() * k;
        let (y0, y1) = ((c.y + y as f32 * k).round(), (c.y + (y + 1) as f32 * k).round().min(horizon));
        if y1 > y0 {
            list.rect(white, Vec2::new((c.x - half).round(), y0), Vec2::new(2.0 * half.round(), y1 - y0), col);
        }
    }
}

/// Ciel entre les cimes de la foret : lignes 75 a 77 du decor (debut, fin).
#[rustfmt::skip]
const TREETOPS: [&[(u8, u8)]; 3] = [
    &[(0, 3), (5, 19), (21, 35), (37, 51), (53, 67), (69, 83), (85, 99), (101, 115), (117, 139), (141, 155), (157, 171), (173, 187), (189, 203), (205, 216)],
    &[(0, 2), (6, 11), (14, 18), (22, 27), (30, 34), (38, 43), (46, 50), (54, 59), (62, 66), (70, 75), (78, 82), (86, 91), (94, 98), (102, 106), (110, 114), (118, 122), (126, 131), (134, 138), (142, 147), (150, 154), (158, 163), (166, 170), (174, 179), (182, 186), (190, 195), (198, 202), (206, 216)],
    &[(0, 1), (7, 9), (15, 17), (23, 25), (31, 33), (39, 41), (47, 49), (55, 57), (63, 65), (71, 73), (79, 81), (87, 89), (95, 97), (103, 105), (111, 113), (119, 121), (127, 129), (135, 137), (143, 145), (151, 153), (159, 161), (167, 169), (175, 177), (183, 185), (191, 193), (199, 201), (207, 209), (211, 214), (215, 216)],
];

/// Decor du generique : le lac de l'ecran titre, l'orage passe. `dawn` : 0 (nuit, lune, etoiles) a 1 (le jour se leve).
fn draw_night(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, ground: f32, t: f32, dawn: f32) {
    let (view, white) = (ctx.view, &ctx.atlas.white);
    let l = title::layout(view, 4);
    let (k, at) = (l.k, |x: f32, y: f32| l.bg_pos + Vec2::new(x, y) * l.k);
    let tint = mix([0.075, 0.085, 0.17], [0.46, 0.30, 0.33], dawn);
    list.frame(ctx.atlas.frame(v.bg, 0.0), l.bg_pos, &Params::default().scale(Vec2::splat(k)).color([tint[0], tint[1], tint[2], 1.0]));
    // cime des arbres ; le ciel va jusqu'au chateau
    let horizon = at(0.0, 75.0).y.round();
    let night = (1.0 - dawn * 1.6).max(0.0);
    let sky = at(212.0, 0.0).x.min(view.x);
    list.set(Space::Ui, Blend::Add);
    for n in 0..70u32 {
        let p = Vec2::new((hash(n * 3) * sky).round(), (hash(n * 3 + 1) * (horizon - 26.0 * k)).round());
        let tw = (0.35 + 0.35 * (t * (0.8 + hash(n * 3 + 2) * 2.0) + n as f32).sin()) * night;
        list.rect(white, p, Vec2::ONE, with_alpha(WHITE, tw));
        // quelques-unes en croix, quand elles brillent le plus
        if n % 9 == 0 && tw > 0.5 {
            list.rect(white, p - Vec2::new(1.0, 0.0), Vec2::new(3.0, 1.0), with_alpha(WHITE, tw - 0.4));
            list.rect(white, p - Vec2::new(0.0, 1.0), Vec2::new(1.0, 3.0), with_alpha(WHITE, tw - 0.4));
        }
    }
    // une etoile filante de temps en temps
    let (n, u) = ((t / 11.0) as u32, (t / 11.0).fract() * 11.0);
    if u < 0.7 && n > 0 {
        let from = Vec2::new((0.35 + 0.6 * hash(n * 5 + 900)) * sky, (0.06 + 0.2 * hash(n * 5 + 901)) * view.y);
        for i in 0..14 {
            let p = from + Vec2::new(-1.0, 0.45) * (u * 190.0 - i as f32 * 2.5);
            list.rect(white, p.round(), Vec2::ONE, with_alpha(WHITE, night * (1.0 - i as f32 / 14.0) * (u / 0.7 * std::f32::consts::PI).sin()));
        }
    }
    // la lune descend et palit
    let moon = at(164.0, 22.0 + 30.0 * dawn);
    let m = (1.0 - dawn * 1.4).max(0.0);
    for r in [15, 12] {
        orb(list, white, moon, r, k, horizon, [0.25, 0.32, 0.6, 0.10 * m]);
    }
    list.set(Space::Ui, Blend::Alpha);
    orb(list, white, moon, 9, k, horizon, [0.62, 0.66, 0.74, 0.9 * m]);
    for (x, y, r) in [(-3.0, -2.0, 2), (3.0, 2.0, 3), (-2.0, 5.0, 1)] {
        orb(list, white, moon + Vec2::new(x, y) * k, r, k, horizon, [0.40, 0.45, 0.58, 0.9 * m]);
    }
    // l'aube : le ciel rougit au-dessus de la foret, par bandes de 3 pixels du decor, jusqu'au mur du chateau (dont le haut
    // monte vers la tour) ; puis le soleil
    list.set(Space::Ui, Blend::Add);
    // (bords arrondis comme ceux de l'image agrandie, `texel` dans gfx.rs : aucun lisere bleu)
    let snap = |x: f32, y: f32| l.bg_pos + (Vec2::new(x, y) * k - Vec2::splat(0.5)).ceil();
    let mut glow = |row: i32, x0: f32, x1: f32| {
        let u = ((row - 6) / 3) as f32 / 23.0;
        let p = snap(x0, row as f32);
        list.rect(white, p, snap(x1, row as f32 + 1.0) - p, [0.62 * u * u, 0.21 * u * u, 0.05 * u * u, dawn]);
    };
    for row in 6..75 {
        // bord du ciel, releve ligne par ligne sur l'image du decor
        let edge = match row {
            16 | 17 => 241.0,
            ..=39 => 240.0,
            40 => 237.0,
            41 => 235.0,
            42 => 233.0,
            43 => 221.0,
            44 => 219.0,
            45 => 218.0,
            46 | 56 | 57 => 217.0,
            _ => 216.0,
        };
        glow(row, 0.0, edge);
    }
    // un pixel de ciel entre deux pierres, puis le ciel entre les cimes
    glow(43, 231.0, 232.0);
    for (i, gaps) in TREETOPS.iter().enumerate() {
        for &(x0, x1) in *gaps {
            glow(75 + i as i32, x0 as f32, x1 as f32);
        }
    }
    let up = smooth(0.55, 1.0, dawn);
    let sun = at(86.0, 88.0 - 22.0 * up);
    for r in [19, 15, 12] {
        orb(list, white, sun, r, k, horizon, [0.5, 0.2, 0.04, 0.16 * up]);
    }
    list.set(Space::Ui, Blend::Alpha);
    orb(list, white, sun, 9, k, horizon, [1.0, 0.66, 0.26, up]);
    // reflets de l'astre sur le lac
    list.set(Space::Ui, Blend::Add);
    for (x, a, col) in [(moon.x, m, [0.35, 0.42, 0.65]), (sun.x, up, [0.9, 0.45, 0.12])] {
        let mut y = at(0.0, 89.0).y.round();
        let mut i = 0;
        while y < ground {
            let w = (5.0 + 5.0 * hash(i + 300) + 3.0 * (t * 1.6 + i as f32 * 1.9).sin()) * k;
            let dx = (t * 0.9 + i as f32 * 2.3).sin() * 1.5 * k;
            list.rect(white, Vec2::new((x + dx - w).round(), y), Vec2::new((2.0 * w).round(), k.round().max(1.0)), [col[0], col[1], col[2], 0.35 * a]);
            y += (2.0 * k).round();
            i += 1;
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Herbe du premier stage sous les coureurs : touffes, fleurs, et des buissons au fond.
fn draw_meadow(list: &mut DrawList, ctx: &Ctx, ground: f32, light: [f32; 3]) {
    let (view, atlas) = (ctx.view, &ctx.atlas);
    let prm = Params::default().color([light[0], light[1], light[2], 1.0]);
    let tiles = atlas.tiles("grass");
    if tiles.is_empty() {
        return;
    }
    let mut y = ground;
    let mut row = 0;
    while y < view.y {
        for x in 0..(view.x / 16.0).ceil() as u32 {
            let h = hash(row * 97 + x + 2000);
            // surtout de l'herbe nue
            let n = if h < 0.72 { 0 } else { 1 + ((h - 0.72) / 0.28 * (tiles.len() - 1) as f32) as usize };
            list.frame(&tiles[n.min(tiles.len() - 1)], Vec2::new(x as f32 * 16.0, y), &prm);
        }
        y += 16.0;
        row += 1;
    }
    list.rect(&atlas.white, Vec2::new(0.0, ground - 1.0), Vec2::new(view.x, 2.0), [0.05 * light[0], 0.16 * light[1], 0.04 * light[2], 1.0]);
    // un par case : ils ne se touchent pas
    let bush = atlas.find("prop_bush", "0");
    for i in 0..9u32 {
        let Some(a) = bush else { break };
        let x = (i as f32 + 0.3 + 0.4 * hash(i * 11 + 7)) / 9.0 * view.x;
        list.frame(atlas.frame(a, 0.0), Vec2::new(x.round(), ground + 7.0), &prm);
    }
}

/// Generique : la nuit sur le lac d'Hyrule, ou le jour se leve a mesure que les noms passent ; le logo se forme en montant,
/// et les personnages courent de droite a gauche dans l'herbe. `scroll` : defilement du rouleau ; `t` : temps ecoule.
#[allow(clippy::too_many_arguments)]
pub fn draw_credits(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, roster: &[String], (vis, minish): (&TitleVis, Option<&crate::mctitle::McTitle>), c: &Credits, t: f32, scroll: f32, done: bool, touch: Option<&[(Pad, Vec2)]>) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let ground = view.y - parade_h(view);
    let dawn = smooth(0.35, 1.0, scroll / c.stop.max(1.0));
    list.set(Space::Ui, Blend::Alpha);
    match minish {
        Some(m) => crate::mctitle::draw_forest(list, ctx, m, dawn),
        None => draw_night(list, ctx, vis, ground, t, dawn),
    }
    // rouleau
    let area = ground;
    let base = area + 8.0 - scroll;
    let logo = (base + LOGO_Y).round();
    if logo > -70.0 {
        title::draw_logo(list, ctx, vis, 1.0, Vec2::new((view.x * 0.5).round(), logo), t);
    }
    for l in &c.lines {
        let y = (base + l.y).round();
        let h = 12.0 * l.scale;
        if y + h < 0.0 || y > area {
            continue;
        }
        // efface avant les buissons du bord de l'herbe
        let a = smooth(-4.0, 26.0, y) * (1.0 - smooth(area - 34.0, area - 10.0, y + h));
        if a > 0.0 && !l.text.is_empty() {
            text(list, main, &l.text, Vec2::new(l.x, y), l.scale, with_alpha(l.color, l.color[3] * a), Align::Center);
            if l.head {
                // le filet s'etire pendant que le titre monte
                let half = (main.measure(&l.text) as f32 * 0.5).round() + 9.0;
                let long = (64.0 * smooth(area - 14.0, area - 90.0, y)).min(l.x - half - 14.0).max(0.0);
                for s in [-1.0, 1.0] {
                    let x = l.x + s * half;
                    for r in 0..4 {
                        list.rect(white, Vec2::new(x - r as f32, y + 4.0 + r as f32), Vec2::new(1.0 + 2.0 * r as f32, 1.0), with_alpha(GOLD, a));
                    }
                    for i in 0..(long / 4.0) as i32 {
                        let far = x + s * (6.0 + i as f32 * 4.0);
                        list.rect(white, Vec2::new(if s > 0.0 { far } else { far - 3.0 }, y + 6.0), Vec2::new(4.0, 1.0), with_alpha(GOLD, a * 0.8 * (1.0 - i as f32 * 4.0 / 64.0)));
                    }
                }
            }
        }
    }
    // la Triforce au-dessus du mot de l'auteur : un tour sur place de temps en temps, et sa poussiere d'or
    let y = base + c.tri;
    if y < area + 24.0 {
        let a = 1.0 - smooth(area - 40.0, area - 4.0, y + 21.0);
        let at = Vec2::new((view.x * 0.5).round(), y.round());
        let u = ((t % 7.0) / 1.4).min(1.0);
        title::prestige_triforce(list, ctx, at, &Tri { lit: [1.0; 3], turn: smooth(0.0, 1.0, u) * TAU, alpha: a, ..Default::default() });
        list.set(Space::Ui, Blend::Add);
        for i in 0..16u32 {
            let life = (t * (0.16 + 0.1 * hash(i + 700)) + hash(i + 720)).fract();
            let p = at + Vec2::new((hash(i + 740) - 0.5) * 110.0 + (t + i as f32).sin() * 3.0, 24.0 - 56.0 * life);
            crate::menus::spark(list, white, p, if i % 4 == 0 { 2.0 } else { 1.0 }, with_alpha(GOLD, 0.8 * a * (life * std::f32::consts::PI).sin()));
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    // herbe et defile : 4 couloirs, les plus lointains plus sombres et plus lents (parallaxe)
    draw_meadow(list, ctx, ground, mix([0.11, 0.16, 0.30], [0.80, 0.62, 0.46], dawn));
    let moonlit = mix([0.72, 0.80, 1.0], [1.0, 0.94, 0.84], dawn);
    let shadow = atlas.find("shadow", "0");
    if !roster.is_empty() {
        let lanes = 4;
        for lane in 0..lanes {
            let depth = lane as f32 / (lanes - 1) as f32; // 0 = au fond
            let y = (ground + 26.0 + depth * (view.y - ground - 34.0)).round();
            let v = 55.0 + 45.0 * depth;
            let period = 1.25 - 0.3 * depth + hash(lane * 7) * 0.3;
            let travel = (view.x + 60.0) / v;
            let n1 = (t / period).floor() as i64;
            let n0 = ((t - travel) / period).floor().max(0.0) as i64;
            let shade = 0.55 + 0.45 * depth;
            for n in n0..=n1 {
                let born = n as f32 * period;
                let x = (view.x + 30.0 - (t - born) * v).round();
                let pick = (hash(lane * 1000 + n as u32) * roster.len() as f32) as usize % roster.len();
                let Some(def) = content.characters.get(&roster[pick]) else { continue };
                let Some(anim) = atlas.find(&def.sprite, "walk_side") else { continue };
                if let (Some(s), false) = (shadow, def.own_shadow) {
                    list.frame(atlas.frame(s, 0.0), Vec2::new(x, y), &Params::default().color([1.0, 1.0, 1.0, 0.45]));
                }
                let f = atlas.frame(anim, t * 1.6 + hash(n as u32) * 2.0);
                let prm = Params::default().flip(!def.side_faces_left).color([shade * moonlit[0], shade * moonlit[1], shade * moonlit[2], 1.0]);
                list.frame(f, Vec2::new(x, y), &prm);
            }
        }
    }
    // lucioles au ras de l'herbe, jusqu'a l'aube
    list.set(Space::Ui, Blend::Add);
    for i in 0..18u32 {
        let r = |j: u32| hash(i * 5 + j + 500);
        let p = Vec2::new(r(0) * view.x + (t * (0.3 + 0.3 * r(1)) + i as f32).sin() * 16.0, ground - 14.0 + r(2) * (view.y - ground) + (t * (0.5 + 0.4 * r(3)) + i as f32 * 2.0).cos() * 7.0);
        let a = (t * (0.7 + r(4)) + i as f32 * 1.7).sin().max(0.0) * (1.0 - dawn * 1.5).max(0.0);
        crate::menus::spark(list, white, p, 5.0, [0.5, 0.8, 0.15, 0.16 * a]);
        crate::menus::spark(list, white, p, 1.0, [0.85, 1.0, 0.4, 0.95 * a]);
    }
    list.set(Space::Ui, Blend::Alpha);
    // l'ecran s'ouvre depuis le noir
    if t < 1.0 {
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 1.0 - t]);
    }
    // aide, ou boutons au doigt, chacun sur un fond plein
    list.probe_layer();
    if let Some(pads) = touch {
        draw_pads(list, ctx, lang, white, pads, scroll >= c.stop);
        return;
    }
    let hint = lang.get(if done { "credits.hint_end" } else { "credits.hint" });
    let w = main.measure(hint) as f32;
    // plein jusqu'aux bords de l'ecran : rien du decor ne depasse dessous ni a droite
    list.rect(white, Vec2::new(view.x - 16.0 - w, view.y - 18.0), Vec2::new(w + 16.0, 18.0), PAD_BACK);
    if (t * 1.2).fract() < 0.8 || !done {
        text(list, main, hint, Vec2::new(view.x - 8.0, crate::hud::mid_y(main, view.y - 18.0, 18.0, 1.0)), 1.0, with_alpha(SOFT, if done { 0.9 } else { 0.5 }), Align::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.5.3 : boutons du generique au doigt : dans l'ecran, sur le defile, sans se recouvrir ; chacun fait ce qu'il montre.
    #[test]
    fn credits_pads() {
        for view in [Vec2::new(480.0, 360.0), Vec2::new(640.0, 360.0), Vec2::new(853.0, 360.0)] {
            for (replay, end) in [(false, false), (false, true), (true, false), (true, true)] {
                let all = pads(view, replay, end);
                assert_eq!(all.iter().any(|b| b.0 == Pad::Back), replay);
                assert_eq!(all.iter().any(|b| b.0 == Pad::Fast), !end);
                assert!(all.iter().any(|b| b.0 == Pad::Rewind) && all.iter().any(|b| b.0 == Pad::Skip));
                for (k, &(b, c)) in all.iter().enumerate() {
                    assert_eq!(pad_at(&all, c), Some(b));
                    assert!(c.x >= PAD_R && c.x + PAD_R <= view.x && c.y - PAD_R > view.y - parade_h(view) && c.y + PAD_R + 20.0 <= view.y);
                    assert!(all[k + 1..].iter().all(|o| o.1.distance(c) > 2.0 * (PAD_R + 6.0)));
                    let want = match b {
                        Pad::Fast => Some(5.0),
                        Pad::Rewind => Some(-5.0),
                        _ => None,
                    };
                    assert_eq!(pad_speed(&all, [c].into_iter()), want);
                }
                assert_eq!(pad_at(&all, Vec2::new(view.x * 0.5, 60.0)), None);
            }
        }
    }
}
