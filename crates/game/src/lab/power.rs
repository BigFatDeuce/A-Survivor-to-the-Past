//! Force des armes : degats par seconde sur une minute, dans chaque situation et a chaque etat de l'arme ; ce que chaque bonus
//! change ; les duos.
use super::bench::{comfort, distances, measure, Bench, Scene, Setup, METRICS, SPOTS};
use super::run::{par, sample, short, table, Lab};
use serde_json::{json, Value};
use sim::defs::Stat;

/// Boss du 1 contre 1 : tous ceux qui finissent un stage.
const BOSSES: [&str; 10] = ["armos_knight", "agahnim", "lanmola", "helmasaur_king", "moldorm", "arrghus", "mothula", "blind", "kholdstare", "ganon"];
/// Duree d'une mesure (s).
const SECS: f32 = 60.0;

/// Etat d'une arme : un niveau sans aucun bonus, puis le dernier niveau avec chaque bonus a son maximum, puis avec tout ce que le
/// jeu peut donner, sans maximum.
#[derive(Clone, Copy, PartialEq)]
enum State {
    Level(u32),
    Capped,
    Free,
}

impl State {
    fn name(self) -> String {
        match self {
            State::Level(l) => l.to_string(),
            State::Capped => "cap".into(),
            State::Free => "libre".into(),
        }
    }

    fn setup(self, lab: &Lab, k: usize, scene: Scene) -> Setup {
        let id = &lab.c.weapon_ids[k];
        match self {
            State::Level(l) => Setup::of(id, l, scene),
            State::Capped => Setup { stats: lab.c.rules.caps.clone(), ..Setup::of(id, 0, scene) },
            State::Free => Setup { stats: super::most(&lab.c, &lab.meta), caps: false, ..Setup::of(id, 0, scene) },
        }
    }
}

fn arms(lab: &Lab) -> Vec<usize> {
    (0..lab.c.weapons.len()).filter(|&k| lab.wants(&lab.c.weapon_ids[k])).collect()
}

/// Une partie du banc, `SECS` secondes : valeurs de `METRICS`.
fn play(lab: &Lab, s: &Setup) -> Vec<f64> {
    let (mut w, mut b) = Bench::new(&lab.c, &lab.shot_hit, s, false);
    b.run(&mut w, SECS);
    b.meter.values().to_vec()
}

/// Chaque arme, dans chaque etat : la foule, un boss seul (chacun des dix), un boss dans la foule, une cible immobile ; sa zone et
/// sa portee.
pub fn power(lab: &Lab) -> Value {
    let states: Vec<(usize, State)> = arms(lab)
        .into_iter()
        .flat_map(|k| {
            let top = lab.c.weapons[k].max_level();
            (1..=top).map(State::Level).chain([State::Capped, State::Free]).map(move |s| (k, s))
        })
        .collect();
    let near = par(&states, |&(k, s)| comfort(&lab.c, &lab.shot_hit, &s.setup(lab, k, Scene::Target)));
    let at = |i: usize, scene| Setup { near: near[i], distance: near[i], ..states[i].1.setup(lab, states[i].0, scene) };

    // la foule et le boss dans la foule : autant de parties qu'il en faut ; les boss seuls : un par partie
    let kinds = [("foule", Scene::Crowd), ("boss_foule", Scene::BossCrowd)];
    let cells: Vec<(usize, usize)> = (0..states.len()).flat_map(|i| (0..kinds.len()).map(move |s| (i, s))).collect();
    let runs = sample(lab, &cells, |r| if r[1] > 0.0 { r[1] } else { r[0] }, |&(i, s), seed| play(lab, &Setup { seed, ..at(i, kinds[s].1) }));
    let duel: Vec<(usize, usize)> = (0..states.len()).flat_map(|i| (0..BOSSES.len()).map(move |b| (i, b))).collect();
    let duels = par(&duel, |&(i, b)| play(lab, &Setup { boss: BOSSES[b].into(), seed: b as u64 + 1, ..at(i, Scene::Boss) }));
    let still = par(&(0..states.len()).collect::<Vec<_>>(), |&i| {
        let zone = measure(&lab.c, &lab.shot_hit, &at(i, Scene::Grid), 12.0, 1, true)["zone"].clone();
        (play(lab, &at(i, Scene::Target)), distances(&lab.c, &lab.shot_hit, &at(i, Scene::Target), 4), zone)
    });
    let arsenal = (0..lab.c.weapons.len()).map(|k| json!({ "id": lab.c.weapon_ids[k], "fusion": lab.c.weapons[k].evolved, "kind": format!("{:?}", lab.c.weapons[k].kind), "levels": lab.c.weapons[k].max_level() }));
    json!({
        "metrics": METRICS,
        "bosses": BOSSES,
        "spots": SPOTS,
        "secs": SECS,
        "most": super::most(&lab.c, &lab.meta),
        "weapons": arsenal.collect::<Vec<_>>(),
        "rows": states.iter().enumerate().map(|(i, &(k, s))| {
            let mut scenes: serde_json::Map<String, Value> =
                kinds.iter().enumerate().map(|(n, (name, _))| (name.to_string(), table(&runs[i * kinds.len() + n]))).collect();
            scenes.insert("boss".into(), table(&duels[i * BOSSES.len()..(i + 1) * BOSSES.len()]));
            scenes.insert("cible".into(), table(std::slice::from_ref(&still[i].0)));
            json!({
                "id": lab.c.weapon_ids[k], "state": s.name(), "near": near[i], "scenes": scenes,
                "reach": still[i].1.iter().map(|&v| short(v)).collect::<Vec<_>>(), "zone": still[i].2,
            })
        }).collect::<Vec<_>>(),
    })
}

/// Ce que chaque objet, et chaque bonus a son maximum, change a chaque arme au dernier niveau : degats autour (quadrillage
/// d'ennemis immobiles), degats sur une cible, zone couverte, portee, touches. Scenes immobiles et memes graines : un bonus sans
/// effet donne exactement zero.
pub fn links(lab: &Lab) -> Value {
    let c = &lab.c;
    let useful = |s: Stat| matches!(s, Stat::Might | Stat::Area | Stat::Cooldown | Stat::Amount | Stat::Duration | Stat::Speed | Stat::Luck);
    // rien, chaque bonus a son maximum, chaque objet au dernier niveau
    let mut boosts: Vec<(String, Setup)> = vec![("rien".into(), Setup::default())];
    boosts.extend(c.rules.caps.iter().filter(|x| useful(x.0)).map(|&x| (format!("{:?}", x.0), Setup { stats: vec![x], ..Default::default() })));
    boosts.extend(c.passive_ids.iter().map(|p| (p.clone(), Setup { items: vec![(p.clone(), 0)], ..Default::default() })));
    let mine = arms(lab);
    let near = par(&mine, |&k| comfort(c, &lab.shot_hit, &Setup::of(&c.weapon_ids[k], 0, Scene::Target)));
    let cells: Vec<(usize, usize)> = (0..mine.len()).flat_map(|i| (0..boosts.len()).map(move |b| (i, b))).collect();
    let got = par(&cells, |&(i, b)| {
        let base = Setup { weapons: vec![(c.weapon_ids[mine[i]].clone(), 0)], distance: near[i], ..boosts[b].1.clone() };
        let of = |scene, secs| measure(c, &lab.shot_hit, &Setup { scene, ..base.clone() }, secs, 2, scene == Scene::Grid);
        let (around, one) = (of(Scene::Grid, 20.0), of(Scene::Target, 30.0));
        let v = |x: &Value, k: &str| short(x[k].as_f64().unwrap_or(0.0));
        [v(&around, "dps"), v(&one, "dps"), v(&around["zone"], "tiles"), v(&around, "reach"), v(&around, "hits")]
    });
    json!({
        "metrics": ["foule", "cible", "zone", "portee", "touches"],
        "boosts": boosts.iter().map(|b| &b.0).collect::<Vec<_>>(),
        "rows": mine.iter().zip(got.chunks(boosts.len())).map(|(&k, r)| json!({ "id": c.weapon_ids[k], "values": r })).collect::<Vec<_>>(),
    })
}

/// Deux armes portees ensemble (dernier niveau) : degats du duo, et la somme des deux seules dans les memes parties. Un ecart
/// vient de ce que l'une fait aux ennemis de l'autre : figes, repousses, rassembles.
pub fn duos(lab: &Lab) -> Value {
    let c = &lab.c;
    let mine = arms(lab);
    let near = par(&mine, |&k| comfort(c, &lab.shot_hit, &Setup::of(&c.weapon_ids[k], 0, Scene::Target)));
    // chaque arme seule, puis chaque paire
    let mut cells: Vec<(usize, usize)> = (0..mine.len()).map(|i| (i, i)).collect();
    cells.extend((0..mine.len()).flat_map(|i| (i + 1..mine.len()).map(move |j| (i, j))));
    let got = par(&cells, |&(i, j)| {
        let mut weapons = vec![(c.weapon_ids[mine[i]].clone(), 0)];
        if j != i {
            weapons.push((c.weapon_ids[mine[j]].clone(), 0));
        }
        let of = |scene, boss: &str, seed| play(lab, &Setup { weapons: weapons.clone(), scene, boss: boss.into(), near: near[i].min(near[j]), seed, ..Default::default() })[0];
        let crowd = (1..=3).map(|s| of(Scene::Crowd, "", s)).sum::<f64>() / 3.0;
        let duel = ["armos_knight", "moldorm", "ganon"].iter().map(|b| of(Scene::Boss, b, 1)).sum::<f64>() / 3.0;
        [short(crowd), short(duel)]
    });
    json!({
        "ids": mine.iter().map(|&k| &c.weapon_ids[k]).collect::<Vec<_>>(),
        "alone": &got[..mine.len()],
        "pairs": cells[mine.len()..].iter().zip(&got[mine.len()..]).map(|(&(i, j), v)| json!([i, j, v[0], v[1]])).collect::<Vec<_>>(),
    })
}
