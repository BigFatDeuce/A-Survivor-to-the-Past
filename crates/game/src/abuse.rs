//! Recherche d'abus et d'incoherences de gameplay (1.4.5) : ce que `soak` (plantages, valeurs invalides) et
//! `balance` (puissance des armes) ne voient pas. A relancer a chaque nouvel objet, arme, relique ou personnage :
//! `cargo test --release -p game abuse -- --ignored --nocapture --test-threads 1`
//!
//! - `abuse_stats` : une caracteristique amelioree ne doit jamais affaiblir une arme (recharge, duree, zone,
//!   vitesse, quantite, a plusieurs valeurs) ; signale les cas ou les degats baissent de plus de 5 %.
//! - `abuse_levels` : un niveau d'arme de plus ne doit jamais l'affaiblir.
//! - `abuse_matrix` : ce que chaque bonus apporte a chaque arme avec une boutique au maximum ; signale les bonus sans effet.
//! - `abuse_matrix_real` : la recharge et la quantite en vraie partie (horde mortelle, robot qui bouge).
//! - `abuse_invest` : gain de chaque arme quand tout est au maximum (boutique, objets, relique et personnage) ; signale celles
//!   qui s'emballent ou qui n'en profitent pas.
//! - `abuse_fusions` : chaque fusion doit battre l'arme au maximum dont elle vient, dans la foule et sur une cible seule.
//! - `abuse_invincible` : part du temps ou le joueur est intouchable, avec les meilleurs cumuls qu'un profil
//!   permet (personnage, objets, reliques) : dash et Plume de Roc.
//! - `abuse_difficulty` : degats de chaque boss en Normal et en Heros ; signale ceux que la difficulte oublie.
//! - `abuse_control` : part du temps ou un ennemi ordinaire et un boss sont immobilises, par arme.
//! - `abuse_pairs` : chaque arme a cote de chaque autre ; signale celle qui perd des degats a cause de l'autre.
//! - `abuse_boosts` : gain de chaque carte de champion, de la chance et des deux fleches, sur chaque arme.
//! - `abuse_reach` : arme qui se declenche hors d'atteinte ; boomerang ou grappin qui ne revient pas.
//! - `abuse_kits` : six fusions ensemble font la somme de ce qu'elles font seules.
//! - `abuse_control_pairs` : deux armes qui figent ou etourdissent ne se genent pas.
//! - `abuse_guests` : mini-boss de 7:00, un par un, dans leurs deux phases : arme qui ne les touche jamais, mini-boss fige trop longtemps
//!   par un cumul, coups qui ne suivent pas la difficulte.
//! - `abuse_collisions` : joueur et ennemis pris dans le decor, ennemis traverses, boss hors d'atteinte.
use engine::Vec2;
use sim::defs::{Content, Stat, WeaponKind};
use sim::upgrades::Offer;
use sim::{Event, PlayerInput, World, DT};

fn content() -> Content {
    crate::content::load_content(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn max_weapon(w: &mut World, k: u16, top: u32) {
    w.add_weapon(k);
    let top = w.content.weapons[k as usize].max_level().min(top);
    while w.weapon_level(k).is_some_and(|l| l < top) {
        w.apply_offer(Offer::UpgradeWeapon(k));
    }
}

/// Ennemis de la cible : 260 px de rayon, meme densite partout (une arme qui porte loin n'en sort pas).
const RING: usize = 400;

/// Joueur immobile au milieu d'ennemis immobiles et presque immortels, sans apparitions : la mesure ne depend
/// que de l'arme.
fn ring(c: &Content, seed: u64, weapons: &[u16], stats: &[(Stat, f32)], top: u32) -> World {
    let mut w = World::new(c.clone(), "link", "hyrule_field", seed);
    w.player.god = true;
    w.spawning = false;
    w.char_stats.clear();
    w.char_stats.extend_from_slice(stats);
    w.weapons.clear();
    for &k in weapons {
        max_weapon(&mut w, k, top);
    }
    w.recompute_stats();
    let kind = c.enemy_index("soldier_green").expect("ennemi");
    for j in 0..RING {
        let at = Vec2::from_angle(j as f32 * 2.399_963) * (14.0 + (j as f32 / RING as f32).sqrt() * 246.0);
        let i = w.spawn_enemy(kind, at);
        w.horde.hp[i] = 1e9;
        w.horde.max_hp[i] = 1e9;
    }
    w
}

/// Degats par seconde de chaque arme (indice de `weapons`), ennemis remis a leur place a chaque pas.
fn dps(c: &Content, weapons: &[u16], stats: &[(Stat, f32)]) -> Vec<f64> {
    dps_at(c, weapons, stats, u32::MAX)
}

fn dps_at(c: &Content, weapons: &[u16], stats: &[(Stat, f32)], top: u32) -> Vec<f64> {
    let mut out = vec![0.0; weapons.len()];
    const SECS: usize = 30;
    for seed in 1..=2 {
        let mut w = ring(c, seed, weapons, stats, top);
        let home = w.horde.pos.clone();
        for _ in 0..SECS * 60 {
            w.tick(&PlayerInput::default());
            for e in w.events.drain(..) {
                if let Event::EnemyHit { damage, weapon, .. } = e {
                    if let Some(k) = weapons.iter().position(|&k| k == weapon) {
                        out[k] += damage as f64 / (2 * SECS) as f64;
                    }
                }
            }
            for (i, &p) in home.iter().enumerate() {
                w.horde.pos[i] = p;
                w.horde.knock[i] = Vec2::ZERO;
            }
        }
    }
    out
}

/// Degats par seconde sur une cible seule (comme un boss), a 26 px : a portee de toutes les armes.
fn lone(c: &Content, k: u16, stats: &[(Stat, f32)]) -> f64 {
    lone_at(c, k, stats, 26.0)
}

fn lone_at(c: &Content, k: u16, stats: &[(Stat, f32)], x: f32) -> f64 {
    // deux graines : les tornades et les fees errent au hasard, une seule partie mesure surtout la chance
    (1..=2).map(|seed| lone_run(c, seed, k, stats, Vec2::new(x, 0.0))).sum::<f64>() * 0.5
}

fn lone_from(c: &Content, k: u16, at: Vec2) -> f64 {
    lone_run(c, 1, k, &[], at)
}

fn lone_run(c: &Content, seed: u64, k: u16, stats: &[(Stat, f32)], at: Vec2) -> f64 {
    let mut w = ring(c, seed, &[k], stats, u32::MAX);
    while w.horde.len() > 1 {
        let last = w.horde.len() - 1;
        w.horde.remove(last);
    }
    let mut sum = 0.0;
    for _ in 0..3600 {
        w.horde.pos[0] = w.player.pos + at;
        w.horde.knock[0] = Vec2::ZERO;
        w.tick(&PlayerInput::default());
        for e in w.events.drain(..) {
            if let Event::EnemyHit { damage, .. } = e {
                sum += damage as f64 / 60.0;
            }
        }
    }
    sum * c.weapons[k as usize].boss as f64
}

/// Bonus permanents d'un profil au maximum (boutique de Cocorico et Grande Fee).
fn full_shop() -> Vec<(Stat, f32)> {
    let meta = crate::meta::Meta::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let mut p = crate::profile::Profile::default();
    p.shop.extend(meta.shop.iter().map(|s| (s.id.clone(), s.max)));
    p.blessings.extend(meta.blessings.iter().map(|b| b.id.clone()));
    meta.run_mods(&p).stats
}

fn par<I: Sync, T: Send>(items: &[I], f: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(2));
    let size = items.len().div_ceil(n).max(1);
    std::thread::scope(|s| {
        let hs: Vec<_> = items.chunks(size).map(|ch| s.spawn(|| ch.iter().map(&f).collect::<Vec<T>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

#[test]
#[ignore]
fn abuse_stats() {
    let c = content();
    let steps: [(Stat, &[f32]); 5] = [
        (Stat::Cooldown, &[-0.1, -0.2, -0.3, -0.4, -0.5, -0.65]),
        (Stat::Duration, &[0.25, 0.5, 1.0]),
        (Stat::Area, &[0.25, 0.5, 1.0]),
        (Stat::Speed, &[0.25, 0.5, 1.0]),
        (Stat::Amount, &[1.0, 2.0, 4.0]),
    ];
    let jobs: Vec<(u16, Stat, &[f32])> = (0..c.weapons.len() as u16).flat_map(|k| steps.iter().map(move |&(s, v)| (k, s, v))).collect();
    let rows = par(&jobs, |&(k, s, vals)| {
        let base = dps(&c, &[k], &[])[0];
        (base, vals.iter().map(|&v| (v, dps(&c, &[k], &[(s, v)])[0] / base.max(0.01))).collect::<Vec<_>>())
    });
    println!("degats par seconde quand une caracteristique s'ameliore (1,00 : sans bonus) ; << : baisse de plus de 5 %");
    for ((k, s, _), (base, r)) in jobs.iter().zip(rows) {
        if r.iter().any(|x| x.1 < 0.95) {
            let txt: Vec<String> = r.iter().map(|(v, x)| format!("{v:+.2}: {x:.2}{}", if *x < 0.95 { "<<" } else { "" })).collect();
            println!("{:18} {:9} base {base:6.0}  {}", c.weapon_ids[*k as usize], format!("{s:?}"), txt.join("  "));
        }
    }
}

#[test]
#[ignore]
fn abuse_levels() {
    let c = content();
    let ids: Vec<u16> = (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].max_level() > 1).collect();
    // sans bonus, et avec la recharge de la boutique et de la Grande Fee (-19 %), que tout joueur avance possede
    let rows = par(&ids, |&k| [0.0, -0.19].map(|cd| (1..=c.weapons[k as usize].max_level()).map(|l| dps_at(&c, &[k], &[(Stat::Cooldown, cd)], l)[0]).collect::<Vec<_>>()));
    for (k, r) in ids.iter().zip(rows) {
        for (name, v) in ["sans bonus", "recharge -19 %"].iter().zip(r) {
            let bad = v.windows(2).any(|p| p[1] < p[0] * 0.97);
            println!("{:18} {name:15} {}{}", c.weapon_ids[*k as usize], v.iter().map(|x| format!("{x:6.0}")).collect::<Vec<_>>().join(" "), if bad { "  << un niveau affaiblit l'arme" } else { "" });
        }
    }
}

#[test]
#[ignore]
fn abuse_matrix() {
    let c = content();
    let shop = full_shop();
    let sum = |s: Stat| shop.iter().filter(|x| x.0 == s).map(|x| x.1).sum::<f32>();
    println!("boutique au maximum : recharge {:+.2}, puissance {:+.2}, zone {:+.2}, quantite {:+.0}", sum(Stat::Cooldown), sum(Stat::Might), sum(Stat::Area), sum(Stat::Amount));
    // un objet au maximum de plus : Demi-magie, Lampe, Carquois, Cape magique, Palmes, Gant
    let adds = [(Stat::Cooldown, -0.4), (Stat::Area, 0.5), (Stat::Amount, 2.0), (Stat::Duration, 0.5), (Stat::Speed, 0.5), (Stat::Might, 0.5)];
    // recharge de la boutique seule (premiere colonne) : profil au maximum compare au meme sans sa recharge
    let no_cd: Vec<(Stat, f32)> = shop.iter().copied().filter(|x| x.0 != Stat::Cooldown).collect();
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let rows = par(&ids, |&k| {
        let base = (dps(&c, &[k], &shop)[0], lone(&c, k, &shop));
        let mut out = vec![(base.0 / dps(&c, &[k], &no_cd)[0], base.1 / lone(&c, k, &no_cd))];
        for a in adds {
            let st = [shop.as_slice(), &[a]].concat();
            out.push((dps(&c, &[k], &st)[0] / base.0, lone(&c, k, &st) / base.1));
        }
        out
    });
    println!("gain en degats, foule / cible seule ; -- : moins de 3 %. Recharge attendue : boutique x1,23, Demi-magie x1,98");
    println!("{:18} {:>13} {:>13} {:>13} {:>13} {:>13} {:>13} {:>13}", "arme", "rech.boutique", "Demi-magie", "Lampe", "Carquois", "Cape", "Palmes", "Gant");
    for (k, r) in ids.iter().zip(rows) {
        let f = |x: f64| if (x - 1.0).abs() < 0.03 { "  -- ".into() } else { format!("{x:5.2}") };
        println!("{:18} {}", c.weapon_ids[*k as usize], r.iter().map(|(a, b)| format!("{} /{}", f(*a), f(*b))).collect::<Vec<_>>().join("  "));
    }
}

#[test]
#[ignore]
fn abuse_matrix_real() {
    let c = content();
    let shop = full_shop();
    // Pyramide en Heros, minutes 5 et 6 : assez de vie en face pour que l'arme ne manque jamais de cibles
    let run = |k: u16, extra: &[(Stat, f32)]| -> f64 {
        (1..=8u64)
            .map(|seed| {
                let mut w = World::new(c.clone(), "link", "pyramid", seed);
                w.mods.enemy_hp = 2.0;
                w.mods.spawn_rate = 1.4;
                w.player.god = true;
                w.char_stats = [shop.as_slice(), extra].concat();
                w.weapons.clear();
                max_weapon(&mut w, k, u32::MAX);
                w.recompute_stats();
                w.skip_to(300.0);
                let mut sum = 0.0;
                for t in 0..90 * 60 {
                    w.tick(&crate::soak::bot_input(&w, t));
                    w.pending_levels = 0;
                    w.pending_chests.clear();
                    w.pending_rewards = 0;
                    for e in w.events.drain(..) {
                        if let Event::EnemyHit { damage, weapon, .. } = e {
                            sum += if weapon == k && t > 30 * 60 { damage as f64 / 60.0 } else { 0.0 };
                        }
                    }
                }
                sum
            })
            .sum::<f64>()
            / 8.0
    };
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let rows = par(&ids, |&k| (run(k, &[]), run(k, &[(Stat::Cooldown, -0.4)]), run(k, &[(Stat::Amount, 2.0)])));
    println!("vraie partie : degats/s avec la boutique au maximum, puis gain de la Demi-magie (x1,98 attendu) et du Carquois");
    for (k, (a, b, q)) in ids.iter().zip(rows) {
        println!("{:18} {a:6.0}   x{:4.2}   x{:4.2}", c.weapon_ids[*k as usize], b / a, q / a);
    }
}

#[test]
#[ignore]
fn abuse_invest() {
    let c = content();
    let shop = full_shop();
    // six objets d'attaque au maximum, puis le meilleur cumul d'un personnage et de reliques
    let items = [(Stat::Might, 0.5), (Stat::Cooldown, -0.18), (Stat::Area, 0.5), (Stat::Amount, 2.0), (Stat::Duration, 0.5), (Stat::Speed, 0.5)];
    let more = [(Stat::Might, 0.3), (Stat::Cooldown, -0.15), (Stat::Area, 0.3), (Stat::Amount, 1.0), (Stat::Duration, 0.3), (Stat::Speed, 0.3), (Stat::Luck, 1.0)];
    let sets = [vec![], shop.clone(), [&shop[..], &items].concat(), [&shop[..], &items, &more].concat()];
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let rows = par(&ids, |&k| sets.iter().map(|s| (dps(&c, &[k], s)[0], lone(&c, k, s))).collect::<Vec<_>>());
    let gain = |r: &[(f64, f64)], i: usize| (r[i].0 / r[0].0, r[i].1 / r[0].1);
    let mid = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let med = (mid(rows.iter().map(|r| gain(r, 3).0).collect()), mid(rows.iter().map(|r| gain(r, 3).1).collect()));
    println!("gain foule | cible seule : boutique, + six objets, + personnage et reliques (medianes de la fin : x{:.1} | x{:.1})", med.0, med.1);
    for (k, r) in ids.iter().zip(&rows) {
        let g: Vec<String> = (1..4).map(|i| gain(r, i)).map(|(a, b)| format!("x{a:5.1} |x{b:5.1}")).collect();
        let (a, b) = gain(r, 3);
        let odd = |x: f64, m: f64| x > 2.0 * m || x < 0.5 * m;
        println!("{:18} {}   {:7.0} | {:5.0}{}", c.weapon_ids[*k as usize], g.join("   "), r[3].0, r[3].1, if odd(a, med.0) || odd(b, med.1) { "  <<" } else { "" });
    }
}

#[test]
#[ignore]
fn abuse_fusions() {
    let c = content();
    let pairs: Vec<(u16, u16)> = (0..c.weapons.len() as u16)
        .flat_map(|k| c.weapons[k as usize].recipes().filter_map(|e| c.weapon_index(&e.into)).map(|i| (k, i)).collect::<Vec<_>>())
        .collect();
    let single = |k: u16| lone(&c, k, &[]);
    let rows = par(&pairs, |&(a, b)| [dps(&c, &[a], &[])[0], dps(&c, &[b], &[])[0], single(a), single(b)]);
    println!("{:18} {:18} {:>22} {:>22}", "arme au maximum", "fusion", "foule", "cible seule");
    for ((a, b), r) in pairs.iter().zip(rows) {
        let weak = r[1] < r[0] || r[3] < r[2];
        println!("{:18} {:18} {:6.0} {:6.0}  x{:4.2}  {:6.0} {:6.0}  x{:4.2}{}", c.weapon_ids[*a as usize], c.weapon_ids[*b as usize], r[0], r[1], r[1] / r[0], r[2], r[3], r[3] / r[2], if weak { "  << fusion plus faible" } else { "" });
    }
}

#[test]
#[ignore]
fn abuse_invincible() {
    let c = content();
    let meta = crate::meta::Meta::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let relic = |id: &str| meta.relics.iter().find(|r| r.id == id).map(|r| r.stats.clone()).unwrap_or_default();
    let boots = c.passive_index("pegasus_boots").expect("bottes");
    // dash des qu'il est pret : part du temps ou `invuln` protege le joueur
    let dash = |ch: &str, extra: &[(Stat, f32)], boots_on: bool| {
        let mut w = World::new(c.clone(), ch, "hyrule_field", 1);
        w.spawning = false;
        w.weapons.clear();
        if boots_on {
            w.apply_offer(Offer::NewPassive(boots));
            (0..3).for_each(|_| w.apply_offer(Offer::UpgradePassive(boots)));
        }
        w.add_run_stats(extra);
        let mut safe = 0;
        for t in 0..3600 {
            let a = t as f32 / 200.0;
            w.tick(&PlayerInput { move_dir: Vec2::from_angle(a), dash: true, ..Default::default() });
            w.events.clear();
            safe += (w.player.invuln > 0.0) as u32;
        }
        (w.player.stats.dash_cd, safe as f32 / 36.0)
    };
    let (key, wind) = (relic("small_key"), relic("element_wind"));
    let both = [key.clone(), wind.clone()].concat();
    let mut rows = Vec::new();
    for ch in c.characters.keys() {
        rows.push(([dash(ch, &[], false), dash(ch, &[], true), dash(ch, &key, true), dash(ch, &wind, true), dash(ch, &both, true)], ch.clone()));
    }
    rows.sort_by(|a, b| b.0[4].1.total_cmp(&a.0[4].1).then(a.0[4].0.total_cmp(&b.0[4].0)));
    println!("dash : recharge (x) et part du temps intouchable, dash des qu'il est pret");
    println!("{:18} {:>14} {:>14} {:>14} {:>14} {:>14}", "personnage", "seul", "+ Bottes", "Bottes + Cle", "Bottes + Vent", "les trois");
    let f = |x: (f32, f32)| format!("x{:.2} {:3.0} %", x.0, x.1);
    for r in rows.iter().take(8).chain(rows.iter().filter(|r| r.1 == "link")) {
        println!("{:18} {:>14} {:>14} {:>14} {:>14} {:>14}", r.1, f(r.0[0]), f(r.0[1]), f(r.0[2]), f(r.0[3]), f(r.0[4]));
    }
    for (k, name) in ["seul", "Bottes", "Bottes + Petite cle", "Bottes + Vent", "les trois"].iter().enumerate() {
        println!("{name:20} : {} personnages sur {} intouchables plus de 95 % du temps", rows.iter().filter(|r| r.0[k].1 > 95.0).count(), rows.len());
    }
    println!("\nPlume de Roc : part du temps intouchable au milieu des ennemis");
    for id in ["roc_feather", "roc_cape"] {
        let k = c.weapon_index(id).expect("plume");
        for (cd, dur) in [(0.0, 0.0), (-0.4, 0.0), (0.0, 0.5), (-0.4, 0.5), (-0.65, 0.5), (-0.65, 1.0)] {
            let mut w = ring(&c, 1, &[k], &[(Stat::Cooldown, cd), (Stat::Duration, dur)], u32::MAX);
            let home = w.horde.pos.clone();
            let mut safe = 0;
            for _ in 0..3600 {
                w.tick(&PlayerInput::default());
                w.events.clear();
                safe += (w.player.invuln > 0.0) as u32;
                w.horde.pos.copy_from_slice(&home);
            }
            println!("{id:12} recharge {cd:+.2} duree {dur:+.2} : {:3.0} %", safe as f32 / 36.0);
        }
    }
}

#[test]
#[ignore]
fn abuse_difficulty() {
    let c = content();
    let bosses: Vec<u16> = (0..c.enemies.len() as u16).filter(|&k| c.enemies[k as usize].boss).collect();
    let rows = par(&bosses, |&k| {
        [1.0, 2.0].map(|power| {
            // coups recus (valeur, nombre) en 90 s a 70 px du boss, sans autre ennemi
            let mut w = World::new(c.clone(), "link", "hyrule_field", 5);
            w.spawning = false;
            w.weapons.clear();
            w.mods.enemy_damage = power;
            let b = w.spawn_enemy(k, Vec2::new(70.0, 0.0));
            w.horde.hp[b] = 1e9;
            w.horde.max_hp[b] = 1e9;
            let mut hits = std::collections::BTreeMap::<u32, u32>::new();
            for t in 0..90 * 60 {
                w.player.max_hp = 1e6;
                w.player.hp = 1e6;
                w.tick(&PlayerInput { move_dir: Vec2::from_angle(t as f32 / 60.0), ..Default::default() });
                for e in w.events.drain(..) {
                    if let Event::PlayerHurt { damage, .. } = e {
                        *hits.entry((damage * 10.0).round() as u32).or_default() += 1;
                    }
                }
            }
            hits
        })
    });
    println!("coups des boss, Normal puis Heros (x2 attendu) : valeur x nombre");
    for (k, r) in bosses.iter().zip(rows) {
        let txt = r.map(|h| h.iter().map(|(v, n)| format!("{:.0}x{n}", *v as f32 / 10.0)).collect::<Vec<_>>().join(" "));
        println!("{:22} {:36} | {}", c.enemy_ids[*k as usize], txt[0], txt[1]);
    }
}

#[test]
#[ignore]
fn abuse_control() {
    let c = content();
    let boss = c.enemies.iter().position(|e| e.boss).expect("boss") as u16;
    println!("part du temps immobilise (gel ou etourdi) : ennemi ordinaire / boss, arme au maximum");
    let ids: Vec<u16> = (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].status.is_some()).collect();
    let builds: [&[(Stat, f32)]; 3] = [&[], &[(Stat::Cooldown, -0.4), (Stat::Duration, 0.5)], &[(Stat::Cooldown, -0.65), (Stat::Duration, 1.0), (Stat::Amount, 4.0)]];
    let rows = par(&ids, |&k| {
        builds.map(|stats| {
            let mut w = ring(&c, 1, &[k], stats, u32::MAX);
            let b = w.spawn_enemy(boss, Vec2::new(40.0, 0.0));
            w.horde.hp[b] = 1e9;
            w.horde.max_hp[b] = 1e9;
            let home = w.horde.pos.clone();
            let (mut mob, mut big) = (0u32, 0u32);
            for _ in 0..3600 {
                w.tick(&PlayerInput::default());
                w.events.clear();
                mob += (0..b).filter(|&i| w.horde.held(i)).count() as u32;
                big += w.horde.held(b) as u32;
                w.horde.pos[..home.len()].copy_from_slice(&home);
            }
            (mob as f32 / b as f32 / 36.0, big as f32 / 36.0)
        })
    });
    println!("{:18} {:>13} {:>22} {:>22}", "arme", "sans bonus", "recharge-40 duree+50", "cumul extreme");
    for (k, r) in ids.iter().zip(rows) {
        if r[2].0 > 1.0 {
            println!("{:18} {}", c.weapon_ids[*k as usize], r.map(|(m, b)| format!("{m:3.0} % / {b:3.0} %      ")).join("  "));
        }
    }
}

/// Le mini-boss de `map`, seul avec un joueur immobile, dans sa premiere ou sa seconde phase ; il ne meurt pas et ne part pas.
#[allow(clippy::too_many_arguments)]
fn guest_duel(c: &Content, map: &str, second: bool, arm: Option<u16>, stats: &[(Stat, f32)], power: f32, secs: usize, mut each: impl FnMut(&mut World, usize)) {
    let mut w = World::new(c.clone(), "link", map, 7);
    w.player.god = true;
    w.mods.enemy_damage = power;
    w.char_stats.clear();
    w.char_stats.extend_from_slice(stats);
    w.weapons.clear();
    w.skip_to(420.0);
    w.boss_uid = None;
    while w.time < 422.0 {
        w.tick(&PlayerInput::default());
    }
    w.spawning = false;
    w.guest_index().expect("mini-boss");
    if let Some(k) = arm {
        max_weapon(&mut w, k, u32::MAX);
    }
    w.recompute_stats();
    w.player.god = false;
    if second {
        let k = w.guest.as_mut().unwrap();
        (k.phase, k.t) = (sim::guest::Phase::Second, 0.0);
    }
    for _ in 0..secs * 60 {
        w.time = 425.0;
        let i = w.guest_index().expect("mini-boss parti");
        for j in (0..w.horde.len()).filter(|&j| j != i) {
            w.horde.hp[j] = 0.0;
        }
        (w.horde.hp[i], w.horde.max_hp[i]) = (1e9, 1e9);
        (w.player.hp, w.player.max_hp) = (1e6, 1e6);
        (w.pending_levels, w.pending_rewards) = (0, 0);
        w.events.clear();
        w.tick(&PlayerInput::default());
        let i = w.guest_index().expect("mini-boss parti");
        each(&mut w, i);
    }
}

#[test]
#[ignore]
fn abuse_guests() {
    let c = &content();
    // une carte par mini-boss
    let mut maps = std::collections::BTreeMap::new();
    for m in crate::stages::stage_ids(c).into_iter().chain(crate::stages::dlc_ids(c)) {
        maps.entry(c.maps[&m].guest.clone()).or_insert(m);
    }
    maps.remove("");
    assert_eq!(maps.len(), c.rules.guests.list.len());
    let extreme = [(Stat::Cooldown, -0.65), (Stat::Duration, 1.0), (Stat::Amount, 4.0)];
    let jobs: Vec<(&String, &String, bool, u16)> =
        maps.iter().flat_map(|(g, m)| [false, true].into_iter().flat_map(move |s| (0..c.weapons.len() as u16).map(move |k| (g, m, s, k)))).collect();
    let rows = par(&jobs, |&(_, map, second, k)| {
        let mut hurt = 0.0;
        guest_duel(c, map, second, Some(k), &[], 1.0, 20, |w, _| {
            hurt += w.events.iter().map(|e| if let Event::EnemyHit { damage, .. } = e { *damage as f64 } else { 0.0 }).sum::<f64>();
        });
        let mut held = 0u32;
        if c.weapons[k as usize].status.is_some() {
            guest_duel(c, map, second, Some(k), &extreme, 1.0, 20, |w, i| held += w.horde.held(i) as u32);
        }
        (hurt / 20.0, held as f32 / 12.0)
    });
    println!("mini-boss, joueur immobile : armes qui ne les touchent pas en 20 s, et part du temps fige avec un cumul extreme");
    let mut worst = 0.0f32;
    for (g, second) in maps.keys().flat_map(|g| [(g, false), (g, true)]) {
        let of = |f: &dyn Fn(&(f64, f32)) -> bool| -> Vec<String> {
            jobs.iter().zip(&rows).filter(|(j, r)| j.0 == g && j.2 == second && f(r)).map(|(j, r)| format!("{} ({:.0}/s, {:.0} %)", c.weapon_ids[j.3 as usize], r.0, r.1)).collect()
        };
        worst = jobs.iter().zip(&rows).filter(|(j, _)| j.0 == g && j.2 == second).fold(worst, |m, (_, r)| m.max(r.1));
        println!("{g:16} phase {} : sans effet {:?}\n{:26} fige plus de 25 % {:?}", second as u8 + 1, of(&|r| r.0 <= 0.0), "", of(&|r| r.1 > 25.0));
    }
    println!("\ncoups recus, Normal puis Heros (x2 attendu) : valeur x nombre");
    for (g, map) in &maps {
        for second in [false, true] {
            let txt = [1.0, 2.0].map(|power| {
                let mut hits = std::collections::BTreeMap::<u32, u32>::new();
                guest_duel(c, map, second, None, &[], power, 40, |w, _| {
                    for e in &w.events {
                        if let Event::PlayerHurt { damage, .. } = e {
                            *hits.entry(damage.round() as u32).or_default() += 1;
                        }
                    }
                });
                assert!(!hits.is_empty(), "{g} : ne blesse pas un joueur immobile");
                hits.iter().map(|(v, n)| format!("{v}x{n}")).collect::<Vec<_>>().join(" ")
            });
            println!("{g:16} phase {} : {:30} | {}", second as u8 + 1, txt[0], txt[1]);
        }
    }
    assert!(worst <= 25.0, "un mini-boss reste fige {worst:.0} % du temps");
}

#[test]
#[ignore]
fn abuse_pairs() {
    let c = content();
    let n = c.weapons.len() as u16;
    let ids: Vec<u16> = (0..n).collect();
    let alone = par(&ids, |&k| dps(&c, &[k], &[])[0]);
    // controle (gel, etourdissement) sans effet ici : les ennemis ne bougent pas ; toute perte vient des regles
    let pairs: Vec<(u16, u16)> = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).collect();
    let rows = par(&pairs, |&(a, b)| [dps(&c, &[a, b], &[]), dps(&c, &[b, a], &[])]);
    let mut bad = 0;
    for (&(a, b), r) in pairs.iter().zip(&rows) {
        for (first, second, d) in [(a, b, &r[0]), (b, a, &r[1])] {
            for (k, x) in [(first, d[0]), (second, d[1])] {
                let part = x / alone[k as usize].max(0.01);
                if part < 0.9 {
                    bad += 1;
                    println!("{} puis {} : {} ne fait que {:.0} % de ses degats", c.weapon_ids[first as usize], c.weapon_ids[second as usize], c.weapon_ids[k as usize], part * 100.0);
                }
            }
        }
    }
    println!("{} paires essayees dans les deux ordres, {bad} perte(s) de plus de 10 %", pairs.len());
}

#[test]
#[ignore]
fn abuse_collisions() {
    let c = content();
    let maps: Vec<String> = crate::stages::stage_ids(&c).into_iter().chain(crate::stages::dlc_ids(&c)).collect();
    let rows = par(&maps, |map| {
        let mut w = World::new(c.clone(), "link", map, 11);
        w.player.god = true;
        w.weapons.clear();
        let props = w.map.props.clone();
        let (mut player_in, mut deepest, mut mobs_in, mut mobs, mut stuck, mut far_boss) = (0u32, 0.0f32, 0u64, 0u64, 0u32, 0u32);
        let ticks = 60 * 60 * 10u32;
        for t in 0..ticks {
            let before = w.player.pos;
            // marche tout droit (change de cap toutes les 4 s) et dashe souvent : pire cas pour le decor
            let dir = Vec2::from_angle((t / 240) as f32 * 2.4);
            w.tick(&PlayerInput { move_dir: dir, dash: t.is_multiple_of(150), ..Default::default() });
            w.events.clear();
            w.pending_levels = 0;
            w.pending_chests.clear();
            w.pending_rewards = 0;
            stuck += ((w.player.pos - before).length() < w.player.speed * DT * 0.2) as u32;
            let inside = |p: Vec2, r: f32| {
                let mut deep = 0.0f32;
                sim::props::for_each(&props, w.prop_seed, p - Vec2::splat(48.0), p + Vec2::splat(48.0), |o| {
                    if o.radius > 0.0 {
                        deep = deep.max(o.radius + r - (p - o.pos).length());
                    }
                });
                deep
            };
            let d = inside(w.player.pos, w.player.radius);
            player_in += (d > 1.0) as u32;
            deepest = deepest.max(d);
            if t % 60 == 0 {
                for i in 0..w.horde.len() {
                    let def = &c.enemies[w.horde.kind[i] as usize];
                    if !def.flying && !def.boss {
                        mobs += 1;
                        mobs_in += (inside(w.horde.pos[i], w.horde.radius[i] * 0.8) > 2.0) as u64;
                    }
                }
            }
            if let Some(b) = w.boss_index() {
                far_boss += ((w.horde.pos[b] - w.player.pos).length() > 400.0) as u32;
            }
        }
        (player_in, deepest, mobs_in as f64 * 100.0 / mobs.max(1) as f64, stuck, far_boss)
    });
    println!("{:16} {:>22} {:>14} {:>16} {:>14} {:>18}", "stage", "joueur dans le decor", "au plus (px)", "ennemis dedans", "joueur bloque", "boss a + de 400 px");
    for (m, r) in maps.iter().zip(rows) {
        println!("{m:16} {:>18} pas {:>14.1} {:>14.2} % {:>10} pas {:>14} pas", r.0, r.1, r.2, r.3, r.4);
    }
}

/// Recharge et duree s'appliquent a chaque famille d'arme connue : une famille ajoutee doit etre examinee ici.
#[test]
fn every_kind_is_covered() {
    for w in &content().weapons {
        match w.kind {
            WeaponKind::Swing | WeaponKind::Projectile | WeaponKind::Boomerang | WeaponKind::Lob | WeaponKind::Slam | WeaponKind::Orbit | WeaponKind::Pillars => {}
            WeaponKind::Aura | WeaponKind::Somaria | WeaponKind::Bees | WeaponKind::Jump | WeaponKind::Tornado | WeaponKind::Flyby => {}
        }
        // un delai de touche se compte en pas sur un octet : 4,25 s au plus
        assert!(w.base.hit_interval < 4.25, "delai de touche trop long");
    }
}

/// 1.5.0 : abus et bugs corriges, a ne pas revoir : dash permanent, aura affaiblie par sa propre recharge,
/// ennemi ordinaire fige en permanence.
#[test]
fn known_abuses_stay_fixed() {
    let c = content();
    let mut w = World::new(c.clone(), "link", "hyrule_field", 1);
    for cut in [0.0, -0.4, -0.95, -1.5] {
        w.player.stats.dash_cd = 1.0 + cut;
        let safe = (w.player.dash.duration + 0.06) / w.player.dash_cooldown();
        assert!(safe < 0.35, "dash : intouchable {safe:.2} du temps avec {cut}");
    }
    let powder = c.weapon_index("magic_powder").expect("poudre");
    let (base, fast) = (dps(&c, &[powder], &[])[0], dps(&c, &[powder], &[(Stat::Cooldown, -0.2)])[0]);
    assert!(fast > base * 1.1, "recharge -20 % : {base:.0} -> {fast:.0}");
    let kind = c.enemy_index("soldier_green").expect("ennemi");
    w.spawning = false;
    w.weapons.clear();
    w.player.god = true;
    let i = w.spawn_enemy(kind, Vec2::new(150.0, 0.0));
    let mut held = 0;
    for _ in 0..1200 {
        w.apply_status(i, sim::defs::StatusDef::Freeze { time: 2.0 });
        w.tick(&PlayerInput::default());
        held += w.horde.held(i) as u32;
    }
    assert!(held < 900, "fige {held} pas sur 1200");
    // orbites et sauts : jamais permanents, une pause d'une demi-seconde quel que soit l'investissement
    let boost = sim::upgrades::WeaponBoost { cooldown: 0.4, ..Default::default() };
    for (def, id) in c.weapons.iter().zip(&c.weapon_ids).filter(|(d, _)| matches!(d.kind, WeaponKind::Orbit | WeaponKind::Jump)) {
        for (cd, dur) in [(1.0, 1.0), (0.8, 1.5), (0.2, 3.0)] {
            let st = sim::upgrades::Stats { cooldown: cd, duration: dur, ..Default::default() };
            let s = sim::upgrades::resolve(def, def.max_level(), &st, &boost);
            assert!(s.cooldown >= s.duration + sim::upgrades::MIN_PAUSE - 1e-4, "{id} : {:.2} s pour un effet de {:.2} s", s.cooldown, s.duration);
        }
    }
}

/// 1.5.0 : aucun bonus n'affaiblit une arme (cible seule, la mesure rapide ; la foule : `abuse_matrix`).
#[test]
fn no_bonus_is_a_malus() {
    let c = content();
    let adds = [(Stat::Cooldown, -0.3), (Stat::Area, 0.5), (Stat::Amount, 2.0), (Stat::Duration, 0.5), (Stat::Speed, 0.5), (Stat::Might, 0.5)];
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let bad: Vec<String> = par(&ids, |&k| {
        // a trois distances, celle du milieu : au ras de la portee, un projectile effleure la cible ou non selon sa vitesse
        let base = [20.0, 26.0, 32.0].map(|x| (x, lone_at(&c, k, &[], x)));
        let gain = |a: (Stat, f32)| {
            let mut g: Vec<f64> = base.iter().filter(|b| b.1 > 0.0).map(|&(x, b)| lone_at(&c, k, &[a], x) / b).collect();
            g.sort_by(f64::total_cmp);
            g[g.len() / 2]
        };
        adds.iter().map(|&a| (a, gain(a))).filter(|x| x.1 < 0.9).map(|(a, g)| format!("{} {:?} x{g:.2}", c.weapon_ids[k as usize], a.0)).collect::<Vec<_>>()
    })
    .concat();
    assert!(bad.is_empty(), "bonus qui affaiblissent : {bad:?}");
}

/// 1.5.1 : ce que les autres mesures ne voyaient pas : ameliorations de champion, chance, deux fleches.
#[test]
#[ignore]
fn abuse_boosts() {
    use sim::upgrades::WeaponBoost;
    let c = content();
    let d = WeaponBoost::default;
    let cards = [WeaponBoost { damage: 0.3, ..d() }, WeaponBoost { area: 0.2, ..d() }, WeaponBoost { cooldown: 0.08, ..d() }, WeaponBoost { amount: 1, ..d() }];
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    // foule et cible seule ; `set` prepare le monde (carte, chance, fleches)
    let run = |k: u16, set: &dyn Fn(&mut World)| -> (f64, f64) {
        let one = |alone: bool| -> f64 {
            (1..=4u64)
                .map(|seed| {
                    let mut w = ring(&c, seed, &[k], &[], u32::MAX);
                    while alone && w.horde.len() > 1 {
                        w.horde.remove(w.horde.len() - 1);
                    }
                    set(&mut w);
                    let home = w.horde.pos.clone();
                    let mut sum = 0.0;
                    for _ in 0..1800 {
                        for (i, &p) in home.iter().enumerate() {
                            w.horde.pos[i] = if alone { Vec2::new(26.0, 0.0) } else { p };
                            w.horde.knock[i] = Vec2::ZERO;
                        }
                        w.tick(&PlayerInput::default());
                        sum += w.events.drain(..).map(|e| if let Event::EnemyHit { damage, .. } = e { damage as f64 / 120.0 } else { 0.0 }).sum::<f64>();
                    }
                    sum
                })
                .sum()
        };
        (one(false), one(true))
    };
    let rows = par(&ids, |&k| {
        let base = run(k, &|_| {});
        let mut out: Vec<(f64, f64)> = cards.iter().map(|&b| run(k, &|w| w.boost_weapon(0, b))).collect();
        out.push(run(k, &|w| w.add_run_stats(&[(Stat::Luck, 0.5)])));
        out.push(run(k, &|w| {
            w.player.rapid = 1e6;
            w.recompute_stats();
        }));
        out.into_iter().map(|(a, b)| (a / base.0.max(0.01), b / base.1.max(0.01))).collect::<Vec<_>>()
    });
    println!("gain foule / cible seule ; << : la carte proposee ne sert a rien ou affaiblit");
    println!("{:18} {:>13} {:>13} {:>13} {:>13} {:>13} {:>13}", "arme", "degats +30", "zone +20", "recharge -8", "nombre +1", "chance +50", "2 fleches");
    for (k, r) in ids.iter().zip(rows) {
        let def = &c.weapons[*k as usize];
        let cell = |i: usize| {
            let offered = match i {
                1 => def.share(Stat::Area) > 0.0,
                3 => def.share(Stat::Amount) > 0.0 && def.kind != WeaponKind::Swing,
                _ => true,
            };
            if !offered {
                return format!("{:>13}", "-");
            }
            let bad = r[i].0.max(r[i].1) < 1.03 || r[i].0.min(r[i].1) < 0.95;
            format!("{:5.2} /{:4.2}{}", r[i].0, r[i].1, if bad { "<<" } else { "  " })
        };
        println!("{:18} {}", c.weapon_ids[*k as usize], (0..6).map(cell).collect::<Vec<_>>().join(" "));
    }
}

/// 1.5.1 : une arme qui se declenche doit pouvoir toucher ; un boomerang ou un grappin revient toujours vite.
#[test]
#[ignore]
fn abuse_reach() {
    let c = content();
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let rows = par(&ids, |&k| {
        let mut out = Vec::new();
        for r in (10..=240).step_by(10) {
            let (mut shots, mut hits) = (0u32, 0u32);
            for a in 0..8 {
                let mut w = ring(&c, a + 1, &[k], &[], u32::MAX);
                while w.horde.len() > 1 {
                    w.horde.remove(w.horde.len() - 1);
                }
                let at = Vec2::from_angle(a as f32 * std::f32::consts::FRAC_PI_4 + 0.2) * r as f32;
                // le joueur regarde sa cible (boomerang : lance devant)
                w.player.facing = at.normalize();
                for _ in 0..900 {
                    w.horde.pos[0] = at;
                    w.horde.knock[0] = Vec2::ZERO;
                    w.tick(&PlayerInput::default());
                    for e in w.events.drain(..) {
                        match e {
                            Event::Fire { .. } | Event::Swing { .. } => shots += 1,
                            Event::EnemyHit { weapon, .. } if weapon == k => hits += 1,
                            _ => {}
                        }
                    }
                }
            }
            if shots > 0 && hits == 0 && !matches!(c.weapons[k as usize].kind, WeaponKind::Aura | WeaponKind::Orbit) {
                out.push(r);
            }
        }
        // plus long retour, pour toutes les vitesses qu'un profil peut atteindre
        let mut slow = (0.0f32, 0.0f32);
        if c.weapons[k as usize].kind == WeaponKind::Boomerang {
            for s in 0..40 {
                let sp = s as f32 * 0.05;
                let mut w = ring(&c, 3, &[k], &[(Stat::Speed, sp)], u32::MAX);
                for t in 0..3600 {
                    let mv = if t / 600 % 2 == 0 { Vec2::ZERO } else { Vec2::from_angle(t as f32 * 0.02) };
                    w.tick(&PlayerInput { move_dir: mv, ..Default::default() });
                    w.events.clear();
                    for p in w.projectiles.iter().filter(|p| p.returning) {
                        if p.age > slow.0 {
                            slow = (p.age, sp);
                        }
                    }
                }
            }
        }
        (out, slow)
    });
    for (k, (miss, slow)) in ids.iter().zip(rows) {
        if !miss.is_empty() {
            println!("{:18} se declenche sans jamais toucher a {miss:?} px", c.weapon_ids[*k as usize]);
        }
        if slow.0 > 0.0 {
            println!("{:18} retour le plus long {:.2} s (vitesse +{:.0} %){}", c.weapon_ids[*k as usize], slow.0, slow.1 * 100.0, if slow.0 > 2.0 { "  <<" } else { "" });
        }
    }
}

/// 1.5.1 : equipements complets : six armes ensemble font-elles la somme de ce qu'elles font seules ?
#[test]
#[ignore]
fn abuse_kits() {
    let c = content();
    let fused: Vec<u16> = (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].evolved).collect();
    let shop = full_shop();
    let alone = par(&fused, |&k| dps(&c, &[k], &shop)[0]);
    let mut rng = sim::rng::Rng::new(77);
    let kits: Vec<Vec<usize>> = (0..80)
        .map(|_| {
            let mut pool: Vec<usize> = (0..fused.len()).collect();
            (0..6).map(|_| pool.swap_remove(rng.below(pool.len() as u32) as usize)).collect()
        })
        .collect();
    let rows = par(&kits, |kit| dps(&c, &kit.iter().map(|&j| fused[j]).collect::<Vec<_>>(), &shop));
    let mut lost: Vec<Vec<f64>> = vec![Vec::new(); fused.len()];
    for (kit, r) in kits.iter().zip(&rows) {
        for (&j, x) in kit.iter().zip(r) {
            lost[j].push(x / alone[j]);
        }
    }
    println!("part des degats de chaque fusion dans un equipement de six (1,00 : comme seule) : pire, moyenne");
    for (j, v) in lost.iter().enumerate().filter(|(_, v)| !v.is_empty()) {
        let (lo, mean) = (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().sum::<f64>() / v.len() as f64);
        println!("{:18} {lo:4.2} {mean:4.2}{}", c.weapon_ids[fused[j] as usize], if lo < 0.9 { "  <<" } else { "" });
    }
}

/// 1.5.1 : deux armes qui controlent ne doivent pas se gener : part du temps immobilise, ensemble et chacune seule.
#[test]
#[ignore]
fn abuse_control_pairs() {
    let c = content();
    let boss = c.enemies.iter().position(|e| e.boss).expect("boss") as u16;
    let ids: Vec<u16> = (0..c.weapons.len() as u16)
        .filter(|&k| matches!(c.weapons[k as usize].status, Some(sim::defs::StatusDef::Stun { .. } | sim::defs::StatusDef::Freeze { .. })))
        .collect();
    let held = |kit: &[u16]| -> (f32, f32) {
        let (mut mob, mut big) = (0u32, 0u32);
        for seed in 1..=4 {
            let mut w = ring(&c, seed, kit, &[], u32::MAX);
            let b = w.spawn_enemy(boss, Vec2::new(40.0, 0.0));
            w.horde.hp[b] = 1e9;
            w.horde.max_hp[b] = 1e9;
            let home = w.horde.pos.clone();
            for _ in 0..3600 {
                w.tick(&PlayerInput::default());
                w.events.clear();
                mob += (0..b).filter(|&i| w.horde.held(i)).count() as u32;
                big += w.horde.held(b) as u32;
                w.horde.pos[..home.len()].copy_from_slice(&home);
            }
        }
        (mob as f32 / RING as f32 / 144.0, big as f32 / 144.0)
    };
    let alone = par(&ids, |&k| held(&[k]));
    let pairs: Vec<(usize, usize)> = (0..ids.len()).flat_map(|a| (a + 1..ids.len()).map(move |b| (a, b))).collect();
    let rows = par(&pairs, |&(a, b)| held(&[ids[a], ids[b]]));
    println!("part du temps immobilise, horde / boss : a deux, et la meilleure des deux seule ; << : a deux c'est pire");
    for (&(a, b), r) in pairs.iter().zip(rows) {
        let best = (alone[a].0.max(alone[b].0), alone[a].1.max(alone[b].1));
        let bad = r.0 < best.0 * 0.9 || r.1 < best.1 * 0.85;
        println!("{:16} + {:16} {:4.1} / {:4.1}   seule {:4.1} / {:4.1}{}", c.weapon_ids[ids[a] as usize], c.weapon_ids[ids[b] as usize], r.0, r.1, best.0, best.1, if bad { "  <<" } else { "" });
    }
}

/// 1.5.1 : bugs d'armes corriges, a ne pas revoir.
#[test]
fn weapon_bugs_stay_fixed() {
    use sim::defs::StatusDef;
    use sim::upgrades::WeaponBoost;
    let c = content();
    let id = |s: &str| c.weapon_index(s).unwrap_or_else(|| panic!("{s}"));
    let sum = |k: u16, seeds: u64, set: &dyn Fn(&mut World)| -> f64 {
        (1..=seeds)
            .map(|seed| {
                let mut w = ring(&c, seed, &[k], &[], u32::MAX);
                set(&mut w);
                let home = w.horde.pos.clone();
                let mut sum = 0.0;
                for _ in 0..1800 {
                    w.tick(&PlayerInput::default());
                    sum += w.events.drain(..).map(|e| if let Event::EnemyHit { damage, .. } = e { damage as f64 } else { 0.0 }).sum::<f64>();
                    w.horde.pos.copy_from_slice(&home);
                    w.horde.knock.fill(Vec2::ZERO);
                }
                sum
            })
            .sum()
    };
    // carte de zone sur les blocs, carte d'objet sur les orbites, carte de degats sur les flammes, chance sur les colonnes
    let gain = |name: &str, seeds: u64, set: &dyn Fn(&mut World)| sum(id(name), seeds, set) / sum(id(name), seeds, &|_| {});
    let card = |b: WeaponBoost| move |w: &mut World| w.boost_weapon(0, b);
    for (name, g, min) in [
        ("cane_of_somaria", gain("cane_of_somaria", 2, &card(WeaponBoost { area: 0.2, ..Default::default() })), 1.03),
        ("great_somaria", gain("great_somaria", 1, &card(WeaponBoost { area: 0.2, ..Default::default() })), 1.03),
        ("fairy_ring", gain("fairy_ring", 1, &card(WeaponBoost { amount: 1, ..Default::default() })), 1.05),
        ("bombos", gain("bombos", 1, &card(WeaponBoost { damage: 0.3, ..Default::default() })), 1.27),
        ("fire_rod", gain("fire_rod", 1, &card(WeaponBoost { damage: 0.3, ..Default::default() })), 1.27),
        ("bombos, chance", gain("bombos", 3, &|w| w.add_run_stats(&[(Stat::Luck, 1.0)])), 1.02),
    ] {
        assert!(g > min, "{name} : x{g:.2}");
    }
    // grappins et boomerangs : retour toujours rapide, meme avec toute la vitesse du jeu ; aucun lancer hors d'atteinte
    for k in (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].kind == WeaponKind::Boomerang) {
        for speed in 0..40 {
            let mut w = ring(&c, 1, &[k], &[(Stat::Speed, speed as f32 * 0.05)], u32::MAX);
            for _ in 0..400 {
                w.tick(&PlayerInput::default());
                assert!(w.projectiles.iter().all(|p| !p.returning || p.age < 2.0), "{} : ne revient pas (vitesse +{} %)", c.weapon_ids[k as usize], speed * 5);
            }
        }
        for level in [1, u32::MAX] {
            let mut w = ring(&c, 1, &[k], &[], level);
            while w.horde.len() > 1 {
                w.horde.remove(w.horde.len() - 1);
            }
            let s = w.weapons[0].stats;
            for _ in 0..200 {
                w.horde.pos[0] = Vec2::new(0.8 * s.speed * s.duration + s.area + 25.0, 0.0);
                w.tick(&PlayerInput::default());
                assert!(w.projectiles.is_empty(), "{} : lance sur un ennemi hors d'atteinte", c.weapon_ids[k as usize]);
            }
        }
    }
    // boss : un tout petit etourdissement ne le protege pas d'un gros, mais le gros ne passe qu'une fois
    let boss = c.enemies.iter().position(|e| e.boss).expect("boss") as u16;
    let mut w = ring(&c, 1, &[], &[], 1);
    let b = w.spawn_enemy(boss, Vec2::new(40.0, 0.0));
    w.apply_status(b, StatusDef::Stun { time: 0.3 });
    w.apply_status(b, StatusDef::Freeze { time: 2.0 });
    assert!(w.horde.freeze[b] > 0.4, "petit controle : le gros ne prend plus");
    w.horde.freeze[b] = 0.0;
    w.apply_status(b, StatusDef::Freeze { time: 2.0 });
    assert!(w.horde.freeze[b] == 0.0, "boss : immunite perdue");
}

/// 1.5.1 : aucune arme ne favorise un cote (l'epee fusionnee et l'arc d'argent frappaient surtout a gauche, et presque toutes plus
/// loin en haut qu'en bas) ; un ennemi colle au joueur est touche ; un corps large l'est des que son bord est a portee.
#[test]
fn weapons_hit_all_around() {
    let c = content();
    let soldier = c.enemy_index("soldier_green").expect("ennemi");
    // `turn` : direction du plus proche ennemi, donc des attaques ; les autres par paires, de part et d'autre
    let sides = |k: u16, turn: f32| -> [f64; 2] {
        let mut out = [0.0; 2];
        // chaque partie deux fois, la seconde en miroir : le hasard des places ne penche d'aucun cote
        for (seed, flip) in (1..=3).flat_map(|k| [(k, 1.0), (k, -1.0)]) {
            let mut w = ring(&c, seed, &[k], &[], u32::MAX);
            // un boomerang part devant le joueur
            w.player.facing = Vec2::from_angle(turn);
            while !w.horde.is_empty() {
                w.horde.remove(w.horde.len() - 1);
            }
            let pairs = [22.0, 34.0, 48.0, 64.0, 84.0, 110.0].into_iter().flat_map(|r| (1..=8).flat_map(move |a| [(r, a as f32 * 0.35), (r, a as f32 * -0.35)]));
            let home: Vec<(f32, f32)> = std::iter::once((16.0, 0.0)).chain(pairs).collect();
            for _ in &home {
                let i = w.spawn_enemy(soldier, Vec2::ZERO);
                (w.horde.hp[i], w.horde.max_hp[i]) = (1e9, 1e9);
            }
            // places un peu au hasard, changees trois fois par seconde : a distance egale, une arme prend le premier venu
            let mut rng = sim::rng::Rng::new(seed);
            let mut at = vec![Vec2::ZERO; home.len()];
            for t in 0..1800 {
                if t % 20 == 0 {
                    let near = |x: f32, rng: &mut sim::rng::Rng| x + rng.range(-0.16, 0.16);
                    at.iter_mut().zip(&home).skip(1).for_each(|(p, &(r, a))| *p = Vec2::from_angle(turn + flip * near(a, &mut rng)) * r * near(1.0, &mut rng));
                    at[0] = Vec2::from_angle(turn) * 15.0;
                }
                w.horde.pos.copy_from_slice(&at);
                w.horde.knock.fill(Vec2::ZERO);
                w.tick(&PlayerInput::default());
                for e in w.events.drain(..) {
                    if let Event::EnemyHit { pos, damage, .. } = e {
                        let side = Vec2::from_angle(turn).perp_dot(pos);
                        if side.abs() > 2.0 {
                            out[(side > 0.0) as usize] += damage as f64;
                        }
                    }
                }
            }
        }
        out
    };
    let ids: Vec<u16> = (0..c.weapons.len() as u16).collect();
    let bad: Vec<String> = par(&ids, |&k| {
        [0.0, std::f32::consts::FRAC_PI_2].into_iter().filter_map(|turn| {
            let [a, b] = sides(k, turn);
            (a.max(b) > 1.4 * a.min(b)).then(|| format!("{} vers {:.0} degres : {a:.0} d'un cote, {b:.0} de l'autre", c.weapon_ids[k as usize], turn.to_degrees()))
        }).collect::<Vec<_>>()
    })
    .concat();
    assert!(bad.is_empty(), "{bad:#?}");
    // colle au joueur (les armes en orbite y ont un creux voulu : l'anneau passe au large)
    for k in ["boomerang", "magic_boomerang"] {
        let k = c.weapon_index(k).expect("arme");
        for at in [Vec2::new(5.0, 0.0), Vec2::new(-9.0, 0.0), Vec2::new(0.0, 12.0)] {
            assert!(lone_from(&c, k, at) > 0.0, "{} : rien sur un ennemi a {at:?}", c.weapon_ids[k as usize]);
        }
    }
    // le bord d'un boss large : son centre est hors de portee
    let wide = (0..c.enemies.len()).max_by(|&a, &b| c.enemies[a].radius.total_cmp(&c.enemies[b].radius)).expect("ennemi");
    let k = c.weapon_index("quake").expect("arme");
    let mut w = ring(&c, 1, &[k], &[], u32::MAX);
    while w.horde.len() > 1 {
        w.horde.remove(w.horde.len() - 1);
    }
    let i = w.spawn_enemy(wide as u16, Vec2::ZERO);
    (w.horde.hp[i], w.horde.max_hp[i]) = (1e9, 1e9);
    let at = Vec2::new(-(w.weapons[0].stats.area + w.horde.radius[i] - 3.0), 0.0);
    let mut hit = false;
    for _ in 0..900 {
        (w.horde.pos[0], w.horde.pos[i]) = (Vec2::new(20.0, 0.0), at);
        w.tick(&PlayerInput::default());
        hit |= w.events.drain(..).any(|e| matches!(e, Event::EnemyHit { pos, .. } if pos.x < -20.0));
    }
    assert!(hit, "bord d'un corps de {} px manque", w.horde.radius[i]);
}

/// 1.5.1 : chaque fusion (normale et ultime) s'obtient par sa recette, au niveau comme au coffre, garde les cartes
/// de champion de l'arme, et l'arme de base n'est plus proposee ensuite.
#[test]
fn every_fusion_is_reachable() {
    let c = content();
    let mut seen = 0;
    for k in 0..c.weapons.len() as u16 {
        for e in c.weapons[k as usize].recipes() {
            let (into, pid) = (c.weapon_index(&e.into).expect("fusion"), c.passive_index(&e.passive).expect("objet"));
            for chest in [false, true] {
                let mut w = World::new(c.clone(), "link", "hyrule_field", 4);
                w.locked_weapons.clear();
                w.weapons.clear();
                max_weapon(&mut w, k, u32::MAX);
                w.boost_weapon(0, sim::upgrades::WeaponBoost { damage: 0.3, ..Default::default() });
                w.apply_offer(Offer::NewPassive(pid));
                while w.passive_level(pid).is_some_and(|l| l < c.passives[pid as usize].max_level()) {
                    assert!(w.evolution_ready().is_none(), "{} : trop tot", e.into);
                    w.apply_offer(Offer::UpgradePassive(pid));
                }
                if chest {
                    assert_eq!(w.open_chest(true).evolution, Some((k, into)), "{} : coffre", e.into);
                } else {
                    assert!(w.roll_offers().contains(&Offer::Evolve(into)), "{} : niveau", e.into);
                    w.apply_offer(Offer::Evolve(into));
                }
                assert!(w.weapons.len() == 1 && w.weapons[0].id == into && w.weapons[0].boost.damage == 0.3, "{}", e.into);
                assert!((0..100).all(|_| !w.roll_offers().contains(&Offer::NewWeapon(k))), "{} : arme de base reproposee", e.into);
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 2 * c.weapons.iter().filter(|w| w.evolved).count(), "une fusion n'a pas de recette");
}
