//! Outils d'equilibrage precis : tests ignores, a lancer a la main, par exemple
//! `cargo test --release -p game balance_boss -- --ignored --nocapture`.
//! Chaque case est la moyenne de 3 graines (`BALANCE_SEEDS=10` pour plus de precision : les mesures en
//! fuite varient de 15 a 20 % d'une graine a l'autre) ; les parties tournent en parallele sur tous les coeurs.
//!
//! - `balance_horde` : chaque arme seule au niveau maximal, sans objet passif, sur trois stages (debut,
//!   milieu et fin de l'aventure) : degats/s infliges, robot qui fuit et joueur immobile.
//! - `balance_boss` : degats/s infliges AU BOSS seulement, horde presente ou retiree, joueur colle au boss
//!   (30 px) ou a distance (60 px) : ce que la horde detourne de chaque arme.
//! - `balance_builds` : six armes au maximum et des objets passifs moyens contre plusieurs boss.
//! - `balance_sword` : variantes chiffrees de l'epee, comparees aux autres armes de base.
//! - `balance_arena` (1.1.0) : bilan complet de chaque arme (ennemis vaincus, degats encaisses, boss) et
//!   calibrage de leur puissance ; `research/tools/apply_weapon_mult.py` reporte le resultat dans weapons.ron.
//! - `balance_stats` : valeur de chaque caracteristique de personnage (parties completes, fees sans fin,
//!   chutes comptees). `balance_chars` verifie sur de vrais personnages.
//! - `balance_stats3` (1.4.0) : la meme chose sur trois plans (survie, horde, boss) ; research/tools/char_dna.py
//!   en tire le bareme de points des personnages.
use crate::soak::bot_input;
use engine::Vec2;
use sim::defs::{Content, Mod};
use sim::upgrades::Offer;
use sim::{Event, PlayerInput, World};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stance {
    /// Robot des parties simulees : fuit la horde, ramasse, tourne autour du boss.
    Flee,
    Still,
    /// Tourne autour du boss a cette distance (px, centre a centre).
    Hug(f32),
}

#[derive(Clone, Copy, Debug)]
struct Setup {
    map: &'static str,
    /// Debut de la mesure (s), sans boss.
    start: f32,
    secs: f32,
    stance: Stance,
    /// None : horde seule ; Some(false) : boss du milieu ; Some(true) : boss final.
    boss: Option<bool>,
    /// Faux : tout ce qui n'est pas le boss est retire a chaque pas (boss seul).
    horde: bool,
    /// Vie de la horde (x) : au-dela de 1, l'arme ne manque jamais de cibles, meme une fusion.
    hp: f32,
}

#[derive(Clone, Copy, Default, Debug)]
struct Out {
    dps: f64,
    boss_dps: f64,
    kills: f64,
    /// Degats subis par seconde (robot qui fuit seulement : il est mortel, avec des PV sans fin).
    taken: f64,
    /// Tirs ennemis detruits, tirs recus, et degats de ces tirs par seconde.
    parried: f64,
    shot_hits: f64,
    shot_taken: f64,
}

/// Le boss apparait apres ce temps : la horde a eu le temps de se former autour du joueur.
const WARMUP: f32 = 20.0;

fn seeds() -> u64 {
    std::env::var("BALANCE_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(3)
}

fn content() -> Content {
    crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn id(c: &Content, w: &str) -> u16 {
    c.weapon_index(w).unwrap_or_else(|| panic!("arme inconnue {w}"))
}

fn pid(c: &Content, p: &str) -> u16 {
    c.passive_index(p).unwrap_or_else(|| panic!("objet inconnu {p}"))
}

/// Objets passifs d'une partie moyenne a l'arrivee du boss du milieu (niveau ~20).
fn mid_passives(c: &Content) -> Vec<(u16, u32)> {
    vec![(pid(c, "power_glove"), 2), (pid(c, "half_magic"), 2), (pid(c, "lamp"), 2), (pid(c, "quiver"), 1)]
}

fn boss_index(w: &World) -> Option<usize> {
    let uid = w.boss_uid.or(w.final_uid)?;
    w.horde.uid.iter().position(|&u| u == uid)
}

fn boss_hp(c: &Content, map: &str, last: bool) -> f32 {
    let m = &c.maps[map];
    let b = if last { m.final_boss.as_ref() } else { m.boss.as_ref() }.unwrap();
    b.hp.unwrap_or(c.enemies[c.enemy_index(&b.enemy).unwrap() as usize].hp)
}

fn equip(w: &mut World, weapons: &[u16], passives: &[(u16, u32)]) {
    w.weapons.clear();
    for &k in weapons {
        w.add_weapon(k);
        let max = w.content.weapons[k as usize].max_level();
        while w.weapon_level(k).is_some_and(|l| l < max) {
            w.apply_offer(Offer::UpgradeWeapon(k));
        }
    }
    for &(p, lv) in passives {
        w.apply_offer(Offer::NewPassive(p));
        for _ in 1..lv {
            w.apply_offer(Offer::UpgradePassive(p));
        }
    }
    w.recompute_stats();
}

fn orbit(w: &World, at: Vec2, d: f32) -> PlayerInput {
    let to = at - w.player.pos;
    let l = to.length().max(1e-3);
    let dir = to / l * ((l - d) / 10.0).clamp(-1.0, 1.0) + Vec2::new(-to.y, to.x) / l * 0.5;
    PlayerInput { move_dir: dir.normalize_or_zero(), ..Default::default() }
}

/// Une partie mesuree : armes au niveau donne (max si `level` vaut 0), objets passifs, situation.
fn measure(c: &Content, s: Setup, weapons: &[u16], level: u32, passives: &[(u16, u32)], seed: u64) -> Out {
    let mut w = World::new(c.clone(), "link", s.map, seed);
    // le robot subit les coups (recul, invulnerabilite) pour mesurer les degats encaisses ; sans mourir
    w.player.god = s.stance != Stance::Flee;
    w.mods.enemy_hp *= s.hp;
    w.mods.boss_hp /= s.hp;
    (w.player.base_hp, w.player.hp) = (1e9, 1e9);
    equip(&mut w, weapons, passives);
    if level > 0 {
        // niveau impose (debut de partie) : on repart de zero
        w.weapons.clear();
        for &k in weapons {
            w.add_weapon(k);
            for _ in 1..level {
                w.apply_offer(Offer::UpgradeWeapon(k));
            }
        }
        w.recompute_stats();
    }
    let start = match s.boss {
        None => s.start,
        Some(last) => {
            let m = &c.maps[s.map];
            if last { m.final_boss.as_ref() } else { m.boss.as_ref() }.unwrap().at - WARMUP
        }
    };
    w.skip_to(start);
    let (mut dmg, mut boss_dmg, mut spawn_t, mut died) = (0.0f64, 0.0f64, None::<f32>, None::<f32>);
    let mut taken = 0.0f64;
    let mut shots = (0.0f64, 0.0f64, 0.0f64);
    let mut kills = 0u32;
    let mut t = 0u32;
    loop {
        let boss = boss_index(&w);
        let input = match (s.stance, boss) {
            (Stance::Flee, _) => bot_input(&w, t),
            (Stance::Hug(d), Some(b)) => orbit(&w, w.horde.pos[b], d),
            _ => PlayerInput::default(),
        };
        let k0 = w.player.kills;
        // tir assez pres pour toucher a ce pas : la blessure vient de lui
        let at = w.player.pos - Vec2::new(0.0, 6.0);
        let near = w.shots.iter().any(|s| (s.pos - at).length() < s.radius + w.player.radius + 6.0);
        w.tick(&input);
        let counting = s.boss.is_none() || spawn_t.is_some();
        for e in w.events.drain(..) {
            match e {
                Event::EnemyHit { damage, kind, .. } => {
                    if counting {
                        dmg += damage as f64;
                    }
                    if c.enemies[kind as usize].boss {
                        boss_dmg += damage as f64;
                    }
                }
                Event::PlayerHurt { damage, .. } if counting => {
                    taken += damage as f64;
                    if near {
                        shots.1 += 1.0;
                        shots.2 += damage as f64;
                    }
                }
                Event::ShotParried { .. } if counting => shots.0 += 1.0,
                Event::BossSpawned { .. } if s.boss.is_some() && spawn_t.is_none() => spawn_t = Some(w.time),
                Event::BossDied { .. } if spawn_t.is_some() => died = Some(w.time),
                _ => {}
            }
        }
        if counting {
            kills += w.player.kills - k0;
        }
        if !s.horde {
            let mut i = 0;
            while i < w.horde.len() {
                if c.enemies[w.horde.kind[i] as usize].boss {
                    i += 1;
                } else {
                    w.horde.remove(i);
                }
            }
        }
        w.pending_levels = 0;
        w.pending_chests.clear();
        w.pending_rewards = 0;
        t += 1;
        let t0 = match s.boss {
            None => start,
            Some(_) => match spawn_t {
                Some(t0) => t0,
                None => {
                    assert!(w.time < start + WARMUP + 5.0, "{} : le boss n'apparait pas", s.map);
                    continue;
                }
            },
        };
        if died.is_some() || w.time >= t0 + s.secs {
            let span = (died.unwrap_or(w.time) - t0).max(DT_MIN) as f64;
            return Out { dps: dmg / span, boss_dps: boss_dmg / span, kills: kills as f64, taken: taken / span, parried: shots.0, shot_hits: shots.1, shot_taken: shots.2 / span };
        }
    }
}

const DT_MIN: f32 = 1.0 / 60.0;

fn average(c: &Content, s: Setup, weapons: &[u16], level: u32, passives: &[(u16, u32)]) -> Out {
    let mut sum = Out::default();
    for seed in 1..=seeds() {
        let o = measure(c, s, weapons, level, passives, seed);
        sum.dps += o.dps;
        sum.boss_dps += o.boss_dps;
        sum.kills += o.kills;
        sum.taken += o.taken;
        sum.parried += o.parried;
        sum.shot_hits += o.shot_hits;
        sum.shot_taken += o.shot_taken;
    }
    let n = seeds() as f64;
    Out {
        dps: sum.dps / n,
        boss_dps: sum.boss_dps / n,
        kills: sum.kills / n,
        taken: sum.taken / n,
        parried: sum.parried / n,
        shot_hits: sum.shot_hits / n,
        shot_taken: sum.shot_taken / n,
    }
}

/// `f` sur chaque element, en parallele (une file de travail partagee par tous les coeurs).
fn par_map<I: Sync, T: Send + Default + Clone>(items: &[I], f: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(vec![T::default(); items.len()]);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= items.len() {
                    break;
                }
                let r = f(&items[i]);
                out.lock().unwrap()[i] = r;
            });
        }
    });
    out.into_inner().unwrap()
}

/// Tableau : une ligne par jeu d'armes, une colonne par situation.
fn table(c: &Content, rows: &[(String, Vec<u16>)], cols: &[Setup], level: u32, passives: &[(u16, u32)]) -> Vec<Vec<Out>> {
    let jobs: Vec<(usize, usize)> = (0..rows.len()).flat_map(|r| (0..cols.len()).map(move |k| (r, k))).collect();
    let res = par_map(&jobs, |&(r, k)| average(c, cols[k], &rows[r].1, level, passives));
    rows.iter().enumerate().map(|(r, _)| (0..cols.len()).map(|k| res[r * cols.len() + k]).collect()).collect()
}

const STAGES: [(&str, &str, f32); 3] = [("debut", "hyrule_field", 120.0), ("milieu", "swamp", 330.0), ("fin", "pyramid", 360.0)];

fn horde_cols() -> Vec<Setup> {
    STAGES
        .iter()
        .flat_map(|&(_, map, start)| {
            [Stance::Flee, Stance::Still].map(|stance| Setup { map, start, secs: 90.0, stance, boss: None, horde: true, hp: 1.0 })
        })
        .collect()
}

fn boss_cols(map: &'static str, last: bool) -> Vec<Setup> {
    [(true, 30.0), (true, 60.0), (false, 30.0), (false, 60.0)]
        .map(|(horde, d)| Setup { map, start: 0.0, secs: 60.0, stance: Stance::Hug(d), boss: Some(last), horde, hp: 1.0 })
        .to_vec()
}

#[test]
#[ignore]
fn balance_horde() {
    let c = content();
    let rows: Vec<(String, Vec<u16>)> = c.weapon_ids.iter().enumerate().map(|(k, w)| (w.clone(), vec![k as u16])).collect();
    let res = table(&c, &rows, &horde_cols(), 0, &[]);
    println!("degats/s, chaque arme seule au maximum, sans objet (fuite | immobile), ennemis vaincus en fin de ligne");
    println!("{:18} {:>13} {:>13} {:>13}  tues debut/milieu/fin (immobile)", "", STAGES[0].0, STAGES[1].0, STAGES[2].0);
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|&a, &b| {
        (c.weapons[a].evolved, -res[a][5].dps).partial_cmp(&(c.weapons[b].evolved, -res[b][5].dps)).unwrap()
    });
    for r in order {
        let o = &res[r];
        println!(
            "{:18} {:6.0}|{:<6.0} {:6.0}|{:<6.0} {:6.0}|{:<6.0}  {:4.0} {:4.0} {:4.0}{}",
            rows[r].0, o[0].dps, o[1].dps, o[2].dps, o[3].dps, o[4].dps, o[5].dps, o[1].kills, o[3].kills, o[5].kills,
            if c.weapons[r].evolved { "  (fusion)" } else { "" }
        );
    }
}

#[test]
#[ignore]
fn balance_boss() {
    let c = content();
    for (map, last) in [("hyrule_field", false), ("swamp", false), ("ice_lake", false), ("pyramid", true)] {
        let rows: Vec<(String, Vec<u16>)> = c.weapon_ids.iter().enumerate().map(|(k, w)| (w.clone(), vec![k as u16])).collect();
        let res = table(&c, &rows, &boss_cols(map, last), 0, &[]);
        let hp = boss_hp(&c, map, last);
        println!("\n{map}, boss {} ({hp:.0} PV) : degats/s AU BOSS, chaque arme seule au maximum, sans objet", if last { "final" } else { "du milieu" });
        println!("{:18} {:>9} {:>9} {:>9} {:>9}  {:>9}", "", "horde 30", "horde 60", "seul 30", "seul 60", "detourne");
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by(|&a, &b| res[b][0].boss_dps.total_cmp(&res[a][0].boss_dps));
        for r in order {
            let o = &res[r];
            let lost = if o[2].boss_dps > 0.0 { 100.0 * (1.0 - o[0].boss_dps / o[2].boss_dps) } else { 0.0 };
            println!(
                "{:18} {:9.0} {:9.0} {:9.0} {:9.0}  {:8.0} %{}",
                rows[r].0, o[0].boss_dps, o[1].boss_dps, o[2].boss_dps, o[3].boss_dps, lost,
                if c.weapons[r].evolved { "  (fusion)" } else { "" }
            );
        }
    }
}

#[test]
#[ignore]
fn balance_builds() {
    let c = content();
    let build = |name: &str, ws: &[&str]| (name.to_string(), ws.iter().map(|w| id(&c, w)).collect::<Vec<_>>());
    let rows = vec![
        build("zone", &["bombs", "hammer", "magic_powder", "roc_feather", "ice_rod", "sword"]),
        build("cible unique", &["bow", "boomerang", "fire_rod", "hookshot", "slingshot", "sword"]),
        build("auras", &["magic_powder", "lantern", "gust_jar", "byrna", "bees", "sword"]),
        build("zone (fusions)", &["super_bomb", "quake", "witch_powder", "roc_cape", "ether", "combat_sword"]),
        build("cible (fusions)", &["silver_bow", "magic_boomerang", "longshot", "hyper_slingshot", "great_flight", "combat_sword"]),
        build("auras (fusions)", &["witch_powder", "blue_lantern", "vaati_jar", "fairy_ring", "golden_bees", "combat_sword"]),
    ];
    let passives = mid_passives(&c);
    for (map, last) in [("hyrule_field", false), ("swamp", false), ("ice_lake", false), ("pyramid", true)] {
        let hp = boss_hp(&c, map, last);
        let mut cols = boss_cols(map, last);
        cols.push(Setup { map, start: 0.0, secs: 60.0, stance: Stance::Flee, boss: Some(last), horde: true, hp: 1.0 });
        let res = table(&c, &rows, &cols, 0, &passives);
        println!("\n{map}, boss {} ({hp:.0} PV), objets moyens : degats/s au boss -> temps pour l'abattre", if last { "final" } else { "du milieu" });
        println!("{:16} {:>13} {:>13} {:>13} {:>13} {:>13}", "", "horde 30", "horde 60", "seul 30", "seul 60", "robot");
        for (r, (name, _)) in rows.iter().enumerate() {
            let cell = |o: &Out| format!("{:5.0} {:5.0}s", o.boss_dps, (hp as f64 / o.boss_dps.max(1.0)).min(9999.0));
            let o = &res[r];
            println!("{name:16} {:>13} {:>13} {:>13} {:>13} {:>13}", cell(&o[0]), cell(&o[1]), cell(&o[2]), cell(&o[3]), cell(&o[4]));
        }
    }
}

/// Une variante de l'epee : degats de base, bonus de degats des niveaux 2, 4 et 5, recharge de base.
fn sword_variant(c: &Content, base: f32, lv: [f32; 3], cooldown: f32) -> Content {
    let mut c = c.clone();
    let k = id(&c, "sword") as usize;
    let def = &mut c.weapons[k];
    def.base.damage = base;
    def.base.cooldown = cooldown;
    let mut n = 0;
    for level in def.levels.iter_mut() {
        for m in level.iter_mut() {
            if let Mod::Damage(d) = m {
                *d = lv[n.min(2)];
                n += 1;
            }
        }
    }
    assert_eq!(n, 3, "l'epee devait avoir 3 bonus de degats");
    c
}

#[test]
#[ignore]
fn balance_sword() {
    let c = content();
    let sword = id(&c, "sword");
    let variants: Vec<(String, Content)> = [
        ("actuelle 9 (+3 +3 +4) 0,70 s", 9.0, [3.0, 3.0, 4.0], 0.7),
        ("E 11 (+3 +3 +4) 0,70 s", 11.0, [3.0, 3.0, 4.0], 0.7),
        ("F 12 (+3 +3 +4) 0,65 s", 12.0, [3.0, 3.0, 4.0], 0.65),
        ("G 13 (+3 +4 +4) 0,65 s", 13.0, [3.0, 4.0, 4.0], 0.65),
        ("C 13 (+5 +6 +7) 0,65 s", 13.0, [5.0, 6.0, 7.0], 0.65),
        ("D 14 (+6 +7 +8) 0,60 s", 14.0, [6.0, 7.0, 8.0], 0.6),
    ]
    .into_iter()
    .map(|(n, b, lv, cd)| (n.to_string(), sword_variant(&c, b, lv, cd)))
    .collect();
    let early = Setup { map: "hyrule_field", start: 30.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true, hp: 1.0 };
    let early_flee = Setup { stance: Stance::Flee, ..early };
    let mut cols = horde_cols();
    cols.push(Setup { map: "hyrule_field", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true, hp: 1.0 });
    cols.push(Setup { map: "swamp", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true, hp: 1.0 });
    // reference : les autres armes de base, memes situations
    let refs = ["bow", "boomerang", "fire_rod", "ice_rod", "hammer", "magic_powder", "hookshot", "bombs", "slingshot", "flute"];
    let ref_rows: Vec<(String, Vec<u16>)> = refs.iter().map(|w| (w.to_string(), vec![id(&c, w)])).collect();
    let ref_max = table(&c, &ref_rows, &cols, 0, &[]);
    let ref_l1 = table(&c, &ref_rows, &[early, early_flee], 1, &[]);
    let jobs: Vec<usize> = (0..variants.len()).collect();
    let var_max = par_map(&jobs, |&v| cols.iter().map(|s| average(&variants[v].1, *s, &[sword], 0, &[])).collect::<Vec<_>>());
    let var_l1 = par_map(&jobs, |&v| [early, early_flee].iter().map(|s| average(&variants[v].1, *s, &[sword], 1, &[])).collect::<Vec<_>>());
    println!("degats/s : niveau 1 au debut (immobile|fuite), niveau max sur 3 stages (fuite|immobile), au boss colle (hinox, lanmola)");
    println!("{:30} {:>13} {:>13} {:>13} {:>13} {:>7} {:>7}", "", "niv.1 debut", "debut", "milieu", "fin", "hinox", "lanmola");
    let line = |name: &str, l1: &[Out], m: &[Out]| {
        println!(
            "{:30} {:6.0}|{:<6.0} {:6.0}|{:<6.0} {:6.0}|{:<6.0} {:6.0}|{:<6.0} {:7.0} {:7.0}",
            name, l1[0].dps, l1[1].dps, m[0].dps, m[1].dps, m[2].dps, m[3].dps, m[4].dps, m[5].dps, m[6].boss_dps, m[7].boss_dps
        );
    };
    for (v, (name, _)) in variants.iter().enumerate() {
        line(name, &var_l1[v], &var_max[v]);
    }
    println!();
    for (r, (name, _)) in ref_rows.iter().enumerate() {
        line(name, &ref_l1[r], &ref_max[r]);
    }
    // Epee de combat (fusion) : ses degats doivent rester au-dessus de ceux de l'epee au maximum
    let combat = id(&c, "combat_sword");
    let evo_cols = vec![cols[4], cols[5], cols[6], cols[7], Setup { map: "ice_lake", ..cols[7] }];
    let evo: Vec<(String, Content)> = [20.0f32, 24.0, 26.0, 28.0]
        .into_iter()
        .map(|d| {
            let mut v = c.clone();
            v.weapons[combat as usize].base.damage = d;
            (format!("epee de combat {d}"), v)
        })
        .collect();
    let jobs: Vec<usize> = (0..evo.len()).collect();
    let res = par_map(&jobs, |&v| evo_cols.iter().map(|s| average(&evo[v].1, *s, &[combat], 0, &[])).collect::<Vec<_>>());
    let others = ["master_sword", "super_bomb", "great_somaria", "silver_bow", "witch_powder", "longshot"];
    let other_rows: Vec<(String, Vec<u16>)> = others.iter().map(|w| (w.to_string(), vec![id(&c, w)])).collect();
    let other = table(&c, &other_rows, &evo_cols, 0, &[]);
    println!("
fusions : fin (fuite|immobile), au boss colle (hinox, lanmola, vitreous)");
    let line2 = |name: &str, m: &[Out]| println!("{:30} {:6.0}|{:<6.0} {:7.0} {:7.0} {:7.0}", name, m[0].dps, m[1].dps, m[2].boss_dps, m[3].boss_dps, m[4].boss_dps);
    for (v, (name, _)) in evo.iter().enumerate() {
        line2(name, &res[v]);
    }
    for (r, (name, _)) in other_rows.iter().enumerate() {
        line2(name, &other[r]);
    }
}

/// Boomerangs lances dans la direction de marche : variantes (degats, zone de touche, duree de l'aller,
/// ecart de l'eventail) pour compenser les lancers perdus quand le joueur fuit.
#[test]
#[ignore]
fn balance_boomerang() {
    let c = content();
    let ids = [id(&c, "boomerang"), id(&c, "magic_boomerang")];
    let variant = |dmg: f32, area: f32, dur: f32, arc: f32| {
        let mut v = c.clone();
        for &k in &ids {
            let d = &mut v.weapons[k as usize];
            d.base.damage *= dmg;
            d.base.area *= area;
            d.base.duration *= dur;
            d.arc = arc;
            for m in d.levels.iter_mut().flatten() {
                if let Mod::Damage(x) = m {
                    *x *= dmg;
                }
            }
        }
        v
    };
    // reference : le boomerang d'avant 1.0.4, qui visait les ennemis proches
    let mut before = c.clone();
    for (k, dmg, area, dur, lv) in [(ids[0], 8.0, 6.0, 0.45, [3.0, 5.0]), (ids[1], 20.0, 8.0, 0.6, [0.0, 0.0])] {
        let d = &mut before.weapons[k as usize];
        (d.forward, d.base.damage, d.base.area, d.base.duration) = (false, dmg, area, dur);
        for (m, x) in d.levels.iter_mut().flatten().filter(|m| matches!(m, Mod::Damage(_))).zip(lv) {
            *m = Mod::Damage(x);
        }
    }
    let mut variants: Vec<(String, Content)> = vec![("avant : vise les ennemis".into(), before)];
    variants.extend(
        [("actuel", 1.0, 1.0, 1.0, 50.0), ("actuel + degats x1,15", 1.15, 1.0, 1.0, 50.0), ("actuel, eventail 35", 1.0, 1.0, 1.0, 35.0)]
            .into_iter()
            .map(|(n, d, a, t, arc)| (n.to_string(), variant(d, a, t, arc))),
    );
    let cols = [
        Setup { map: "swamp", start: 330.0, secs: 90.0, stance: Stance::Flee, boss: None, horde: true, hp: 1.0 },
        Setup { map: "swamp", start: 330.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true, hp: 1.0 },
        Setup { map: "pyramid", start: 360.0, secs: 90.0, stance: Stance::Flee, boss: None, horde: true, hp: 1.0 },
        Setup { map: "pyramid", start: 360.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true, hp: 1.0 },
        Setup { map: "swamp", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true, hp: 1.0 },
    ];
    let jobs: Vec<(usize, usize)> = (0..variants.len()).flat_map(|v| (0..2).map(move |w| (v, w))).collect();
    let res = par_map(&jobs, |&(v, w)| cols.iter().map(|s| average(&variants[v].1, *s, &[ids[w]], 0, &[])).collect::<Vec<_>>());
    println!("degats/s : milieu (fuite|immobile), fin (fuite|immobile), boss lanmola colle");
    for (w, name) in ["boomerang", "boomerang magique"].iter().enumerate() {
        println!("\n{name}");
        for (v, (vn, _)) in variants.iter().enumerate() {
            let o = &res[v * 2 + w];
            println!("{vn:26} {:6.0}|{:<6.0} {:6.0}|{:<6.0} {:6.0}", o[0].dps, o[1].dps, o[2].dps, o[3].dps, o[4].boss_dps);
        }
    }
}

/// Multiplie tous les degats d'une arme : base, bonus des niveaux, flammes au sol, brulure.
fn scale_damage(c: &mut Content, k: usize, m: f32) {
    let d = &mut c.weapons[k];
    d.base.damage *= m;
    for x in d.levels.iter_mut().flatten() {
        if let Mod::Damage(v) = x {
            *v *= m;
        }
    }
    if let Some(z) = d.zone.as_mut() {
        z.dps *= m;
    }
    if let Some(sim::defs::StatusDef::Burn { dps, .. }) = d.status.as_mut() {
        *dps *= m;
    }
}

/// Puissance d'une arme : au-dessus de 1, degats seuls ; en dessous, degats x m^0,75 et recharge
/// / m^0,25 (les armes de zone tuent la horde meme avec peu de degats : il faut aussi tirer un peu moins).
fn scale_power(c: &mut Content, k: usize, m: f32) {
    if m >= 1.0 {
        scale_damage(c, k, m);
    } else {
        scale_damage(c, k, m.powf(0.75));
        c.weapons[k].base.cooldown /= m.powf(0.25);
    }
}

/// Situations du bilan d'une arme, toutes jouees par le robot qui fuit (mortel, PV sans fin) :
/// debut (niveau 1, sans objet), milieu et fin (niveau max, objets moyens), boss du marais et boss final.
fn arena_cols() -> [(Setup, u32, bool); 5] {
    let h = |map, start, hp| Setup { map, start, secs: 90.0, stance: Stance::Flee, boss: None, horde: true, hp };
    let b = |map, last, secs| Setup { map, start: 0.0, secs, stance: Stance::Flee, boss: Some(last), horde: true, hp: 1.0 };
    [
        (h("hyrule_field", 30.0, 1.0), 1, false),
        (h("swamp", 330.0, 2.0), 0, true),
        (h("pyramid", 360.0, 2.0), 0, true),
        (b("swamp", false, 60.0), 0, true),
        (b("pyramid", true, 90.0), 0, true),
    ]
}

/// Les 8 mesures d'un bilan : ennemis vaincus et securite (1 / (degats subis/s + 1)) au debut, au
/// milieu et a la fin, puis vitesse d'abattage des deux boss.
fn arena_metrics(o: &[Out]) -> [f64; 8] {
    let safe = |o: &Out| 1.0 / (o.taken + 1.0);
    [o[0].kills, safe(&o[0]), o[1].kills, safe(&o[1]), o[2].kills, safe(&o[2]), o[3].boss_dps, o[4].boss_dps]
}

/// Note globale : moyenne geometrique des mesures rapportees a la mediane des armes de base (1 = arme
/// de base mediane). Les fusions arrivent tard : leur debut (niveau 1) ne compte pas.
fn arena_score(m: &[f64; 8], med: &[f64; 8], fusion: bool) -> f64 {
    let from = if fusion { 2 } else { 0 };
    let logs: Vec<f64> = (from..8).map(|i| (m[i].max(1e-6) / med[i]).ln()).collect();
    (logs.iter().sum::<f64>() / logs.len() as f64).exp()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// Bilan complet de chaque arme, puis calibrage (1.5.0 : deux reglages par arme, passe apres passe, secante en
/// log). Puissance : chaque arme de base vaut la mediane des armes de base, chaque fusion `BALANCE_FUSION` fois
/// (1,6 par defaut) et l'Epee de legende une fois et demie une fusion. Boss (`WeaponDef::boss`, jamais sous 1) :
/// au moins la moitie de la mediane des armes de base, et une fusion bat toujours nettement son arme d'origine.
/// `BALANCE_PASSES` (4 par defaut), `BALANCE_START` (reprise). A la fin : lignes `MULT arme x` et `BOSS arme x`.
#[test]
#[ignore]
fn balance_arena() {
    let c = content();
    let n = c.weapons.len();
    let cols = arena_cols();
    let passives = mid_passives(&c);
    let master = id(&c, "master_sword") as usize;
    let env = |k: &str, d: f64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let passes = env("BALANCE_PASSES", 4.0) as usize;
    let fusion_target = env("BALANCE_FUSION", 1.6);
    // arme d'origine de chaque fusion
    let from: Vec<Option<usize>> = (0..n).map(|k| (0..n).find(|&b| c.weapons[b].recipes().any(|e| e.into == c.weapon_ids[k]))).collect();
    let mut mult = vec![1.0f64; n];
    let mut boss = vec![1.0f64; n];
    // reprise : lignes d'un calibrage precedent
    if let Ok(f) = std::env::var("BALANCE_START") {
        for l in std::fs::read_to_string(f).unwrap().lines() {
            match l.split_whitespace().collect::<Vec<_>>()[..] {
                ["MULT", w, x] => mult[id(&c, w) as usize] = x.parse().unwrap(),
                ["BOSS", w, x] => boss[id(&c, w) as usize] = x.parse().unwrap(),
                _ => {}
            }
        }
    }
    let mut last: Vec<Option<(f64, f64)>> = vec![None; n];
    let mut elast = vec![0.6f64; n];
    let mut med = [1.0f64; 8];
    for pass in 0..passes {
        let mut cc = c.clone();
        for k in 0..n {
            scale_power(&mut cc, k, mult[k] as f32);
            cc.weapons[k].boss *= boss[k] as f32;
        }
        let jobs: Vec<(usize, usize)> = (0..n).flat_map(|k| (0..cols.len()).map(move |j| (k, j))).collect();
        let res = par_map(&jobs, |&(k, j)| {
            let (s, level, items) = cols[j];
            if j == 0 && cc.weapons[k].evolved {
                return Out::default();
            }
            average(&cc, s, &[k as u16], level, if items { &passives } else { &[] })
        });
        let metrics: Vec<[f64; 8]> = (0..n).map(|k| arena_metrics(&res[k * cols.len()..(k + 1) * cols.len()])).collect();
        if pass == 0 {
            for (i, x) in med.iter_mut().enumerate() {
                *x = median((0..n).filter(|&k| !c.weapons[k].evolved).map(|k| metrics[k][i]).collect());
            }
        }
        let score: Vec<f64> = (0..n).map(|k| arena_score(&metrics[k], &med, c.weapons[k].evolved)).collect();
        let on_boss: Vec<f64> = metrics.iter().map(|m| (m[6].max(1e-6) / med[6] * m[7].max(1e-6) / med[7]).sqrt()).collect();
        let target = |k: usize| if k == master { 1.5 * fusion_target } else if c.weapons[k].evolved { fusion_target } else { 1.0 };
        println!("\npasse {} : vaincus et degats subis/s (debut, milieu, fin), secondes pour abattre les boss, boss / arme de base, note / cible", pass + 1);
        println!("{:18} {:>5} {:>5} {:>17} {:>17} {:>17} {:>8} {:>11} {:>11}", "", "mult", "boss", "debut", "milieu", "fin", "deg./s", "boss marais", "boss final");
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| (c.weapons[a].evolved, -score[a]).partial_cmp(&(c.weapons[b].evolved, -score[b])).unwrap());
        let hp = [boss_hp(&c, "swamp", false) as f64, boss_hp(&c, "pyramid", true) as f64];
        for &k in &order {
            let o = &res[k * cols.len()..(k + 1) * cols.len()];
            let cell = |o: &Out| format!("{:5.0} {:5.1}/s", o.kills, o.taken);
            println!(
                "{:18} {:5.2} {:5.2} {:>17} {:>17} {:>17} {:8.0} {:>10.0}s {:>10.0}s {:5.2}  {:5.2} / {:.2}",
                c.weapon_ids[k], mult[k], boss[k], if c.weapons[k].evolved { "-".into() } else { cell(&o[0]) }, cell(&o[1]), cell(&o[2]), o[2].dps,
                hp[0] / o[3].boss_dps.max(1.0), hp[1] / o[4].boss_dps.max(1.0), on_boss[k], score[k], target(k)
            );
        }
        if pass + 1 == passes {
            break;
        }
        for k in 0..n {
            let floor = from[k].map_or(0.5, |b| (on_boss[b] * 1.4).max(1.1)) * if k == master { 1.5 } else { 1.0 };
            let up = (floor / on_boss[k]).powf(0.8).clamp(0.6, 1.8);
            let old = boss[k];
            boss[k] = (boss[k] * up).clamp(1.0, 3.0);
            // la note bouge avec ce reglage (2 mesures sur 8, ou sur 6) : compte dans l'erreur
            let shift = (boss[k] / old).ln() * if c.weapons[k].evolved { 2.0 / 6.0 } else { 2.0 / 8.0 };
            let (m, s) = (mult[k], score[k]);
            if let Some((m0, s0)) = last[k] {
                let dm = (m / m0).ln();
                if dm.abs() > 0.05 {
                    elast[k] = ((s / s0).ln() / dm).clamp(0.25, 1.2);
                }
            }
            last[k] = Some((m, s * shift.exp()));
            let err = (target(k) / s).ln() - shift;
            if err.abs() > 0.03 {
                mult[k] = (m * (err / elast[k]).clamp(-0.5, 0.5).exp()).clamp(0.15, 4.0);
            }
        }
    }
    println!();
    for k in 0..n {
        println!("MULT {} {:.3}\nBOSS {} {:.3}", c.weapon_ids[k], mult[k], c.weapon_ids[k], boss[k]);
    }
}

/// 1.5.0 : tirs ennemis detruits et recus avec chaque arme seule (max, objets moyens), sur les stages a tireurs.
#[test]
#[ignore]
fn balance_shots() {
    let c = content();
    let maps = [("hyrule_field", 330.0), ("hyrule_castle", 330.0), ("death_mountain", 330.0), ("swamp", 330.0), ("pyramid", 360.0)];
    let cols: Vec<Setup> = maps.iter().map(|&(map, start)| Setup { map, start, secs: 90.0, stance: Stance::Flee, boss: None, horde: true, hp: 1.0 }).collect();
    let rows: Vec<(String, Vec<u16>)> =
        ["bow", "silver_bow", "slingshot", "hyper_slingshot", "sword", "fire_rod", "hammer", "magic_powder"].iter().map(|w| (w.to_string(), vec![id(&c, w)])).collect();
    let res = table(&c, &rows, &cols, 0, &mid_passives(&c));
    println!("par minute : tirs detruits, tirs recus ; degats subis/s : tirs, total");
    for (r, o) in rows.iter().zip(&res) {
        let m = |f: fn(&Out) -> f64| o.iter().map(f).sum::<f64>() / o.len() as f64;
        println!("{:18} {:6.1} {:6.2}   {:5.2} {:5.2}", r.0, m(|o| o.parried) / 1.5, m(|o| o.shot_hits) / 1.5, m(|o| o.shot_taken), m(|o| o.taken));
    }
}

/// 1.5.0 : classement des armes (max, objets moyens, robot qui fuit) : degats/s dans la foule (marais et pyramide) et
/// au boss (du marais et final), en pourcentage de l'arme de base mediane. `BALANCE_SEEDS=8` conseille.
/// `BALANCE_ONLY=bow,din_fire` : ces armes seulement (pourcentages alors sans objet, lire les valeurs).
#[test]
#[ignore]
fn balance_ranking() {
    let c = content();
    let only = std::env::var("BALANCE_ONLY").unwrap_or_default();
    let rows: Vec<(String, Vec<u16>)> =
        c.weapon_ids.iter().enumerate().filter(|(_, w)| only.is_empty() || only.split(',').any(|o| o == *w)).map(|(k, w)| (w.clone(), vec![k as u16])).collect();
    let n = rows.len();
    let evolved = |r: usize| c.weapons[rows[r].1[0] as usize].evolved;
    let cols: Vec<Setup> = arena_cols()[1..].iter().map(|x| x.0).collect();
    let res = table(&c, &rows, &cols, 0, &mid_passives(&c));
    // moyenne geometrique des deux stages : aucun ne pese plus que l'autre
    let mean = |a: f64, b: f64| (a.max(1.0) * b.max(1.0)).sqrt();
    let v: Vec<[f64; 4]> = res
        .iter()
        .map(|o| [mean(o[0].dps, o[1].dps), mean(o[0].kills, o[1].kills) / 1.5, mean(o[2].boss_dps, o[3].boss_dps), (o[0].taken + o[1].taken) / 2.0])
        .collect();
    let med: Vec<f64> = (0..4).map(|j| median((0..n).filter(|&k| !evolved(k)).map(|k| v[k][j]).collect())).collect();
    for fusion in [false, true] {
        println!("\n{}", if fusion { "fusions" } else { "armes de base" });
        println!("{:18} {:>14} {:>16} {:>14} {:>10} {:>8}", "", "foule deg./s", "vaincus/min", "boss deg./s", "subis/s", "global");
        let global = |k: usize| (v[k][1] / med[1] * v[k][2] / med[2]).sqrt();
        let mut order: Vec<usize> = (0..n).filter(|&k| evolved(k) == fusion).collect();
        order.sort_by(|&a, &b| global(b).total_cmp(&global(a)));
        for k in order {
            let p = |j: usize| format!("{:.0} {:4.0} %", v[k][j], 100.0 * v[k][j] / med[j]);
            println!("{:18} {:>14} {:>16} {:>14} {:>10.1} {:>6.0} %", rows[k].0, p(0), p(1), p(2), v[k][3], 100.0 * global(k));
        }
    }
}

/// Partie complete jouee par le robot (ameliorations au hasard), avec des fees sans fin : chutes sur tout
/// le stage, +5 si le boss final n'est pas vaincu a temps. Defense, attaque et progression y comptent.
fn run_falls(c: &Content, ch: &str, map: &str, seed: u64) -> f64 {
    let r = crate::soak::play_with(c, ch, map, seed, 11.0, |w| w.mods.revives = u32::MAX);
    r.falls as f64 + if r.won { 0.0 } else { 5.0 }
}

fn env_list(key: &str, default: &str) -> Vec<String> {
    std::env::var(key).unwrap_or_else(|_| default.into()).split(',').map(str::to_string).collect()
}

/// Personnages mesures sur des parties completes, memes graines pour tous (ecarts apparies) : chutes
/// moyennes par stage, puis ecart a la reference (premiere ligne) en log(1 + chutes), moyenne des stages,
/// et son erreur type (-0,10 : environ 10 % de chutes en moins).
fn char_table(rows: &[(String, Content, String)], maps: &[String], runs: u64) -> Vec<f64> {
    let jobs: Vec<(usize, usize, u64)> =
        (0..rows.len()).flat_map(|r| (0..maps.len()).flat_map(move |m| (1..=runs).map(move |s| (r, m, s)))).collect();
    let res = par_map(&jobs, |&(r, m, s)| run_falls(&rows[r].1, &rows[r].2, &maps[m], s));
    let per = (maps.len() as u64 * runs) as usize;
    print!("{:28}", "");
    for m in maps {
        print!(" {m:>13}");
    }
    println!(" {:>9} {:>11}", "moyenne", "ecart");
    let mut deltas = vec![];
    for (r, (name, _, _)) in rows.iter().enumerate() {
        let v = &res[r * per..(r + 1) * per];
        print!("{name:28}");
        for m in 0..maps.len() {
            print!(" {:13.1}", v[m * runs as usize..(m + 1) * runs as usize].iter().sum::<f64>() / runs as f64);
        }
        let d: Vec<f64> = v.iter().zip(&res[..per]).map(|(a, b)| a.ln_1p() - b.ln_1p()).collect();
        let mean = d.iter().sum::<f64>() / per as f64;
        let se = (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (per as f64 * (per as f64 - 1.0).max(1.0))).sqrt();
        println!(" {:9.1} {:+6.3} +-{:<5.3}", v.iter().sum::<f64>() / per as f64, mean, se);
        deltas.push(mean);
    }
    deltas
}

/// Valeur de chaque caracteristique de personnage : Link sans bonus, puis un bonus (ou un defaut) a la
/// fois, sur des parties completes. `BALANCE_MAPS` (stages), `BALANCE_RUNS` (graines par stage).
#[test]
#[ignore]
fn balance_stats() {
    use sim::defs::Stat;
    let c = content();
    let maps = env_list("BALANCE_MAPS", "desert,swamp,pyramid");
    let runs: u64 = std::env::var("BALANCE_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(16);
    let mut base = c.clone();
    base.characters.get_mut("link").unwrap().stats.clear();
    let var = |name: &str, f: &dyn Fn(&mut sim::defs::CharacterDef)| {
        let mut v = base.clone();
        f(v.characters.get_mut("link").unwrap());
        (name.to_string(), v, "link".to_string())
    };
    let stat = |s: Stat, x: f32| move |ch: &mut sim::defs::CharacterDef| ch.stats.push((s, x));
    let mut rows = vec![var("Link neutre (60 PV, 86, 1,8 s)", &|_| {})];
    rows.push(var("PV +10", &|ch| ch.max_hp += 10.0));
    rows.push(var("PV -20", &|ch| ch.max_hp -= 20.0));
    rows.push(var("vitesse +6", &|ch| ch.speed += 6.0));
    rows.push(var("vitesse -6", &|ch| ch.speed -= 6.0));
    rows.push(var("aimant +6", &|ch| ch.magnet += 6.0));
    rows.push(var("PV +30", &|ch| ch.max_hp += 30.0));
    rows.push(var("dash recharge -0,3 s", &|ch| ch.dash.cooldown -= 0.3));
    rows.push(var("dash vitesse +40", &|ch| ch.dash.speed += 40.0));
    rows.push(var("rayon -1", &|ch| ch.radius -= 1.0));
    for (s, x) in [
        (Stat::Might, 0.15), (Stat::Might, -0.1), (Stat::Area, 0.15), (Stat::Area, -0.1), (Stat::Cooldown, -0.1),
        (Stat::Cooldown, 0.1), (Stat::Amount, 1.0), (Stat::Duration, 0.15), (Stat::Speed, 0.15), (Stat::MoveSpeed, 0.08),
        (Stat::MoveSpeed, -0.08), (Stat::Armor, 1.0), (Stat::Armor, 2.0), (Stat::Magnet, 0.3), (Stat::DashCooldown, -0.15),
        (Stat::DashCooldown, 0.2), (Stat::Regen, 0.15), (Stat::Luck, 0.2), (Stat::Luck, -0.1), (Stat::Growth, 0.1),
        (Stat::Growth, -0.1),
    ] {
        rows.push(var(&format!("{s:?} {x:+}"), &stat(s, x)));
    }
    for w in ["bombs", "magic_powder", "fire_rod", "bow", "boomerang", "ice_rod", "hookshot", "hammer", "cane_of_somaria", "byrna", "bees", "flute", "ocarina", "slingshot", "lantern", "gust_jar", "din_fire", "roc_feather"] {
        if c.weapon_index(w).is_some() {
            rows.push(var(&format!("arme {w}"), &|ch| ch.weapon = w.to_string()));
        }
    }
    println!("chutes par partie (fees sans fin ; +5 sans victoire), {runs} parties par stage");
    char_table(&rows, &maps, runs);
}

/// Vrais personnages sur des parties completes (memes mesures que `balance_stats`) : `BALANCE_CHARS`
/// (identifiants separes par des virgules), le premier sert de reference.
#[test]
#[ignore]
fn balance_chars() {
    let c = content();
    let maps = env_list("BALANCE_MAPS", "desert,swamp,pyramid");
    let runs: u64 = std::env::var("BALANCE_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    let rows: Vec<(String, Content, String)> =
        env_list("BALANCE_CHARS", "link").into_iter().map(|ch| (ch.clone(), c.clone(), ch)).collect();
    println!("chutes par partie (fees sans fin ; +5 sans victoire), {runs} parties par stage");
    char_table(&rows, &maps, runs);
}

/// Reliques legendaires : Link neutre, puis Link neutre avec chacune (memes mesures que `balance_stats`).
#[test]
#[ignore]
fn balance_relics() {
    let c = content();
    let meta = crate::meta::Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let maps = env_list("BALANCE_MAPS", "desert,swamp,pyramid");
    let runs: u64 = std::env::var("BALANCE_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    let mut base = c.clone();
    base.characters.get_mut("link").unwrap().stats.clear();
    let mut rows = vec![("Link neutre".to_string(), base.clone(), "link".to_string())];
    for r in meta.relics.iter().filter(|r| crate::meta::relic_tier(r) == 0) {
        let mut v = base.clone();
        v.characters.get_mut("link").unwrap().stats.extend(r.stats.iter().copied());
        rows.push((r.id.clone(), v, "link".to_string()));
    }
    println!("chutes par partie (fees sans fin ; +5 sans victoire), {runs} parties par stage");
    char_table(&rows, &maps, runs);
}

/// 1.4.0 : valeur de chaque statistique de personnage sur trois plans, Link neutre (sans bonus) pour
/// reference, memes graines pour tous : survie (chutes, fees sans fin), horde (ennemis vaincus), boss (temps
/// pour les abattre) et niveau atteint. Ecrit `BALANCE_OUT` (CSV, lu par research/tools/char_dna.py) :
/// ecarts moyens en log (negatif = mieux pour les chutes et le temps des boss) et leur erreur type.
#[test]
#[ignore]
fn balance_stats3() {
    use sim::defs::Stat;
    let c = content();
    let maps = env_list("BALANCE_MAPS", "desert,swamp,pyramid");
    let runs: u64 = std::env::var("BALANCE_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let mut base = c.clone();
    {
        let l = base.characters.get_mut("link").unwrap();
        l.stats.clear();
    }
    let mut rows: Vec<(String, Content)> = vec![("Neutral 0".into(), base.clone())];
    for (s, x) in [
        (Stat::Might, 0.15), (Stat::Might, -0.15), (Stat::Area, 0.2), (Stat::Area, -0.2), (Stat::Cooldown, -0.12),
        (Stat::Cooldown, 0.12), (Stat::Duration, 0.25), (Stat::Duration, -0.25), (Stat::Speed, 0.25), (Stat::Speed, -0.25),
        (Stat::MoveSpeed, 0.12), (Stat::MoveSpeed, -0.12), (Stat::MaxHp, 20.0), (Stat::MaxHp, -20.0), (Stat::Armor, 3.0),
        (Stat::Armor, -3.0), (Stat::Magnet, 0.4), (Stat::Magnet, -0.4), (Stat::DashCooldown, -0.3), (Stat::DashCooldown, 0.3),
        (Stat::Regen, 0.2), (Stat::Luck, 0.3), (Stat::Luck, -0.3), (Stat::Growth, 0.15), (Stat::Growth, -0.15),
    ] {
        let mut v = base.clone();
        v.characters.get_mut("link").unwrap().stats.push((s, x));
        rows.push((format!("{s:?} {x}"), v));
    }
    // 1.4.1 : BALANCE_ROWS="Amount:1;Might:0.15" remplace les lignes (une ligne : stats separees par des
    // virgules) ; BALANCE_RELICS=1 ajoute chaque relique entiere (« relic <id> »)
    if let Ok(spec) = std::env::var("BALANCE_ROWS") {
        rows.truncate(1);
        for row in spec.split(';').filter(|r| !r.is_empty()) {
            let mut v = base.clone();
            for part in row.split(',') {
                let (s, x) = part.split_once(':').expect("Stat:valeur");
                let s: Stat = ron::from_str(s.trim()).expect("statistique");
                v.characters.get_mut("link").unwrap().stats.push((s, x.trim().parse().expect("valeur")));
            }
            rows.push((format!("row {}", row.replace(' ', "")), v));
        }
    }
    if std::env::var("BALANCE_RELICS").is_ok() {
        let meta = crate::meta::Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        for r in meta.relics.iter().filter(|r| !r.stats.is_empty()) {
            let mut v = base.clone();
            v.characters.get_mut("link").unwrap().stats.extend(r.stats.iter().copied());
            rows.push((format!("relic {}", r.id), v));
        }
    }
    let jobs: Vec<(usize, usize, u64)> =
        (0..rows.len()).flat_map(|r| (0..maps.len()).flat_map(move |m| (1..=runs).map(move |s| (r, m, s)))).collect();
    let res: Vec<(f64, f64, f64, f64)> = par_map(&jobs, |&(r, m, s)| {
        let run = crate::soak::play_with(&rows[r].1, "link", &maps[m], s, 11.0, |w| w.mods.revives = u32::MAX);
        let boss = if run.bosses > 0 { run.boss_time as f64 / run.bosses as f64 } else { 120.0 };
        (run.falls as f64 + if run.won { 0.0 } else { 5.0 }, run.kills as f64, boss, run.level as f64)
    });
    let per = (maps.len() as u64 * runs) as usize;
    let stat = |d: Vec<f64>| {
        let n = d.len() as f64;
        let mean = d.iter().sum::<f64>() / n;
        (mean, (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n * (n - 1.0).max(1.0))).sqrt())
    };
    let mut csv = String::from("name,stat,value,falls,falls_se,kills,kills_se,boss,boss_se,level\n");
    println!("{:16} {:>16} {:>16} {:>16} {:>7}", "", "chutes (log)", "ennemis (log)", "boss (log s)", "niveau");
    for (r, (name, _)) in rows.iter().enumerate() {
        let v = &res[r * per..(r + 1) * per];
        let b = &res[..per];
        let (f, fse) = stat(v.iter().zip(b).map(|(a, b)| a.0.ln_1p() - b.0.ln_1p()).collect());
        let (k, kse) = stat(v.iter().zip(b).map(|(a, b)| a.1.max(1.0).ln() - b.1.max(1.0).ln()).collect());
        let (t, tse) = stat(v.iter().zip(b).map(|(a, b)| a.2.max(1.0).ln() - b.2.max(1.0).ln()).collect());
        let lv = v.iter().zip(b).map(|(a, b)| a.3 - b.3).sum::<f64>() / per as f64;
        println!("{name:16} {f:+7.3} +-{fse:5.3} {k:+7.3} +-{kse:5.3} {t:+7.3} +-{tse:5.3} {lv:+7.2}");
        let (s, x) = name.split_once(' ').unwrap();
        csv += &format!("{name},{s},{x},{f},{fse},{k},{kse},{t},{tse},{lv}\n");
    }
    if let Ok(p) = std::env::var("BALANCE_OUT") {
        std::fs::write(p, csv).unwrap();
    }
}

/// 1.4.1 : boss avec et sans immunite au controle (regles 1.4.0 / 1.4.1), memes parties. `cc` : le robot
/// part aussi avec quatre armes de controle, comme les joueurs qui les empilent.
/// `cargo test --release -p game balance_boss_cc -- --ignored --nocapture`
#[test]
#[ignore]
fn balance_boss_cc() {
    let c = content();
    let maps = env_list("BALANCE_MAPS", "desert,swamp,pyramid");
    let runs: u64 = std::env::var("BALANCE_RUNS").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let cc: Vec<u16> =
        ["ice_rod", "hammer", "boomerang", "hookshot"].iter().filter_map(|id| c.weapon_ids.iter().position(|w| w == id).map(|k| k as u16)).collect();
    assert_eq!(cc.len(), 4);
    let nm = maps.len();
    let jobs: Vec<(bool, bool, usize, u64)> = [false, true]
        .into_iter()
        .flat_map(|heavy| [false, true].into_iter().flat_map(move |rules| (0..nm).flat_map(move |m| (1..=runs).map(move |s| (heavy, rules, m, s)))))
        .collect();
    let res: Vec<(u32, f32, f32, u32, bool)> = par_map(&jobs, |&(heavy, rules, m, s)| {
        let r = crate::soak::play_with(&c, "link", &maps[m], s, 11.0, |w| {
            w.mods.revives = u32::MAX;
            w.set_rules_141(rules);
            if heavy {
                for &k in &cc {
                    w.add_weapon(k);
                }
            }
        });
        (r.bosses, r.boss_time, r.boss_held, r.falls, r.won)
    });
    let per = maps.len() * runs as usize;
    println!("{:22} {:>9} {:>9} {:>8} {:>8} {:>8}", "", "boss (s)", "bloque", "chutes", "boss", "gagnees");
    for (g, name) in ["robot, 1.4.0", "robot, 1.4.1", "4 armes CC, 1.4.0", "4 armes CC, 1.4.1"].iter().enumerate() {
        let v = &res[g * per..(g + 1) * per];
        let bosses: u32 = v.iter().map(|r| r.0).sum();
        let time: f32 = v.iter().map(|r| r.1).sum();
        let held: f32 = v.iter().map(|r| r.2).sum();
        let falls = v.iter().map(|r| r.3 as f32).sum::<f32>() / per as f32;
        let won = v.iter().filter(|r| r.4).count();
        println!("{name:22} {:9.1} {:8.0}% {falls:8.2} {bosses:8} {won:5}/{per}", time / bosses.max(1) as f32, 100.0 * held / time.max(1.0));
    }
}
