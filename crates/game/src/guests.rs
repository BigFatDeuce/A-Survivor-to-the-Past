//! 1.5.2 : mini-boss de mi-partie a l'ecran : Shadow Link, Shadow Zelda, le Guardian Stalker et Gay Link (Kammy : `kammy`), leurs
//! coups annonces au sol, feux et lasers ; couleur, musique et voile de chacun. Regles : `sim::guest`. Images :
//! `data/sprites/v152_guests.ron`.
use crate::visuals::CharVis;
use crate::worldrec::rainbow;
use assetkit::meta::Frame;
use engine::assets::{AnimId, Atlas};
use engine::draw::{rgb, with_alpha, Color, Params};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::duel::{size, timing, Blaze, BEAT, BLAST, BURST, DRILL, FLIGHT, GALE, LEAP, SLASH, SPIN, THRUST};
use sim::guardian::{Beam, AIM, EYE, FIRE, LENGTH, LOCK, WIDTH};
use sim::guest::{Act, Guest, Phase, Who, FADE_OUT, RISE};
use sim::horde::{FACE_DOWN, FACE_LEFT, FACE_UP, ST_ACT, ST_WINDUP};
use std::f32::consts::{PI, TAU};

const RED: Color = rgb(255, 60, 70);
const VIOLET: Color = rgb(190, 120, 255);
const WIND: Color = rgb(205, 150, 255);
const SHEIKAH: Color = rgb(90, 200, 255);

/// Fleche, barre de vie, bandeaux.
pub fn color(who: Who, t: f32) -> Color {
    match who {
        Who::Kammy => crate::kammy::COLOR,
        Who::Link => RED,
        Who::Zelda => VIOLET,
        Who::Guardian => rgb(255, 140, 70),
        Who::Fox => WIND,
        Who::Darknut => rgb(255, 90, 110),
        Who::GayLink => {
            let c = rainbow(t * 0.35);
            [0.35 + 0.65 * c[0], 0.35 + 0.65 * c[1], 0.35 + 0.65 * c[2], 1.0]
        }
    }
}

/// Voile sur l'ecran et ses deux couleurs de poussiere.
pub fn veil(who: Who, t: f32) -> (Color, [Color; 2]) {
    match who {
        Who::Kammy => ([0.24, 0.03, 0.42, 0.30], [crate::kammy::MAGIC[0], crate::kammy::MAGIC[1]]),
        Who::Link => ([0.05, 0.02, 0.14, 0.44], [RED, rgb(120, 110, 150)]),
        Who::Zelda => ([0.12, 0.02, 0.30, 0.40], [VIOLET, rgb(250, 230, 255)]),
        Who::Guardian => ([0.40, 0.09, 0.02, 0.26], [rgb(255, 140, 70), SHEIKAH]),
        Who::Fox => ([0.14, 0.04, 0.30, 0.38], [WIND, rgb(230, 235, 250)]),
        Who::Darknut => ([0.16, 0.02, 0.06, 0.40], [rgb(255, 90, 110), rgb(210, 215, 210)]),
        Who::GayLink => {
            let c = rainbow(t * 0.12);
            ([c[0] * 0.7, c[1] * 0.7, c[2] * 0.7, 0.20], [rainbow(t * 0.4), rainbow(t * 0.4 + 0.5)])
        }
    }
}

/// Images par sens : cote (vers la droite), bas, haut.
struct Duo {
    idle: [AnimId; 3],
    walk: [AnimId; 3],
    attack: [AnimId; 3],
    charge: [AnimId; 3],
    /// Bras en arriere, avant le coup (sinon : les deux premieres images du coup).
    wait: Option<[AnimId; 3]>,
    /// Shadow Zelda : elle lance son sort ; Darknut : lame en tourbillon ; Shadow Link : il tourne (la meme pour tous les sens).
    cast: [AnimId; 3],
    hurt: AnimId,
}

pub struct Look {
    link: Duo,
    zelda: Duo,
    gay: CharVis,
    /// Ses coups d'epee : cote (vers la droite), bas, haut.
    swing: [AnimId; 3],
    slash: AnimId,
    whirl: AnimId,
    rapier: AnimId,
    fire: AnimId,
    burst: AnimId,
    crystal: AnimId,
    body: AnimId,
    body_glow: AnimId,
    head: AnimId,
    head_glow: AnimId,
}

impl Look {
    /// `own` : sprite du mini-boss du stage, s'il a les memes gestes que Shadow Link (Keaton) ou les siens (Darknut).
    pub fn new(atlas: &Atlas, own: Option<&str>, gay: CharVis) -> Look {
        let duo = |s: &str, cast: [&str; 3]| {
            let k = |a: &str| atlas.get(s, a);
            let dirs = |p: &str| [k(&format!("{p}_side")), k(&format!("{p}_down")), k(&format!("{p}_up"))];
            Duo { idle: dirs("idle"), walk: dirs("walk"), attack: dirs("attack"), charge: dirs("charge"), cast: cast.map(k), hurt: k("hurt_down"), wait: atlas.find(s, "wait_side").is_some().then(|| dirs("wait")) }
        };
        let own = own.filter(|s| *s != "shadow_zelda").unwrap_or("shadow_link_boss");
        let fx = |a: &str| atlas.get("shadow_fx", a);
        let g = |a: &str| atlas.get("guardian_stalker", a);
        Look {
            link: duo(own, if atlas.find(own, "drill_side").is_some() { ["drill_side", "drill_down", "drill_up"] } else { ["spin"; 3] }),
            zelda: duo("shadow_zelda", ["cast_side", "cast_down", "cast_up"]),
            gay,
            swing: ["swing_side", "swing_down", "swing_up"].map(|a| atlas.get("pride_sword", a)),
            slash: fx("slash_side"),
            whirl: fx("whirl"),
            rapier: fx("rapier_side"),
            fire: fx("fire"),
            burst: fx("burst"),
            crystal: fx("crystal"),
            body: g("body"),
            body_glow: g("body_glow"),
            head: g("head"),
            head_glow: g("head_glow"),
        }
    }
}

/// L'epee de Gay Link : une lame, sa main, sa portee.
pub struct Moment {
    pub face: u8,
    pub state: u8,
    pub timer: f32,
    pub moving: bool,
}

fn dot(list: &mut DrawList, white: &Frame, q: Vec2, s: f32, c: Color) {
    list.rect(white, (q - Vec2::splat(s * 0.5)).round(), Vec2::splat(s), c);
}

/// Huit directions, comme sur Super Nintendo.
fn eighth(d: Vec2) -> f32 {
    (d.y.atan2(d.x) / (TAU / 8.0)).round() * TAU / 8.0
}

/// Zone d'un coup annonce, au sol sous tout le monde : elle se remplit, puis le coup part.
pub fn draw_warning(list: &mut DrawList, white: &Frame, k: &Guest, p: Vec2, state: u8, timer: f32, rt: f32) {
    // l'enchainement du Darknut annonce aussi son deuxieme et son troisieme coup
    let next = (timing(k.act).1 - timer).max(0.0) / BEAT;
    let more = k.act == Act::Combo && state == ST_ACT && next < 2.0;
    if state != ST_WINDUP && !more || !matches!(k.phase, Phase::First | Phase::Second) {
        return;
    }
    let big = size(k.who);
    let u = if more { next.fract() } else { (1.0 - timer / timing(k.act).0.max(0.01)).clamp(0.0, 1.0) };
    let timer = if more { (1.0 - u) * BEAT } else { timer };
    // le dernier quart de seconde : la direction est figee, ca clignote
    let lit = timer < 0.25 && (rt * 20.0) as i32 % 2 == 0;
    let c = if lit { rgb(255, 235, 225) } else { color(k.who, rt) };
    let a0 = k.aim.y.atan2(k.aim.x);
    list.set(Space::World, Blend::Alpha);
    match k.act {
        Act::Slash | Act::Lunge | Act::Combo => {
            let from = if k.act == Act::Lunge { p + k.aim * LEAP * big.sqrt() } else { p };
            if k.act == Act::Lunge {
                let n = 12;
                for side in [-1.0, 1.0] {
                    for j in 0..n {
                        let v = j as f32 / n as f32;
                        dot(list, white, p + k.aim * LEAP * big.sqrt() * v + k.aim.perp() * side * 14.0 * big, 2.0, with_alpha(c, if v < u { 0.95 } else { 0.35 }));
                    }
                }
            }
            let half = 0.4_f32.acos();
            let r = SLASH * big;
            for j in 0..=22 {
                let a = a0 + (j as f32 / 11.0 - 1.0) * half;
                dot(list, white, from + Vec2::from_angle(a) * r, 2.0, with_alpha(c, 0.9));
                dot(list, white, from + Vec2::from_angle(a) * r * u, 2.0, with_alpha(c, 0.5));
            }
            for s in [-half, half] {
                for j in 2..11 {
                    dot(list, white, from + Vec2::from_angle(a0 + s) * r * j as f32 / 11.0, 2.0, with_alpha(c, 0.55));
                }
            }
        }
        Act::Spin => {
            for (r, al) in [(SPIN * big, 0.95), (SPIN * big * u, 0.55)] {
                let n = (r * 0.9) as i32;
                for j in 0..n {
                    dot(list, white, p + Vec2::from_angle(j as f32 / n as f32 * TAU + rt * 1.5) * r, 2.0, with_alpha(c, al));
                }
            }
        }
        Act::Drill => {
            // tout le couloir qu'il va traverser, lame comprise
            let long = DRILL.2 * timing(Act::Drill).1 + DRILL.0;
            for side in [-1.0, 1.0] {
                for j in 0..40 {
                    let v = j as f32 / 39.0;
                    dot(list, white, p + k.aim * long * v + k.aim.perp() * side * DRILL.1, if v < u { 3.0 } else { 2.0 }, with_alpha(c, if v < u { 1.0 } else { 0.55 }));
                }
            }
            for j in -4..=4 {
                dot(list, white, p + k.aim * (long + 14.0 - 3.5 * (j as f32).abs()) + k.aim.perp() * DRILL.1 * j as f32 / 4.0, 2.0, with_alpha(c, 0.9));
            }
        }
        Act::Gale => {
            let n = if k.phase == Phase::First { 3 } else { 5 };
            for j in 0..n {
                let d = Vec2::from_angle(a0 + (j as f32 - (n - 1) as f32 * 0.5) * GALE.2.to_radians());
                for m in 3..16 {
                    let v = m as f32 / 16.0;
                    dot(list, white, p + d * 130.0 * v, 2.0, with_alpha(c, if v < u { 0.95 } else { 0.3 }));
                }
            }
        }
        Act::Thrust => {
            for side in [-1.0, 1.0] {
                for j in 0..14 {
                    let v = j as f32 / 13.0;
                    dot(list, white, p + k.aim * THRUST.0 * v + k.aim.perp() * side * THRUST.1 * (1.0 - v * v), 2.0, with_alpha(c, if v < u { 0.95 } else { 0.35 }));
                }
            }
        }
        _ => {}
    }
}

fn dir_of(face: u8) -> usize {
    match face {
        FACE_DOWN => 1,
        FACE_UP => 2,
        _ => 0,
    }
}

/// `p` au sol ; `prm` : couleurs et taille du moment (coup recu, gel...), sans retournement.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, k: &Guest, m: &Moment, p: Vec2, rt: f32, prm: Params) {
    if k.who == Who::Guardian {
        return guardian(list, atlas, white, look, k, m, p, rt, prm);
    }
    let gay = k.who == Who::GayLink;
    let big = size(k.who);
    let d = dir_of(m.face);
    let mut flip = d == 0 && m.face == FACE_LEFT;
    let duo = if k.who == Who::Zelda { &look.zelda } else { &look.link };
    let since = (timing(k.act).1 - m.timer).max(0.0);
    let fighting = matches!(k.phase, Phase::First | Phase::Second);
    let knight = k.who == Who::Darknut;
    // sonne apres son tourbillon
    let dizzy = fighting && k.rest > 0.0 && matches!(k.act, Act::Spin | Act::Drill) && m.state != ST_ACT;
    let f = if gay {
        let acting = fighting && matches!(m.state, ST_WINDUP | ST_ACT);
        let spinning = (acting && k.act == Act::Spin && m.state == ST_ACT) || k.phase == Phase::Switch;
        let face = if spinning { [FACE_DOWN, FACE_LEFT, FACE_UP, sim::horde::FACE_RIGHT][(rt * 14.0) as usize % 4] } else { m.face };
        if acting || spinning {
            flip = face == FACE_LEFT;
            let step = match (m.state, k.act) {
                _ if spinning => 2.0,
                (ST_WINDUP, _) => if m.timer > 0.2 { 0.0 } else { 1.0 },
                (_, Act::Lunge) => 3.0,
                _ => 1.0 + (since / timing(k.act).1 * 5.0).floor(),
            };
            atlas.frame(look.swing[dir_of(face)], (step + 0.5) / 16.0)
        } else {
            let (a, fl) = look.gay.pick(face, m.moving);
            flip = fl;
            atlas.frame(a, rt)
        }
    } else {
        let zelda = k.who == Who::Zelda;
        let (anim, t) = match (k.phase, m.state) {
            (Phase::Arrive | Phase::Leave, _) => (duo.idle[1], rt),
            (Phase::Switch, _) if zelda => (duo.charge[1], rt),
            (Phase::Switch, _) => (if k.t < 1.0 { duo.hurt } else { duo.charge[1] }, rt),
            (_, ST_WINDUP) if matches!(k.act, Act::Spin | Act::Fire | Act::Drill) => (duo.charge[d], rt),
            (_, ST_WINDUP) if duo.wait.is_some() => (duo.wait.unwrap_or(duo.attack)[d], rt),
            // bras en arriere : les deux premieres images du coup
            (_, ST_WINDUP) => (duo.attack[d], if m.timer > 0.2 { 0.0 } else { 0.07 }),
            (_, ST_ACT) if matches!(k.act, Act::Spin | Act::Fire | Act::Drill) => (duo.cast[d], since),
            // trois coups de suite : il rearme entre deux
            (_, ST_ACT) if k.act == Act::Combo => {
                let beat = since / BEAT;
                if beat < 2.0 && beat.fract() > 0.62 { (duo.wait.unwrap_or(duo.attack)[d], rt) } else { (duo.attack[d], if beat < 2.0 { beat.fract() } else { beat - 2.0 } * BEAT) }
            }
            (_, ST_ACT) if knight => (duo.attack[d], since),
            (_, ST_ACT) => (duo.attack[d], 0.125 + since),
            _ if dizzy => (duo.hurt, rt),
            _ if m.moving => (duo.walk[d], rt),
            _ => (duo.idle[d], rt),
        };
        if !knight && anim == look.link.cast[0] || matches!(k.phase, Phase::Arrive | Phase::Leave | Phase::Switch) || dizzy {
            flip = false;
        }
        atlas.frame(anim, t)
    };
    let mut prm = prm.flip(flip);
    let pos = p.round();
    // il sort d'une flaque d'ombre, et y retourne
    let sunk = match k.phase {
        Phase::Arrive => 1.0 - ((k.t - 0.35) / (RISE - 0.35)).clamp(0.0, 1.0),
        Phase::Leave => (k.t / (FADE_OUT - 0.35)).clamp(0.0, 1.0),
        _ => 0.0,
    };
    if matches!(k.phase, Phase::Arrive | Phase::Leave) {
        let open = if k.phase == Phase::Arrive { (k.t / 0.35).min(1.0) } else { ((FADE_OUT - k.t) / 0.35).clamp(0.0, 1.0) };
        puddle(list, white, pos, 20.0 * big * open, k.who, rt);
        prm.scale.y *= 1.0 - sunk;
        prm = prm.flash(if gay { [1.0; 3] } else { [0.05, 0.02, 0.1] }, sunk);
        if sunk >= 1.0 {
            return;
        }
    }
    if gay {
        let aura = crate::aura::find("rainbow").unwrap_or(0);
        let dash = (k.act == Act::Lunge && m.state == ST_ACT).then_some(k.aim);
        if sunk <= 0.0 {
            crate::aura::draw_hero(list, Space::World, white, f, pos, flip, aura, rt, dash, 2.0, false);
        }
        blade(list, atlas, white, look, k, m, pos - Vec2::new(0.0, 18.0), since, rt, true);
        list.set(Space::World, Blend::Alpha);
        list.frame(f, pos, &prm);
        if sunk <= 0.0 {
            crate::aura::draw_hero(list, Space::World, white, f, pos, flip, aura, rt, dash, 2.0, true);
        }
        blade(list, atlas, white, look, k, m, pos - Vec2::new(0.0, 18.0), since, rt, false);
        if k.phase == Phase::Switch {
            stars(list, pos, 44.0, rt, white, |j| rainbow(j * 0.13 + rt * 0.5));
        }
        if dizzy {
            daze(list, white, pos - Vec2::new(0.0, 50.0), 18.0, 1.0, rt);
        }
        return;
    }
    // bond, tourbillon : ses ombres restent derriere
    if fighting && m.state == ST_ACT && matches!(k.act, Act::Lunge | Act::Drill) {
        for j in (1..=4).rev() {
            let u = j as f32 / 5.0;
            list.frame(f, (pos - k.aim * j as f32 * 13.0).round(), &Params { color: [1.0, 1.0, 1.0, 0.6 * (1.0 - u)], ..prm }.flash(if k.who == Who::Fox { [0.45, 0.15, 0.75] } else { [0.75, 0.05, 0.15] }, 0.8));
        }
    }
    let glow = color(k.who, rt);
    let edge = Params { flash: [glow[0], glow[1], glow[2], 1.0], ..prm };
    let hands = pos - Vec2::new(0.0, 12.0 * big);
    let back = k.aim.y < -0.35;
    if fighting && m.state == ST_ACT && k.act == Act::Spin {
        list.frame(atlas.frame(look.whirl, since), hands, &Params::default());
    }
    if back {
        weapon(list, atlas, white, look, k, m, hands, since);
    }
    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        list.frame(f, pos + d, &edge);
    }
    list.frame(f, pos, &prm);
    if !back {
        weapon(list, atlas, white, look, k, m, hands, since);
    }
    if dizzy {
        daze(list, white, pos - Vec2::new(0.0, if knight { 60.0 } else { 36.0 }), 13.0 * big, 1.0, rt);
    }
    if fighting && m.state == ST_WINDUP && matches!(k.act, Act::Fire | Act::Spin | Act::Gale) {
        // la magie se rassemble dans ses mains
        let u = 1.0 - m.timer / timing(k.act).0;
        for j in 0..10 {
            let a = j as f32 * TAU / 10.0 + rt * 5.0;
            dot(list, white, hands + Vec2::from_angle(a) * (30.0 - 24.0 * (u + j as f32 * 0.03).fract()), 2.0, with_alpha(if j % 3 == 0 { rgb(255, 240, 255) } else { glow }, 0.9));
        }
    }
    if k.phase == Phase::Switch {
        if k.who == Who::Zelda {
            // l'Amour de Nayru : le cristal tourne autour d'elle, puis vole en eclats
            let end = Who::Zelda.switch() - 0.5;
            let t = if k.t < end { (k.t / 0.083) as usize % 10 + 1 } else { 11 + ((k.t - end) / 0.083) as usize };
            let a = if k.t < 0.15 { k.t / 0.15 } else { 1.0 };
            list.frame(atlas.frame(look.crystal, (t.min(16) as f32 + 0.5) / 12.0), pos - Vec2::new(0.0, 18.0), &Params::default().color([1.0, 1.0, 1.0, 0.82 * a]));
        } else {
            stars(list, pos, 34.0 * big, rt, white, |j| if j as i32 % 2 == 0 { glow } else { rgb(70, 50, 100) });
        }
    }
}

/// Lame de Shadow Link (arc rouge) et rapiere de Shadow Zelda.
#[allow(clippy::too_many_arguments)]
fn weapon(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, k: &Guest, m: &Moment, hands: Vec2, since: f32) {
    if m.state != ST_ACT || !matches!(k.phase, Phase::First | Phase::Second) {
        return;
    }
    let a = eighth(k.aim);
    let d = Vec2::from_angle(a);
    let big = size(k.who);
    match k.act {
        // la lame du Darknut est dans son image : une trainee large, au bout de sa portee
        Act::Slash | Act::Combo if k.who == Who::Darknut => {
            let t = if k.act == Act::Combo { since % BEAT } else { since };
            if t < 0.2 {
                list.frame(atlas.frame(look.slash, t * 0.55), (hands + d * 26.0 * big).round(), &Params::default().rot(a).scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, 0.75 * (1.0 - t / 0.2)]));
            }
        }
        Act::Slash => list.frame(atlas.frame(look.slash, since * 0.55), (hands + d * 17.0).round(), &Params::default().rot(a).scale(Vec2::splat(1.15))),
        Act::Lunge if m.timer < 0.12 => list.frame(atlas.frame(look.slash, 0.0), (hands + d * 17.0).round(), &Params::default().rot(a).scale(Vec2::splat(1.15))),
        Act::Thrust => {
            let out = (since / 0.08).min(1.0);
            list.frame(atlas.frame(look.rapier, since * 0.8), (hands + d * (12.0 + 16.0 * out)).round(), &Params::default().rot(a));
            for j in 0..12 {
                let v = j as f32 / 11.0;
                let q = hands + d * (THRUST.0 - 4.0) * v * out;
                dot(list, white, q, if v < 0.6 { 3.0 } else { 2.0 }, with_alpha(if j % 3 == 0 { rgb(255, 230, 235) } else { RED }, (1.0 - since / 0.25) * 0.9));
            }
        }
        _ => {}
    }
}

/// L'epee de Gay Link, deux fois plus grande, et sa trainee arc-en-ciel ; `under` : la partie derriere lui.
#[allow(clippy::too_many_arguments)]
fn blade(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, k: &Guest, m: &Moment, hand: Vec2, since: f32, rt: f32, under: bool) {
    if !matches!(k.phase, Phase::First | Phase::Second) || matches!(k.act, Act::None) || !matches!(m.state, ST_WINDUP | ST_ACT) {
        return;
    }
    let big = size(k.who);
    let a0 = k.aim.y.atan2(k.aim.x);
    let half = 0.4_f32.acos();
    let dur = timing(k.act).1;
    let e = |u: f32| 1.0 - (1.0 - u) * (1.0 - u);
    let wind = m.state == ST_WINDUP;
    let u = (since / dur).clamp(0.0, 1.0);
    // angle de la lame, et la part de son chemin deja faite
    let at = |u: f32| match k.act {
        Act::Spin => a0 + u * TAU * 2.0,
        Act::Lunge => a0,
        _ => a0 - half + 2.0 * half * e(u),
    };
    let a = match (wind, k.act) {
        (true, Act::Lunge) => a0,
        (true, _) => a0 - half * 1.25 + (rt * 40.0).sin() * 0.05,
        _ => at(u),
    };
    if (a.sin() < 0.0) != under {
        return;
    }
    let r = (if k.act == Act::Spin { SPIN } else { SLASH }) * big;
    if !wind && k.act != Act::Lunge {
        list.set(Space::World, Blend::Add);
        let back = if k.act == Act::Spin { 0.32 } else { u };
        for s in 0..=26 {
            let v = s as f32 / 26.0;
            let q = Vec2::from_angle(at(u - back * (1.0 - v)));
            for n in 0..7 {
                dot(list, white, hand + q * r * (0.45 + 0.09 * n as f32), 3.0, with_alpha(rainbow(n as f32 / 7.0), 0.85 * v * v));
            }
        }
    }
    list.set(Space::World, Blend::Alpha);
    let f = atlas.frame(look.gay.weapon, 0.0);
    let d = Vec2::from_angle(a);
    // la lame de l'epee de Link, etiree jusqu'au bout de sa portee
    list.frame(f, (hand + d * 10.0).round(), &Params::default().rot(a).scale(Vec2::new((r - 10.0) / f.w as f32, 2.5)));
}

/// Lame de vent du Keaton argente : un croissant violet qui tourne vers sa course, et son sillage.
pub fn draw_wind(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, at: Vec2, vel: Vec2, age: f32) {
    let d = vel.normalize_or(Vec2::X);
    for j in 1..5 {
        let q = at - d * j as f32 * 7.0 + d.perp() * ((age * 26.0 + j as f32 * 1.9).sin() * 5.0);
        dot(list, white, q, if j < 3 { 3.0 } else { 2.0 }, with_alpha(WIND, 0.75 - 0.15 * j as f32));
    }
    let f = atlas.frame(look.slash, 0.0);
    let prm = Params::default().rot(d.y.atan2(d.x)).scale(Vec2::splat(0.62));
    list.frame(f, at.round(), &prm.flash([WIND[0], WIND[1], WIND[2]], if (age * 14.0).fract() < 0.5 { 0.85 } else { 0.6 }));
}

pub fn daze(list: &mut DrawList, white: &Frame, at: Vec2, r: f32, size: f32, rt: f32) {
    for j in 0..3 {
        let a = rt * 6.0 + j as f32 * TAU / 3.0;
        let q = at + Vec2::new(a.cos() * r, a.sin() * 4.0);
        dot(list, white, q, 3.0 * size, rgb(255, 222, 40));
        dot(list, white, q, size, rgb(255, 255, 230));
    }
}

/// Etincelles qui montent pendant qu'il change de phase.
fn stars(list: &mut DrawList, p: Vec2, h: f32, rt: f32, white: &Frame, c: impl Fn(f32) -> Color) {
    for j in 0..14 {
        let u = (rt * 1.8 + j as f32 * 0.137).fract();
        dot(list, white, p + Vec2::new((j as f32 - 6.5) * h / 10.0, 4.0 - h * u), if u < 0.5 { 3.0 } else { 2.0 }, with_alpha(c(j as f32), 1.0 - u));
    }
}

fn ellipse(list: &mut DrawList, white: &Frame, at: Vec2, rx: f32, ry: f32, c: Color) {
    let n = ry.ceil() as i32;
    for y in -n..n {
        let v = (y as f32 + 0.5) / ry.max(0.5);
        let hw = (rx * (1.0 - v * v).max(0.0).sqrt()).round();
        list.rect(white, Vec2::new(at.x - hw, at.y + y as f32).round(), Vec2::new(hw * 2.0, 1.0), c);
    }
}

fn puddle(list: &mut DrawList, white: &Frame, at: Vec2, r: f32, who: Who, rt: f32) {
    let c = color(who, rt);
    ellipse(list, white, at, r, r * 0.4, with_alpha(c, 0.8));
    ellipse(list, white, at, r - 2.0, r * 0.4 - 1.5, if who == Who::GayLink { with_alpha(rainbow(rt), 0.9) } else { [0.05, 0.02, 0.1, 0.95] });
    for j in 0..9 {
        let u = (rt * 1.6 + j as f32 * 0.29).fract();
        dot(list, white, at + Vec2::new((j as f32 / 4.0 - 1.0) * r * 0.9, -26.0 * u), 2.0, with_alpha(c, 1.0 - u));
    }
}

/// Le Gardien : son corps et ses pattes ne bougent pas, sa tete suit le joueur, ses motifs s'allument.
#[allow(clippy::too_many_arguments)]
fn guardian(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, k: &Guest, m: &Moment, p: Vec2, rt: f32, mut prm: Params) {
    let p = p.round();
    // teleportation sheikah : une colonne bleue, il se forme de bas en haut en filaments
    let gone = match k.phase {
        Phase::Arrive => 1.0 - (k.t / RISE).clamp(0.0, 1.0),
        Phase::Leave => (k.t / FADE_OUT).clamp(0.0, 1.0),
        _ => 0.0,
    };
    ellipse(list, white, p + Vec2::new(0.0, 4.0), 58.0 * (1.0 - gone), 19.0 * (1.0 - gone), [0.0, 0.0, 0.0, 0.38]);
    if gone > 0.0 {
        prm = prm.flash([SHEIKAH[0], SHEIKAH[1], SHEIKAH[2]], (gone * 1.6).min(1.0)).color([1.0, 1.0, 1.0, (1.4 - gone * 1.4).min(1.0)]);
    }
    let mut a = k.aim.y.atan2(k.aim.x);
    // il s'emballe : sa tete tourne sur elle-meme
    if k.phase == Phase::Switch {
        a += (k.t / k.who.switch() * PI).sin() * k.t * 9.0;
    }
    let turn = (8.0 - a / (TAU / 16.0)).round().rem_euclid(16.0);
    let bob = Vec2::new(0.0, if (rt * 1.6).sin() > 0.3 { 1.0 } else { 0.0 });
    let jolt = if m.state == ST_WINDUP { Vec2::new((rt * 50.0).sin().round(), 0.0) } else { Vec2::ZERO };
    let head = |id| atlas.frame(id, turn + 0.5);
    list.frame(atlas.frame(look.body, 0.0), p, &prm);
    list.frame(head(look.head), p + bob + jolt, &prm);
    // motifs : roses au repos, vifs quand il vise, affoles quand il s'emballe
    let beat = 0.5 + 0.5 * (rt * if k.phase == Phase::Second { 7.0 } else { 3.0 }).sin();
    let power = match k.phase {
        Phase::Switch => 1.0,
        _ if m.state == ST_WINDUP => 0.95,
        _ => 0.2 + 0.35 * beat,
    } * (1.0 - gone);
    list.set(Space::World, Blend::Add);
    let g = Params { color: [1.0, 1.0, 1.0, power], ..prm };
    list.frame(atlas.frame(look.body_glow, 0.0), p, &g);
    list.frame(head(look.head_glow), p + bob + jolt, &g);
    if gone > 0.0 {
        for j in 0..26 {
            let s = j as f32 * 0.618_034;
            let u = (rt * (1.1 + s.fract()) + s * 3.1).fract();
            let x = (s.fract() * 2.0 - 1.0) * 62.0;
            list.rect(white, (p + Vec2::new(x, 20.0 - 110.0 * u)).round(), Vec2::new(2.0, 14.0), with_alpha(SHEIKAH, (1.0 - u) * gone.sqrt()));
        }
    }
    list.set(Space::World, Blend::Alpha);
    if k.phase == Phase::Switch {
        stars(list, p - Vec2::new(0.0, 30.0), 60.0, rt, white, |j| if j as i32 % 2 == 0 { rgb(255, 140, 70) } else { SHEIKAH });
    }
}

/// Un trait droit de `w` pixels d'epaisseur.
fn ray(list: &mut DrawList, white: &Frame, from: Vec2, dir: Vec2, len: f32, w: f32, c: Color) {
    let a = dir.y.atan2(dir.x);
    // le pixel blanc part de son coin : on le recentre sur le trait
    let at = from - dir.perp() * w * 0.5;
    list.frame(white, at, &Params { scale: Vec2::new(len, w), rot: a, color: c, ..Default::default() });
}

/// Laser du Gardien : trait rouge qui suit, puis fige et clignote, puis le rayon.
pub fn draw_beam(list: &mut DrawList, white: &Frame, b: &Beam, rt: f32) {
    if b.age < 0.0 {
        return;
    }
    let eye = b.from - Vec2::new(0.0, EYE) + Vec2::new(b.dir.x * 13.0, b.dir.y.max(-0.4) * 5.0);
    if b.age < AIM + LOCK {
        let locked = b.age >= AIM;
        let on = !locked || (rt * 24.0) as i32 % 2 == 0;
        list.set(Space::World, Blend::Alpha);
        if locked {
            ray(list, white, eye, b.dir, LENGTH, WIDTH * 2.0, [1.0, 0.1, 0.1, 0.16]);
        }
        ray(list, white, eye, b.dir, LENGTH, if locked { 3.0 } else { 1.0 }, if on { [1.0, 0.2, 0.2, if locked { 1.0 } else { 0.85 }] } else { [1.0, 0.85, 0.8, 1.0] });
        // l'oeil se charge
        let u = b.age / (AIM + LOCK);
        list.set(Space::World, Blend::Add);
        for j in 0..8 {
            let a = j as f32 * TAU / 8.0 + rt * 6.0;
            dot(list, white, eye + Vec2::from_angle(a) * 16.0 * (1.0 - (u * 3.0 + j as f32 * 0.1).fract()), 2.0, with_alpha(SHEIKAH, 0.9));
        }
        let r = 2.0 + 4.0 * u;
        list.rect(white, (eye - Vec2::splat(r)).round(), Vec2::splat(r * 2.0), with_alpha(SHEIKAH, 0.5));
        list.set(Space::World, Blend::Alpha);
        return;
    }
    let u = ((b.age - AIM - LOCK) / FIRE).clamp(0.0, 1.0);
    let w = WIDTH * 2.0 * (1.0 - u * u) * (1.0 + 0.12 * (rt * 60.0).sin());
    list.set(Space::World, Blend::Add);
    ray(list, white, eye, b.dir, LENGTH, w * 1.7, with_alpha(SHEIKAH, 0.35));
    list.set(Space::World, Blend::Alpha);
    ray(list, white, eye, b.dir, LENGTH, w, SHEIKAH);
    ray(list, white, eye, b.dir, LENGTH, w * 0.55, rgb(235, 252, 255));
    for j in 0..24 {
        let s = j as f32 * 0.618_034;
        let q = eye + b.dir * LENGTH * (s.fract() * 0.9 + 0.03) + b.dir.perp() * ((s * 7.0).sin() * (6.0 + 22.0 * u));
        dot(list, white, q, 2.0, with_alpha(if j % 2 == 0 { SHEIKAH } else { rgb(255, 255, 255) }, 1.0 - u));
    }
}

/// Feu de Din : la zone ou il va tomber, au sol.
pub fn draw_blaze_mark(list: &mut DrawList, white: &Frame, b: &Blaze, rt: f32) {
    if b.age < 0.0 || b.age >= FLIGHT {
        return;
    }
    let u = b.age / FLIGHT;
    let hot = u > 0.7 && (rt * 20.0) as i32 % 2 == 0;
    let c = if hot { rgb(255, 235, 255) } else { VIOLET };
    let mut y = -BLAST;
    while y < BLAST {
        let hw = ((BLAST * BLAST - y * y).max(0.0).sqrt() * 0.5).round() * 2.0;
        list.rect(white, (b.to + Vec2::new(-hw, y)).round(), Vec2::new(hw * 2.0, 2.0), [0.40, 0.08, 0.72, 0.16 + 0.22 * u]);
        y += 2.0;
    }
    for (r, al) in [(BLAST, 0.95), (BLAST * u, 0.6)] {
        let n = (r * 1.1) as i32;
        for j in 0..n {
            dot(list, white, b.to + Vec2::from_angle(j as f32 / n as f32 * TAU - rt) * r, 2.0, with_alpha(c, al));
        }
    }
}

/// Le feu en l'air, puis son explosion.
pub fn draw_blaze(list: &mut DrawList, atlas: &Atlas, white: &Frame, look: &Look, b: &Blaze, rt: f32) {
    if b.age < 0.0 {
        return;
    }
    if b.age >= FLIGHT {
        list.frame(atlas.frame(look.burst, (b.age - FLIGHT) / BURST * 10.0 / 16.0), (b.to - Vec2::new(0.0, 4.0)).round(), &Params::default());
        return;
    }
    let at = |u: f32| b.from.lerp(b.to - Vec2::new(0.0, 6.0), u) - Vec2::new(0.0, (u * PI).sin() * 34.0);
    let u = b.age / FLIGHT;
    for j in 1..7 {
        let v = (u - j as f32 * 0.035).max(0.0);
        dot(list, white, at(v) + Vec2::from_angle(rt * 11.0 + j as f32 * 2.1) * 3.0, if j < 4 { 3.0 } else { 2.0 }, with_alpha(VIOLET, 0.8 - 0.11 * j as f32));
    }
    list.frame(atlas.frame(look.fire, rt), at(u).round(), &Params::default());
}
