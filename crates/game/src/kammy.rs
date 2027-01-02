//! 1.5.2 : Kammy Koopa a l'ecran : son balai, sa chute, sa magie (trois formes qui tournent, cercle au sol) et le voile violet.
//! Regles : `sim::kammy`. Images : `data/sprites/v152_kammy.ron`.
use assetkit::meta::Frame;
use engine::assets::{AnimId, Atlas};
use engine::draw::{rgb, with_alpha, Color, Params};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::horde::{FACE_DOWN, FACE_RIGHT, FACE_UP, ST_ACT, ST_WINDUP};
use sim::guest::{Guest, Phase, Who};
use sim::kammy::{Hex, ALOFT, DROP, MOUNT};
use std::f32::consts::TAU;

/// Fleche, barre de vie, bandeaux.
pub const COLOR: Color = rgb(255, 130, 225);
/// Couleurs de ses formes magiques (celles de la planche).
pub const MAGIC: [Color; 4] = [rgb(90, 214, 255), rgb(255, 150, 200), rgb(255, 222, 40), rgb(140, 255, 60)];
/// Voile : fondu a l'arrivee et au depart (s), comme la musique.
pub const FADE: f32 = 1.6;

/// Sens a l'ecran. La camera suit un heros souvent plus rapide qu'elle : elle peut avancer vers la droite et glisser vers la
/// gauche de l'ecran. Quand les deux se contredisent, elle se montre de face ou de dos : jamais a reculons.
#[derive(Default)]
pub struct Gaze {
    pub face: u8,
    uid: u32,
    tick: u64,
    /// Temps avant de pouvoir se retourner encore.
    hold: f32,
    at: Vec2,
    hero: Vec2,
    /// Vitesses adoucies : sur le terrain, a l'ecran.
    ground: Vec2,
    screen: Vec2,
}

impl Gaze {
    pub fn follow(&mut self, w: &sim::world::World) {
        let (Some(g), Some(i)) = (&w.guest, w.guest_index()) else { return };
        let (face, at, hero, tick) = (w.horde.face[i], w.horde.pos[i], w.player.pos, w.ticks);
        let steps = tick.wrapping_sub(self.tick);
        // elle arrive, tombe ou s'en va : ses gestes ont leur propre sens
        if g.uid != self.uid || steps > 30 || !matches!(g.phase, Phase::First | Phase::Second) {
            *self = Gaze { face, uid: g.uid, tick, at, hero, ..Default::default() };
            return;
        }
        if steps == 0 {
            return;
        }
        let dt = steps as f32 / 60.0;
        let k = 1.0 - (-dt / 0.1).exp();
        let (step, drift) = ((at - self.at) / dt, (hero - self.hero) / dt);
        self.ground += (step - self.ground) * k;
        self.screen += (step - drift - self.screen) * k;
        self.hold -= dt;
        (self.at, self.hero, self.tick) = (at, hero, tick);
        // 1 : elle regarde ou elle va ; -1 : a reculons
        let score = |f: u8| {
            let look = match f {
                FACE_DOWN => Vec2::Y,
                FACE_UP => -Vec2::Y,
                FACE_RIGHT => Vec2::X,
                _ => -Vec2::X,
            };
            [self.ground, self.screen].into_iter().filter(|v| v.length() > 12.0).map(|v| v.normalize().dot(look)).fold(1.0, f32::min)
        };
        let next = if score(face) > -0.3 {
            face
        } else {
            // a egalite, celui qu'elle a deja, puis celui du heros
            let toward = sim::horde::face_from(hero - at, face);
            let rank = |f: u8| score(f) + if f == self.face { 0.15 } else { 0.0 } + if f == toward { 0.1 } else { 0.0 };
            (0..4).max_by(|&a, &b| rank(a).total_cmp(&rank(b))).unwrap_or(face)
        };
        if next != self.face && (self.hold <= 0.0 || score(self.face) < -0.3) {
            (self.face, self.hold) = (next, 0.25);
        }
    }
}

/// Images par sens : cote (vers la gauche), bas, haut.
pub struct Look {
    walk: [AnimId; 3],
    raise: [AnimId; 3],
    cast: [AnimId; 3],
    fly: [AnimId; 3],
    fly_raise: [AnimId; 3],
    fly_cast: [AnimId; 3],
    hit: AnimId,
    drop: AnimId,
    downed: AnimId,
    mount: AnimId,
    broom: AnimId,
    shapes: [AnimId; 3],
}

impl Look {
    pub fn new(atlas: &Atlas) -> Look {
        let k = |a: &str| atlas.get("kammy", a);
        let dirs = |p: &str| [k(&format!("{p}_side")), k(&format!("{p}_down")), k(&format!("{p}_up"))];
        Look {
            walk: dirs("walk"),
            raise: dirs("raise"),
            cast: dirs("cast"),
            fly: dirs("fly"),
            fly_raise: dirs("fly_raise"),
            fly_cast: dirs("fly_cast"),
            hit: k("hit"),
            drop: k("drop"),
            downed: k("downed"),
            mount: k("mount"),
            broom: k("broom"),
            shapes: ["square", "circle", "triangle"].map(|a| atlas.get("kammy_magic", a)),
        }
    }

    /// Image, retournee ou non, et decalage. `timer` : temps restant du geste (`ST_ACT`).
    fn pose<'a>(&self, atlas: &'a Atlas, k: &Guest, face: u8, state: u8, timer: f32, rt: f32) -> (&'a Frame, bool, Vec2) {
        let d = match face {
            FACE_DOWN => 1,
            FACE_UP => 2,
            _ => 0,
        };
        let flip = d == 0 && face == FACE_RIGHT;
        let act = (0.35 - timer).max(0.0);
        match k.phase {
            Phase::Arrive | Phase::First | Phase::Second => {
                let fly = k.phase == Phase::First;
                let (set, t) = match state {
                    ST_WINDUP => (if fly { &self.fly_raise } else { &self.raise }, rt),
                    ST_ACT => (if fly { &self.fly_cast } else { &self.cast }, act),
                    // a pied, deux fois plus lente : ses pas aussi
                    _ => (if fly { &self.fly } else { &self.walk }, if fly { rt } else { rt * 0.7 }),
                };
                (atlas.frame(set[d], t), flip, Vec2::ZERO)
            }
            Phase::Switch if k.t < 0.2 => (atlas.frame(self.hit, 0.0), face == FACE_RIGHT, Vec2::new((k.t * 60.0).sin().round(), 0.0)),
            // elle bascule d'un cote puis de l'autre en tombant
            Phase::Switch if k.t < DROP => (atlas.frame(self.drop, 0.0), (k.t * 9.0) as i32 % 2 == 1, Vec2::ZERO),
            Phase::Switch => {
                let t = k.t - DROP;
                // un petit rebond, puis assise et sonnee ; elle se releve en brandissant sa baguette
                let hop = if t < 0.3 { -(t / 0.3 * std::f32::consts::PI).sin() * 7.0 } else { 0.0 };
                if k.t > Who::Kammy.switch() - 0.4 {
                    return (atlas.frame(self.raise[1], rt), false, Vec2::ZERO);
                }
                (atlas.frame(self.downed, 0.0), t > 0.3 && (t * 3.0) as i32 % 2 == 1, Vec2::new(0.0, hop.round()))
            }
            Phase::Leave if k.walked && k.t < MOUNT => (atlas.frame(self.mount, k.t), face == FACE_RIGHT, Vec2::ZERO),
            Phase::Leave => (atlas.frame(self.fly[0], rt), face == FACE_RIGHT, Vec2::ZERO),
        }
    }
}

/// Kammy : `p` au sol, `z` sa hauteur ; `prm` : couleurs du moment (coup recu, gel...), sans retournement.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, k: &Guest, (face, state, timer): (u8, u8, f32), p: Vec2, z: f32, rt: f32, prm: Params) {
    let (f, flip, off) = look.pose(atlas, k, face, state, timer, rt);
    let pos = (p - Vec2::new(0.0, z.round()) + off).round();
    let prm = prm.flip(flip);
    // lueur claire : sa robe est aussi violette que le voile
    list.set(Space::World, Blend::Add);
    let beat = 0.5 + 0.5 * (rt * 4.0).sin();
    let halo = Params { scale: prm.scale * 1.18, ..prm }.flash([1.0, 0.75, 1.0], 1.0).color([1.0, 1.0, 1.0, 0.16 + 0.12 * beat]);
    list.frame(f, pos + Vec2::new(0.0, 3.0), &halo);
    list.set(Space::World, Blend::Alpha);
    let edge = Params { flash: [1.0, 0.86, 1.0, 1.0], ..prm };
    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        list.frame(f, pos + d, &edge);
    }
    // le balai lui echappe et s'en va en tournoyant
    if k.phase == Phase::Switch && k.t > 0.2 && k.t < 1.5 {
        let t = k.t - 0.2;
        let side = if flip { -1.0 } else { 1.0 };
        let q = p + Vec2::new(side * (10.0 + 62.0 * t), -ALOFT - 60.0 * t + 34.0 * t * t);
        if t < 0.9 || (rt * 16.0) as i32 % 2 == 0 {
            // tourne par huitiemes de tour, comme sur Super Nintendo
            let turn = (t * 14.0).floor() * TAU / 8.0;
            list.frame(atlas.frame(look.broom, 0.0), q.round(), &Params::default().rot(turn * side));
        }
    }
    list.frame(f, pos, &prm);
    // sonnee : etoiles qui tournent ; elle se releve : etincelles qui montent
    if k.phase == Phase::Switch && k.t > DROP {
        let rise = k.t > Who::Kammy.switch() - 0.4;
        for j in 0..if rise { 8 } else { 3 } {
            if rise {
                let u = (rt * 2.4 + j as f32 * 0.137).fract();
                let q = p + Vec2::new((j as f32 - 3.5) * 5.0, 2.0 - 34.0 * u);
                list.rect(white, q.round(), Vec2::splat(2.0), with_alpha(MAGIC[j % 4], 1.0 - u));
            } else {
                let a = rt * 6.0 + j as f32 * TAU / 3.0;
                let q = pos + Vec2::new(a.cos() * 13.0, -36.0 + a.sin() * 4.0);
                star(list, white, q, MAGIC[2]);
            }
        }
    }
    // baguette levee : ses trois formes se rassemblent au-dessus d'elle
    if state == ST_WINDUP && matches!(k.phase, Phase::First | Phase::Second) {
        let u = (1.0 - timer / 0.7).clamp(0.0, 1.0);
        shapes(list, atlas, look, pos - Vec2::new(0.0, 46.0), 20.0 - 13.0 * u, rt * 9.0, rt, 1);
    }
}

fn star(list: &mut DrawList, white: &Frame, at: Vec2, c: Color) {
    let at = at.round();
    list.rect(white, at - Vec2::new(2.0, 0.0), Vec2::new(5.0, 1.0), c);
    list.rect(white, at - Vec2::new(0.0, 2.0), Vec2::new(1.0, 5.0), c);
    list.rect(white, at - Vec2::ONE, Vec2::splat(3.0), c);
}

/// Les trois formes qui tournent l'une autour de l'autre ; chacune change de couleur. `style` : contour des tirs (reglages).
#[allow(clippy::too_many_arguments)]
fn shapes(list: &mut DrawList, atlas: &Atlas, look: &Look, at: Vec2, r: f32, turn: f32, rt: f32, style: u8) {
    for (j, &a) in look.shapes.iter().enumerate() {
        let q = at + Vec2::from_angle(turn + j as f32 * TAU / 3.0) * r;
        crate::visuals::draw_shot(list, atlas.frame(a, rt + j as f32 * 0.17), q.round(), &Params::default(), style);
    }
}

/// Un sort en vol, et ses etincelles.
#[allow(clippy::too_many_arguments)]
pub fn draw_shot(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, pos: Vec2, vel: Vec2, age: f32, style: u8) {
    for j in 1..5 {
        let u = j as f32 / 5.0;
        let q = pos - vel * 0.055 * j as f32 + Vec2::from_angle(age * 9.0 + j as f32 * 2.1) * 4.0;
        list.rect(white, q.round(), Vec2::splat(if j < 3 { 2.0 } else { 1.0 }), with_alpha(MAGIC[(j + (age * 8.0) as usize) % 4], 0.9 - 0.6 * u));
    }
    shapes(list, atlas, look, pos, 6.0, age * 10.0, age, style);
}

/// Cercle de magie au sol : disque violet, double anneau de points, carre et triangle qui tournent en sens contraires.
pub fn draw_hex(list: &mut DrawList, white: &Frame, h: &Hex, radius: f32, life: f32, rt: f32) {
    let left = life - h.age;
    // facon retro : il clignote avant de disparaitre
    if left < 0.6 && (left * 16.0) as i32 % 2 == 1 {
        return;
    }
    let r = radius * (h.age / 0.25).min(1.0);
    let beat = 0.5 + 0.5 * (rt * 5.0).sin();
    let rows = (r / 2.0) as i32;
    for y in -rows..rows {
        let dy = y as f32 * 2.0 + 1.0;
        let half = ((r * r - dy * dy).max(0.0).sqrt() / 2.0).round() * 2.0;
        list.rect(white, (h.pos + Vec2::new(-half, dy - 1.0)).round(), Vec2::new(half * 2.0, 2.0), [0.46, 0.04, 0.72, 0.46 + 0.1 * beat]);
    }
    let dot = |list: &mut DrawList, q: Vec2, c: Color| list.rect(white, (q - Vec2::ONE).round(), Vec2::splat(2.0), c);
    let n = (r * 1.5) as i32;
    for j in 0..n {
        let a = j as f32 / n as f32 * TAU;
        dot(list, h.pos + Vec2::from_angle(a) * r, rgb(255, 130, 235));
        if j % 3 == 0 {
            dot(list, h.pos + Vec2::from_angle(a + rt) * r * 0.8, with_alpha(MAGIC[j as usize / 3 % 4], 0.9));
        }
    }
    for (sides, spin, size, c) in [(3, 1.1, 0.72, rgb(255, 214, 250)), (4, -0.8, 0.5, MAGIC[0])] {
        for s in 0..sides {
            let at = |k: i32| h.pos + Vec2::from_angle(rt * spin + k as f32 / sides as f32 * TAU) * r * size;
            let (a, b) = (at(s), at(s + 1));
            let steps = ((b - a).length() / 2.0).max(1.0) as i32;
            for k in 0..steps {
                dot(list, a.lerp(b, k as f32 / steps as f32), with_alpha(c, 0.8));
            }
        }
    }
}

/// Voile sur tout l'ecran (couleurs : `guests::veil`), plus clair autour du mini-boss (`at`, en pixels de l'interface) ; par lignes de gros pixels.
/// `power` : 0 a 1 ; un decor deja sombre n'en recoit qu'une partie (`map_dark`).
#[allow(clippy::too_many_arguments)]
pub fn draw_veil(list: &mut DrawList, white: &Frame, (tint, dust): (Color, [Color; 2]), view: Vec2, at: Option<Vec2>, power: f32, map_dark: f32, lite: bool, t: f32) {
    if power <= 0.0 {
        return;
    }
    let a = tint[3] * power * (1.0 - map_dark).clamp(0.35, 1.0);
    let veil = |k: f32| [tint[0], tint[1], tint[2], a * k];
    list.set(Space::Ui, Blend::Alpha);
    let px = if lite { 8.0 } else { 4.0 };
    // de l'exterieur vers elle : trois paliers
    const STEPS: [(f32, f32); 3] = [(74.0, 0.7), (56.0, 0.42), (38.0, 0.15)];
    let mut y = 0.0;
    while y < view.y {
        let dy = at.map_or(f32::MAX, |c| y + px * 0.5 - c.y);
        // demi-largeur de chaque palier sur cette ligne
        let half = STEPS.map(|(r, _)| ((r * r - dy * dy).max(0.0).sqrt() / px).round() * px);
        if half[0] <= 0.0 || at.is_none() {
            // toutes les lignes pleines d'un coup
            let mut y1 = y + px;
            while y1 < view.y && at.is_none_or(|c| (y1 + px * 0.5 - c.y).abs() >= STEPS[0].0 - px * 0.5) {
                y1 += px;
            }
            list.rect(white, Vec2::new(0.0, y), Vec2::new(view.x, y1.min(view.y) - y), veil(1.0));
            y = y1;
            continue;
        }
        let cx = (at.unwrap().x / px).round() * px;
        let mut band = |x0: f32, x1: f32, k: f32| {
            let (x0, x1) = (x0.max(0.0), x1.min(view.x));
            if x1 > x0 {
                list.rect(white, Vec2::new(x0, y), Vec2::new(x1 - x0, px), veil(k));
            }
        };
        band(0.0, cx - half[0], 1.0);
        band(cx + half[0], view.x, 1.0);
        for j in 0..3 {
            let inner = if j < 2 { half[j + 1] } else { 0.0 };
            band(cx - half[j], cx - inner, STEPS[j].1);
            band(cx + inner, cx + half[j], STEPS[j].1);
        }
        y += px;
    }
    if lite {
        return;
    }
    // poussiere magique qui monte lentement
    list.set(Space::Ui, Blend::Add);
    for j in 0..26 {
        let s = j as f32 * 0.618_034;
        let u = (t * (0.035 + 0.03 * s.fract()) + s * 3.7).fract();
        let q = Vec2::new((s * 7.31).fract() * view.x + (t * 0.8 + s * 9.0).sin() * 9.0, view.y * (1.05 - 1.1 * u));
        let glow = (0.5 + 0.5 * (t * 2.6 + s * 17.0).sin()) * 0.6 * power;
        list.rect(white, q.round(), Vec2::splat(if j % 3 == 0 { 2.0 } else { 1.0 }), with_alpha(dust[j % 2], glow));
    }
}
