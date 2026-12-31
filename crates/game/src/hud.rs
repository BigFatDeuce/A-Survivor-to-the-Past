//! Interface en jeu : coeurs, rubis, experience, chronometre, armes et objets, boss, annonces,
//! et la jauge de vie en cases sous Link.
use crate::lang::Lang;
use crate::visuals::Vis;
use assetkit::meta::{Font, Frame, PRESTIGE, PRESTIGE_GAP, PRESTIGE_W};
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::input::{Binding, Bindings, Device};
use engine::Vec2;
use sim::World;

pub const XP_GREEN: Color = rgb(64, 216, 64);
pub const BACK: Color = [0.06, 0.04, 0.10, 0.85];
pub const GOLD: Color = rgb(248, 216, 88);
/// Pas des lignes d'un paragraphe : le jambage (g, y, p, ombre comprise) d'une ligne ne touche ni la hampe ni
/// l'accent minuscule de la suivante (police « main » : encre des lignes -1 a 14).
pub const LINE: f32 = 17.0;
pub const HP_RED: Color = rgb(224, 48, 56);
const DASH_BLUE: Color = rgb(120, 200, 255);

// ---------------------------------------------------------------------------------------------
// Mise en valeur dans les textes : un nom d'objet, d'arme ou de personnage entoure de balises
// (caracteres de controle, invisibles et sans largeur) est dessine en couleur, avec un reflet qui
// le parcourt et quelques etincelles. Retour 0.6.2 : le joueur doit reperer d'un coup d'oeil ce
// dont parle un message (« Une seule arme peut fusionner avec Carquois »).

/// Objet, arme, boss : or.
pub const HL: char = '\u{1}';
/// Fin de mise en valeur.
pub const HL_END: char = '\u{2}';
/// Fusion, evolution : rose qui chatoie.
pub const HL_FUSION: char = '\u{3}';
/// Deblocage, nouveaute : vert.
pub const HL_NEW: char = '\u{4}';

/// 0.7.1 : avantage (vert) et defaut (rouge) d'un personnage, sans reflet ni etincelles.
pub const HL_GOOD: char = '\u{5}';
pub const HL_BAD: char = '\u{6}';
/// 1.5.0 : partie gagnee, a la place du temps : vert discret.
pub const HL_WON: char = '\u{7}';
/// Croix d'une case d'arme ou d'objet fermee.
const SLOT_OFF: Color = rgb(190, 50, 50);
pub const RUN_WON: Color = rgb(88, 165, 98);

/// 1.1.5 : cadre dore autour du mot mis en valeur qui suit (paliers 1 a 5 : offrandes a la Grande Fee).
pub const FRAME_1: char = '\u{10}';
pub const FRAME_5: char = '\u{14}';

pub fn frame_mark(tier: u32) -> char {
    char::from_u32(FRAME_1 as u32 + tier.clamp(1, 5) - 1).unwrap_or(FRAME_1)
}

/// 1.5.2 : une couleur par caracteristique, a elle seule (avant : une par famille), la meme partout ; calme, sans reflet ni
/// etincelle. Choisies par calcul, loin les unes des autres (ecart CIEDE2000 d'au moins 16 entre les 14 de la pause), et loin du
/// jaune et du blanc des textes et du rouge des malus. L'ecran les eclaircit : une valeur d'ici parait plus claire en jeu.
/// Puissance, degats : orange.
pub const C_DAMAGE: char = '\u{86}';
/// Recharge : bleu.
pub const C_COOLDOWN: char = '\u{87}';
/// Zone : vert de jade.
pub const C_AREA: char = '\u{88}';
/// Quantite : rose clair.
pub const C_COUNT: char = '\u{89}';
/// Vitesse des tirs : corail.
pub const C_SHOT: char = '\u{8a}';
/// Duree : sable (sablier).
pub const C_DURATION: char = '\u{8b}';
/// Chance : vert trefle, presque citron.
pub const C_LUCK: char = '\u{8c}';
/// Attraction : magenta.
pub const C_MAGNET: char = '\u{8d}';
/// Croissance : violet.
pub const C_GROWTH: char = '\u{8e}';
/// Vitesse de course : turquoise vif.
pub const C_MOVE: char = '\u{8f}';
/// Recharge du dash : bleu glace, comme sa jauge en jeu.
pub const C_DASH: char = '\u{90}';
/// Coeurs, PV : rose.
pub const C_HP: char = '\u{91}';
/// Armure : gris acier.
pub const C_ARMOR: char = '\u{92}';
/// Regeneration : vert.
pub const C_REGEN: char = '\u{93}';
/// Critique : framboise.
pub const C_CRIT: char = '\u{94}';
/// Recul : olive.
pub const C_FORCE: char = '\u{95}';
/// Perforation, cibles : menthe.
pub const C_PIERCE: char = '\u{96}';
/// Total montre par une jauge : il monterait (or), baisserait (rouge clair), ne monterait plus (orange).
pub const C_GAIN: char = '\u{97}';
pub const C_LESS: char = '\u{98}';
pub const C_OVER: char = '\u{99}';
/// Dans l'ordre des codes.
const STAT_COLORS: [Color; 20] = [
    rgb(255, 135, 30),
    rgb(22, 82, 245),
    rgb(44, 123, 87),
    rgb(238, 142, 223),
    rgb(253, 58, 30),
    rgb(141, 90, 58),
    rgb(128, 254, 7),
    rgb(248, 20, 186),
    rgb(110, 74, 236),
    rgb(23, 254, 240),
    rgb(74, 179, 255),
    rgb(245, 61, 95),
    rgb(101, 105, 107),
    rgb(4, 144, 9),
    rgb(252, 4, 61),
    rgb(98, 105, 19),
    rgb(97, 231, 113),
    rgb(248, 216, 88),
    rgb(255, 70, 95),
    rgb(255, 135, 30),
];

/// 1.4.1 : rouge des malus (defauts, reliques, potions, Sceau du hasard), plus sombre que le rose des coeurs.
pub const MALUS: Color = rgb(170, 20, 25);

/// Couleur d'un code de caracteristique (`C_DAMAGE`...).
pub fn stat_col(c: char) -> Option<Color> {
    (c as u32).checked_sub(C_DAMAGE as u32).and_then(|i| STAT_COLORS.get(i as usize)).copied()
}

/// Texte dans la couleur d'une caracteristique.
pub fn tag(c: char, s: &str) -> String {
    format!("{c}{s}{HL_END}")
}

/// Mise en valeur sans reflet ni etincelles.
fn calm(st: char) -> bool {
    matches!(st, HL_GOOD | HL_BAD | HL_WON | HL_GLITCH) || stat_col(st).is_some()
}

/// 1.5.0 : voix de la Triforce qui s'eveille : des lettres remplacees par d'autres, qui changent sans cesse, le tout lisible.
pub const HL_GLITCH: char = '\u{8}';

/// Une lettre de la voix : place et avance de la vraie lettre (rien ne bouge autour), mais parfois un autre signe.
#[allow(clippy::too_many_arguments)]
fn glitch_letter(list: &mut DrawList, font: &Font, c: char, i: u32, at: Vec2, scale: f32, t: f32, alpha: f32) -> f32 {
    const ODD: [char; 14] = ['#', '%', '&', '?', '!', '*', '+', '=', '/', '0', '7', '3', '$', '@'];
    let adv = font.measure(&c.to_string()) as f32 * scale;
    if c == ' ' {
        return adv;
    }
    let roll = |salt: u32, step: f32| crate::worldrec::hash(i.wrapping_mul(7919) ^ (step as u32).wrapping_mul(104_729) ^ salt);
    // quelques signes restent longtemps faux, d'autres clignotent un instant
    let odd = roll(3, (t * 0.7 + i as f32 * 0.37).floor()) < 0.06 || roll(5, (t * 9.0).floor()) < 0.025;
    let pick = ODD[(roll(11, (t * 6.0).floor()) * ODD.len() as f32) as usize % ODD.len()];
    let shown = if odd && font.glyph(pick).is_some() { pick } else { c };
    let s = shown.to_string();
    let dx = ((adv - font.measure(&s) as f32 * scale) * 0.5).round();
    let dy = if roll(17, (t * 8.0).floor()) < 0.05 { scale } else { 0.0 };
    let k = 0.5 + 0.5 * (t * 1.7 - i as f32 * 0.12).sin();
    let mut col = if odd { rgb(255, 120, 150) } else { mix(rgb(176, 160, 214), rgb(236, 226, 255), k) };
    col[3] = alpha;
    // image fantome a cote, comme une page mal recopiee
    if roll(23, (t * 5.0).floor()) < 0.08 {
        list.text_ex(font, &s, at + Vec2::new(dx + 2.0 * scale, dy), scale, [0.3, 0.9, 0.9, alpha * 0.35], Align::Left, None);
    }
    list.text_ex(font, &s, at + Vec2::new(dx, dy), scale, col, Align::Left, Some([0.0, 0.0, 0.0, alpha * 0.75]));
    adv
}

/// 1.5.0 : pseudo suivi de la Triforce de prestige (`level` 0 : rien).
pub fn with_prestige(name: &str, level: u32) -> String {
    match level {
        0 => name.to_string(),
        n => format!("{name}{}", PRESTIGE[n.min(4) as usize - 1]),
    }
}

/// Texte et signe de prestige final (vide s'il n'y en a pas) : un pseudo coupe garde sa Triforce.
pub fn split_prestige(s: &str) -> (&str, &str) {
    match s.char_indices().last() {
        Some((k, c)) if PRESTIGE.contains(&c) => s.split_at(k),
        _ => (s, ""),
    }
}

/// Premiere ligne d'un libelle trop large, avec « … » ; entier s'il tient.
pub fn one_line(font: &Font, s: &str, w: f32) -> String {
    if wrap(font, s, w, 1.0).len() < 2 {
        return s.to_string();
    }
    let (name, mark) = split_prestige(s);
    let lines = wrap(font, name, (w - font.measure(mark) as f32).max(20.0), 1.0);
    format!("{}{}{mark}", lines[0], if lines.len() > 1 { "…" } else { "" })
}

/// Triforce de 13 x 12 px, contour compris : les triangles gagnes en or (en bas a gauche, en bas a droite, en haut), les
/// autres eteints ; au troisieme prestige, un reflet passe dessus de temps en temps. 1.5.3 : quatrieme, toute rouge sombre.
fn prestige_mark(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, level: u32, k: f32, t: f32, alpha: f32) {
    const ROWS: [f32; 5] = [1.0, 1.0, 3.0, 3.0, 5.0];
    let at = at.round();
    let mut px = |x: f32, y: f32, w: f32, h: f32, c: Color| list.rect(white, at + Vec2::new(x, y) * k, Vec2::new(w, h) * k, with_alpha(c, c[3] * alpha));
    // contour sombre, creux du milieu compris
    for r in 0..10 {
        let w = if r < 5 { ROWS[r] } else { 6.0 + ROWS[r - 5] };
        px(6.0 - (w - 1.0) * 0.5 - 1.0, r as f32, w + 2.0, 3.0, [0.012, 0.008, 0.02, 1.0]);
    }
    let evil = level >= 4;
    if evil {
        // lueur qui bat, juste hors du contour
        let a = 0.16 + 0.14 * (t * 2.2).sin();
        for r in 0..12 {
            let w = if r < 6 { ROWS[r.min(4)] } else { 6.0 + ROWS[(r - 6).min(4)] };
            px(6.0 - (w - 1.0) * 0.5 - 2.0, r as f32, w + 4.0, 1.0, [1.0, 0.03, 0.06, a]);
        }
        for r in 0..10 {
            let w = if r < 5 { ROWS[r] } else { 6.0 + ROWS[r - 5] };
            px(6.0 - (w - 1.0) * 0.5 - 1.0, r as f32, w + 2.0, 3.0, [0.012, 0.002, 0.006, 1.0]);
        }
    }
    let [face, light, low] = if evil { [rgb(176, 16, 28), rgb(255, 84, 72), rgb(104, 4, 18)] } else { [rgb(250, 208, 32), rgb(255, 240, 150), rgb(214, 158, 16)] };
    let sweep = (t % 4.5) * 34.0 - 3.0;
    for (n, (cx, y0)) in [(3.0, 6.0), (9.0, 6.0), (6.0, 1.0)].into_iter().enumerate() {
        let on = level > n as u32;
        for (r, w) in ROWS.into_iter().enumerate() {
            let (x, y) = (cx - (w - 1.0) * 0.5, y0 + r as f32);
            px(x, y, w, 1.0, if on { face } else { rgb(92, 88, 104) });
            if on {
                // arete claire a gauche, ombre en bas
                px(x, y, 1.0, 1.0, light);
                if r == 4 {
                    px(x + 1.0, y, w - 1.0, 1.0, low);
                }
            }
            if level == 3 {
                let g = sweep - y;
                if g >= x - 1.0 && g < x + w {
                    let a = g.max(x);
                    px(a, y, (g + 2.0).min(x + w) - a, 1.0, [1.0, 1.0, 1.0, 0.85]);
                }
            }
        }
    }
    // petite etoile a la pointe quand le reflet a fini de passer
    let s = (t % 4.5 - 0.55) / 0.5;
    if level == 3 && (0.0..1.0).contains(&s) {
        let a = (s * std::f32::consts::PI).sin();
        px(4.0, 1.0, 5.0, 1.0, [1.0, 1.0, 0.85, a]);
        px(6.0, -1.0, 1.0, 5.0, [1.0, 1.0, 0.85, a]);
    }
}

pub fn hl_good(s: &str) -> String {
    format!("{HL_GOOD}{s}{HL_END}")
}

pub fn hl_bad(s: &str) -> String {
    format!("{HL_BAD}{s}{HL_END}")
}

pub fn hl(s: &str) -> String {
    format!("{HL}{s}{HL_END}")
}

pub fn hl_fusion(s: &str) -> String {
    format!("{HL_FUSION}{s}{HL_END}")
}

pub fn hl_new(s: &str) -> String {
    format!("{HL_NEW}{s}{HL_END}")
}

thread_local! {
    /// Horloge des reflets (temps reel, mis a jour a chaque image).
    static HL_TIME: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

pub fn set_text_time(t: f32) {
    HL_TIME.with(|c| c.set(t));
}

thread_local! {
    /// Pixel blanc de l'atlas, pour les cadres des pseudos (le texte n'a pas acces a `Vis`).
    static TEXT_WHITE: std::cell::Cell<Option<assetkit::meta::Frame>> = const { std::cell::Cell::new(None) };
}

pub fn set_text_white(f: assetkit::meta::Frame) {
    TEXT_WHITE.with(|c| c.set(Some(f)));
}

/// Place laissee de chaque cote d'un mot encadre (pixels a l'echelle 1), cadre compris.
pub fn frame_pad(tier: u32) -> f32 {
    if tier >= 2 { 6.0 } else { 4.0 }
}

/// Place a laisser au-dessus et au-dessous d'une ligne de texte pour son cadre dore (`name_frame` deborde
/// de 2 pixels, 4 a partir du double filet), plus un pixel d'ecart ; 0 sans cadre.
pub fn frame_room(s: &str) -> f32 {
    s.chars().filter(|c| (FRAME_1..=FRAME_5).contains(c)).map(|c| if c as u32 > FRAME_1 as u32 { 5.0 } else { 3.0 }).fold(0.0, f32::max)
}

/// Cadre dore autour d'un mot (de `x0` a `x1`, ligne en `y` de hauteur `h`) ; `u` : taille d'un pixel. Il
/// depasse la ligne de 4 pixels au plus (hauteur des lignes de liste : `hub::ROW_H`). 1 : filet ; 2 : double
/// filet ; 3 : coins ; 4 : reflet qui fait le tour ; 5 : triforce et etincelles.
#[allow(clippy::too_many_arguments)]
pub fn name_frame(list: &mut DrawList, white: &assetkit::meta::Frame, x0: f32, x1: f32, y: f32, h: f32, tier: u32, t: f32, alpha: f32, u: f32) {
    let light = [1.0, 0.94, 0.6, alpha];
    let mid = [0.97, 0.76, 0.22, alpha];
    let dark = [0.5, 0.3, 0.04, alpha];
    let ring = |list: &mut DrawList, i: f32, c: Color| {
        let p = Vec2::new(x0 - (2.0 + i) * u, y - (1.0 + i) * u);
        let s = Vec2::new(x1 - x0 + (4.0 + 2.0 * i) * u, h + (2.0 + 2.0 * i) * u);
        list.rect(white, p, Vec2::new(s.x, u), c);
        list.rect(white, p + Vec2::new(0.0, s.y - u), Vec2::new(s.x, u), c);
        list.rect(white, p + Vec2::new(0.0, u), Vec2::new(u, s.y - 2.0 * u), c);
        list.rect(white, p + Vec2::new(s.x - u, u), Vec2::new(u, s.y - 2.0 * u), c);
        (p, s)
    };
    ring(list, 0.0, dark);
    let (mut p, mut s) = ring(list, 1.0, mid);
    if tier >= 2 {
        // second filet, ferme sur les quatre cotes
        ring(list, 2.0, dark);
        (p, s) = ring(list, 3.0, light);
    }
    if tier >= 3 {
        for c in [p, p + Vec2::new(s.x - 2.0 * u, 0.0), p + Vec2::new(0.0, s.y - 2.0 * u), p + s - Vec2::splat(2.0 * u)] {
            // or fonce du cadre : en clair, les coins se confondaient avec le filet (III = II)
            list.rect(white, c, Vec2::splat(2.0 * u), dark);
        }
    }
    if tier >= 4 {
        // reflet : un trait blanc qui fait le tour du cadre
        let per = 2.0 * (s.x + s.y);
        let head = (t * 0.45).fract() * per;
        for k in 0..6 {
            let d = (head - k as f32 * u + per) % per;
            let q = if d < s.x {
                p + Vec2::new(d, 0.0)
            } else if d < s.x + s.y {
                p + Vec2::new(s.x - u, d - s.x)
            } else if d < 2.0 * s.x + s.y {
                p + Vec2::new(s.x - (d - s.x - s.y) - u, s.y - u)
            } else {
                p + Vec2::new(0.0, s.y - (d - 2.0 * s.x - s.y) - u)
            };
            list.rect(white, q.floor(), Vec2::splat(u), [1.0, 1.0, 0.95, alpha * (1.0 - k as f32 / 6.0)]);
        }
    }
    if tier >= 5 {
        // petite triforce posee sur le haut du cadre (7 x 4 pixels)
        let cx = (p.x + s.x * 0.5).floor() - 3.0 * u;
        let top = p.y - 2.0 * u;
        for (r, row) in ["...#...", "..###..", ".#...#.", "###.###"].iter().enumerate() {
            for (k, ch) in row.chars().enumerate() {
                if ch == '#' {
                    list.rect(white, Vec2::new(cx + k as f32 * u, top + r as f32 * u), Vec2::splat(u), if r == 3 { mid } else { light });
                }
            }
        }
        // etincelles qui font le tour du cadre
        let c = p + s * 0.5;
        for k in 0..4 {
            let a = t * 1.6 + k as f32 * std::f32::consts::FRAC_PI_2;
            let q = c + Vec2::new(a.cos() * (s.x * 0.5 + 2.0 * u), a.sin() * (s.y * 0.5));
            let tw = 0.5 + 0.5 * (t * 7.0 + k as f32 * 1.3).sin();
            list.rect(white, (q - Vec2::new(u, 0.0)).floor(), Vec2::new(3.0 * u, u), [1.0, 1.0, 0.9, alpha * tw]);
            list.rect(white, (q - Vec2::new(0.0, u)).floor(), Vec2::new(u, 3.0 * u), [1.0, 1.0, 0.9, alpha * tw]);
        }
    }
}

fn mix(a: Color, b: Color, k: f32) -> Color {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k, a[3] + (b[3] - a[3]) * k]
}

/// Texte avec ombre a une echelle entiere ; les balises de mise en valeur sont prises en compte.
/// Largeur des colonnes du HUD (coeurs, rubis, objets a gauche ; niveau, ennemis vaincus a droite), qui restent
/// dessinees sous les menus poses sur la partie.
pub const HUD_SIDE: f32 = 150.0;

/// Echelle du titre d'un menu pose sur la partie : `big`, ou plus petit s'il deborderait sur les colonnes du HUD
/// (ecrans etroits, titres longs).
pub fn title_scale(font: &Font, s: &str, view_x: f32, big: f32) -> f32 {
    let w = font.measure(s) as f32;
    let mut k = big;
    while k > 1.0 && w * k > view_x - 2.0 * HUD_SIDE {
        k -= 1.0;
    }
    k
}

/// Haut d'une ligne de texte centree verticalement dans un cadre (`top`, hauteur `h`) : avec `nudge`, le milieu de
/// la ligne est le milieu de l'encre des lettres (ombre comprise) ; un demi-pixel restant va vers le haut.
pub fn mid_y(font: &Font, top: f32, h: f32, scale: f32) -> f32 {
    (top + (h - font.line_height as f32 * scale) * 0.5).floor()
}

pub fn text(list: &mut DrawList, font: &Font, s: &str, pos: Vec2, scale: f32, color: Color, align: Align) -> f32 {
    if !s.chars().any(|c| c.is_control() && c != '\n') {
        return list.text_ex(font, s, pos, scale, color, align, Some([0.0, 0.0, 0.0, color[3] * 0.75]));
    }
    rich_text(list, font, s, pos, scale, color, align)
}

#[allow(clippy::too_many_arguments)]
fn rich_text(list: &mut DrawList, font: &Font, s: &str, pos: Vec2, scale: f32, color: Color, align: Align) -> f32 {
    let framed: f32 = s.chars().filter(|c| (FRAME_1..=FRAME_5).contains(c)).map(|c| 2.0 * frame_pad(c as u32 - FRAME_1 as u32 + 1)).sum();
    let w = font.measure(s) as f32 * scale + framed * scale.max(1.0);
    let mut x = match align {
        Align::Left => pos.x,
        Align::Center => (pos.x - w * 0.5).round(),
        Align::Right => pos.x - w,
    };
    let x_start = x;
    // controle des ecrans : une seule boite pour toute la phrase (pas une par lettre ni par etincelle)
    let probe = list.probe.take();
    let t = HL_TIME.with(|c| c.get());
    let shadow = |c: Color| Some([0.0, 0.0, 0.0, c[3] * 0.75]);
    let sp = font.spacing as f32 * scale;
    let mut style: Option<char> = None;
    let mut first = true;
    let mut words: Vec<(f32, f32, char)> = Vec::new();
    let mut word_start = 0.0;
    let mut frame: Option<u32> = None;
    let mut frames: Vec<(f32, f32, u32)> = Vec::new();
    let mut idx = 0usize;
    let mut buf = String::new();
    // texte ordinaire : par morceaux ; texte mis en valeur : lettre par lettre (couleur et reflet)
    let flush = |list: &mut DrawList, buf: &mut String, x: &mut f32, first: &mut bool| {
        if buf.is_empty() {
            return;
        }
        if !*first {
            *x += sp;
        }
        *first = false;
        let ww = list.text_ex(font, buf, Vec2::new(*x, pos.y), scale, color, Align::Left, shadow(color));
        *x += ww;
        buf.clear();
    };
    for ch in s.chars() {
        match ch {
            HL | HL_FUSION | HL_NEW | HL_GOOD | HL_BAD | HL_WON | HL_GLITCH => {
                flush(list, &mut buf, &mut x, &mut first);
                style = Some(ch);
                word_start = x + if first { 0.0 } else { sp };
                idx = 0;
            }
            c if PRESTIGE.contains(&c) => {
                flush(list, &mut buf, &mut x, &mut first);
                if let Some(white) = TEXT_WHITE.with(|c| c.get()) {
                    let level = PRESTIGE.iter().position(|&m| m == c).map_or(0, |k| k as u32 + 1);
                    let at = Vec2::new(x + PRESTIGE_GAP as f32 * scale, pos.y + ((font.line_height as f32 - 12.0) * 0.5).floor() * scale);
                    prestige_mark(list, &white, at, level, scale, t, color[3]);
                }
                x += PRESTIGE_W as f32 * scale;
            }
            FRAME_1..=FRAME_5 => {
                flush(list, &mut buf, &mut x, &mut first);
                let tier = ch as u32 - FRAME_1 as u32 + 1;
                frame = Some(tier);
                x += frame_pad(tier) * scale.max(1.0);
            }
            c if stat_col(c).is_some() => {
                flush(list, &mut buf, &mut x, &mut first);
                style = Some(c);
                word_start = x + if first { 0.0 } else { sp };
                idx = 0;
            }
            HL_END => {
                // mot encadre : pas d'etincelles (elles passeraient sur le cadre)
                let framed = frame.take();
                let st = style.take();
                if let Some(tier) = framed {
                    frames.push((word_start, x, tier));
                    x += frame_pad(tier) * scale.max(1.0);
                } else if let Some(st) = st.filter(|st| !calm(*st)) {
                    words.push((word_start, x, st));
                }
            }
            c if c.is_control() => {}
            c => match style {
                None => buf.push(c),
                Some(st) => {
                    if !first {
                        x += sp;
                    }
                    first = false;
                    let i = idx as f32;
                    idx += 1;
                    if st == HL_GLITCH {
                        x += glitch_letter(list, font, c, idx as u32, Vec2::new(x, pos.y), scale, t, color[3]);
                        continue;
                    }
                    // reflet blanc qui balaie le mot
                    let glint = if calm(st) { 0.0 } else { ((t * 3.2 - i * 0.45).sin().max(0.0)).powi(6) };
                    let (base, bob) = match st {
                        HL_FUSION => {
                            let k = 0.5 + 0.5 * (t * 2.5 - i * 0.6).sin();
                            // dans un cadre, les lettres ne sautillent pas (elles toucheraient le cadre)
                            let bob = if frame.is_some() { 0.0 } else { ((t * 5.0 - i * 0.7).sin() * 1.0).round() };
                            (mix(rgb(255, 120, 240), rgb(255, 210, 120), k), bob)
                        }
                        HL_NEW => (rgb(120, 255, 150), 0.0),
                        HL_GOOD => (rgb(90, 220, 90), 0.0),
                        HL_BAD => (MALUS, 0.0),
                        HL_WON => (RUN_WON, 0.0),
                        _ => (stat_col(st).unwrap_or(GOLD), 0.0),
                    };
                    let mut col = mix(base, WHITE, glint * 0.85);
                    col[3] = color[3];
                    let cs = c.to_string();
                    let ww = list.text_ex(font, &cs, Vec2::new(x, pos.y + bob * scale), scale, col, Align::Left, shadow(col));
                    x += ww;
                }
            },
        }
    }
    flush(list, &mut buf, &mut x, &mut first);
    if let Some(st) = style.filter(|st| !calm(*st)) {
        words.push((word_start, x, st));
    }
    if let Some(white) = TEXT_WHITE.with(|c| c.get()) {
        for &(x0, x1, tier) in &frames {
            name_frame(list, &white, x0, x1, pos.y, font.line_height as f32 * scale, tier, t, color[3], scale.max(1.0));
        }
    }
    // etincelles autour des mots mis en valeur
    if color[3] > 0.3 {
        let space = list.space();
        list.set(space, Blend::Add);
        for (k, &(x0, x1, st)) in words.iter().enumerate() {
            let ww = (x1 - x0).max(4.0);
            let n = if st == HL_FUSION { 3 } else { 2 };
            for j in 0..n {
                let seed = k as f32 * 1.7 + j as f32 * 2.3;
                let ph = (t * 0.8 + seed * 0.37).fract();
                let cycle = (t * 0.8 + seed * 0.37).floor();
                let rx = ((cycle * 12.9898 + seed * 78.233).sin() * 43758.547).fract().abs();
                let ry = ((cycle * 39.346 + seed * 11.135).sin() * 24634.635).fract().abs();
                let a = (ph * std::f32::consts::PI).sin() * color[3];
                let c = match st {
                    HL_FUSION => [1.0, 0.75, 1.0, a],
                    HL_NEW => [0.7, 1.0, 0.8, a],
                    _ => [1.0, 0.95, 0.6, a],
                };
                let p = Vec2::new((x0 + rx * ww).round(), (pos.y + (ry * 10.0 - 3.0) * scale).round());
                list.text_ex(font, "+", p - Vec2::new(3.0, 3.0), 1.0, c, Align::Left, None);
            }
        }
        list.set(space, Blend::Alpha);
    }
    list.probe = probe;
    let ui = list.space() == Space::Ui;
    if let (Some(pr), true) = (list.probe.as_mut(), ui) {
        let clean: String = s.chars().filter(|c| !c.is_control()).collect();
        let missing: Vec<char> = clean.chars().filter(|&c| c != ' ' && font.glyph(c).is_none()).collect();
        let size = Vec2::new(w, font.line_height as f32 * scale);
        // boite de mise en page, sans `nudge` (meme regle que `text_ex`)
        let at = Vec2::new(x_start, pos.y);
        for ch in missing {
            pr.push(engine::gfx::Probe::MissingGlyph { ch, text: clean.clone() });
        }
        let ink = engine::draw::ink_band(font, scale, true);
        let glyphs = engine::draw::glyph_cells(font, &clean, Vec2::new(x_start, pos.y + font.nudge as f32 * scale), scale);
        pr.push(engine::gfx::Probe::Ink { glyphs, scale, shadow: true, lh: font.line_height, text: clean.clone() });
        pr.push(engine::gfx::Probe::Text { pos: at, size, text: clean, ink });
    }
    w
}

/// Decoupe un texte en lignes d'au plus `width` pixels (coupure aux espaces). Une mise en valeur
/// coupee en fin de ligne est refermee, puis rouverte sur la ligne suivante.
pub fn wrap(font: &Font, s: &str, width: f32, scale: f32) -> Vec<String> {
    let lines = wrap_plain(font, s, width, scale);
    if !s.chars().any(|c| c.is_control() && c != '\n') {
        return lines;
    }
    let mut open: Option<char> = None;
    lines
        .into_iter()
        .map(|l| {
            let mut out = String::new();
            if let Some(o) = open {
                out.push(o);
            }
            for c in l.chars() {
                match c {
                    HL | HL_FUSION | HL_NEW | HL_GOOD | HL_BAD | HL_WON | HL_GLITCH => open = Some(c),
                    c if stat_col(c).is_some() => open = Some(c),
                    HL_END => open = None,
                    _ => {}
                }
                out.push(c);
            }
            if open.is_some() {
                out.push(HL_END);
            }
            out
        })
        .collect()
}

/// Mots d'une ligne ; un grand nombre (« 1 000 000 ») n'en fait qu'un : jamais coupe entre deux lignes.
fn words(para: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(para);
    std::iter::from_fn(move || {
        let s = rest?;
        let mut end = 0;
        while let Some(k) = s[end..].find(' ').map(|k| end + k) {
            let head = s[end..k].bytes().rev().take_while(u8::is_ascii_digit).count();
            let group = s[k + 1..].bytes().take_while(u8::is_ascii_digit).count();
            if !(1..=3).contains(&head) || group != 3 {
                rest = Some(&s[k + 1..]);
                return Some(&s[..k]);
            }
            end = k + 1;
        }
        rest = None;
        Some(s)
    })
}

#[test]
fn big_numbers_stay_whole() {
    let w = |s| words(s).collect::<Vec<_>>();
    assert_eq!(w("gagne 1 000 000 rubis, 500 000 et 2 500."), ["gagne", "1 000 000", "rubis,", "500 000", "et", "2 500."]);
    assert_eq!(w("en 1987 250 gains  x 12 34 "), ["en", "1987", "250", "gains", "", "x", "12", "34", ""]);
    assert_eq!(w(""), [""]);
}

// Han text has no word spaces. Prefer breaks outside Latin words, amounts and punctuation pairs.
fn han_line_end(font: &Font, text: &str, width: f32, scale: f32) -> usize {
    let latin = |c: char| c.is_ascii_alphanumeric() || ".,:/+-".contains(c);
    let mut cut = 0;
    let mut prev = ' ';
    let mut pixels = 0;
    for (i, c) in text.char_indices() {
        if c.is_control() {
            if PRESTIGE.contains(&c) {
                pixels += PRESTIGE_W;
            }
            continue;
        }
        if !("，。、：！？；）》”」…%".contains(c) || "（《“「".contains(prev) || (latin(prev) && latin(c))) {
            cut = i;
        }
        let advance = font.glyph(c).map_or(font.space, |g| g.w) as i32;
        pixels += advance + if pixels == 0 { 0 } else { font.spacing as i32 };
        if pixels as f32 * scale > width && i > 0 {
            return if cut == 0 { i } else { cut };
        }
        prev = c;
    }
    text.len()
}

#[test]
fn han_line_breaks() {
    let font = Font { space: 1, ..Font::default() };
    let wrap = |s, w| wrap_plain(&font, s, w, 1.0);
    assert_eq!(wrap("海拉鲁，出发！", 3.0), ["海拉", "鲁，出", "发！"]);
    assert_eq!(wrap("获得50%加成", 4.0), ["获得", "50%加", "成"]);
    assert_eq!(wrap("林克\n冒险", 0.5), ["林", "克", "冒", "险"]);
}

fn wrap_plain(font: &Font, s: &str, width: f32, scale: f32) -> Vec<String> {
    let mut lines = Vec::new();
    // un saut de ligne force une nouvelle ligne
    for para in s.split('\n') {
        let mut cur = String::new();
        if para.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
            let mut rest = para;
            while !rest.is_empty() {
                let cut = han_line_end(font, rest, width, scale);
                lines.push(rest[..cut].trim_end_matches(' ').to_owned());
                rest = rest[cut..].trim_start_matches(' ');
            }
            continue;
        }
        for word in words(para) {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && font.measure(&cand) as f32 * scale > width {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

/// Annonce d'un deblocage en pleine partie (arme debloquee par un mini-boss) : panneau en bas.
pub struct Toast {
    pub icon: engine::assets::AnimId,
    pub title: String,
    pub name: String,
    pub sub: String,
    pub t: f32,
    pub life: f32,
}

/// Grande annonce au centre de l'ecran.
pub struct Banner {
    pub text: String,
    pub color: Color,
    pub t: f32,
    pub life: f32,
    /// Lettres aux couleurs de l'arc-en-ciel, qui ondulent.
    pub rainbow: bool,
}

pub struct Hud {
    /// Rubis affiches (comptent vers la vraie valeur).
    shown_rupees: f32,
    /// Rubis rouges deja gagnes pour la boutique si la partie s'arretait maintenant (fourni par le jeu).
    pub banked: u64,
    pub heart_shake: f32,
    pub mode_banner: f32,
    pub banner: Option<Banner>,
    /// Vie « perdue » affichee en blanc qui rattrape la vraie vie.
    hp_trail: f32,
    boss_trail: f32,
    /// Eclat de la jauge de dash quand elle redevient pleine.
    dash_ready: f32,
    dash_was_full: bool,
    t: f32,
    /// Reliques actives pendant la partie (equipees), affichees sous les objets.
    pub relics: Vec<engine::assets::AnimId>,
    /// Deblocages a annoncer (le premier est affiche).
    pub toasts: Vec<Toast>,
    /// Arme qui vient d'evoluer : sa case brille en rose (identifiant, temps restant).
    pub evo_flash: Option<(u16, f32)>,
    /// Menu pose sur la partie (niveau, coffre...) : le HUD reste, mais le chrono (fige), le nom et la barre du boss
    /// et les annonces (au milieu de l'ecran) sont caches : ils passeraient sous le titre du menu. En pause, le chrono reste.
    pub busy: bool,
    /// Replay en lecture : ni mode d'attaque ni raccourcis en bas a gauche (bandeau du lecteur).
    pub replay: bool,
    pub paused: bool,
    /// 1.5.1 : cartes a choisir : la colonne des bonus prend le bas a gauche (`menus::draw_card_columns`).
    pub cards: bool,
    pub combo: crate::combo::Combo,
}

fn heart_rows(world: &World) -> i32 {
    ((world.player.max_hp / 10.0).ceil() as i32 - 1) / 10 + 1
}

/// Case d'une arme ou d'un objet.
const SLOT: f32 = 20.0;

/// Ecran etroit (4:3) : la barre de vie du boss commence tout pres des armes et des rubis.
fn tight(view: Vec2) -> bool {
    view.x < 640.0
}

/// Bulle « ! » (PNJ de passage, Chain Chomp apeure) : contour sombre, fond blanc, point d'exclamation rouge, petite pointe.
/// `top` : son milieu, `k` : taille d'un pixel.
pub fn bubble(list: &mut DrawList, white: &assetkit::meta::Frame, top: Vec2, k: f32, a: f32) {
    let (ink, red) = ([0.1, 0.05, 0.15, a], [0.85, 0.1, 0.15, a]);
    for (x, y, w, h, c) in [
        (-6.0, -7.0, 12.0, 14.0, ink), (-5.0, -6.0, 10.0, 12.0, [1.0, 1.0, 1.0, a]), (-1.0, -4.0, 2.0, 5.0, red),
        (-1.0, 2.0, 2.0, 2.0, red), (-1.0, 7.0, 3.0, 2.0, ink), (0.0, 9.0, 1.0, 1.0, ink),
    ] {
        list.rect(white, top + Vec2::new(x, y) * k, Vec2::new(w, h) * k, c);
    }
}

impl Hud {
    pub fn new() -> Hud {
        Hud {
            shown_rupees: 0.0,
            banked: 0,
            heart_shake: 0.0,
            mode_banner: 0.0,
            toasts: Vec::new(),
            evo_flash: None,
            busy: false,
            replay: false,
            paused: false,
            cards: false,
            combo: Default::default(),
            banner: None,
            hp_trail: 0.0,
            boss_trail: 1.0,
            dash_ready: 0.0,
            dash_was_full: true,
            relics: Vec::new(),
            t: 0.0,
        }
    }

    pub fn banner(&mut self, text: &str, color: Color, life: f32) {
        self.banner = Some(Banner { text: text.to_string(), color, t: 0.0, life, rainbow: false });
    }

    pub fn rainbow_banner(&mut self, text: &str, life: f32) {
        self.banner = Some(Banner { text: text.to_string(), color: WHITE, t: 0.0, life, rainbow: true });
    }

    /// Compteurs et trainees deja a leur valeur (arrivee d'un saut dans un replay).
    pub fn settle(&mut self, world: &World) {
        self.combo.settle(world);
        (self.shown_rupees, self.hp_trail, self.boss_trail) = (world.player.rupees as f32, world.player.hp, 0.0);
    }

    pub fn update(&mut self, dt: f32, world: &World) {
        self.t += dt;
        let p = &world.player;
        let tr = p.rupees as f32;
        if self.shown_rupees < tr {
            self.shown_rupees = (self.shown_rupees + (tr - self.shown_rupees).max(4.0) * dt * 8.0).min(tr);
        } else {
            self.shown_rupees = tr;
        }
        self.heart_shake = (self.heart_shake - dt * 2.5).max(0.0);
        self.mode_banner = (self.mode_banner - dt).max(0.0);
        self.combo.update(dt, world);
        if let Some(t) = self.toasts.first_mut() {
            t.t += dt;
            if t.t >= t.life {
                self.toasts.remove(0);
            }
        }
        if let Some((_, r)) = &mut self.evo_flash {
            *r -= dt;
            if *r <= 0.0 {
                self.evo_flash = None;
            }
        }
        if let Some(b) = &mut self.banner {
            b.t += dt;
            if b.t > b.life {
                self.banner = None;
            }
        }
        // la trainee blanche attend un instant puis rattrape la vie
        if self.hp_trail < p.hp {
            self.hp_trail = p.hp;
        } else if p.hurt_t > 0.35 {
            self.hp_trail = (self.hp_trail - dt * 40.0).max(p.hp);
        }
        if let Some(i) = world.boss_index() {
            let f = world.horde.hp[i] / world.horde.max_hp[i];
            self.boss_trail = if self.boss_trail < f { f } else { (self.boss_trail - dt * 0.25).max(f) };
        } else {
            self.boss_trail = 1.0;
        }
        let full = p.dash_cd <= 0.0;
        if full && !self.dash_was_full {
            self.dash_ready = 1.0;
        }
        self.dash_was_full = full;
        self.dash_ready = (self.dash_ready - dt * 4.0).max(0.0);
    }

    /// Jauges sous Link (dans le monde) : vie en cases (1 case = 1 coeur) et recharge du dash.
    pub fn draw_under_player(&self, list: &mut DrawList, world: &World, vis: &Vis, feet: Vec2) {
        let p = &world.player;
        // labo : le heros a une vie sans fin
        if !p.alive || cfg!(feature = "banc") {
            return;
        }
        let white = &vis.white;
        let n = (p.max_hp / 10.0).ceil().max(1.0) as i32;
        let bw = if n > 10 { 3.0 } else { 4.0 };
        let total = n as f32 * bw + (n - 1) as f32;
        let x0 = (feet.x - total * 0.5).round();
        let y0 = (feet.y + 4.0).round();
        list.set(Space::World, Blend::Alpha);
        list.rect(white, Vec2::new(x0 - 1.0, y0 - 1.0), Vec2::new(total + 2.0, 5.0), [0.0, 0.0, 0.0, 0.7]);
        let low = p.hp <= p.max_hp * 0.25;
        let blink = low && (self.t * 4.0).fract() < 0.5;
        for k in 0..n {
            let x = x0 + k as f32 * (bw + 1.0);
            list.rect(white, Vec2::new(x, y0), Vec2::new(bw, 3.0), [0.25, 0.08, 0.1, 1.0]);
            let lo = k as f32 * 10.0;
            let trail = ((self.hp_trail - lo) / 10.0).clamp(0.0, 1.0);
            let fill = ((p.hp - lo) / 10.0).clamp(0.0, 1.0);
            if trail > fill {
                list.rect(white, Vec2::new(x, y0), Vec2::new((bw * trail).round(), 3.0), [1.0, 1.0, 1.0, 0.9]);
            }
            if fill > 0.0 {
                let c = if blink { rgb(255, 140, 140) } else { HP_RED };
                list.rect(white, Vec2::new(x, y0), Vec2::new((bw * fill).round().max(1.0), 3.0), c);
                list.rect(white, Vec2::new(x, y0), Vec2::new((bw * fill).round().max(1.0), 1.0), [1.0, 0.6, 0.6, 1.0]);
            }
        }
        // recharge du dash : fine ligne visible seulement pendant la recharge, eclat quand prete (jamais pleine avant)
        let cd = p.dash_cooldown().max(0.01);
        let frac = 1.0 - (p.dash_cd / cd).clamp(0.0, 1.0);
        if frac < 1.0 || self.dash_ready > 0.0 {
            let y = y0 + 4.0;
            list.rect(white, Vec2::new(x0 - 1.0, y), Vec2::new(total + 2.0, 2.0), [0.0, 0.0, 0.0, 0.6]);
            let c = if frac >= 1.0 { with_alpha(WHITE, self.dash_ready) } else { with_alpha(DASH_BLUE, 0.9) };
            list.rect(white, Vec2::new(x0, y), Vec2::new((total * frac).floor(), 1.0), c);
        }
    }

    /// Rubis rouges sous les verts : a cote, ils iraient jusqu'a la barre de vie du boss, qui ne change jamais de taille, ou, dans un
    /// ecran etroit, jusqu'au titre des fenetres (coffres, diseuse, record).
    fn red_below(&self, view: Vec2, world: &World) -> bool {
        tight(view) || self.banked.min(world.player.rupees as u64) >= 10_000
    }

    /// Bas des coeurs, des rubis et des cases d'armes et d'objets, en haut a gauche (sans les reliques, dessous).
    pub fn left_bottom(&self, view: Vec2, world: &World) -> f32 {
        let rupees = if self.red_below(view, world) { 40.0 } else { 22.0 };
        12.0 + heart_rows(world) as f32 * 16.0 + 4.0 + rupees + 2.0 * (SLOT + 2.0)
    }

    /// Boss : nom et barre de vie.
    fn draw_boss(&self, list: &mut DrawList, view: Vec2, main: &Font, white: &Frame, world: &World, lang: &Lang) {
        if let (Some(i), false) = (world.boss_index(), self.busy) {
            let kind = world.horde.kind[i] as usize;
            let key = format!("enemy.{}", world.content.enemy_ids[kind]);
            let f = (world.horde.hp[i] / world.horde.max_hp[i]).clamp(0.0, 1.0);
            let bw = (view.x * 0.45).round();
            let pos = Vec2::new(((view.x - bw) * 0.5).round(), 54.0);
            text(list, main, lang.get(&key), Vec2::new(view.x * 0.5, 38.0), 1.0, rgb(255, 200, 200), Align::Center);
            list.rect(white, pos - Vec2::splat(2.0), Vec2::new(bw + 4.0, 10.0), [0.0, 0.0, 0.0, 0.8]);
            list.probe_block(pos - Vec2::splat(2.0), Vec2::new(bw + 4.0, 10.0), "barre du boss");
            list.rect(white, pos, Vec2::new(bw, 6.0), [0.25, 0.05, 0.08, 1.0]);
            list.rect(white, pos, Vec2::new((bw * self.boss_trail).round(), 6.0), [1.0, 1.0, 1.0, 0.85]);
            list.rect(white, pos, Vec2::new((bw * f).round(), 6.0), HP_RED);
            list.rect(white, pos, Vec2::new((bw * f).round(), 2.0), rgb(255, 130, 130));
            // reperes tous les 10 %
            for s in 1..10 {
                list.rect(white, pos + Vec2::new((bw * s as f32 / 10.0).round(), 0.0), Vec2::new(1.0, 6.0), [0.0, 0.0, 0.0, 0.5]);
            }
            // 1.4.1 : immunite au gel et a l'etourdissement : trait argente sous la barre, qui se vide jusqu'a la fin de l'immunite, et
            // (1.5.1) un bouclier argente au-dessus de chaque bout, le nom entre les deux ; ecran etroit : de chaque cote du chrono, les
            // coeurs et les rubis vont jusqu'aux bouts de la barre
            let h = &world.horde;
            let immune = h.cc_lock[i] > 0.0 && !h.held(i);
            if immune {
                let left = (h.cc_lock[i] / sim::World::BOSS_CC_IMMUNE).clamp(0.0, 1.0);
                let sy = pos.y + 9.0;
                list.rect(white, Vec2::new(pos.x - 2.0, sy - 1.0), Vec2::new(bw + 4.0, 5.0), [0.0, 0.0, 0.0, 0.8]);
                list.rect(white, Vec2::new(pos.x, sy), Vec2::new((bw * left).round(), 3.0), SILVER);
                let (dx, y) = if tight(view) { (54.0, 10.0) } else { (bw * 0.5 - 10.0, 28.0) };
                let mid = pos.x + bw * 0.5;
                for x in [mid - dx, mid + dx - 18.0] {
                    shield(list, white, Vec2::new(x.round(), y));
                }
            }
            // boss final : bonus de vitesse du score en cours et secondes avant sa prochaine baisse
            // 1.6.1 : celui du milieu aussi
            let since = if world.final_uid == Some(world.horde.uid[i]) {
                world.final_at.filter(|_| world.final_down.is_none()).map(|f| f.0)
            } else {
                world.mid_at.filter(|_| world.mid_fight.is_none() && world.final_at.is_none() && self.combo.on)
            };
            if let Some(at) = since {
                let secs = (world.time - at).max(0.0);
                let pct = crate::profile::speed_bonus(secs);
                if pct > 0 {
                    let left = (5.0 - secs % 5.0).ceil() as u32;
                    let s = lang.get("ui.speed_live").replace("{n}", &pct.to_string()).replace("{s}", &left.to_string());
                    text(list, main, &s, Vec2::new(view.x * 0.5, if immune { 69.0 } else { 64.0 }), 1.0, GOLD, Align::Center);
                }
            }
        }
    }

    pub fn draw(&self, list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, bindings: &Bindings) {
        let view = ctx.view;
        let atlas = &ctx.atlas;
        let main = atlas.font("main");
        let hudf = atlas.font("hud");
        let white = &vis.white;
        let p = &world.player;
        list.set(Space::Ui, Blend::Alpha);
        // labo a l'ecran : le combat, et la barre du boss
        if cfg!(feature = "banc") {
            return self.draw_boss(list, view, main, white, world, lang);
        }

        // barre d'experience tout en haut
        let frac = (p.xp / p.xp_next).clamp(0.0, 1.0);
        list.rect(white, Vec2::ZERO, Vec2::new(view.x, 7.0), BACK);
        list.rect(white, Vec2::ZERO, Vec2::new((view.x * frac).round(), 6.0), XP_GREEN);
        list.rect(white, Vec2::ZERO, Vec2::new((view.x * frac).round(), 1.0), rgb(160, 255, 160));
        list.rect(white, Vec2::new(0.0, 6.0), Vec2::new(view.x, 1.0), [0.0, 0.0, 0.0, 0.7]);

        // coeurs x2 (1 coeur = 10 PV), rangees de 10
        let hearts = (p.max_hp / 10.0).ceil() as i32;
        let low = p.hp <= p.max_hp * 0.25 && p.alive;
        for i in 0..hearts {
            let hp_here = p.hp - i as f32 * 10.0;
            // demi-coeur : le coeur encadre de la planche du HUD (l'ancien, etroit, paraissait ecrase)
            let id = if hp_here >= 10.0 {
                vis.hud_heart[0]
            } else if hp_here >= 5.0 {
                vis.hud_heart[1]
            } else {
                vis.hud_heart[2]
            };
            let (row, col) = (i / 10, i % 10);
            let mut pos = Vec2::new(8.0 + col as f32 * 16.0, 12.0 + row as f32 * 16.0);
            if self.heart_shake > 0.0 {
                let s = self.heart_shake * 3.0;
                pos += Vec2::new(((self.t * 70.0 + i as f32).sin() * s).round(), ((self.t * 53.0 + i as f32 * 2.0).cos() * s).round());
            }
            // le dernier coeur bat quand la vie est basse
            let mut sc = 2.0;
            if low && hp_here > 0.0 && hp_here <= 10.0 && (self.t * 3.0).fract() < 0.18 {
                sc = 3.0;
                pos -= Vec2::splat(4.0);
            }
            list.frame(atlas.frame(id, 0.0), pos, &Params::default().scale(Vec2::splat(sc)));
        }
        let mut y = 12.0 + heart_rows(world) as f32 * 16.0 + 4.0;

        // rubis
        // 1.5.0 : rubis de l'interface d'ALttP, sans animation ; le rouge est le meme, repeint
        let twice = Params::default().scale(Vec2::splat(2.0));
        list.frame(atlas.frame(vis.hud_rupee[0], 0.0), Vec2::new(8.0, y), &twice);
        let txt = format!("{:03}", self.shown_rupees as u32);
        let tw = text(list, hudf, &txt, Vec2::new(26.0, y + 1.0), 2.0, WHITE, Align::Left);
        // rubis rouges gagnes pour la boutique (au moins ce montant, plus en cas de victoire)
        // choix des cartes dans un ecran etroit : leur phrase prend la place, comme les cartes celle de ce qui suit
        let covered = self.cards && crate::menus::narrow_cards(view);
        if !covered {
            let mut rx = (26.0 + tw + 6.0).max(78.0);
            if self.red_below(view, world) {
                (rx, y) = (8.0, y + 18.0);
            }
            list.frame(atlas.frame(vis.hud_rupee[1], 0.0), Vec2::new(rx, y), &twice);
            text(list, hudf, &format!("{:03}", self.banked), Vec2::new(rx + 18.0, y + 1.0), 2.0, rgb(255, 150, 150), Align::Left);
        }
        y += 22.0;

        // armes puis objets : cases vides visibles (la place est comptee) ; ecran etroit : sans espace, la barre du boss commence la
        let rules = &world.content.rules;
        let slot = SLOT;
        let pitch = if tight(view) { slot } else { slot + 2.0 };
        for row in (0..2).filter(|_| !covered) {
            let (n, open) = if row == 0 { (rules.max_weapons, world.weapon_slots()) } else { (rules.max_passives, world.passive_slots()) };
            for k in 0..n {
                let pos = Vec2::new(8.0 + k as f32 * pitch, y);
                list.rect(white, pos, Vec2::splat(slot), [0.0, 0.0, 0.0, 0.45]);
                // Sceau de la negativite : derniere case barree
                if k >= open {
                    frame_rect(list, white, pos, Vec2::splat(slot), with_alpha(SLOT_OFF, 0.7));
                    for d in 0..13 {
                        let d = d as f32;
                        for (x, w) in [(3.0 + d, 2.0), (15.0 - d, 2.0)] {
                            list.rect(white, pos + Vec2::new(x, 3.0 + d), Vec2::new(w, 2.0), SLOT_OFF);
                        }
                    }
                    continue;
                }
                let (icon, level, max, evolved) = if row == 0 {
                    match world.weapons.get(k) {
                        Some(w) => {
                            let d = &world.content.weapons[w.id as usize];
                            (Some(vis.weapons[w.id as usize].icon), w.level, d.max_level(), d.evolved)
                        }
                        None => (None, 0, 0, false),
                    }
                } else {
                    match world.passives.get(k) {
                        Some(ps) => (Some(vis.passives[ps.id as usize]), ps.level, world.content.passives[ps.id as usize].max_level(), false),
                        None => (None, 0, 0, false),
                    }
                };
                let border = if evolved {
                    GOLD
                } else if icon.is_some() {
                    [1.0, 1.0, 1.0, 0.55]
                } else {
                    [1.0, 1.0, 1.0, 0.15]
                };
                frame_rect(list, white, pos, Vec2::splat(slot), border);
                // arme qui vient d'evoluer : halo rose qui pulse
                if let (0, Some((id, r)), Some(w)) = (row, self.evo_flash, world.weapons.get(k)) {
                    if w.id == id {
                        let a = r.min(1.0) * (0.55 + 0.45 * (self.t * 8.0).sin());
                        list.set(Space::Ui, Blend::Add);
                        for g in 1..4 {
                            let o = g as f32;
                            frame_rect(list, white, pos - Vec2::splat(o), Vec2::splat(slot + 2.0 * o), [1.0, 0.5, 0.95, a / o]);
                        }
                        list.set(Space::Ui, Blend::Alpha);
                    }
                }
                if let Some(ic) = icon {
                    list.frame(atlas.frame(ic, 0.0), pos + Vec2::splat(slot * 0.5), &Params::default());
                    if !evolved {
                        let c = if level >= max { GOLD } else { WHITE };
                        text(list, hudf, &level.to_string(), pos + Vec2::new(slot - 1.0, slot - 8.0), 1.0, c, Align::Right);
                    }
                }
            }
            y += slot + 2.0;
        }

        // coin bas droit des cases (une longue annonce passe dessous)
        let mut corner = Vec2::new(8.0 + rules.max_weapons.max(rules.max_passives) as f32 * pitch, y);

        // reliques actives (equipees) : cases dorees, plus petites, sous les objets ; en pause, leur panneau les remplace, et
        // au choix des cartes la colonne des bonus passe d'abord
        if !(self.relics.is_empty() || self.paused || covered || (self.cards && heart_rows(world) > 4)) {
            let rs = 18.0;
            for (k, ic) in self.relics.iter().enumerate() {
                let pos = Vec2::new(8.0 + k as f32 * (rs + 2.0), y + 1.0);
                corner = corner.max(pos + Vec2::splat(rs + 2.0));
                list.rect(white, pos, Vec2::splat(rs), [0.16, 0.11, 0.02, 0.75]);
                frame_rect(list, white, pos, Vec2::splat(rs), with_alpha(GOLD, 0.8));
                list.frame(atlas.frame(*ic, 0.0), pos + Vec2::splat(rs * 0.5), &Params::default());
            }
        }

        // chronometre
        let secs = world.time as u32;
        let tt = format!("{:02}:{:02}", secs / 60, secs % 60);
        if !self.busy || self.paused {
            text(list, main, &tt, Vec2::new(view.x * 0.5, 9.0), 2.0, WHITE, Align::Center);
        }

        // niveau et ennemis vaincus
        let lv = format!("{} {}", lang.get("ui.level"), p.level);
        // la colonne des bonus passe juste dessous dans un ecran etroit : niveau en petit, sans les ennemis vaincus
        let (y, scale) = if covered { (3.0, 1.0) } else { (9.0, 2.0) };
        text(list, main, &lv, Vec2::new(view.x - 8.0, y), scale, GOLD, Align::Right);
        // 1.6.1 : les fees en reserve d'abord, les ennemis vaincus juste au-dessus de la jauge de combo ; pause dans un ecran etroit : le
        // tableau des bonus prend la seconde place, les ennemis vaincus montent a la premiere
        let fairies = !(covered || self.paused && crate::menus::narrow_cards(view));
        if !covered {
            let ky = if fairies { 62.0 } else { 40.0 };
            let k = format!("{}", p.kills);
            let w = text(list, hudf, &k, Vec2::new(view.x - 8.0, ky), 2.0, WHITE, Align::Right);
            let skull = with_alpha(WHITE, 0.85);
            let sx = view.x - 20.0 - w;
            list.rect(white, Vec2::new(sx, ky + 1.0), Vec2::new(7.0, 6.0), skull);
            list.rect(white, Vec2::new(sx + 1.0, ky + 7.0), Vec2::new(5.0, 3.0), skull);
            list.rect(white, Vec2::new(sx + 1.0, ky + 3.0), Vec2::new(2.0, 2.0), [0.0, 0.0, 0.0, 0.9]);
            list.rect(white, Vec2::new(sx + 4.0, ky + 3.0), Vec2::new(2.0, 2.0), [0.0, 0.0, 0.0, 0.9]);
        }
        // 1.5.1 : vies en reserve : fees qui peuvent encore relever le heros ; plus aucune : en gris
        if fairies {
            let n = world.mods.revives.min(99);
            let c = if n > 0 { WHITE } else { [0.65, 0.65, 0.7, 0.8] };
            let x = view.x - 8.0 - text(list, hudf, &n.to_string(), Vec2::new(view.x - 8.0, 40.0), 2.0, c, Align::Right);
            pixels(list, white, Vec2::new(x - 14.0, 44.0), &TIMES, |k| if k == 'o' { c } else { [0.0, 0.0, 0.0, c[3]] });
            let at = Vec2::new(x - 34.0, 39.0);
            list.frame(atlas.frame(vis.specials[1], 0.0), at + Vec2::splat(8.0), &Params::default().color(c));
            list.probe_block(at, Vec2::splat(16.0), "fees en reserve");
        }

        if !self.busy {
            self.combo.draw(list, ctx, world, lang);
        }
        self.draw_boss(list, view, main, white, world, lang);

        // Boss Rush : le prochain boss, entre deux combats
        if let (None, false, false) = (world.boss_index(), self.busy, world.map.rush.is_empty()) {
            let s = lang.get("ui.rush_count").replace("{n}", &(world.step + 1).to_string()).replace("{m}", &world.map.rush.len().to_string());
            text(list, main, &s, Vec2::new(view.x * 0.5, 38.0), 1.0, with_alpha(rgb(255, 200, 200), 0.85), Align::Center);
        }

        // mode d'attaque et raccourcis (pas en replay : le bandeau du lecteur prend le bas de l'ecran ; ni sous les panneaux
        // de la pause et des cartes)
        if !(self.replay || self.paused || self.cards) {
            // mode d'attaque
            let mode = if p.auto_attack { lang.get("ui.auto") } else { lang.get("ui.manual") };
            let a = if self.mode_banner > 0.0 { 1.0 } else { 0.7 };
            let sc = if self.mode_banner > 1.2 { 2.0 } else { 1.0 };
            let my = view.y - 8.0 - 14.0 * sc;
            let mw = text(list, main, mode, Vec2::new(8.0, my), sc, with_alpha(if p.auto_attack { GOLD } else { WHITE }, a), Align::Left);
            // milieu de l'encre des majuscules (lettre A : decalage `nudge`, haut et hauteur du glyphe) : icones,
            // cadres des touches et leur texte se centrent tous sur cette ligne
            let ink_mid = main.glyph('A').map_or(4.0, |g| (main.nudge + g.oy) as f32 + g.h as f32 * 0.5);
            let cy = (my + ink_mid * sc).round();
            // le mode ne concerne que l'epee : son icone a cote (grisee si le personnage n'en a pas)
            let sword = world.weapons.iter().find(|w| world.content.weapons[w.id as usize].kind == sim::defs::WeaponKind::Swing).map(|w| (w.id, true));
            let sword = sword.or_else(|| world.content.weapon_index("sword").map(|i| (i, false)));
            let mut hx = 8.0 + mw;
            if let Some((id, owned)) = sword {
                let c = if owned { [1.0, 1.0, 1.0, a] } else { [0.6, 0.6, 0.6, 0.45 * a] };
                // icone centree sur la ligne des lettres, 4 px d'ecart
                let f = atlas.frame(vis.weapons[id as usize].icon, 0.0);
                let half_w = (f.w as f32 * 0.5).ceil();
                let at = Vec2::new((8.0 + mw + (4.0 + half_w) * sc).round(), cy);
                list.frame(f, at, &Params::default().scale(Vec2::splat(sc)).color(c));
                list.probe_block(at - Vec2::splat(8.0 * sc), Vec2::splat(16.0 * sc), "icone du mode d'attaque");
                hx = at.x + half_w * sc;
            }
            // raccourcis de l'appareil utilise (premiere touche liee) : bascule du mode, puis dash (bottes)
            let dev = ctx.input.last_device;
            if dev != Device::Touch && !self.busy {
                let pad = dev == Device::Gamepad;
                let first = |act: &str| {
                    let b = bindings.actions.get(act)?.iter().find(|b| matches!(b, Binding::Pad(_)) == pad)?;
                    Some(crate::controls::binding_name(&ctx.input, lang, b))
                };
                let cap = |list: &mut DrawList, x: f32, s: &str| -> f32 {
                    let w = main.measure(s) as f32;
                    list.rect(white, Vec2::new(x, cy - 7.0), Vec2::new(w + 6.0, 14.0), [0.0, 0.0, 0.0, 0.7 * a]);
                    text(list, main, s, Vec2::new(x + 3.0, (cy - ink_mid).round()), 1.0, with_alpha(WHITE, 0.8 * a), Align::Left);
                    w + 6.0
                };
                let mut x = hx + 6.0;
                if let Some(s) = first("toggle_auto") {
                    x += cap(list, x, &s) + 12.0;
                }
                if let (Some(boots), Some(s)) = (atlas.find("icon_boots", "0"), first("dash")) {
                    let f = atlas.frame(boots, 0.0);
                    let hw = (f.w as f32 * 0.5).ceil();
                    list.frame(f, Vec2::new(x + hw, cy), &Params::default().color([1.0, 1.0, 1.0, a]));
                    cap(list, x + hw * 2.0 + 4.0, &s);
                }
                // zoom en partie, en bas a droite et plus discret : « loupe [Q] - | [E] + » (touches de l'appareil),
                // une barre separe les deux touches
                if let (Some(out), Some(zin)) = (first("zoom_out"), first("zoom")) {
                    let za = 0.55;
                    let loupe = atlas.find("icon_zoom_hint", "0").map(|l| atlas.frame(l, 0.0));
                    let lw = loupe.map_or(0.0, |f| f.w as f32);
                    let w = |s: &str| main.measure(s) as f32;
                    let parts = [(out.as_str(), "-"), (zin.as_str(), "+")];
                    let total = lw + parts.iter().map(|(k, sign)| 6.0 + w(k) + 6.0 + 3.0 + w(sign)).sum::<f32>() + 7.0;
                    let ty = (cy - ink_mid).round();
                    let mut x = (view.x - 8.0 - total).round();
                    if let Some(f) = loupe {
                        list.frame(f, Vec2::new(x + (lw * 0.5).ceil(), cy), &Params::default().color([1.0, 1.0, 1.0, 0.85]));
                        x += lw;
                    }
                    for (i, (k, sign)) in parts.into_iter().enumerate() {
                        if i == 1 {
                            x += 6.0;
                            list.rect(white, Vec2::new(x, cy - 6.0), Vec2::new(1.0, 12.0), with_alpha(WHITE, za * 0.6));
                            x += 1.0;
                        }
                        x += 6.0;
                        list.rect(white, Vec2::new(x, cy - 7.0), Vec2::new(w(k) + 6.0, 14.0), [0.0, 0.0, 0.0, 0.6 * za]);
                        text(list, main, k, Vec2::new(x + 3.0, ty), 1.0, with_alpha(WHITE, za), Align::Left);
                        x += w(k) + 6.0 + 3.0;
                        x += text(list, main, sign, Vec2::new(x, ty), 1.0, with_alpha(WHITE, za * 0.8), Align::Left);
                    }
                }
            }
        }

        // annonce
        if self.busy {
            return;
        }
        if let Some(tt) = self.toasts.first() {
            self.draw_toast(list, ctx, vis, tt);
        }
        if let Some(b) = &self.banner {
            // bandeau qui s'ouvre depuis le centre, texte qui glisse en fondu ; sortie vers le haut
            let ease = |x: f32| 1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3);
            let open = ease(b.t / 0.25);
            let out = ease((b.t - (b.life - 0.35)) / 0.35);
            let a = open * (1.0 - out);
            // bandeau centre sur l'encre des majuscules (lettre A de la police : decalage `nudge` et hauteur,
            // ombre comprise) ; les jambages des p, g... descendent dans la marge du bas (mesure au pixel)
            let (ink_top, ink_h) = main.glyph('A').map_or((0.0, main.line_height as f32), |g| ((main.nudge + g.oy) as f32, g.h as f32));
            let pad = 6.0;
            // au tiers haut de l'ecran ; trop longue pour tenir a cote des cases, elle descend dessous (en petit si c'est trop bas)
            let high = (view.y * 0.26).round() + 6.0;
            let place = |sc: f32| {
                let beside = (view.x - main.measure(&b.text) as f32 * sc - 48.0) * 0.5 > corner.x + 4.0;
                if beside { high } else { high.max(corner.y + 5.0 + pad - ink_top * sc) }
            };
            let fits = main.measure(&b.text) as f32 * 2.0 <= view.x - 48.0 && place(2.0) <= view.y * 0.37;
            let sc = if fits { 2.0 } else { 1.0 };
            let cy = place(sc).round();
            let th = (ink_h + 1.0) * sc + pad * 2.0;
            let tw = main.measure(&b.text) as f32 * sc;
            let bw = ((tw + 48.0) * open).round();
            let bp = Vec2::new(((view.x - bw) * 0.5).round(), (cy + ink_top * sc - pad - out * 6.0).round());
            list.rect(white, bp, Vec2::new(bw, th), [0.0, 0.0, 0.0, 0.45 * a]);
            list.rect(white, bp, Vec2::new(bw, 1.0), with_alpha(b.color, 0.8 * a));
            list.rect(white, bp + Vec2::new(0.0, th - 1.0), Vec2::new(bw, 1.0), with_alpha(b.color, 0.8 * a));
            let dy = ((1.0 - open) * 6.0 - out * 6.0).round();
            let at = Vec2::new(view.x * 0.5, cy + dy);
            if b.rainbow {
                crate::worldrec::rainbow_text(list, main, &b.text, at, sc, b.t, a);
            } else {
                text(list, main, &b.text, at, sc, with_alpha(b.color, a), Align::Center);
            }
        }
    }
}

impl Hud {
    /// Panneau de deblocage : monte depuis le bas (le haut est pris par les armes et la barre du boss),
    /// icone dans un cadre qui scintille.
    fn draw_toast(&self, list: &mut DrawList, ctx: &Ctx, vis: &Vis, tt: &Toast) {
        let view = ctx.view;
        let atlas = &ctx.atlas;
        let main = atlas.font("main");
        let white = &vis.white;
        let slide = (tt.t / 0.3).min(1.0).min(((tt.life - tt.t) / 0.4).max(0.0));
        let e = 1.0 - (1.0 - slide) * (1.0 - slide);
        let tw = [&tt.title, &tt.name, &tt.sub].iter().map(|s| main.measure(s) as f32).fold(0.0, f32::max);
        let size = Vec2::new((tw + 62.0).round(), 56.0);
        let pos = Vec2::new(((view.x - size.x) * 0.5).round(), (view.y - 90.0 + (1.0 - e) * 100.0).round());
        let green = rgb(120, 255, 150);
        list.rect(white, pos, size, BACK);
        let pulse = 0.6 + 0.4 * (self.t * 5.0).sin();
        frame_rect(list, white, pos, size, with_alpha(GOLD, pulse));
        list.set(Space::Ui, Blend::Add);
        frame_rect(list, white, pos - Vec2::ONE, size + Vec2::splat(2.0), with_alpha(GOLD, pulse * 0.4));
        // reflet qui balaie le panneau
        let sweep = ((self.t * 0.7).fract() * (size.x + 40.0)) - 20.0;
        for i in 0..5 {
            let x = (pos.x + sweep + i as f32 * 3.0).clamp(pos.x, pos.x + size.x - 2.0);
            list.rect(white, Vec2::new(x.round(), pos.y + 1.0), Vec2::new(2.0, size.y - 2.0), [1.0, 0.95, 0.6, 0.06]);
        }
        list.set(Space::Ui, Blend::Alpha);
        // icone x2 avec etincelles qui tournent autour
        let ib = Vec2::new(36.0, 36.0);
        let ip = pos + Vec2::new(6.0, 10.0);
        list.rect(white, ip, ib, [0.0, 0.0, 0.0, 0.5]);
        frame_rect(list, white, ip, ib, with_alpha(green, 0.7));
        list.frame(atlas.frame(tt.icon, 0.0), ip + ib * 0.5, &Params::default().scale(Vec2::splat(2.0)));
        list.set(Space::Ui, Blend::Add);
        for k in 0..6 {
            let a = self.t * 2.5 + k as f32 * std::f32::consts::TAU / 6.0;
            let p = ip + ib * 0.5 + Vec2::new(a.cos() * 21.0, a.sin() * 21.0);
            list.rect(white, (p - Vec2::ONE).round(), Vec2::splat(2.0), [0.7, 1.0, 0.8, 0.8]);
        }
        list.set(Space::Ui, Blend::Alpha);
        let tx = ip.x + ib.x + 8.0;
        text(list, main, &tt.title, Vec2::new(tx, pos.y + 3.0), 1.0, GOLD, Align::Left);
        text(list, main, &hl_new(&tt.name), Vec2::new(tx, pos.y + 3.0 + LINE), 1.0, WHITE, Align::Left);
        text(list, main, &tt.sub, Vec2::new(tx, pos.y + 3.0 + 2.0 * LINE), 1.0, rgb(200, 200, 220), Align::Left);
    }
}

/// Contour d'un rectangle (1 pixel).
pub fn frame_rect(list: &mut DrawList, white: &assetkit::meta::Frame, pos: Vec2, size: Vec2, c: Color) {
    list.probe_panel(pos, size, "cadre");
    list.rect(white, pos, Vec2::new(size.x, 1.0), c);
    list.rect(white, pos + Vec2::new(0.0, size.y - 1.0), Vec2::new(size.x, 1.0), c);
    list.rect(white, pos + Vec2::new(0.0, 1.0), Vec2::new(1.0, size.y - 2.0), c);
    list.rect(white, pos + Vec2::new(size.x - 1.0, 1.0), Vec2::new(1.0, size.y - 2.0), c);
}

/// 1.4.1 : argent de l'immunite des boss au controle.
const SILVER: [f32; 4] = [0.82, 0.9, 1.0, 1.0];

/// Petit bouclier argente, coin haut gauche en `at`.
fn shield(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2) {
    list.probe_block(at, Vec2::new(18.0, 22.0), "bouclier du boss");
    const ROWS: [&str; 11] =
        ["#########", "#ooooooo#", "#ooo#ooo#", "#ooo#ooo#", "#o#####o#", "#ooo#ooo#", ".#oo#oo#.", ".#ooooo#.", "..#ooo#..", "...#o#...", "....#...."];
    pixels(list, white, at, &ROWS, |c| if c == 'o' { SILVER } else { [0.15, 0.2, 0.3, 1.0] });
}

/// « x » penche comme les chiffres du HUD (leur police n'a que des chiffres), devant le nombre de fees.
const TIMES: [&str; 5] = [".oo#oo#", ".#ooo##", ".ooo##.", "oo#oo#.", "######."];

/// Petit dessin en pixels doubles, ligne par ligne (`.` : vide), coin haut gauche en `at`.
fn pixels(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, rows: &[&str], ink: impl Fn(char) -> Color) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate().filter(|p| p.1 != '.') {
            list.rect(white, at + Vec2::new(x as f32, y as f32) * 2.0, Vec2::splat(2.0), ink(c));
        }
    }
}
