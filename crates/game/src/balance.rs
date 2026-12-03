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
}

#[derive(Clone, Copy, Default, Debug)]
struct Out {
    dps: f64,
    boss_dps: f64,
    kills: f64,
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
    w.player.god = true;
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
            return Out { dps: dmg / span, boss_dps: boss_dmg / span, kills: kills as f64 };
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
    }
    let n = seeds() as f64;
    Out { dps: sum.dps / n, boss_dps: sum.boss_dps / n, kills: sum.kills / n }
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
            [Stance::Flee, Stance::Still].map(|stance| Setup { map, start, secs: 90.0, stance, boss: None, horde: true })
        })
        .collect()
}

fn boss_cols(map: &'static str, last: bool) -> Vec<Setup> {
    [(true, 30.0), (true, 60.0), (false, 30.0), (false, 60.0)]
        .map(|(horde, d)| Setup { map, start: 0.0, secs: 60.0, stance: Stance::Hug(d), boss: Some(last), horde })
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
    for (map, last) in [("swamp", false), ("ice_lake", false)] {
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
        cols.push(Setup { map, start: 0.0, secs: 60.0, stance: Stance::Flee, boss: Some(last), horde: true });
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
    let early = Setup { map: "hyrule_field", start: 30.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true };
    let early_flee = Setup { stance: Stance::Flee, ..early };
    let mut cols = horde_cols();
    cols.push(Setup { map: "hyrule_field", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true });
    cols.push(Setup { map: "swamp", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true });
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
        Setup { map: "swamp", start: 330.0, secs: 90.0, stance: Stance::Flee, boss: None, horde: true },
        Setup { map: "swamp", start: 330.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true },
        Setup { map: "pyramid", start: 360.0, secs: 90.0, stance: Stance::Flee, boss: None, horde: true },
        Setup { map: "pyramid", start: 360.0, secs: 90.0, stance: Stance::Still, boss: None, horde: true },
        Setup { map: "swamp", start: 0.0, secs: 60.0, stance: Stance::Hug(30.0), boss: Some(false), horde: true },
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
