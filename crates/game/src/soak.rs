//! Parties completes jouees par un robot, sans fenetre : recherche de plantages, de valeurs
//! invalides (NaN, vie hors bornes) et de listes qui grossissent sans fin, et rapport d'equilibrage.
//!
//! `cargo test --release -p game soak` : quelques parties courtes (rapide, dans la suite normale).
//! `cargo test --release -p game soak_report -- --ignored --nocapture` : tous les stages, plusieurs
//! personnages, mortels : survie, niveau et degats par arme (outil d'equilibrage).
use crate::lab::pilots::wish;
use sim::upgrades::Offer;
use engine::Vec2;
use sim::{Event, PlayerInput, World};

/// Bilan d'une partie.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub survived: f32,
    pub won: bool,
    pub level: u32,
    pub kills: u32,
    /// Boss apparus, boss vaincus.
    pub spawned: u32,
    pub bosses: u32,
    /// 1.5.2 : mini-boss vaincu.
    pub guest: bool,
    /// Chutes rattrapees par une fee (parties d'equilibrage a fees illimitees).
    pub falls: u32,
    /// 1.4.0 : secondes entre l'apparition et la mort de chaque boss vaincu (somme), et leur nombre.
    pub boss_time: f32,
    /// 1.4.1 : secondes ou un boss en vie est gele ou etourdi (somme).
    pub boss_held: f32,
    /// Degats infliges par arme (identifiant, total).
    pub damage: Vec<(String, f64)>,
    /// Pics observes : ennemis, projectiles, zones, objets au sol.
    pub peaks: [usize; 4],
    /// 1.5.0 : instant de chaque fusion (s), et premier instant ou chaque arme atteint son dernier niveau.
    pub fusions: Vec<f32>,
    /// 1.5.0 : niveau a la fin de chaque minute, et instant ou plus rien n'est a ameliorer (s).
    pub pace: Vec<u32>,
    pub full: Option<f32>,
    /// 1.6.1 : quarts d'ennemi donnes par la jauge de combo, duree du combat contre le boss du milieu, et a chaque minute la plus longue attente entre
    /// deux ennemis vaincus.
    pub combo: u32,
    pub mid: Option<f32>,
    pub waits: [f32; 10],
}

/// Joue `minutes` de partie avec un robot qui fuit la horde, ramasse les coffres et choisit ses
/// ameliorations au hasard (fusions d'abord). Panique a la premiere incoherence.
pub fn play(content: &sim::defs::Content, character: &str, map: &str, seed: u64, minutes: f32, god: bool) -> Run {
    play_with(content, character, map, seed, minutes, |w| w.player.god = god)
}

/// `play`, avec une preparation du monde avant la partie.
pub fn play_with(content: &sim::defs::Content, character: &str, map: &str, seed: u64, minutes: f32, prep: impl FnOnce(&mut World)) -> Run {
    play_as(content, character, map, seed, minutes, false, prep)
}

/// `play_with` ; `smart` : choix d'un joueur qui vise ses fusions (`wish`) au lieu du hasard.
pub fn play_as(content: &sim::defs::Content, character: &str, map: &str, seed: u64, minutes: f32, smart: bool, prep: impl FnOnce(&mut World)) -> Run {
    run_out(content, character, map, seed, minutes, smart, prep, |_| {})
}

/// Partie jusqu'au portail (15 min au plus) ; `end` recoit le monde a la fin.
pub fn play_out(content: &sim::defs::Content, character: &str, map: &str, seed: u64, prep: impl FnOnce(&mut World), end: impl FnOnce(&World)) -> Run {
    run_out(content, character, map, seed, 15.0, true, prep, end)
}

#[allow(clippy::too_many_arguments)]
fn run_out(content: &sim::defs::Content, character: &str, map: &str, seed: u64, minutes: f32, smart: bool, prep: impl FnOnce(&mut World), end: impl FnOnce(&World)) -> Run {
    let mut w = World::new(content.clone(), character, map, seed);
    prep(&mut w);
    let mut run = Run::default();
    let mut dmg = vec![0.0f64; content.weapons.len()];
    let mut rng = sim::rng::Rng::new(seed ^ 0x5eed);
    let ticks = (minutes * 60.0 * 60.0) as u32;
    let mut boss_since: Option<f32> = None;
    for t in 0..ticks {
        let input = bot_input(&w, t);
        w.tick(&input);
        if let Some(x) = run.waits.get_mut((w.time / 60.0) as usize).filter(|_| w.combo_open()) {
            *x = x.max(w.player.kill_t.min(w.time));
        }
        if boss_since.is_some() {
            let h = &w.horde;
            if (0..h.len()).any(|i| h.hp[i] > 0.0 && h.held(i) && w.content.enemies[h.kind[i] as usize].boss) {
                run.boss_held += sim::DT;
            }
        }
        for e in w.events.drain(..) {
            match e {
                Event::EnemyHit { damage, weapon, .. } => {
                    assert!(damage.is_finite() && damage >= 0.0, "degats invalides {damage} (arme {weapon})");
                    if let Some(d) = dmg.get_mut(weapon as usize) {
                        *d += damage as f64;
                    }
                }
                Event::BossSpawned { .. } => {
                    run.spawned += 1;
                    boss_since = Some(w.time);
                }
                Event::BossDied { .. } => {
                    run.bosses += 1;
                    if let Some(t0) = boss_since.take() {
                        run.boss_time += w.time - t0;
                    }
                }
                Event::GuestDefeated { .. } => run.guest = true,
                Event::Victory { .. } => run.won = true,
                Event::Revived { fairy: true, .. } => run.falls += 1,
                _ => {}
            }
        }
        // choix de niveau, coffres et recompenses : resolus tout de suite (le jeu ouvre un menu)
        while w.pending_levels > 0 {
            w.pending_levels -= 1;
            let offers = w.roll_offers();
            assert!(!offers.is_empty(), "aucun choix de niveau");
            if run.full.is_none() && offers.iter().all(|o| matches!(o, Offer::Heal | Offer::Rupees)) {
                run.full = Some(w.time);
            }
            let pick = if smart {
                offers.iter().copied().max_by_key(|&o| wish(&w, o)).unwrap()
            } else {
                offers.iter().copied().find(|o| matches!(o, Offer::Evolve(_))).unwrap_or(offers[rng.below(offers.len() as u32) as usize])
            };
            w.apply_offer(pick);
        }
        while let Some(big) = w.pending_chests.pop() {
            w.open_chest(big);
        }
        // Morshu (Master Quest) : un de ses objets, au hasard
        if let n @ 1.. = w.morshu_offer.len() {
            w.morshu_gives(rng.below(n as u32) as usize);
        }
        w.pending_rewards = 0;
        let fused = w.weapons.iter().filter(|s| content.weapons[s.id as usize].evolved).count();
        while run.fusions.len() < fused {
            run.fusions.push(w.time);
        }
        if t % 30 == 0 {
            check(&w, &mut run.peaks);
        }
        if t % 3600 == 3599 {
            run.pace.push(w.player.level);
        }
        if run.won || !w.any_alive() {
            break;
        }
        // le portail de fin s'ouvre apres le boss final : le robot y entre
        if let Some(p) = w.portal {
            w.player.pos = p;
        }
    }
    end(&w);
    run.survived = w.time;
    run.level = w.player.level;
    run.kills = w.player.kills;
    (run.combo, run.mid) = (w.player.combo, w.mid_fight);
    run.damage = dmg
        .into_iter()
        .enumerate()
        .filter(|(_, d)| *d > 0.0)
        .map(|(k, d)| (content.weapon_ids[k].clone(), d))
        .collect();
    run
}

/// Fuit les ennemis proches en tournant autour d'eux, ramasse rubis et coffres, tourne autour du boss a
/// portee de ses armes, dashe quand il est serre.
pub(crate) fn bot_input(w: &World, t: u32) -> PlayerInput {
    let pp = w.player.pos;
    let mut away = Vec2::ZERO;
    let mut close = false;
    for i in 0..w.horde.len() {
        let d = pp - w.horde.pos[i];
        let l2 = d.length_squared();
        if w.horde.hp[i] > 0.0 && l2 < 70.0 * 70.0 {
            away += d / l2.max(1.0);
            close |= l2 < 22.0 * 22.0;
        }
    }
    // caverne du Mad Batter : une graine sur deux y entre ; dedans, droit vers la dalle
    if let Some(move_dir) = w.cave_guide().filter(|_| w.in_cave() || w.prop_seed.is_multiple_of(2)) {
        return PlayerInput { move_dir, ..Default::default() };
    }
    // objet le plus proche (les coffres et objets rares comptent pour plus pres qu'ils ne sont)
    let loot = (0..w.pickups.len())
        .map(|i| {
            let rare = w.pickups.kind[i].is_chest() || w.pickups.kind[i].is_special();
            (w.pickups.pos[i], (w.pickups.pos[i] - pp).length() * if rare { 0.3 } else { 1.0 })
        })
        .filter(|(_, d)| *d < 220.0)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let tangent = Vec2::new(-away.y, away.x);
    let mut dir = away.normalize_or_zero() + tangent.normalize_or_zero() * 0.6;
    if let Some((at, _)) = loot {
        dir += (at - pp).normalize_or_zero() * 0.7;
    }
    if let Some(b) = w.boss_index() {
        // a 60 px du boss : ni trop pres (coups), ni hors de portee des armes
        let to = w.horde.pos[b] - pp;
        dir += to.normalize_or_zero() * (to.length() - 60.0).clamp(-1.0, 1.0);
    }
    // sans menace : promenade lente (le decor et les objets defilent)
    if dir.length_squared() < 0.01 {
        dir = Vec2::from_angle(t as f32 * 0.002);
    }
    PlayerInput { move_dir: dir.normalize_or_zero(), dash: close && t.is_multiple_of(20), ..Default::default() }
}

/// Incoherences : positions et vies invalides, listes sans fin, statistiques d'armes cassees.
pub(crate) fn check(w: &World, peaks: &mut [usize; 4]) {
    let p = &w.player;
    assert!(p.pos.is_finite(), "position du joueur invalide a {:.1} s", w.time);
    assert!(p.hp.is_finite() && p.hp <= p.max_hp + 0.01, "vie du joueur {} / {} a {:.1} s", p.hp, p.max_hp, w.time);
    assert!(p.max_hp > 0.0);
    // cumuls d'objets, de reliques et de fontaines : la vitesse ne s'inverse pas, rien ne devient infini
    let st = &p.stats;
    for v in [p.speed, p.magnet, p.vel.x, p.vel.y, p.invuln, p.dash_cd, p.xp, st.dash_cd, st.armor] {
        assert!(v.is_finite(), "joueur invalide a {:.1} s : {st:?}", w.time);
    }
    // (f32::MAX : intouchable une fois le stage gagne)
    assert!(p.speed > 0.0 && (p.invuln < 60.0 || p.invuln == f32::MAX), "vitesse {} ou invincibilite {} a {:.1} s", p.speed, p.invuln, w.time);
    for i in 0..w.horde.len() {
        assert!(w.horde.pos[i].is_finite() && !w.horde.hp[i].is_nan() && w.horde.power[i].is_finite() && w.horde.power[i] >= 0.0, "ennemi {} invalide a {:.1} s", w.horde.kind[i], w.time);
    }
    for pr in &w.projectiles {
        assert!(pr.pos.is_finite() && pr.vel.is_finite(), "projectile invalide (arme {}) a {:.1} s", pr.weapon, w.time);
    }
    for k in 0..w.pickups.len() {
        assert!(w.pickups.pos[k].is_finite(), "objet au sol invalide a {:.1} s", w.time);
    }
    // attaques des mini-boss
    for v in w.hexes.iter().map(|h| (h.pos, h.damage)).chain(w.blazes.iter().map(|b| (b.to, b.damage))).chain(w.beams.iter().map(|b| (b.dir, b.damage))) {
        assert!(v.0.is_finite() && v.1.is_finite() && v.1 >= 0.0, "attaque de mini-boss invalide a {:.1} s", w.time);
    }
    assert!(w.hexes.len() < 100 && w.blazes.len() < 100 && w.beams.len() < 100, "attaques de mini-boss sans fin a {:.1} s", w.time);
    for ws in &w.weapons {
        let s = &ws.stats;
        assert!(s.cooldown > 0.0 && s.cooldown.is_finite() && s.damage.is_finite() && s.damage >= 0.0 && s.area.is_finite() && s.area > 0.0 && s.duration >= 0.0 && s.speed.is_finite(), "arme {} : {s:?}", ws.id);
    }
    assert!(w.weapons.len() <= w.weapon_slots() && w.passives.len() <= w.passive_slots());
    let now = [w.horde.len(), w.projectiles.len(), w.zones.len(), w.pickups.len()];
    for (pk, n) in peaks.iter_mut().zip(now) {
        *pk = (*pk).max(n);
    }
    // bornes larges : au-dela, une liste grossit sans jamais se vider
    // la horde suit le plafond du stage (jusqu'a 4800) ; les invocations des boss peuvent le depasser un peu
    assert!(now[0] <= w.map.max_enemies as usize + 200 && now[1] < 6000 && now[2] <= 160 && now[3] < 5000, "listes trop longues a {:.1} s : {now:?}", w.time);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn content() -> sim::defs::Content {
        crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    /// Trois stages jusqu'au boss final (invincible) : aucune incoherence, la partie avance jusqu'aux deux
    /// boss. Battre un boss depend des armes tirees au hasard : pas exige ici (voir `soak_stage_end`).
    /// Le robot fuit : avec une arme courte, une graine sur quarante environ ne demarre pas (ici, aucune des trois).
    #[test]
    fn soak_runs_stay_consistent() {
        let c = content();
        for (ch, map, seed) in [("link", "hyrule_field", 1), ("sonic", "ice_lake", 2), ("ganondorf", "pyramid", 4)] {
            let r = play(&c, ch, map, seed, 10.5, true);
            println!("{ch} / {map} : {r:?}");
            assert!(r.level > 10 && r.kills > 300 && r.spawned >= 2, "{ch} / {map} : {r:?}");
        }
    }

    /// 1.4.5 : parties entieres au hasard (personnage, stage, choix du robot), Mode Infini compris, a la
    /// recherche d'une combinaison qui casse le jeu : `SOAK_RUNS=200 cargo test --release -p game soak_random -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn soak_random() {
        let c = content();
        // une partie sur deux avec toute la boutique et toutes les benedictions (harmonie, sorciere, seconde fee...)
        let meta = crate::meta::Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let mut rich = crate::profile::Profile::default();
        rich.shop.extend(meta.shop.iter().map(|s| (s.id.clone(), s.max)));
        rich.blessings.extend(meta.blessings.iter().map(|b| b.id.clone()));
        let full = meta.run_mods(&rich);
        let guests = std::sync::atomic::AtomicU64::new(0);
        let runs: u64 = std::env::var("SOAK_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(48);
        let mut chars: Vec<&String> = c.characters.keys().collect();
        chars.sort();
        let maps: Vec<String> = crate::stages::stage_ids(&c).into_iter().chain(crate::stages::dlc_ids(&c)).chain([crate::quest::FIRST.to_string()]).collect();
        let next = std::sync::atomic::AtomicU64::new(0);
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(2));
        let bad = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if k >= runs {
                        break;
                    }
                    let mut r = sim::rng::Rng::new(k ^ 0xab5e);
                    let (ch, map) = (chars[r.below(chars.len() as u32) as usize], &maps[r.below(maps.len() as u32) as usize]);
                    let run = std::panic::catch_unwind(|| {
                        play_with(&c, ch, map, k, 14.0, |w| {
                            w.player.god = true;
                            if k % 2 == 1 {
                                w.set_mods(full.clone());
                            }
                            // 1.7.1 : toutes les reliques a la fois, le pire cas d'une partie ou les champions les donnent toutes
                            if k.is_multiple_of(3) {
                                meta.relics.iter().for_each(|x| w.add_run_stats(&x.stats));
                            }
                        })
                    });
                    match run {
                        Ok(r) => _ = guests.fetch_add(r.guest as u64, std::sync::atomic::Ordering::Relaxed),
                        Err(_) => bad.lock().unwrap().push(format!("{ch} / {map} graine {k}")),
                    }
                });
            }
        });
        let bad = bad.into_inner().unwrap();
        println!("{runs} parties, {} en erreur, {} mini-boss vaincus", bad.len(), guests.into_inner());
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// La porte de sortie (16 px), l'entree de la caverne (22) et les personnages (12) ne se retrouvent jamais coinces dans le decor,
    /// ni loin de l'endroit voulu.
    #[test]
    fn places_to_reach_are_never_blocked() {
        let c = content();
        for (id, m) in &c.maps {
            let mut rng = sim::rng::Rng::new(7);
            for k in 0..20_000 {
                let (seed, at) = (k % 50, rng.dir() * rng.range(0.0, 30_000.0));
                for r in [12.0, 16.0, 22.0] {
                    let p = sim::props::clear_spot(&m.props, seed, at, r);
                    assert!(sim::props::is_free(&m.props, seed, p, r) && (p - at).length() < 200.0, "{id} {at} {r} : {p}");
                }
            }
        }
    }

    /// Fin de stage avec une arme forte (l'issue ne depend pas du tirage) : boss final vaincu, porte de
    /// sortie ouverte et franchie, victoire.
    #[test]
    fn soak_stage_end() {
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 1);
        w.player.god = true;
        w.weapons.clear();
        w.apply_offer(Offer::NewWeapon(c.weapon_index("master_sword").unwrap()));
        w.skip_to(c.maps["hyrule_field"].final_boss.as_ref().unwrap().at - 5.0);
        let (mut died, mut won) = (false, false);
        for t in 0..150 * 60 {
            w.tick(&bot_input(&w, t));
            for e in w.events.drain(..) {
                died |= matches!(e, Event::BossDied { last: true, .. });
                won |= matches!(e, Event::Victory { .. });
            }
            w.pending_levels = 0;
            w.pending_chests.clear();
            w.pending_rewards = 0;
            if let Some(p) = w.portal {
                w.player.pos = p;
            }
            if won {
                break;
            }
        }
        assert!(died, "boss final pas vaincu en 150 s");
        assert!(won, "porte de sortie : pas de victoire");
    }

    /// Outil d'equilibrage : chaque arme seule, au niveau maximal (fusions comprises), sur le meme stage et
    /// pendant les memes 2 minutes : degats et ennemis vaincus. Stage dur (Pyramide, 6:00 a 8:00) : la
    /// horde est trop forte pour que les armes tuent tout ce qui arrive, les ecarts se voient.
    #[test]
    #[ignore]
    fn soak_weapon_report() {
        let c = content();
        let mut rows = Vec::new();
        for (k, def) in c.weapons.iter().enumerate() {
            let mut cols = [(0.0f64, 0u32); 2];
            // 0 : le robot fuit en tournant ; 1 : il reste sur place (juste pour les armes de contact)
            for (mode, col) in cols.iter_mut().enumerate() {
                let (mut dmg, mut kills) = (0.0f64, 0);
                for seed in 1..=3 {
                    let mut w = World::new(c.clone(), "link", "pyramid", seed);
                    w.player.god = true;
                    w.weapons.clear();
                    w.add_weapon(k as u16);
                    while w.weapon_level(k as u16).is_some_and(|l| l < def.max_level()) {
                        w.apply_offer(Offer::UpgradeWeapon(k as u16));
                    }
                    w.recompute_stats();
                    w.skip_to(360.0);
                    let k0 = w.player.kills;
                    for t in 0..120 * 60 {
                        let input = if mode == 0 { bot_input(&w, t) } else { PlayerInput::default() };
                        w.tick(&input);
                        for e in w.events.drain(..) {
                            if let Event::EnemyHit { damage, .. } = e {
                                dmg += damage as f64;
                            }
                        }
                        w.pending_levels = 0;
                        w.pending_chests.clear();
                        w.pending_rewards = 0;
                    }
                    kills += w.player.kills - k0;
                }
                *col = (dmg / 3.0 / 120.0, kills / 3);
            }
            rows.push((c.weapon_ids[k].clone(), def.evolved, cols));
        }
        rows.sort_by(|a, b| (a.1, b.2[0].0.max(b.2[1].0)).partial_cmp(&(b.1, a.2[0].0.max(a.2[1].0))).unwrap());
        println!("{:22} {:>14} {:>14}", "arme (niveau max)", "fuite deg/s|tues", "sur place");
        for (id, evo, [m, s]) in rows {
            println!("{:22} {:8.0} {:5} {:8.0} {:5}{}", id, m.0, m.1, s.0, s.1, if evo { "  (fusion)" } else { "" });
        }
    }

    /// 1.5.0 : rythme d'une partie : niveau a chaque minute, fusions, moment ou tout est au maximum, chutes, par
    /// profil, difficulte et stage. Premiere ligne : la partie d'un vrai joueur (profil neuf, Normal), a retrouver
    /// partout. Les reglages se lisent dans data/ : rien a recompiler entre deux essais (une minute environ).
    /// `PACE_SEEDS=8 PACE_MAPS=pyramid PACE_ONLY=Heros cargo test --release -p game soak_pace -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn soak_pace() {
        let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
        let seeds: u64 = env("PACE_SEEDS", "6").parse().unwrap();
        let (maps, only) = (env("PACE_MAPS", "hyrule_field,desert,dark_palace,pyramid"), env("PACE_ONLY", ""));
        let c = content();
        let meta = crate::meta::Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        // (nom, difficulte, profil au maximum, Sceaux)
        let cases = [("neuf, Facile", 0, false, false), ("neuf, Normal", 1, false, false), ("maximum, Normal", 1, true, false), ("maximum, Difficile", 2, true, false), ("maximum, Heros", 3, true, false), ("maximum, Heros + Sceaux", 3, true, true)];
        let jobs: Vec<(usize, &str, u64)> = (0..cases.len()).filter(|&k| cases[k].0.contains(&only)).flat_map(|k| maps.split(',').flat_map(move |m| (0..seeds).map(move |s| (k, m, s)))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![None; jobs.len()]);
        std::thread::scope(|sc| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
                sc.spawn(|| loop {
                    let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(k, m, s)) = jobs.get(j) else { break };
                    let (_, diff, full, seals) = cases[k];
                    let mut p = crate::profile::Profile { difficulty: diff, ..Default::default() };
                    if full {
                        p.shop.extend(meta.shop.iter().map(|s| (s.id.clone(), s.max)));
                        p.blessings.extend(meta.blessings.iter().map(|b| b.id.clone()));
                        p.equipped = ["crystal_ball", "pendant_wisdom", "emerald", "green_tunic", "magic_jar", "big_key"].map(String::from).to_vec();
                        p.relics = p.equipped.iter().cloned().collect();
                    }
                    if seals {
                        p.seals.extend(meta.seals.iter().map(|s| s.id.clone()));
                    }
                    let mods = sim::mods::RunMods { revives: u32::MAX, ..meta.run_mods(&p) };
                    let locked: Vec<u16> = if full { vec![] } else { (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].unlock.is_some()).collect() };
                    let r = play_as(&c, "link", m, 50 + s, 11.0, true, |w| {
                        w.set_mods(mods);
                        w.locked_weapons = locked;
                    });
                    out.lock().unwrap()[j] = Some(r);
                });
            }
        });
        let runs: Vec<Run> = out.into_inner().unwrap().into_iter().map(Option::unwrap).collect();
        println!("{:24} {:13} {:>36}   tout au max   fusions (premiere)  chutes  victoires  tues", "", "", "niveau aux minutes 1 a 9");
        println!("{:24} {:13}   4   5  10  13  17  20  25  27  32   jamais       3 (330 s)", "UN VRAI JOUEUR (neuf)", "hyrule_field");
        for (rows, js) in runs.chunks(seeds as usize).zip(jobs.chunks(seeds as usize)) {
            let n = rows.len() as f32;
            let mean = |f: &dyn Fn(&Run) -> f32| rows.iter().map(f).sum::<f32>() / n;
            let pace: String = (0..9).map(|i| format!("{:4.0}", mean(&|r| r.pace.get(i).copied().unwrap_or(r.level) as f32))).collect();
            let full: Vec<f32> = rows.iter().filter_map(|r| r.full).collect();
            let first: Vec<f32> = rows.iter().filter_map(|r| r.fusions.first().copied()).collect();
            let avg = |v: &[f32]| if v.is_empty() { "-".into() } else { format!("{:.0} s", v.iter().sum::<f32>() / v.len() as f32) };
            println!("{:24} {:13}{pace}   {:>7} {}/{}   {:3.1} ({:>5})  {:5.1}   {}/{}  {:6.0}", cases[js[0].0].0, js[0].1, avg(&full), full.len(), rows.len(),
                mean(&|r| r.fusions.len() as f32), avg(&first), mean(&|r| r.falls as f32), rows.iter().filter(|r| r.won).count(), rows.len(), mean(&|r| r.kills as f32));
            // 1.6.1 : combo (points des ennemis, en moyenne) et rythme des victoires, pour regler `combo` de data/rules.ron
            let waits: String = (0..10).map(|i| format!("{:5.1}", mean(&|r| r.waits[i]))).collect();
            let mid: Vec<f32> = rows.iter().filter_map(|r| r.mid).collect();
            println!("{:38}combo x{:.2}, boss du milieu {}, attentes{waits}", "", 1.0 + mean(&|r| r.combo as f32 / 4.0 / r.kills.max(1) as f32), avg(&mid));
        }
    }

    /// Essai : rythme du Boss Rush, moyenne de `PACE_SEEDS` graines par etape : arrivee du boss, duree du combat, niveau, chutes
    /// (robot aux vies infinies), ennemis en vie a l'arrivee du boss, vaincus. `PACE_RUSH` : reglages a essayer, separes par « ; » :
    /// monstres (premiere, derniere etape), vie des boss (premiere, derniere), experience, puissance a la fin, puis
    /// (facultatif) la vie de chacun des douze boss ; 1,1,1,1,1,1 : comme dans le jeu.
    #[test]
    #[ignore]
    fn rush_pace() {
        let seeds: u64 = std::env::var("PACE_SEEDS").map_or(4, |s| s.parse().unwrap());
        let meta = crate::meta::Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let sets = std::env::var("PACE_RUSH").unwrap_or("1,1,1,1,1,1".into());
        for set in sets.split(';') {
            let v: Vec<f32> = set.split(',').map(|x| x.trim().parse().unwrap()).collect();
            let mut c = content();
            let map = c.maps.get_mut("boss_rush").unwrap();
            map.xp *= v[4];
            for (k, s) in map.rush.iter_mut().enumerate() {
                let u = k as f32 / 11.0;
                s.rate *= v[0] + (v[1] - v[0]) * u;
                s.boss.hp = s.boss.hp.map(|h| h * v.get(6 + k).copied().unwrap_or(v[2] + (v[3] - v[2]) * u));
                s.power *= 1.0 + (v[5] - 1.0) * u;
            }
            for (name, full) in [("neuf", 0), ("moyen", 1), ("au maximum", 2)] {
                let runs: Vec<Vec<[f32; 7]>> = std::thread::scope(|sc| {
                    let one = |s: u64| {
                        let mut p = crate::profile::Profile { difficulty: 1, ..Default::default() };
                        if full > 0 {
                            p.shop.extend(meta.shop.iter().map(|s| (s.id.clone(), if full == 2 { s.max } else { s.max / 2 })));
                            p.blessings.extend(meta.blessings.iter().take(if full == 2 { 99 } else { 4 }).map(|b| b.id.clone()));
                            p.equipped = ["crystal_ball", "pendant_wisdom", "emerald", "green_tunic", "magic_jar"][if full == 2 { 0 } else { 2 }..].iter().map(|s| s.to_string()).collect();
                            p.relics = p.equipped.iter().cloned().collect();
                        }
                        let mut w = World::new(c.clone(), "link", "boss_rush", 70 + s);
                        w.set_mods(sim::mods::RunMods { revives: u32::MAX, ..meta.run_mods(&p) });
                        let (mut out, mut from, mut falls, mut alive) = (vec![], 0.0, 0, 0);
                        for t in 0..60 * 3600 {
                            w.tick(&bot_input(&w, t));
                            for e in std::mem::take(&mut w.events) {
                                match e {
                                    Event::BossSpawned { .. } => (from, alive) = (w.time, w.horde.len()),
                                    Event::BossDied { .. } => {
                                        out.push([from, w.time - from, w.player.level as f32, falls as f32, alive as f32, w.player.kills as f32, w.player.rupees as f32]);
                                        falls = 0;
                                    }
                                    Event::Revived { fairy: true, .. } => falls += 1,
                                    _ => {}
                                }
                            }
                            while w.pending_levels > 0 {
                                w.pending_levels -= 1;
                                let o = w.roll_offers();
                                let pick = o.iter().copied().max_by_key(|&o| wish(&w, o)).unwrap();
                                w.apply_offer(pick);
                            }
                            while let Some(big) = w.pending_chests.pop() {
                                w.open_chest(big);
                            }
                            w.pending_rewards = 0;
                            if w.won || w.portal.is_some() {
                                break;
                            }
                        }
                        out
                    };
                    let hs: Vec<_> = (0..seeds).map(|s| sc.spawn(move || one(s))).collect();
                    hs.into_iter().map(|h| h.join().unwrap()).collect()
                });
                println!("--- {set} | profil {name}");
                let col = |k: usize, f: usize| runs.iter().filter_map(|r| r.get(k)).map(|r| r[f]).sum::<f32>() / runs.iter().filter(|r| r.len() > k).count().max(1) as f32;
                for (label, f) in [("arrivee", 0), ("combat s", 1), ("niveau", 2), ("chutes", 3), ("en vie", 4), ("vaincus", 5), ("rubis", 6)] {
                    let row: String = (0..12).map(|k| if f == 0 { format!("{:>7}", crate::stages::fmt_time(col(k, f))) } else if f == 3 { format!("{:7.1}", col(k, f)) } else { format!("{:7.0}", col(k, f)) }).collect();
                    println!("{label:9}{row}");
                }
                println!("fin {} | chutes {:.1}", crate::stages::fmt_time(col(11, 0) + col(11, 1)), (0..12).map(|k| col(k, 3)).sum::<f32>());
            }
        }
    }

    #[test]
    #[ignore]
    fn soak_report() {
        let c = content();
        let mut total: std::collections::BTreeMap<String, f64> = Default::default();
        for map in crate::stages::stage_ids(&c) {
            for (k, ch) in ["link", "sonic", "ganondorf", "zelda"].into_iter().enumerate() {
                let r = play(&c, ch, &map, 100 + k as u64, 11.0, false);
                let top: Vec<String> = r.damage.iter().map(|(w, d)| format!("{w} {:.0}k", d / 1000.0)).collect();
                println!("{map:15} {ch:10} {:6.1} s  niv {:3}  tues {:5}  boss {}  {}  pics {:?}  {}",
                    r.survived, r.level, r.kills, r.bosses, if r.won { "GAGNE" } else { "     " }, r.peaks, top.join(", "));
                for (w, d) in r.damage {
                    *total.entry(w).or_default() += d;
                }
            }
        }
        println!("\ndegats cumules par arme :");
        let mut v: Vec<_> = total.into_iter().collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (w, d) in v {
            println!("  {w:20} {:.0}k", d / 1000.0);
        }
    }
    /// Fin de partie au plus dur : profil au maximum (boutique, Grande Fee), difficulte `SOAK_DIFF`
    /// (Heros par defaut) et les cinq Sceaux, sur les trois derniers stages, fees illimitees : chutes par partie.
    /// `cargo test --release -p game soak_endgame -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn soak_endgame() {
        let c = content();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = crate::meta::Meta::load(&root);
        let mut p = crate::profile::Profile::default();
        for s in &meta.shop {
            p.shop.insert(s.id.clone(), s.max);
        }
        p.blessings.extend(meta.blessings.iter().map(|b| b.id.clone()));
        p.difficulty = std::env::var("SOAK_DIFF").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
        p.seals.extend(meta.seals.iter().map(|s| s.id.clone()));
        let mods = meta.run_mods(&p);
        let jobs: Vec<(String, &str, u64)> = ["thieves_town", "ice_lake", "pyramid"]
            .iter()
            .flat_map(|m| ["link", "sonic", "ganondorf", "zelda"].into_iter().flat_map(move |ch| (0..3).map(move |s| (m.to_string(), ch, 7 + s))))
            .collect();
        let runs: Vec<(String, Run)> = std::thread::scope(|sc| {
            let hs: Vec<_> = jobs
                .iter()
                .map(|(m, ch, s)| {
                    let (c, mut mods) = (&c, mods.clone());
                    // fees illimitees : on compte les chutes sur une partie complete
                    mods.revives = u32::MAX;
                    sc.spawn(move || (m.clone(), play_with(c, ch, m, *s, 11.0, |w| w.set_mods(mods))))
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for m in ["thieves_town", "ice_lake", "pyramid"] {
            let r: Vec<&Run> = runs.iter().filter(|(x, _)| x == m).map(|(_, r)| r).collect();
            let falls = r.iter().map(|r| r.falls).sum::<u32>() as f32 / r.len() as f32;
            let won = r.iter().filter(|r| r.won).count();
            let lvl = r.iter().map(|r| r.level).sum::<u32>() as f32 / r.len() as f32;
            println!("{m:14} chutes moyennes {falls:5.1}   niveau {lvl:4.1}   victoires {won}/{}", r.len());
        }
    }

    /// Cout d'un pas de simulation avec une grande horde qui suit le joueur, et empreinte finale (une optimisation ne doit
    /// pas la changer) : `cargo test --release -p game sim_cost -- --ignored --nocapture --test-threads 1`.
    #[test]
    #[ignore]
    fn sim_cost() {
        let c = content();
        for (map, n) in [("hyrule_field", 2000), ("hyrule_field", 4800), ("pyramid", 4800)] {
            let mut w = World::new(c.clone(), "link", map, 7);
            w.player.god = true;
            w.spawning = false;
            for k in 0..n {
                let kind = c.enemy_index(["soldier_green", "soldier_blue", "rat", "rope", "keese"][k % 5]).expect("ennemi");
                let p = w.rng.dir() * w.rng.range(40.0, 370.0);
                let i = w.spawn_enemy(kind, p);
                w.horde.hp[i] = 1e9;
            }
            let t0 = std::time::Instant::now();
            for t in 0..1200 {
                let a = t as f32 / 200.0;
                w.tick(&PlayerInput { move_dir: Vec2::new((a % 2.0) - 1.0, (a * 0.7 % 2.0) - 1.0), ..Default::default() });
                w.events.clear();
            }
            println!("{map} {n} : {:.3} ms/pas, empreinte {:x}", t0.elapsed().as_secs_f64() * 1000.0 / 1200.0, w.checksum());
        }
    }
}

