//! Boss montes piece par piece comme dans A Link to the Past (data/sprites/bosses.ron, `*_parts`) :
//! Moldorm et Lanmola tirent leurs anneaux derriere eux (trace de la tete), Arrghus est entoure de ses
//! Arrgi, l'oeil de Kholdstare regarde le joueur sous sa coque, la queue du Roi Helmasaur ondule.
//! Purement visuel : la simulation ne connait que la tete / le corps.
use std::f32::consts::{PI, TAU};

use engine::assets::{AnimId, Atlas};
use engine::draw::Params;
use engine::gfx::DrawList;
use engine::Vec2;
use sim::horde::ST_WINDUP;

enum Parts {
    /// Anneaux (image, distance a la tete le long de la trace), du plus proche au plus loin.
    Moldorm(Vec<(AnimId, f32)>),
    /// Tete et anneau en 16 directions (0 = haut, sens horaire), ombre.
    Lanmola { head: Vec<AnimId>, body: Vec<AnimId>, shadow: AnimId },
    /// Moldworm : tete dans 8 sens (0 = haut, sens horaire), gueule fermee puis ouverte ; ses anneaux.
    Worm { shut: Vec<AnimId>, wide: Vec<AnimId>, ring: AnimId, mid: AnimId, tail: AnimId },
    Arrghus(AnimId),
    Kholdstare { shell: AnimId, cloud: AnimId, lens: AnimId },
    Helmasaur { body: AnimId, seg: AnimId, end: AnimId },
}

/// Teinte de la poussiere des boss qui se teleportent.
pub const MAGIC: engine::draw::Color = [1.0, 0.8, 1.0, 1.0];

/// 1.6.0 : place ou un boss va reapparaitre (`World::landing`) : une tache sombre a sa taille, un anneau qui se resserre sur
/// elle et de la poussiere qui s'eparpille tout autour.
pub fn landing(list: &mut DrawList, atlas: &Atlas, dust: AnimId, at: Vec2, r: f32, u: f32, rt: f32) {
    let white = &atlas.white;
    let r = r.max(12.0) * 1.35;
    let grow = r * (0.35 + 0.65 * u);
    let n = (grow * 0.55).ceil() as i32;
    for dy in -n..=n {
        let half = (grow * (1.0 - (dy as f32 / (n as f32 + 0.5)).powi(2)).max(0.0).sqrt()).round();
        list.rect(white, Vec2::new((at.x - half).round(), at.y.round() + dy as f32), Vec2::new(half * 2.0, 1.0), [0.1, 0.0, 0.18, 0.7]);
    }
    let ring = r * (1.75 - 0.6 * u);
    for k in 0..24 {
        let q = at + Vec2::from_angle(k as f32 * TAU / 24.0 + rt * 3.0) * Vec2::new(ring, ring * 0.55);
        let c = if (k + (rt * 12.0) as i32) % 3 == 0 { [1.0, 0.98, 1.0, 1.0] } else { [1.0, 0.55, 1.0, 1.0] };
        list.rect(white, (q - Vec2::ONE).round(), Vec2::splat(3.0), c);
    }
    puffs(list, atlas, dust, at, r, rt, MAGIC);
}

/// Bouffees de poussiere qui s'eparpillent sans arret autour d'un boss, au ras du sol.
pub fn puffs(list: &mut DrawList, atlas: &Atlas, dust: AnimId, at: Vec2, r: f32, rt: f32, c: engine::draw::Color) {
    for k in 0..12 {
        let v = rt * 2.6 + k as f32 * 0.37;
        let u = v.fract();
        // chaque bouffee repart dans une autre direction
        let d = Vec2::from_angle(k as f32 * TAU / 12.0 + v.floor() * 1.3) * Vec2::new(1.0, 0.55);
        list.frame(atlas.frame(dust, u * 0.5), (at + d * r * (0.7 + 0.8 * u)).round(), &Params::default().scale(Vec2::splat(1.5)).color([c[0], c[1], c[2], 1.0 - 0.7 * u]));
    }
}

pub struct BossVis {
    pub kind: usize,
    parts: Parts,
}

const LANMOLA_RINGS: usize = 7;
const LANMOLA_GAP: f32 = 9.0;

pub fn build(atlas: &Atlas, ids: &[String]) -> Vec<BossVis> {
    let one = |id: &str, f: &dyn Fn() -> Option<Parts>| Some(BossVis { kind: ids.iter().position(|e| e == id)?, parts: f()? });
    let a = |s: &str, n: &str| atlas.find(s, n);
    let ring = |s: &str, p: &str| (0..16).map(|k| a(s, &format!("{p}{k}"))).collect::<Option<Vec<_>>>();
    [
        one("moldorm", &|| {
            let m = |n| a("moldorm_parts", n);
            Some(Parts::Moldorm(vec![(m("big")?, 13.0), (m("mid")?, 25.0), (m("small")?, 35.0), (m("tail")?, 43.0)]))
        }),
        one("lanmola", &|| {
            Some(Parts::Lanmola { head: ring("lanmola_parts", "head")?, body: ring("lanmola_parts", "body")?, shadow: a("lanmola_parts", "shadow")? })
        }),
        one("mc_big_moldworm", &|| {
            let m = |n: &str| a("mc_moldworm_parts", n);
            let head = |p: &str| (0..8).map(|k| m(&format!("{p}{k}"))).collect::<Option<Vec<_>>>();
            Some(Parts::Worm { shut: head("shut")?, wide: head("wide")?, ring: m("ring")?, mid: m("mid")?, tail: m("tail")? })
        }),
        one("arrghus", &|| Some(Parts::Arrghus(a("arrgi", "0")?))),
        one("kholdstare", &|| {
            let k = |n| a("kholdstare_parts", n);
            Some(Parts::Kholdstare { shell: k("shell")?, cloud: k("cloud")?, lens: k("lens")? })
        }),
        one("helmasaur_king", &|| {
            let h = |n| a("helmasaur_parts", n);
            Some(Parts::Helmasaur { body: a("helmasaur_body", "0")?, seg: h("seg")?, end: h("end")? })
        }),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Ce qui doit survivre d'une image a l'autre : trace de la tete (sol, hauteur), regard de Kholdstare.
#[derive(Default)]
pub struct State {
    who: usize,
    trail: Vec<(Vec2, f32)>,
    eye: Vec2,
    dir: usize,
    t: f32,
}

impl State {
    fn follow(&mut self, who: usize, p: Vec2, z: f32, keep: f32) {
        if self.who != who || self.trail.is_empty() {
            self.who = who;
            self.trail = vec![(p, z)];
        }
        if self.trail[0].0.distance(p) >= 1.0 {
            self.trail.insert(0, (p, z));
        } else {
            self.trail[0].1 = z;
        }
        // garde juste la longueur utile
        let mut len = 0.0;
        for k in 1..self.trail.len() {
            len += self.trail[k - 1].0.distance(self.trail[k].0);
            if len > keep {
                self.trail.truncate(k + 1);
                break;
            }
        }
    }

    /// Point de la trace a `d` pixels de la tete (le plus vieux si la trace est plus courte).
    fn at(&self, d: f32) -> (Vec2, f32) {
        let mut left = d;
        for w in self.trail.windows(2) {
            let step = w[0].0.distance(w[1].0);
            if step >= left {
                let u = if step > 0.0 { left / step } else { 0.0 };
                return (w[0].0.lerp(w[1].0, u), w[0].1 + (w[1].1 - w[0].1) * u);
            }
            left -= step;
        }
        *self.trail.last().unwrap_or(&(Vec2::ZERO, 0.0))
    }
}

/// Direction 0..16 (0 = haut, sens horaire) d'un vecteur ecran.
fn dir16(v: Vec2) -> usize {
    ((v.x.atan2(-v.y) / (TAU / 16.0)).round() as i32).rem_euclid(16) as usize
}

/// Dessine le boss a la place de son image simple `f` (dessinee ici au bon moment).
#[allow(clippy::too_many_arguments)]
/// `split` : boss separe (1.4.1, `SplitDef`) : Kholdstare a perdu sa coque.
pub fn draw(bv: &BossVis, st: &mut State, list: &mut DrawList, atlas: &Atlas, f: &assetkit::meta::Frame, who: usize, ground: Vec2, z: f32, state: u8, target: Vec2, rt: f32, prm: &Params, split: bool) {
    let pos = ground - Vec2::new(0.0, z);
    let s = prm.scale.y.abs().max(0.01);
    let flat = Params { scale: Vec2::splat(s), ..*prm };
    let part = |list: &mut DrawList, a: AnimId, t: f32, q: Vec2, p: &Params| list.frame(atlas.frame(a, t), q.round(), p);
    match &bv.parts {
        Parts::Moldorm(rings) => {
            st.follow(who, ground, z, 60.0);
            for (k, &(a, d)) in rings.iter().enumerate().rev() {
                let (q, qz) = st.at(d * s);
                part(list, a, rt + k as f32 * 0.13, q - Vec2::new(0.0, qz), &flat);
            }
            list.frame(f, pos, prm);
        }
        Parts::Lanmola { head, body, shadow } => {
            st.follow(who, ground, z, LANMOLA_GAP * (LANMOLA_RINGS as f32 + 2.0) * s);
            let ahead = st.at(6.0 * s).0;
            if ground.distance(ahead) > 2.0 {
                st.dir = dir16(ground - ahead);
            }
            let shade = Params { color: [1.0, 1.0, 1.0, 0.5], ..flat };
            // de la queue vers la tete : chaque anneau suit la direction de la trace a sa place
            for k in (1..=LANMOLA_RINGS).rev() {
                let d = LANMOLA_GAP * k as f32 * s;
                let (q, qz) = st.at(d);
                let (n, _) = st.at(d - LANMOLA_GAP * s);
                let dir = if q.distance(n) > 1.0 { dir16(n - q) } else { st.dir };
                if qz > 1.0 {
                    part(list, *shadow, 0.0, q, &shade);
                }
                part(list, body[dir], 0.0, q - Vec2::new(0.0, qz), &flat);
            }
            part(list, head[st.dir], 0.0, pos, prm);
        }
        Parts::Worm { shut, wide, ring, mid, tail } => {
            const GAP: f32 = 8.0;
            st.follow(who, ground, z, GAP * 10.0 * s);
            let ahead = st.at(6.0 * s).0;
            if ground.distance(ahead) > 2.0 {
                st.dir = dir16(ground - ahead);
            }
            for k in (1..=9).rev() {
                let (q, qz) = st.at(GAP * k as f32 * s);
                // les boules vont de la plus grosse a la queue ; toutes posees au meme niveau que la tete
                let (img, up) = match k {
                    1 => (*ring, 0.0),
                    9 => (*tail, 3.0),
                    _ => (*mid, 1.0),
                };
                part(list, img, 0.0, q - Vec2::new(0.0, qz + up * s), &flat);
            }
            let head = if state == ST_WINDUP { wide } else { shut };
            part(list, head[st.dir.div_ceil(2) % 8], 0.0, pos, prm);
        }
        Parts::Arrghus(arrgi) => {
            // 13 Arrgi en anneau qui respire et tourne ; ceux du fond passent derriere le corps
            let c = pos - Vec2::new(0.0, 20.0 * s);
            let r = (21.0 + 3.0 * (rt * 1.3).sin()) * s;
            let at = |j: usize| {
                let a = rt * 1.2 + j as f32 * TAU / 13.0;
                (a.sin(), c + Vec2::new(a.cos() * r, a.sin() * r * 0.6 + (rt * 4.0 + j as f32).sin() * s))
            };
            for j in 0..13 {
                let (depth, q) = at(j);
                if depth < 0.0 {
                    part(list, *arrgi, rt + j as f32 * 0.21, q, &flat);
                }
            }
            list.frame(f, pos, prm);
            for j in 0..13 {
                let (depth, q) = at(j);
                if depth >= 0.0 {
                    part(list, *arrgi, rt + j as f32 * 0.21, q, &flat);
                }
            }
        }
        Parts::Kholdstare { shell, cloud, lens } => {
            // l'oeil glisse vers le joueur dans la coque (lisse) et flotte un peu
            let dt = (rt - st.t).clamp(0.0, 0.1);
            st.t = rt;
            let c = pos - Vec2::new(0.0, 32.0 * s);
            let want = (target - c).normalize_or(Vec2::Y) * 9.0 * s;
            st.eye += (want - st.eye) * (dt * 4.0).min(1.0);
            let eye = c + st.eye + Vec2::new((rt * 1.7).sin(), (rt * 2.3).cos()) * 2.0 * s;
            part(list, *cloud, rt, eye, &flat);
            part(list, *lens, rt, eye + st.eye * 0.35, &flat);
            if !split {
                part(list, *shell, 0.0, pos, &Params { color: [1.0, 1.0, 1.0, 0.72 * prm.color[3]], ..flat });
            }
        }
        Parts::Helmasaur { body, seg, end } => {
            // queue dressee derriere le corps : 16 anneaux, ondulation qui s'amplifie vers le bout
            // (plus vive pendant l'annonce d'une attaque)
            let speed = if state == ST_WINDUP { 4.0 } else { 1.6 };
            let mut q = pos + Vec2::new(0.0, -72.0) * s;
            let mut pts = Vec::with_capacity(17);
            for k in 0..17 {
                pts.push(q);
                let u = k as f32 / 16.0;
                let a = -PI / 2.0 + 0.9 * u * (rt * speed).sin() + 0.35 * (rt * speed * 1.9 - k as f32 * 0.45).sin();
                q += Vec2::new(a.cos(), a.sin()) * 7.0 * s;
            }
            part(list, *end, 0.0, pts[16], &flat);
            for k in (0..16).rev() {
                part(list, *seg, 0.0, pts[k], &flat);
            }
            part(list, *body, rt, pos, prm);
        }
    }
}

/// Bras de Vaati, de l'epaule `from` a la griffe `to` : de grosses boules noires, puis des petites, en arc vers l'exterieur (`side`).
#[allow(clippy::too_many_arguments)]
pub fn arm(list: &mut DrawList, atlas: &Atlas, (big, small): (AnimId, AnimId), from: Vec2, to: Vec2, side: f32, rt: f32, prm: &Params) {
    let bend = (from + to) * 0.5 + Vec2::new(side * 34.0, -20.0);
    for j in 0..6 {
        let u = (j as f32 + 0.3) / 6.0;
        let q = from.lerp(bend, u).lerp(bend.lerp(to, u), u);
        let a = if j < 3 { big } else { small };
        let f = atlas.frame(a, rt + j as f32 * 0.17);
        list.frame(f, (q + Vec2::new(0.0, f.h as f32 * 0.6)).round(), &Params { scale: Vec2::splat(if j < 3 { 1.25 } else { 1.7 }), ..*prm });
    }
}

/// Electricite qui court autour d'un boss ; `r` : jusqu'ou elle blesse.
pub fn shock(list: &mut DrawList, atlas: &Atlas, white: &assetkit::meta::Frame, a: AnimId, at: Vec2, r: f32, rt: f32) {
    let c = at - Vec2::new(0.0, r * 0.35);
    for j in 0..9 {
        let turn = Vec2::from_angle(j as f32 * TAU / 9.0 + (rt * 9.0).floor() * 0.7);
        let f = atlas.frame(a, rt + j as f32 * 0.31);
        let q = c + turn * (r * 0.78) + Vec2::new(0.0, f.h as f32 * 0.5);
        list.frame(f, q.round(), &Params::default().flip(j % 2 == 0));
    }
    for j in 0..32 {
        let q = at + Vec2::from_angle(j as f32 * TAU / 32.0 + rt) * r;
        list.rect(white, q.round(), Vec2::splat(2.0), [1.0, 1.0, 0.6, 0.5]);
    }
}

/// Ce qu'un boss aspire : des grains d'air qui filent vers sa gueule `at`, jusqu'a `r` pixels.
pub fn inhale(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, r: f32, rt: f32) {
    for j in 0..44 {
        let u = (rt * 1.3 + j as f32 * 0.137).fract();
        let dir = Vec2::from_angle(j as f32 * 2.4 + u * 0.5);
        for k in 0..4 {
            let q = at + dir * (r * (1.0 - u) + k as f32 * 4.0);
            list.rect(white, q.round(), Vec2::splat(2.0), [0.9, 0.95, 1.0, (0.75 - k as f32 * 0.17) * (u * 4.0).min(1.0)]);
        }
    }
}
