//! Trinexx monte piece par piece, comme dans A Link to the Past : carapace, pattes, queue qui ondule et
//! trois tetes au bout de cous en boules. La tete de feu (gauche) et celle de glace (droite) tendent le
//! cou vers le joueur et ouvrent la bouche pendant l'annonce d'un tir vise ; la tete de pierre se tend
//! pendant la charge. Les bouches des tirs (`muzzle` dans data/enemies.ron) suivent REST/REACH ci-dessous.
use engine::assets::{AnimId, Atlas};
use engine::draw::Params;
use engine::gfx::DrawList;
use engine::Vec2;
use sim::defs::{Behavior, BossAction, EnemyDef};
use sim::horde::{ST_ACT, ST_WINDUP};

const STONE: usize = 0;
const FIRE: usize = 1;
const ICE: usize = 2;
/// Depuis les pieds : naissance du cou (trous de la carapace), centre de la tete au repos, longueur
/// dont la tete avance vers le joueur, ecart entre deux boules du cou.
const SOCKET: [(f32, f32); 3] = [(0.0, -18.0), (-14.0, -51.0), (14.0, -51.0)];
const REST: [(f32, f32); 3] = [(0.0, -6.0), (-54.0, -29.0), (54.0, -29.0)];
const REACH: [f32; 3] = [70.0, 60.0, 60.0];
const GAP: [f32; 3] = [9.0, 6.0, 6.0];

pub struct TrinexxVis {
    shell: AnimId,
    legs: [AnimId; 2],
    tail: Vec<AnimId>,
    /// Tete de pierre : e, se, s, sw, w, nw, n, ne (angle croissant, y vers le bas).
    stone: Vec<AnimId>,
    /// Tetes de feu et de glace : 6 images, bouche fermee -> grande ouverte.
    heads: [AnimId; 2],
    balls: [AnimId; 3],
}

impl TrinexxVis {
    pub fn new(atlas: &Atlas) -> Option<TrinexxVis> {
        let f = |a: &str| atlas.find("trinexx_parts", a);
        Some(TrinexxVis {
            shell: f("shell")?,
            legs: [f("leg_l")?, f("leg_r")?],
            tail: (0..7).map(|i| f(&format!("tail{i}"))).collect::<Option<_>>()?,
            stone: ["e", "se", "s", "sw", "w", "nw", "n", "ne"].iter().map(|d| f(&format!("stone_{d}"))).collect::<Option<_>>()?,
            heads: [f("fire")?, f("ice")?],
            balls: [f("ball")?, f("ball_fire")?, f("ball_ice")?],
        })
    }
}

/// Allongement lisse de chaque cou (0 = repos, 1 = tendu), garde d'une image a l'autre.
#[derive(Default)]
pub struct Pose {
    ext: [f32; 3],
    t: f32,
}

/// Cou a tendre pour l'action en cours du boss.
fn wanted(def: &EnemyDef, step: u8, state: u8) -> Option<usize> {
    let Behavior::Boss { actions, .. } = &def.behavior else { return None };
    match actions.get(step as usize % actions.len().max(1))? {
        BossAction::Charge { .. } if state == ST_WINDUP || state == ST_ACT => Some(STONE),
        BossAction::Throw { shot, .. } if state == ST_WINDUP && shot.muzzle.is_some() => {
            Some(if shot.sprite == "shot_kholdstare_ice" { ICE } else { FIRE })
        }
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(tx: &TrinexxVis, pose: &mut Pose, list: &mut DrawList, atlas: &Atlas, def: &EnemyDef, step: u8, state: u8, p: Vec2, target: Vec2, rt: f32, prm: &Params) {
    let dt = (rt - pose.t).clamp(0.0, 0.1);
    pose.t = rt;
    let want = wanted(def, step, state);
    for (k, e) in pose.ext.iter_mut().enumerate() {
        // se tend en 1/3 s (avant la fin de l'annonce), revient en 0,4 s
        *e = if want == Some(k) { (*e + dt * 3.0).min(1.0) } else { (*e - dt * 2.5).max(0.0) };
    }
    let s = prm.scale.x;
    let at = |v: (f32, f32)| p + Vec2::new(v.0, v.1) * s;
    let dir = (target - p).normalize_or(Vec2::Y);
    let part = |list: &mut DrawList, a: AnimId, t: f32, q: Vec2| list.frame(atlas.frame(a, t), q.round(), prm);

    let tail = (rt * 6.0) as usize % 12; // aller-retour sur les 7 images
    part(list, tx.tail[if tail < 7 { tail } else { 12 - tail }], 0.0, at((0.0, -66.0)));
    part(list, tx.legs[0], 0.0, at((-27.0, 0.0)));
    part(list, tx.legs[1], 0.0, at((27.0, 0.0)));
    part(list, tx.shell, 0.0, at((0.0, -10.0)));
    // tetes de cote d'abord, la tete de pierre devant
    for k in [FIRE, ICE, STONE] {
        let e = pose.ext[k];
        let sway = Vec2::new((rt * 2.0 + k as f32 * 2.1).sin() * 2.0, (rt * 1.6 + k as f32).cos() * 1.5) * s;
        let socket = at(SOCKET[k]);
        let rest = at(REST[k]);
        let head = rest + sway + dir * REACH[k] * s * e;
        // cou en arc : sort de cote puis descend (point de controle au niveau du trou de la carapace)
        let ctrl = Vec2::new(rest.x, socket.y) + dir * REACH[k] * s * e * 0.3;
        let len = socket.distance(ctrl) + ctrl.distance(head);
        let n = (len / (GAP[k] * s)).ceil().max(1.0) as usize;
        for i in 0..n {
            let u = i as f32 / n as f32;
            let q = socket * (1.0 - u) * (1.0 - u) + ctrl * 2.0 * u * (1.0 - u) + head * u * u;
            part(list, tx.balls[k], 0.0, q);
        }
        if k == STONE {
            let v = head - socket;
            let a = if v.length() < 4.0 { 2 } else { ((v.y.atan2(v.x) / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8) as usize };
            part(list, tx.stone[a], 0.0, head);
        } else {
            // bouche qui s'ouvre avec le cou (6 images a 10 i/s), ancree en haut de la tete
            let frame = (e * 5.0).round();
            part(list, tx.heads[k - 1], (frame + 0.5) / 10.0, head - Vec2::new(0.0, 12.0) * s);
        }
    }
}
