//! Effets des objets ramasses de cinq secondes, autour du heros : deux fleches (projectiles et vitesse d'attaque doubles),
//! bouclier (aucun degat) et Puffshroom (il seme des spores, voir `spores`) ; l'etoile n'a ici que son temps restant (ses couleurs :
//! `world_draw`). Regles : `World::POWER_TIME`, `World::collect`,
//! `World::hurt_player`.
use crate::visuals::Vis;
use engine::assets::Atlas;
use engine::draw::{with_alpha, Color, Params};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::pickups::PickupKind;
use sim::world::{Player, World};
use std::f32::consts::TAU;

pub const ARROWS: Color = [1.0, 0.85, 0.35, 1.0];
pub const SHIELD: Color = [0.5, 0.82, 1.0, 1.0];
pub const NET: Color = [0.59, 0.9, 0.59, 1.0];
/// Rayon de la bulle du bouclier.
const DOME: f32 = 17.0;

/// `front` : ce qui passe devant le heros (sinon derriere lui). `feet` : ses pieds. `star` : duree d'une etoile sur cette carte.
pub fn draw(list: &mut DrawList, atlas: &Atlas, vis: &Vis, (p, star): (&Player, f32), feet: Vec2, rt: f32, front: bool) {
    let mut row = 0.0;
    // temps restant, au-dessus de la tete : une barre par effet, l'une sur l'autre
    let mut bar = |list: &mut DrawList, part: f32, col: Color| {
        let at = (feet - Vec2::new(9.0, 34.0 + row * 5.0)).round();
        list.rect(&vis.white, at - Vec2::ONE, Vec2::new(20.0, 4.0), [0.0, 0.0, 0.0, 0.7]);
        list.rect(&vis.white, at, Vec2::new((18.0 * part.min(1.0)).ceil(), 2.0), col);
        row += 1.0;
    };
    // 1.5.2 : etoile : la barre passe par les couleurs de l'arc-en-ciel, comme le heros
    if front && p.star > 0.0 && p.alive {
        list.set(Space::World, Blend::Alpha);
        bar(list, p.star / p.span(PickupKind::Star, star), crate::worldrec::rainbow(rt * 1.3));
    }
    let all = [
        (p.rapid, ARROWS, vis.specials[5], PickupKind::Arrows),
        (p.guard, SHIELD, vis.specials[6], PickupKind::Shield),
        (p.spores, crate::spores::COLOR, vis.specials[7], PickupKind::Puff),
        (p.pull, NET, vis.specials[0], PickupKind::Magnet),
    ];
    for (left, col, icon, kind) in all {
        if left <= 0.0 || !p.alive {
            continue;
        }
        let shield = col == SHIELD;
        let time = p.span(kind, World::POWER_TIME);
        // apparait d'un coup en grandissant, clignote avant de finir
        let born = ((time - left) / 0.2).clamp(0.0, 1.0);
        let a = if left < 1.2 && (left * 8.0).fract() < 0.4 { 0.35 } else { 1.0 };
        let mid = feet - Vec2::new(0.0, 9.0);
        list.set(Space::World, Blend::Add);
        if shield && front {
            let r = DOME * (1.6 - 0.6 * born) + (rt * 5.0).sin() * 0.7;
            let n = r.ceil() as i32;
            for dy in -n..n {
                let y = dy as f32 + 0.5;
                let hw = (r * r - y * y).max(0.0).sqrt().round();
                if hw > 0.0 {
                    // plus clair en haut, comme une bulle de verre
                    let v = 0.1 + 0.12 * (0.5 - y / r * 0.5);
                    list.rect(&vis.white, Vec2::new((mid.x - hw).round(), (mid.y + y).round()), Vec2::new(hw * 2.0, 1.0), with_alpha(col, v * a));
                }
            }
            for s in 0..40 {
                let ang = s as f32 / 40.0 * TAU;
                // un reflet fait le tour
                let shine = (ang - rt * 3.0).cos().max(0.0).powi(6);
                list.rect(&vis.white, (mid + Vec2::from_angle(ang) * r).round() - Vec2::ONE, Vec2::splat(2.0), with_alpha(col, (0.35 + 0.65 * shine) * a));
            }
        }
        if col == ARROWS && !front {
            // traits de vitesse qui montent
            for s in 0..8 {
                let u = (rt * 2.2 + s as f32 * 0.37).fract();
                let x = ((s as f32 * 2.4).sin() * 11.0).round();
                list.rect(&vis.white, (feet + Vec2::new(x, 2.0 - 30.0 * u)).round(), Vec2::new(1.0, 7.0), with_alpha(col, (1.0 - u) * 0.8 * a));
            }
        }
        // deux petits objets tournent autour de lui : derriere, puis devant
        list.set(Space::World, Blend::Alpha);
        let f = atlas.frame(icon, 0.0);
        for s in 0..2 {
            let ang = rt * if col == ARROWS { -5.0 } else { 2.6 } + s as f32 * TAU * 0.5;
            if (ang.sin() > 0.0) == front {
                let r = if shield { DOME + 3.0 } else { 15.0 } * born;
                list.frame(f, (mid + Vec2::new(ang.cos() * r, ang.sin() * r * 0.4 + 7.0)).round(), &Params::default().color([1.0, 1.0, 1.0, a]));
            }
        }
        if front {
            bar(list, left / time, col);
        }
    }
}

/// Duree du coup de maillet.
pub const HAMMER_TIME: f32 = 0.55;

/// Maillet geant ramasse : il bascule du haut, s'ecrase au sol en `at`, rebondit un peu et s'efface. `side` : cote du heros.
pub fn draw_hammer(list: &mut DrawList, atlas: &Atlas, vis: &Vis, (at, side, t): (Vec2, f32, f32)) {
    let fall = (t / 0.1).min(1.0);
    let bounce = if t > 0.1 { ((t - 0.1) * 26.0).sin().abs() * (1.0 - (t - 0.1) / 0.3).max(0.0) } else { 0.0 };
    let a = 1.0 - ((t - 0.35) / (HAMMER_TIME - 0.35)).clamp(0.0, 1.0);
    let squash = (1.0 - ((t - 0.1) / 0.12).abs()).max(0.0) * 0.25;
    let rot = side * (2.0 - 1.9 * (1.0 - fall * fall) - 0.3 * bounce);
    let hand = at - Vec2::new(side * 46.0, 21.0);
    list.set(Space::World, Blend::Alpha);
    let prm = Params { rot, ..Params::default().scale(Vec2::new(4.0 * (1.0 + squash), 4.0 * (1.0 - squash))).color([1.0, 1.0, 1.0, a]).flash([1.0, 1.0, 1.0], (1.0 - t / 0.15).max(0.0) * 0.7) };
    list.frame(atlas.frame(vis.specials[4], 0.0), hand, &prm);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::guest::Phase;
    use sim::{Event, PlayerInput, DT};
    use std::path::Path;

    fn world(seed: u64) -> World {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut w = World::new(crate::content::load_content(&root), "link", "hyrule_field", seed);
        w.encounter_t = f32::INFINITY;
        w.thief_t = f32::INFINITY;
        w
    }

    fn give(w: &mut World, kind: PickupKind) {
        w.pickups.spawn(kind, 0, w.player.pos, Vec2::ZERO, 0.0);
        for _ in 0..60 {
            if !w.pickups.kind.contains(&kind) {
                return;
            }
            w.tick(&PlayerInput::default());
        }
        panic!("{kind:?} pas ramasse");
    }

    /// Hyu : a 8:30, quatre fois la vie d'un ennemi ordinaire, un objet quand il approche, un Puffshroom s'il est vaincu, sinon
    /// il part a 9:00 ; une seule fois, seul ou a plusieurs.
    #[test]
    fn hyu_visits_every_run() {
        let mut gifts = std::collections::BTreeSet::new();
        for seed in 0..20 {
            let mut w = world(seed);
            w.player.god = true;
            w.weapons.clear();
            let r = w.content.rules.hyu.clone();
            w.skip_to(r.at - 0.1);
            let kill = seed % 2 == 0;
            let (mut gave, mut left, mut down, mut visits) = (0, 0, 0, 0);
            while w.time < r.leave + 5.0 {
                w.tick(&PlayerInput::default());
                for e in std::mem::take(&mut w.events) {
                    match e {
                        Event::HyuSpawned { .. } => {
                            visits += 1;
                            let i = w.horde.uid.iter().position(|&u| u == w.hyu.unwrap().uid).unwrap();
                            let hps: Vec<f32> = w.map.waves.iter().filter_map(|v| w.content.enemy_index(&v.enemy)).map(|k| w.content.enemies[k as usize].hp).collect();
                            let want = 4.0 * hps.iter().sum::<f32>() / hps.len() as f32 * w.map.enemy_hp * (1.0 + w.time / 60.0 * w.content.rules.hp_growth);
                            assert!((w.horde.max_hp[i] / want - 1.0).abs() < 0.05, "vie {} pour {want}", w.horde.max_hp[i]);
                        }
                        Event::HyuGift { pos } => {
                            gave += 1;
                            assert!((pos - w.player.pos).length() < w.view_half.x + 1.0);
                            gifts.insert(*w.pickups.kind.last().unwrap() as u8);
                            // le souffle d'une Bob-omb l'epargne
                            w.screen_clear(pos);
                            assert!(w.hyu_pos().is_some());
                            if kill {
                                let i = w.horde.uid.iter().position(|&u| u == w.hyu.unwrap().uid).unwrap();
                                w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
                                // 1.5.2 : plus d'etoile ; 1 000 rubis rouges par rang du stage (ici le premier)
                                assert_eq!(w.pickups.kind.last(), Some(&PickupKind::Puff));
                                assert!(!w.pickups.kind.contains(&PickupKind::Star));
                                assert_eq!(w.player.red, 1000);
                                down += 1;
                            }
                        }
                        Event::HyuLeft { .. } => left += 1,
                        _ => {}
                    }
                }
            }
            assert_eq!((visits, gave, left, down), (1, 1, !kill as u32, kill as u32), "graine {seed}");
            assert!(w.hyu.is_none());
        }
        assert_eq!(gifts.len(), 3, "les trois objets sortent : {gifts:?}");
    }

    /// Boss Rush : Hyu vient a trois etapes et ne repart jamais de lui-meme : vaincu, meme tard, 5 000 rubis rouges.
    #[test]
    fn hyu_never_leaves_the_boss_rush() {
        let c = world(1).content.clone();
        for wait in [1.0, 60.0] {
            let mut w = World::new(c.clone(), "link", crate::stages::RUSH, 5);
            w.skip_to(200.0);
            w.player.god = true;
            w.weapons.clear();
            let (mut came, mut down) = (None, 0);
            for _ in 0..60 * 80 {
                w.tick(&PlayerInput::default());
                for e in std::mem::take(&mut w.events) {
                    match e {
                        Event::HyuSpawned { .. } => came = Some(w.time),
                        Event::HyuLeft { .. } => panic!("Hyu est parti"),
                        Event::HyuDefeated { .. } => down += 1,
                        _ => {}
                    }
                }
                if let (Some(t), Some(uid)) = (came, w.hyu.map(|h| h.uid)) {
                    if w.time > t + wait {
                        let i = w.horde.uid.iter().position(|&u| u == uid).unwrap();
                        w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
                        assert!(w.pickups.kind.contains(&PickupKind::Puff) && w.player.red == 5000);
                    }
                }
            }
            assert!(came.is_some() && down == 1, "attente {wait} : {came:?} {down}");
        }
    }

    /// 1.5.2 : un mini-boss avance dans le sens ou il regarde (jamais a reculons), meme pousse par la foule ou en lancant un sort.
    #[test]
    fn a_guest_walks_where_it_looks() {
        for map in ["hyrule_field", "swamp", "ice_lake", "pyramid_wtf", "mc_hyrule_field", "mc_castor_wilds", "mc_dark_castle"] {
            for seed in [3, 8] {
                let mut w = stage(map, seed);
                w.skip_to(405.0);
                w.boss_uid = None;
                let (mut moved, mut back, mut states) = (0, 0, [0; 4]);
                let mut last = None;
                for t in 0..60 * 75 {
                    // le joueur court en rond, change de sens
                    let a = t as f32 / 60.0 * if (t / 400) % 2 == 0 { 0.9 } else { -1.3 };
                    w.tick(&PlayerInput { move_dir: Vec2::from_angle(a), ..Default::default() });
                    let Some(i) = w.guest_index() else { last = None; continue };
                    if t == 2400 {
                        w.horde.hp[i] = w.horde.max_hp[i] * 0.5;
                    }
                    let look = match w.horde.face[i] {
                        sim::horde::FACE_LEFT => -Vec2::X,
                        sim::horde::FACE_RIGHT => Vec2::X,
                        sim::horde::FACE_UP => -Vec2::Y,
                        _ => Vec2::Y,
                    };
                    let p = w.horde.pos[i];
                    if let Some(q) = last.replace(p) {
                        let step: Vec2 = p - q;
                        if step.length() > 0.25 {
                            moved += 1;
                            if step.normalize().dot(look) < -0.3 {
                                back += 1;
                                states[w.horde.state[i] as usize % 4] += 1;
                            }
                        }
                    }
                }
                assert!(moved > 1000 && back * 100 <= moved, "{map} {seed} : {back} images a reculons sur {moved} ({states:?})");
            }
        }
    }

    /// 1.5.2 : a l'ecran non plus, Kammy ne recule pas, meme si le heros court bien plus vite qu'elle (la camera le suit).
    #[test]
    fn kammy_never_slides_backwards_on_screen() {
        for (map, boost) in [("ice_lake", 1.0), ("lost_woods", 1.6), ("thieves_town", 1.6)] {
            for seed in [3, 8] {
                let mut w = stage(map, seed);
                w.skip_to(405.0);
                let mut gaze = crate::kammy::Gaze::default();
                let (mut last, mut seen, mut back, mut turns) = (None, [0; 2], [0; 2], 0);
                for t in 0..60 * 104 {
                    w.boss_uid = None;
                    let a = t as f32 / 60.0;
                    // en rond, puis des allers et retours
                    let dir = if (t / 600) % 2 == 0 { Vec2::from_angle(a * 0.9) } else if (t / 150) % 2 == 0 { Vec2::X } else { -Vec2::X };
                    let from = w.player.pos;
                    w.tick(&PlayerInput { move_dir: dir, ..Default::default() });
                    w.player.pos = from + (w.player.pos - from) * boost;
                    let before = gaze.face;
                    gaze.follow(&w);
                    let Some(i) = w.guest_index() else { last = None; continue };
                    if t == 60 * 60 {
                        w.horde.hp[i] = w.horde.max_hp[i] * 0.5 + 1.0;
                        w.damage_enemy(i, 5.0, false, Vec2::X, 0.0, 0);
                    }
                    let fights = matches!(w.guest.unwrap().phase, sim::guest::Phase::First | sim::guest::Phase::Second);
                    let look = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X][gaze.face as usize];
                    let now = (w.horde.pos[i], w.player.pos);
                    if let (Some((p, q)), true) = (last.replace(now), fights) {
                        turns += (gaze.face != before) as i32;
                        let step: Vec2 = now.0 - p;
                        for (k, v) in [step, step - (now.1 - q)].into_iter().enumerate() {
                            if v.length() > 0.25 {
                                seen[k] += 1;
                                back[k] += (v.normalize().dot(look) < -0.5) as i32;
                            }
                        }
                    }
                }
                println!("{map} {seed} : a reculons {back:?} sur {seen:?} (terrain, ecran), {turns} changements de sens");
                assert!(seen[1] > 2000 && back.iter().zip(seen).all(|(b, s)| b * 100 <= s * 4), "{map} {seed} : {back:?} sur {seen:?}");
            }
        }
    }

    /// 1.5.2 : Lanmola s'arrete un quart de seconde sous le sable avant de jaillir : le temps de s'ecarter.
    #[test]
    fn lanmola_waits_before_it_strikes() {
        let mut w = stage("desert", 3);
        w.spawning = false;
        let k = w.content.enemy_index("lanmola").unwrap();
        let i = w.spawn_enemy(k, Vec2::new(90.0, 0.0));
        let uid = w.horde.uid[i];
        w.horde.hp[i] = 1e9;
        let (mut still, mut rises, mut under) = (0, 0, 0);
        for t in 0..60 * 60 {
            let before = w.horde.uid.iter().position(|&u| u == uid).map(|i| (w.horde.pos[i], w.horde.z[i])).unwrap();
            w.tick(&PlayerInput { move_dir: Vec2::from_angle(t as f32 / 90.0), ..Default::default() });
            let i = w.horde.uid.iter().position(|&u| u == uid).unwrap();
            if w.horde.z[i] < 0.0 {
                under += 1;
                still = if (w.horde.pos[i] - before.0).length() < 0.05 { still + 1 } else { 0 };
            } else if before.1 < 0.0 {
                rises += 1;
                assert!((13..=17).contains(&still), "immobile {still} images");
            }
        }
        println!("Lanmola : {rises} sorties par minute, {:.0} % du temps sous terre", under as f32 / 36.0);
        assert!(rises >= 8 && (1360..=1520).contains(&under), "{rises} sorties, {under} images sous terre");
    }

    /// Mazaal : ses deux mains arrivent avec lui, de chaque cote, y restent, et il est sonne une seule fois, quand la seconde tombe ;
    /// s'il tombe avant elles, elles tombent avec lui.
    #[test]
    fn mazaal_and_his_two_hands() {
        let k = world(1).content.enemy_index("mc_mazaal").unwrap();
        let arrive = |w: &mut World| {
            w.map.waves.clear();
            w.map.bursts.clear();
            w.map.elites.clear();
            (w.map.boss, w.time) = (None, 571.0);
            w.tick(&PlayerInput::default());
            w.spawning = false;
            (0..w.horde.len()).find(|&i| w.horde.kind[i] == k).map(|i| w.horde.uid[i]).expect("Mazaal")
        };
        let at = |w: &World, u: u32| w.horde.uid.iter().position(|&v| v == u);
        let mut w = stage("mc_castor_wilds", 3);
        let boss = arrive(&mut w);
        let hands = w.splits[0].1.clone();
        assert_eq!(hands.len(), 2);
        let (mut near, mut seen) = (0, 0);
        for _ in 0..60 * 20 {
            w.tick(&PlayerInput::default());
            let b = w.horde.pos[at(&w, boss).unwrap()];
            let x: Vec<f32> = hands.iter().map(|&u| w.horde.pos[at(&w, u).unwrap()].x - b.x).collect();
            seen += 1;
            near += (x[0] < -40.0 && x[1] > 40.0) as i32;
        }
        assert!(near * 10 > seen * 6, "mains a leur place {near} images sur {seen}");
        w.events.clear();
        for (n, &u) in hands.iter().enumerate() {
            let i = at(&w, u).unwrap();
            w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
            let dazed = w.events.iter().filter(|e| matches!(e, Event::BossDazed { .. })).count();
            assert_eq!(dazed, n);
        }
        assert!(w.horde.held(at(&w, boss).unwrap()));
        // a mi-vie, rien de plus
        w.events.clear();
        let i = at(&w, boss).unwrap();
        w.horde.hp[i] = w.horde.max_hp[i] * 0.4;
        w.damage_enemy(i, 1.0, false, Vec2::X, 0.0, 0);
        assert!(!w.events.iter().any(|e| matches!(e, Event::BossDazed { .. })));

        let mut w = stage("mc_castor_wilds", 3);
        let boss = arrive(&mut w);
        let i = at(&w, boss).unwrap();
        w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
        assert!(!(0..w.horde.len()).any(|j| w.horde.hp[j] > 0.0 && w.content.enemies[w.horde.kind[j] as usize].sprite.starts_with("mc_mazaal")));
        assert!(!w.events.iter().any(|e| matches!(e, Event::BossDazed { .. })));
    }

    /// 1.6.0 : Vaati et ses gardes : huit perles tournent autour de lui, leur chute le sonne ; a mi-vie il devient sa colere, avec
    /// deux bras ; le meme boss jusqu'au bout, et tout tombe avec lui.
    #[test]
    fn vaati_turns_into_his_wrath() {
        let mut w = stage("mc_dark_castle", 3);
        w.map.waves.clear();
        w.map.bursts.clear();
        w.map.elites.clear();
        (w.map.boss, w.time) = (None, 571.0);
        w.tick(&PlayerInput::default());
        w.spawning = false;
        let (orb, wrath) = (w.content.enemy_index("mc_vaati_orb").unwrap(), w.content.enemy_index("mc_vaati_wrath").unwrap());
        let boss = (0..w.horde.len()).find(|&i| w.horde.kind[i] == orb).map(|i| w.horde.uid[i]).expect("Vaati");
        let at = |w: &World, u: u32| w.horde.uid.iter().position(|&v| v == u);
        let pearls = w.splits[0].1.clone();
        assert_eq!(pearls.len(), 8);
        let (mut near, mut seen) = (0, 0);
        for t in 0..60 * 15 {
            w.tick(&PlayerInput::default());
            if t > 60 {
                let b = w.horde.pos[at(&w, boss).unwrap()];
                seen += 8;
                near += pearls.iter().filter(|&&u| (45.0..125.0).contains(&w.horde.pos[at(&w, u).unwrap()].distance(b))).count();
            }
        }
        assert!(near * 10 > seen * 7, "perles autour de lui {near} sur {seen}");
        let dazed = |w: &World| w.events.iter().filter(|e| matches!(e, Event::BossDazed { .. })).count();
        w.events.clear();
        for (n, &u) in pearls.iter().enumerate() {
            let i = at(&w, u).unwrap();
            w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
            assert_eq!(dazed(&w), n / 7);
        }
        w.events.clear();
        let i = at(&w, boss).unwrap();
        w.horde.hp[i] = w.horde.max_hp[i] * 0.4;
        let left = w.horde.hp[i];
        w.damage_enemy(i, 1.0, false, Vec2::X, 0.0, 0);
        w.damage_enemy(i, 1.0, false, Vec2::X, 0.0, 0);
        assert_eq!(w.events.iter().filter(|e| matches!(e, Event::BossTurned { .. })).count(), 1);
        assert!(w.horde.kind[i] == wrath && w.horde.hp[i] < left && w.horde.hp[i] > left * 0.9 && w.final_uid == Some(boss));
        let arms = w.splits.iter().find(|s| s.0 == boss).unwrap().1.clone();
        assert_eq!(arms.len(), 2);
        run(&mut w, 600.0, |_| false);
        w.events.clear();
        for u in arms {
            let i = at(&w, u).unwrap();
            w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
        }
        assert_eq!(dazed(&w), 1);
        let i = at(&w, boss).unwrap();
        w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
        assert!(w.events.iter().any(|e| matches!(e, Event::BossDied { last: true, .. })));
        assert!(!(0..w.horde.len()).any(|j| w.horde.hp[j] > 0.0 && w.content.enemies[w.horde.kind[j] as usize].sprite.starts_with("mc_vaati")));
        // retires de la horde, chaque compte retombe a zero
        w.tick(&PlayerInput::default());
        assert!(at(&w, boss).is_none() && w.horde.alive[orb as usize] == 0 && w.horde.alive[wrath as usize] == 0);
    }

    /// 1.6.0 : chaque boss des stages « DLC » passe par toutes ses actions, crache tous les tirs de ses souffles, et un boss renverse ne
    /// blesse pas.
    #[test]
    fn dlc_bosses_go_through_their_patterns() {
        use sim::defs::{Behavior, BossAction};
        let first = stage("mc_hyrule_field", 3);
        let ids: Vec<String> = first.content.maps.values().filter(|m| m.dlc > 0).flat_map(|m| m.boss.iter().chain(&m.final_boss).map(|b| b.enemy.clone())).chain(["mc_vaati_wrath".to_string()]).collect();
        assert_eq!(ids.len(), 15);
        let mut pulled = 0.0f32;
        for id in &ids {
            let mut w = stage("mc_hyrule_field", 3);
            w.spawning = false;
            let k = w.content.enemy_index(id).unwrap();
            let Behavior::Boss { actions } = w.content.enemies[k as usize].behavior.clone() else { panic!("{id}") };
            let i = w.spawn_enemy(k, Vec2::new(150.0, 0.0));
            let (uid, mut seen, mut last) = (w.horde.uid[i], vec![false; actions.len()], usize::MAX);
            w.horde.hp[i] = 1e9;
            let (mut fired, mut done) = (0usize, 0);
            for _ in 0..60 * 90 {
                let from = w.player.pos;
                w.events.clear();
                w.tick(&PlayerInput::default());
                let i = w.horde.uid.iter().position(|&u| u == uid).unwrap();
                let step = w.horde.step[i] as usize % actions.len();
                if step != last {
                    if let Some(BossAction::Breath { shots, .. }) = actions.get(last) {
                        assert!((fired as i32 - *shots as i32).abs() <= 1, "{id} : {fired} tirs sur {shots}");
                        done += 1;
                    }
                    (last, fired) = (step, 0);
                }
                seen[step] = true;
                fired += w.events.iter().filter(|e| matches!(e, Event::EnemyShot { kind, .. } if *kind == k)).count();
                if w.inhaling(i).is_some() {
                    pulled += (w.player.pos - from).dot((w.horde.pos[i] - from).normalize_or_zero());
                }
            }
            assert!(seen.iter().all(|&s| s), "{id} : {seen:?}");
            assert!(done > 0 || !actions.iter().any(|a| matches!(a, BossAction::Breath { .. })), "{id}");
        }
        assert!(pulled > 60.0, "aspire de {pulled} px");
    }

    /// 1.6.0 : tout boss qui se teleporte montre d'avance sa place d'arrivee, qui ne bouge plus, et reapparait exactement dessus.
    #[test]
    fn teleports_land_where_the_ground_shows() {
        use sim::defs::{Behavior, BossAction};
        let mut w = stage("mc_hyrule_field", 3);
        w.spawning = false;
        let ids: Vec<u16> = (0..w.content.enemies.len() as u16)
            .filter(|&k| matches!(&w.content.enemies[k as usize].behavior, Behavior::Boss { actions } if actions.iter().any(|a| matches!(a, BossAction::Teleport { .. }))))
            .collect();
        assert_eq!(ids.len(), 5, "agahnim, ganon, gustaf, vaati, vaati reincarne");
        for k in ids {
            let mut w = stage("mc_hyrule_field", 3);
            w.spawning = false;
            let i = w.spawn_enemy(k, Vec2::new(150.0, 0.0));
            w.horde.hp[i] = 1e9;
            let uid = w.horde.uid[i];
            let (mut shown, mut jumps): (Option<Vec2>, u32) = (None, 0);
            for _ in 0..60 * 40 {
                w.events.clear();
                w.tick(&PlayerInput { move_dir: Vec2::X, ..Default::default() });
                for e in &w.events {
                    if let Event::Teleport { to, .. } = e {
                        assert_eq!(shown, Some(*to));
                        jumps += 1;
                    }
                }
                let i = w.horde.uid.iter().position(|&u| u == uid).unwrap();
                let now = w.landing(i).map(|l| l.0);
                assert!(shown.is_none() || now.is_none() || shown == now);
                shown = now;
            }
            assert!(jumps >= 2, "{}", w.content.enemy_ids[k as usize]);
        }
    }

    /// 1.5.2 : a la moitie de sa vie, Lanmola reste etourdi trois secondes en surface, une seule fois, sans blesser au contact.
    #[test]
    fn lanmola_is_dazed_at_half_life() {
        let mut w = stage("desert", 3);
        w.spawning = false;
        let k = w.content.enemy_index("lanmola").unwrap();
        let i = w.spawn_enemy(k, Vec2::new(60.0, 0.0));
        let (uid, half) = (w.horde.uid[i], w.horde.max_hp[i] * 0.5);
        let at = |w: &World| w.horde.uid.iter().position(|&u| u == uid).unwrap();
        run(&mut w, 1.0, |_| false);
        let i = at(&w);
        w.horde.hp[i] = half + 5.0;
        w.damage_enemy(i, 20.0, false, Vec2::X, 0.0, 0);
        assert!(w.events.iter().any(|e| matches!(e, Event::BossDazed { .. })));
        (w.player.god, w.player.hp, w.player.max_hp) = (false, 1e6, 1e6);
        let (start, t0) = (w.horde.pos[i], w.time);
        while w.time < t0 + 2.9 {
            let i = at(&w);
            w.player.pos = w.horde.pos[i];
            w.tick(&PlayerInput::default());
            let i = at(&w);
            assert!(w.horde.held(i) && w.horde.z[i] >= 0.0 && w.horde.pos[i].distance(start) < 2.0);
        }
        assert_eq!(w.player.hp, 1e6, "il blesse encore au contact");
        // il marche d'abord, puis replonge ; plus jamais sonne
        let i = at(&w);
        w.events.clear();
        w.damage_enemy(i, 20.0, false, Vec2::X, 0.0, 0);
        assert!(!w.events.iter().any(|e| matches!(e, Event::BossDazed { .. })));
        let until = w.time + 1.5;
        run(&mut w, until, |_| false);
        let i = at(&w);
        assert!(!w.horde.held(i) && w.horde.z[i] >= 0.0);
    }

    /// 1.5.2 : il touche de tres loin, hors de l'ecran, un joueur qui ne bouge pas ; il ne le suit pas.
    #[test]
    fn the_guardian_hits_from_far_away() {
        let mut w = duel("pyramid");
        let home = w.horde.pos[guest_at(&w)];
        w.player.pos = home + Vec2::new(1000.0, 300.0);
        w.player.prev = w.player.pos;
        (w.player.god, w.player.hp, w.player.max_hp) = (false, 1e6, 1e6);
        let until = w.time + 8.0;
        run(&mut w, until, |_| false);
        assert!(w.player.hp < 1e6, "le rayon ne porte pas jusqu'a lui");
        assert!(w.horde.pos[guest_at(&w)].distance(home) < 1.0);
    }

    /// 1.5.2 : partout, chevalier d'elite < champion errant < mini-boss, qui a la vie du boss de mi-parcours.
    #[test]
    fn champions_stand_between_knights_and_guests() {
        for map in world(1).content.maps.keys().filter(|m| *m != crate::stages::RUSH && *m != "arena_test" && *m != crate::quest::FIRST).cloned().collect::<Vec<_>>() {
            let mut w = stage(&map, 6);
            w.skip_to(424.0);
            w.boss_uid = None;
            (w.encounter, w.encounter_t) = (None, 0.0);
            let until = w.time + 1.0;
            run(&mut w, until, |_| false);
            let c = w.content.clone();
            let champion = (0..w.horde.len()).find(|&i| w.is_champion(i)).map(|i| w.horde.max_hp[i]).expect("champion");
            let knight = w.map.elites.iter().filter_map(|e| c.enemy_index(&e.enemy)).map(|k| c.enemies[k as usize].hp).fold(0.0, f32::max);
            let knight = knight * c.rules.elite_hp * w.map.enemy_hp * (1.0 + w.time / 60.0 * c.rules.hp_growth);
            let guest = w.horde.max_hp[guest_at(&w)];
            println!("{map} : elite {knight:.0} champion {champion:.0} mini-boss {guest:.0}");
            assert!(knight < champion && champion < guest && guest == w.map.boss.as_ref().unwrap().hp.unwrap(), "{map}");
        }
    }

    fn stage(map: &str, seed: u64) -> World {
        let mut w = World::new(world(1).content.clone(), "link", map, seed);
        w.player.god = true;
        w.weapons.clear();
        w
    }

    fn guest_at(w: &World) -> usize {
        w.horde.uid.iter().position(|&u| u == w.guest.unwrap().uid).unwrap()
    }

    /// Avance jusqu'a `until` ; vrai si `f` a vu son evenement.
    fn run(w: &mut World, until: f32, mut f: impl FnMut(&Event) -> bool) -> bool {
        let mut seen = false;
        while w.time < until {
            w.tick(&PlayerInput::default());
            seen |= std::mem::take(&mut w.events).iter().any(&mut f);
        }
        seen
    }

    /// 1.5.2 : un mini-boss vient a 7:00 dans chaque stage, avec une part de la vie du boss de mi-parcours, et s'en va a 8:30.
    #[test]
    fn a_guest_visits_every_stage() {
        for map in world(1).content.maps.keys().filter(|m| *m != crate::stages::RUSH && *m != "arena_test" && *m != crate::quest::FIRST).cloned().collect::<Vec<_>>() {
            let mut w = stage(&map, 4);
            w.skip_to(419.0);
            w.boss_uid = None;
            assert!(w.guest.is_none(), "{map} : trop tot");
            assert!(run(&mut w, 421.0, |e| matches!(e, Event::GuestSpawned { .. })), "{map} : pas venu");
            let i = guest_at(&w);
            let c = w.content.clone();
            assert_eq!(c.enemy_ids[w.horde.kind[i] as usize], w.map.guest);
            let want = w.guest_def.hp * w.map.boss.as_ref().unwrap().hp.unwrap();
            assert!((w.horde.max_hp[i] - want).abs() < 1.0, "{map} : vie {} pour {want}", w.horde.max_hp[i]);
            assert!(run(&mut w, 514.0, |e| matches!(e, Event::GuestLeft { .. })), "{map} : reste");
            assert!(w.guest.is_none() && !w.guest_won && !w.horde.kind.contains(&w.guest_kind.unwrap()));
            assert!(w.blazes.is_empty() && w.beams.is_empty());
        }
    }

    /// 1.6.1 : la jauge monte tant que des ennemis tombent (delai de plus en plus court), redescend sinon, un coup la vide ; les ennemis
    /// valent plus aux deux paliers, jusqu'au boss final. Le boss du milieu est chronometre dans chaque stage.
    #[test]
    fn combo_and_mid_boss_clock() {
        let mut w = stage("hyrule_field", 3);
        let every: Vec<f32> = (0..10).map(|m| w.content.rules.combo.every_at(m as f32 * 60.0 + 1.0)).collect();
        assert_eq!((every[0], every[1], every[7], every[9]), (5.0, 4.5, 1.0, 1.0));
        assert!(every.windows(2).all(|p| p[0] >= p[1]));
        let hold = |w: &mut World, secs: f32, kills: bool| {
            let until = w.time + secs;
            while w.time < until {
                if kills {
                    w.player.kill_t = 0.0;
                }
                w.tick(&PlayerInput::default());
            }
        };
        hold(&mut w, 15.1, true);
        assert!(w.player.combo_tier == 1);
        // plus rien ne tombe : 5 s de grace, puis elle redescend ; le palier tient
        w.player.kill_t = 0.0;
        hold(&mut w, 10.0, false);
        assert!((w.player.combo_t - 15.1).abs() < 0.2 && w.player.combo_tier == 1, "{}", w.player.combo_t);
        hold(&mut w, 15.1, true);
        // pleine : elle le reste
        assert!(w.player.combo_tier == 2);
        hold(&mut w, 5.0, true);
        assert!(w.player.combo_tier == 2 && w.player.combo_t == 30.0);
        // un ennemi vaut 1, 1,25 puis 1,5 (compte en quarts)
        for tier in 0..3 {
            w.player.combo_tier = tier;
            let had = (w.player.kills, w.player.combo);
            while w.player.kills == had.0 {
                for i in 0..w.horde.len() {
                    w.damage_enemy(i, 1e6, false, Vec2::X, 0.0, 0);
                }
                w.tick(&PlayerInput { ..Default::default() });
                w.player.combo_t = 30.0;
                w.player.combo_tier = tier;
            }
            assert_eq!(w.player.combo - had.1, (w.player.kills - had.0) * tier as u32);
        }
        // un coup recu : la jauge retombe, ce qu'elle a rapporte reste
        w.skip_to(200.0);
        w.player.god = false;
        (w.player.hp, w.player.max_hp) = (1e6, 1e6);
        assert!(run(&mut w, 260.0, |e| matches!(e, Event::ComboLost { .. })), "jamais touche");
        assert!(w.player.combo_t < 0.1 && w.player.combo_tier == 0 && w.player.combo > 0);
        for map in w.content.maps.keys().filter(|m| *m != crate::stages::RUSH && *m != "arena_test" && *m != crate::quest::FIRST) {
            let mut w = stage(map, 5);
            w.skip_to(269.0);
            assert!(run(&mut w, 271.0, |e| matches!(e, Event::BossSpawned { last: false, .. })), "{map}");
            let mut n = 0;
            while w.mid_fight.is_none() {
                for i in 0..w.horde.len() {
                    if w.content.enemies[w.horde.kind[i] as usize].boss {
                        w.damage_enemy(i, 1e4, false, Vec2::X, 0.0, 0);
                    }
                }
                w.tick(&PlayerInput::default());
                n += 1;
                assert!(n < 3000, "{map} : boss du milieu sans chrono");
            }
            assert!(w.boss_uid.is_none() && w.mid_fight.unwrap() < 50.0, "{map}");
            // boss final : plus de combo
            w.skip_to(569.0);
            assert!(run(&mut w, 571.0, |e| matches!(e, Event::BossSpawned { last: true, .. })), "{map}");
            let had = w.player.combo;
            hold(&mut w, 20.0, true);
            assert!(!w.combo_open() && w.player.combo == had, "{map}");
        }
    }

    /// Un stage a 7:02, le mini-boss arrive, tout seul avec le joueur (qui n'est plus invincible).
    fn duel(map: &str) -> World {
        let mut w = stage(map, 9);
        w.skip_to(420.0);
        w.boss_uid = None;
        run(&mut w, 421.0, |_| false);
        w.spawning = false;
        let i = guest_at(&w);
        for j in (0..w.horde.len()).filter(|&j| j != i) {
            w.horde.hp[j] = 0.0;
        }
        let until = w.time + 1.2;
        run(&mut w, until, |_| false);
        w.shots.clear();
        (w.player.god, w.player.hp, w.player.max_hp) = (false, 1e6, 1e6);
        w
    }

    /// Chacun attaque, blesse un joueur immobile, change de phase a la moitie de sa vie sans etre ni touchable ni dangereux.
    #[test]
    fn each_guest_fights_in_two_phases() {
        for map in ["desert", "swamp", "pyramid", "pyramid_wtf", "mc_hyrule_field", "mc_castor_wilds", "mc_dark_castle"] {
            let mut w = duel(map);
            let hp = w.player.hp;
            let until = w.time + 12.0;
            assert!(run(&mut w, until, |e| matches!(e, Event::GuestStrike { .. } | Event::BeamFired { .. })), "{map} : aucune attaque");
            assert!(w.player.hp < hp, "{map} : inoffensif");
            let i = guest_at(&w);
            assert_eq!(w.guest.unwrap().phase, Phase::First, "{map}");
            w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
            let half = w.horde.max_hp[i] * 0.5;
            assert_eq!((w.horde.hp[i], w.guest.unwrap().phase), (half, Phase::Switch), "{map}");
            let hp = w.player.hp;
            // au dernier pas, il se bat de nouveau
            while w.guest.is_some_and(|k| k.phase == Phase::Switch && k.t < k.who.switch() - 0.03) {
                let i = guest_at(&w);
                w.player.pos = w.horde.pos[i];
                // un champion a pu passer par la
                w.shots.clear();
                for j in (0..w.horde.len()).filter(|&j| j != i) {
                    w.horde.hp[j] = 0.0;
                }
                w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
                assert_eq!(w.horde.hp[i], half, "{map} : touche entre ses deux phases");
                w.tick(&PlayerInput::default());
            }
            assert!(w.player.hp >= hp, "{map} : blesse entre ses deux phases");
            let until = w.time + 0.1;
            run(&mut w, until, |_| false);
            let i = guest_at(&w);
            w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
            w.tick(&PlayerInput::default());
            assert!(w.guest_won && w.guest.is_none(), "{map} : pas vaincu");
        }
    }

    /// 1.6.0 : quand un epeiste frappe, dans ses deux phases et de tous les cotes, il regarde ou son coup part, coup apres coup, et
    /// fonce droit devant lui ; chacune de ses attaques est vue.
    #[test]
    fn a_guest_strikes_where_it_looks() {
        use sim::guest::Act;
        let sets: [(&str, &[Act]); 4] = [
            ("mc_hyrule_field", &[Act::Slash, Act::Lunge, Act::Spin]),
            ("mc_castor_wilds", &[Act::Slash, Act::Drill, Act::Combo]),
            ("mc_dark_castle", &[Act::Slash, Act::Lunge, Act::Spin, Act::Gale]),
            ("pyramid_wtf", &[Act::Slash, Act::Lunge, Act::Spin]),
        ];
        for (map, acts) in sets {
            let (mut seen, mut faces, mut bad) = (Vec::new(), [0; 4], Vec::new());
            for second in [false, true] {
                let mut w = duel(map);
                w.player.god = true;
                if second {
                    let k = w.guest.as_mut().unwrap();
                    (k.phase, k.t) = (Phase::Second, 0.0);
                }
                for t in 0..60 * 80 {
                    w.time = 425.0;
                    let i = guest_at(&w);
                    for j in (0..w.horde.len()).filter(|&j| j != i) {
                        w.horde.hp[j] = 0.0;
                    }
                    // le joueur passe d'un cote a l'autre, tantot pres, tantot loin
                    if t % 170 == 0 {
                        let n = t / 170;
                        w.player.pos = w.horde.pos[i] + Vec2::from_angle(n as f32 * 1.9) * [40.0, 120.0, 200.0][n % 3];
                    }
                    let was = w.horde.pos[i];
                    w.tick(&PlayerInput { move_dir: Vec2::from_angle(t as f32 * 0.02), ..Default::default() });
                    let (i, k) = (guest_at(&w), w.guest.unwrap());
                    let face = w.horde.face[i];
                    let look = match face {
                        sim::horde::FACE_LEFT => -Vec2::X,
                        sim::horde::FACE_RIGHT => Vec2::X,
                        sim::horde::FACE_UP => -Vec2::Y,
                        _ => Vec2::Y,
                    };
                    let struck = w.events.drain(..).any(|e| matches!(e, Event::GuestStrike { .. }));
                    if struck {
                        faces[face as usize % 4] += 1;
                        if !seen.contains(&k.act) {
                            seen.push(k.act);
                        }
                        // le tourbillon frappe tout autour
                        if k.act != Act::Spin && k.aim.dot(look) < 0.6 {
                            bad.push(format!("{t} {:?} regarde {look}, frappe {}", k.act, k.aim));
                        }
                    }
                    let step = w.horde.pos[i] - was;
                    if w.horde.state[i] == sim::horde::ST_ACT && !struck && matches!(k.act, Act::Lunge | Act::Drill | Act::Combo) && step.length() > 0.8 && step.normalize().dot(look) < 0.5 {
                        bad.push(format!("{t} {:?} regarde {look}, avance {step}", k.act));
                    }
                }
            }
            assert!(bad.is_empty(), "{map} : {} fois {:?}", bad.len(), &bad[..bad.len().min(6)]);
            assert!(acts.iter().all(|a| seen.contains(a)), "{map} : {seen:?}");
            assert!(faces.iter().all(|&n| n >= 3), "{map} : un sens jamais vu {faces:?}");
        }
    }

    /// Le Gardien ne bouge jamais ; ses pattes comptent comme son corps ; son laser rate celui qui s'ecarte une fois le trait fige.
    #[test]
    fn the_guardian_stands_still() {
        let mut w = duel("pyramid");
        let at = w.horde.pos[guest_at(&w)];
        let (mut fired, mut hits) = (0, 0);
        w.player.pos = at + Vec2::new(110.0, 30.0);
        for _ in 0..60 * 20 {
            let i = guest_at(&w);
            w.damage_enemy(i, 0.01, false, Vec2::X, 400.0, 0);
            // reste sur place pendant que le trait suit, puis fait un pas de cote
            let locked = w.beams.first().is_some_and(|b| b.age > sim::guardian::AIM);
            w.tick(&PlayerInput { move_dir: if locked { Vec2::Y } else { Vec2::ZERO }, ..Default::default() });
            for e in w.events.drain(..) {
                fired += matches!(e, Event::BeamFired { .. }) as u32;
                hits += matches!(e, Event::PlayerHurt { .. }) as u32;
            }
            assert_eq!(w.horde.pos[guest_at(&w)], at);
            if w.beams.is_empty() {
                w.player.pos = at + Vec2::new(110.0, 30.0);
            }
        }
        assert!(fired >= 5 && hits == 0, "{fired} tirs, {hits} touches");
        // au bout de ses pattes, l'epee touche ; le contact, lui, ne blesse pas
        let sword = w.content.weapon_index("sword").unwrap();
        w.add_weapon(sword);
        let hp = w.horde.hp[guest_at(&w)];
        for _ in 0..180 {
            w.beams.clear();
            w.player.pos = at + Vec2::new(62.0, 4.0);
            w.tick(&PlayerInput::default());
        }
        assert!(w.horde.hp[guest_at(&w)] < hp, "l'epee rate ses pattes");
        assert!(!w.events.drain(..).any(|e| matches!(e, Event::PlayerHurt { .. })));
    }

    /// Elle attend la mort du boss de mi-parcours, ne vient plus apres 8:00, ni au Boss Rush.
    #[test]
    fn a_guest_waits_for_the_boss() {
        for (free, comes) in [(450.0, true), (481.0, false)] {
            let mut w = stage("hyrule_field", 7);
            w.skip_to(419.0);
            w.boss_uid = Some(u32::MAX);
            assert!(!run(&mut w, free, |e| matches!(e, Event::GuestSpawned { .. })));
            w.boss_uid = None;
            assert_eq!(run(&mut w, free + 40.0, |e| matches!(e, Event::GuestSpawned { .. })), comes, "libre a {free}");
        }
        let mut w = stage(crate::stages::RUSH, 7);
        w.skip_to(415.0);
        assert!(!run(&mut w, 485.0, |e| matches!(e, Event::GuestSpawned { .. })));
    }

    /// Sur son balai, les epees ne la touchent pas ; a la moitie de sa vie elle tombe, ni touchable ni dangereuse, puis elle se bat a pied.
    #[test]
    fn kammy_falls_at_half_life() {
        let mut w = stage("ice_lake", 9);
        w.skip_to(420.0);
        w.boss_uid = None;
        run(&mut w, 421.0, |_| false);
        w.spawning = false;
        let sword = w.content.weapon_index("sword").unwrap();
        w.add_weapon(sword);
        let hold = |w: &mut World, secs: f32| {
            let mut shots = 0;
            for _ in 0..(secs * 60.0) as u32 {
                let (i, pp) = (guest_at(w), w.player.pos);
                w.horde.pos[i] = pp + Vec2::new(18.0, 0.0);
                w.tick(&PlayerInput::default());
                shots += w.events.drain(..).filter(|e| matches!(e, Event::KammyCast { .. })).count();
            }
            shots
        };
        let full = w.horde.hp[guest_at(&w)];
        assert!(hold(&mut w, 8.0) >= 2, "elle attaque sur son balai");
        assert_eq!(w.horde.hp[guest_at(&w)], full, "l'epee la touche en vol");
        // un coup enorme ne la tue pas : elle tombe
        w.weapons.clear();
        let i = guest_at(&w);
        w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
        let half = w.horde.max_hp[i] * 0.5;
        assert_eq!((w.horde.hp[i], w.guest.unwrap().phase), (half, Phase::Switch));
        w.shots.clear();
        w.hexes.clear();
        // les autres ennemis, loin de la
        for j in (0..w.horde.len()).filter(|&j| j != i).collect::<Vec<_>>() {
            w.horde.hp[j] = 0.0;
        }
        w.tick(&PlayerInput::default());
        w.player.god = false;
        let hp = w.player.hp;
        for _ in 0..115 {
            let i = guest_at(&w);
            w.player.pos = w.horde.pos[i];
            w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
            w.tick(&PlayerInput::default());
            assert_eq!(w.horde.hp[guest_at(&w)], half, "touchee pendant sa chute");
        }
        assert!(w.player.hp >= hp && w.shots.is_empty(), "elle blesse pendant sa chute");
        hold(&mut w, 0.3);
        assert_eq!(w.guest.unwrap().phase, Phase::Second);
        w.player.god = true;
        w.add_weapon(sword);
        hold(&mut w, 3.0);
        assert!(w.horde.hp[guest_at(&w)] < half, "a pied, l'epee la touche");
    }

    /// 1.5.5 : a pied, chaque coup d'epee touche Kammy, seule ou au milieu de la foule (elle passe avant les ennemis plus proches).
    #[test]
    fn swords_reach_kammy_on_foot() {
        let mut bad = Vec::new();
        for weapon in ["sword", "combat_sword", "master_sword"] {
            for crowd in [0, 40] {
                for side in 0..4 {
                    let mut w = stage("ice_lake", 9);
                    w.skip_to(420.0);
                    w.boss_uid = None;
                    run(&mut w, 421.0, |_| false);
                    w.spawning = false;
                    let i = guest_at(&w);
                    w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
                    run(&mut w, 423.5, |_| false);
                    assert_eq!(w.guest.unwrap().phase, Phase::Second);
                    for j in (0..w.horde.len()).filter(|&j| j != guest_at(&w)).collect::<Vec<_>>() {
                        w.horde.hp[j] = 0.0;
                    }
                    w.tick(&PlayerInput::default());
                    let kind = w.content.enemy_index("soldier_green").unwrap();
                    let pack: Vec<u32> = (0..crowd)
                        .map(|_| {
                            let j = w.spawn_enemy(kind, w.player.pos);
                            w.horde.uid[j]
                        })
                        .collect();
                    let k = w.content.weapon_index(weapon).unwrap();
                    w.add_weapon(k);
                    let dir = Vec2::from_angle(side as f32 * std::f32::consts::FRAC_PI_2);
                    let (mut swings, mut hits) = (0, 0);
                    for _ in 0..600 {
                        let pp = w.player.pos;
                        for (n, u) in pack.iter().enumerate() {
                            if let Some(j) = w.horde.uid.iter().position(|v| v == u) {
                                w.horde.pos[j] = pp + dir.rotate(Vec2::from_angle((n as f32 / 39.0 - 0.5) * 1.6)) * 14.0;
                                w.horde.hp[j] = 1e6;
                            }
                        }
                        let i = guest_at(&w);
                        w.horde.pos[i] = pp + dir * 26.0;
                        w.horde.hp[i] = w.horde.max_hp[i] * 0.5;
                        w.tick(&PlayerInput::default());
                        swings += w.events.drain(..).filter(|e| matches!(e, Event::Swing { .. })).count();
                        let i = guest_at(&w);
                        hits += (w.horde.hp[i] < w.horde.max_hp[i] * 0.5) as usize;
                    }
                    if swings == 0 || hits < swings {
                        bad.push(format!("{weapon}, foule {crowd}, cote {side} : {hits} / {swings}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Vaincu, meme a la derniere minute : etoile, points et prix de la potion.
    #[test]
    fn a_guest_rewards() {
        // toutes les cartes, donc les cinq mini-boss, au debut puis juste avant le depart
        let maps: Vec<String> = world(1).content.maps.keys().filter(|m| *m != crate::stages::RUSH && *m != "arena_test" && *m != crate::quest::FIRST).cloned().collect();
        let mut met = std::collections::BTreeSet::new();
        for (map, at) in maps.iter().flat_map(|m| [(m, 440.0), (m, 502.0)]) {
            let mut w = stage(map, 11);
            w.skip_to(420.0);
            w.boss_uid = None;
            run(&mut w, at, |_| false);
            (w.player.potion, w.player.rupees) = (250, 40);
            for _ in 0..2 {
                let until = w.time + 2.6;
                run(&mut w, until, |_| false);
                let i = guest_at(&w);
                met.insert(w.horde.kind[i]);
                w.damage_enemy(i, 1e7, false, Vec2::X, 0.0, 0);
            }
            let (kinds, blue) = (&w.pickups.kind, w.pickups.kind.iter().filter(|k| **k == PickupKind::RupeeBlue).count());
            assert_eq!((w.guest_won, kinds.contains(&PickupKind::Star), w.player.rupees), (true, true, 290), "{map}");
            assert!(w.guest.is_none() && blue >= 6, "{map}");
        }
        assert_eq!(met.len(), 8, "les huit mini-boss");
    }

    /// Les armes blessent le mini-boss comme un boss : le Grand Envol y garde son bonus.
    #[test]
    fn weapons_hit_a_guest_like_a_boss() {
        let mut w = stage("ice_lake", 11);
        w.skip_to(420.0);
        w.boss_uid = None;
        run(&mut w, 424.0, |_| false);
        let i = guest_at(&w);
        for id in ["great_flight", "golden_bees", "master_sword"] {
            let k = w.content.weapon_index(id).unwrap();
            let before = w.horde.hp[i];
            w.damage_enemy(i, 100.0, false, Vec2::X, 0.0, k);
            let want = 100.0 * World::BOSS_FREE_DAMAGE * w.content.weapons[k as usize].boss;
            assert!((before - w.horde.hp[i] - want).abs() < 0.5, "{id}");
        }
    }

    /// Un sort au bout de sa course laisse un cercle qui blesse ceux qui y restent, puis disparait.
    #[test]
    fn kammy_magic_burns_the_ground() {
        let mut w = stage("ice_lake", 13);
        w.spawning = false;
        let pos = w.player.pos;
        w.player.god = false;
        w.shots.push(sim::arsenal::EnemyShot { pos, prev: pos, radius: 8.0, life: 0.05, damage: 14.0, magic: true, ..Default::default() });
        let (mut stung, hp) = (0, w.player.hp);
        for _ in 0..60 * 5 {
            w.tick(&PlayerInput::default());
            stung += w.events.drain(..).filter(|e| matches!(e, Event::Stung { .. })).count();
        }
        assert!((4..=8).contains(&stung) && w.player.hp < hp, "{stung} brulures");
        assert!(w.hexes.is_empty());
    }

    /// Marteau : moitie de la vie et deux secondes d'etourdissement, pour les ennemis ordinaires a l'ecran seulement.
    #[test]
    fn hammer_halves_common_enemies() {
        let mut w = world(3);
        w.spawning = false;
        w.weapons.clear();
        w.player.god = true;
        let at = |w: &mut World, id: &str, x: f32| {
            let k = w.content.enemy_index(id).unwrap();
            let i = w.spawn_enemy(k, Vec2::new(x, 60.0));
            (w.horde.uid[i], w.horde.max_hp[i])
        };
        let near = at(&mut w, "soldier_green", 90.0);
        let far = at(&mut w, "soldier_green", 700.0);
        let safe = [at(&mut w, "ganon", -120.0), at(&mut w, "bobomb", -60.0), at(&mut w, "hyu", 150.0), at(&mut w, "chain_chomp", 40.0)];
        let elite = at(&mut w, "hyrulean_knight_green", 120.0);
        let e = w.horde.uid.iter().position(|&u| u == elite.0).unwrap();
        w.horde.elite[e] = true;
        give(&mut w, PickupKind::Hammer);
        let get = |w: &World, uid: u32| (0..w.horde.len()).find(|&i| w.horde.uid[i] == uid).map(|i| (w.horde.hp[i], w.horde.stun[i])).unwrap();
        let (hp, stun) = get(&w, near.0);
        assert!((hp - near.1 * 0.5).abs() < 0.01 && stun > 1.9, "{hp} {stun}");
        for u in safe.iter().chain([&far, &elite]) {
            assert_eq!(get(&w, u.0), (u.1, 0.0));
        }
    }

    /// Deux fleches : deux fois plus de projectiles, deux fois plus vite, cinq secondes, puis tout redevient comme avant.
    #[test]
    fn arrows_double_the_attack() {
        for id in ["bow", "boomerang", "byrna", "roc_feather", "sword", "lantern"] {
            let mut w = world(4);
            w.spawning = false;
            w.player.god = true;
            w.weapons.clear();
            let k = w.content.weapon_index(id).unwrap_or_else(|| panic!("{id}"));
            w.add_weapon(k);
            let before = w.weapons[0].stats;
            give(&mut w, PickupKind::Arrows);
            let s = w.weapons[0].stats;
            let def = &w.content.weapons[k as usize];
            use sim::defs::WeaponKind as K;
            if matches!(def.kind, K::Orbit | K::Jump) {
                // jamais permanents : la recharge en trop devient de la puissance
                assert!(s.cooldown >= s.duration + sim::upgrades::MIN_PAUSE - 1e-4 && (s.damage > before.damage || (s.cooldown - before.cooldown * 0.5).abs() < 1e-4), "{id}");
            } else {
                assert!((s.cooldown - before.cooldown * 0.5).abs() < 1e-4, "{id}");
            }
            let more = def.share(sim::defs::Stat::Amount) > 0.0;
            assert_eq!(s.amount, before.amount * if more { 2 } else { 1 }, "{id}");
            for _ in 0..(World::POWER_TIME / DT) as u32 + 2 {
                w.tick(&PlayerInput::default());
            }
            let a = w.weapons[0].stats;
            assert_eq!((a.cooldown, a.amount, a.damage), (before.cooldown, before.amount, before.damage), "{id}");
        }
    }

    /// Puffshroom : le nuage reste sur place, une trainee deux fois moins large suit le heros cinq secondes, puis tout s'efface.
    #[test]
    fn puffshroom_leaves_a_trail() {
        use sim::spores::{CLOUD, PUFF, TRAIL, TRAIL_LIFE};
        let mut w = world(6);
        w.spawning = false;
        w.player.god = true;
        w.weapons.clear();
        give(&mut w, PickupKind::Puff);
        let home = w.player.pos;
        assert_eq!((w.spores.len(), w.spores[0].radius), (1, CLOUD));
        let (mut most, mut path) = (0, vec![home]);
        for t in 1..=((World::POWER_TIME + TRAIL_LIFE) / DT) as u32 + 2 {
            // il court en rond, puis s'arrete
            let dir = if t < 200 { Vec2::from_angle(t as f32 * 0.02) } else { Vec2::ZERO };
            w.tick(&PlayerInput { move_dir: dir, ..Default::default() });
            path.push(w.player.pos);
            most = most.max(w.spores.len());
            let age = t as f32 * DT;
            if (age - World::POWER_TIME).abs() > 0.05 {
                assert_eq!(w.spores.iter().any(|s| s.radius == CLOUD && s.pos == home), age < World::POWER_TIME, "{age}");
            }
            for s in w.spores.iter().filter(|s| s.rank > 0) {
                let off = path.iter().map(|p| p.distance(s.pos)).fold(f32::INFINITY, f32::min);
                assert!(s.radius == PUFF && off + PUFF <= TRAIL + 0.1, "{off}");
            }
        }
        println!("au plus {most} bouffees");
        assert!((12..40).contains(&most) && w.spores.is_empty() && w.player.spores == 0.0, "{most}");
    }

    /// Dans les spores : deux fois plus lent, empoisonne, et un coup sur deux passe a cote ; dehors, rien ne change.
    #[test]
    fn puffshroom_slows_poisons_and_blinds() {
        for (id, slow, hard) in [("soldier_green", sim::spores::SLOW, 1.0), ("ganon", sim::spores::BOSS_SLOW, 0.85)] {
            // la meme scene avec et sans les spores : chemin parcouru en un tiers de seconde, puis vie perdue en deux
            let [with, without] = [true, false].map(|puff| {
                let mut w = world(7);
                w.spawning = false;
                w.weapons.clear();
                w.player.god = true;
                give(&mut w, PickupKind::Puff);
                if !puff {
                    w.spores.clear();
                    w.player.spores = 0.0;
                }
                let k = w.content.enemy_index(id).unwrap();
                let i = w.spawn_enemy(k, w.player.pos - Vec2::new(36.0, 0.0));
                (w.horde.hp[i], w.horde.max_hp[i]) = (1e6, 1e6);
                let mut path = 0.0;
                for t in 0..30 {
                    w.tick(&PlayerInput::default());
                    path += if t >= 10 { (w.horde.pos[i] - w.horde.prev[i]).length() } else { 0.0 };
                }
                let hp = w.horde.hp[i];
                for _ in 0..120 {
                    w.horde.pos[i] = w.player.pos - Vec2::new(34.0, 0.0);
                    w.tick(&PlayerInput::default());
                }
                (path, (hp - w.horde.hp[i]) * 0.5, w.spores.first().map_or(0.0, |s| s.dps))
            });
            println!("{id} : {with:?} dans les spores, {without:?} sans");
            assert!((with.0 / without.0 - slow).abs() < 0.12, "{id} : {with:?} {without:?}");
            assert!((with.1 / with.2 - hard).abs() < 0.05 && without.1 == 0.0, "{id} : {with:?} {without:?}");
        }
        // corps a corps : un soldat colle au heros pendant les cinq secondes
        let (mut hit, mut missed, mut clear) = (0, 0, 0);
        for seed in 0..80 {
            for puff in [true, false] {
                let mut w = world(seed);
                w.spawning = false;
                w.weapons.clear();
                (w.player.hp, w.player.max_hp) = (1e6, 1e6);
                if puff {
                    give(&mut w, PickupKind::Puff);
                }
                let k = w.content.enemy_index("soldier_green").unwrap();
                let i = w.spawn_enemy(k, w.player.pos + Vec2::new(6.0, 0.0));
                w.horde.hp[i] = 1e6;
                for _ in 0..(4.5 / DT) as u32 {
                    w.tick(&PlayerInput::default());
                    for e in w.events.drain(..) {
                        match e {
                            Event::PlayerHurt { .. } if puff => hit += 1,
                            Event::PlayerHurt { .. } => clear += 1,
                            Event::Missed { .. } => missed += 1,
                            _ => {}
                        }
                    }
                }
            }
        }
        println!("dans les spores : {hit} coups, {missed} rates ; sans : {clear} coups");
        assert!((hit as f32 / (hit + missed) as f32 - 0.5).abs() < 0.08 && ((hit + missed) as f32 / clear as f32 - 1.0).abs() < 0.12);
    }

    /// Bouclier : aucun degat pendant cinq secondes, les coups rebondissent ; ensuite on est de nouveau blesse.
    #[test]
    fn shield_blocks_everything() {
        let mut w = world(5);
        w.spawning = false;
        w.weapons.clear();
        give(&mut w, PickupKind::Shield);
        let k = w.content.enemy_index("soldier_green").unwrap();
        let hp = w.player.hp;
        let (mut blocked, mut held) = (0, 0.0);
        while w.player.guard > 0.0 {
            if w.horde.len() < 6 {
                w.spawn_enemy(k, w.player.pos + Vec2::new(12.0, 0.0));
            }
            w.tick(&PlayerInput::default());
            blocked += w.events.drain(..).filter(|e| matches!(e, Event::Blocked { .. })).count();
            held += DT;
        }
        assert!((4.8..5.1).contains(&held), "{held}");
        assert!(blocked >= 3 && w.player.hp == hp, "{blocked} coups arretes");
        for _ in 0..300 {
            w.tick(&PlayerInput::default());
        }
        assert!(w.player.hp < hp);
    }
}
