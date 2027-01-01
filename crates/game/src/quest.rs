//! Master Quest : des stages tires au sort a la suite, avec le meme heros, jusqu'a la mort. Ici : l'etat garde dans le profil
//! et ses regles ; la clairiere de l'arbre Mojo est dans `glade.rs`, la force des stages dans `sim::quest`.
use crate::meta::Meta;
use crate::profile::Profile;
use sim::defs::{Content, Stat};
use sim::quest::{Carry, Quest};
use sim::rng::Rng;
use sim::World;

/// Rubis rouges de chaque victoire ; la derniere valeur vaut pour toutes les suivantes.
pub const PRIZES: [u64; 5] = [50_000, 100_000, 200_000, 400_000, 1_000_000];

/// Rubis rouges de la `n`e victoire (1 : la premiere).
pub fn prize(n: u32) -> u64 {
    PRIZES[(n.max(1) as usize - 1).min(PRIZES.len() - 1)]
}

/// Totaux de la quete, montres par l'arbre a la fin.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Totals {
    pub kills: u64,
    pub time: f64,
    pub bosses: u32,
    pub guests: u32,
    pub elites: u32,
    pub chests: u32,
    /// Rubis verts ramasses, rubis rouges gagnes (stages et victoires).
    pub rupees: u64,
    pub red: u64,
    pub damage: f64,
    pub combo: u32,
    pub level: u32,
    /// Armes nees des fusions de l'arbre, bonus qu'il a donnes.
    pub fusions: Vec<String>,
    pub gifts: u32,
    /// Stages gagnes, dans l'ordre ; celui de la mort.
    pub stages: Vec<String>,
    pub fell: Option<String>,
}

/// Quete en cours (gardee dans le profil).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Run {
    pub character: String,
    /// Reliques choisies devant l'arbre ; vide et `ready` faux : pas encore choisies.
    pub relics: Vec<String>,
    pub ready: bool,
    pub wins: u32,
    /// Stages deja tires dans ce tour (les 18 passent avant qu'un seul revienne).
    pub seen: Vec<String>,
    pub carry: Option<Carry>,
    /// Bonus gagnes en route (champions, sorciere, arbre), en plus de ceux du depart.
    pub extra: Vec<(Stat, f32)>,
    /// Stage en cours : le jeu s'est ferme pendant la partie s'il est encore la au lancement.
    pub stage: Option<String>,
    /// La partie interrompue a deja ete rejouee une fois : la prochaine compte comme une mort.
    pub retried: bool,
    /// L'arbre doit encore une fusion ou un bonus.
    pub owed: bool,
    /// Le heros est mort : clairiere grise, puis plus rien.
    pub dead: bool,
    pub seed: u64,
    pub total: Totals,
}

impl Run {
    pub fn new(character: &str, seed: u64) -> Run {
        Run { character: character.into(), seed, ..Default::default() }
    }

    /// Partie qui vient ou en cours (1 : la premiere).
    pub fn game(&self) -> u32 {
        self.wins + 1
    }

    /// Hasard propre a la partie qui vient : quitter et revenir ne change ni le stage ni les bonus proposes.
    fn rng(&self, salt: u64) -> Rng {
        Rng::new(self.seed ^ (self.wins as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt)
    }

    /// Stage suivant, au hasard parmi ceux pas encore joues dans ce tour.
    pub fn draw_stage(&mut self, all: &[String]) -> String {
        let mut left: Vec<&String> = all.iter().filter(|s| !self.seen.contains(s)).collect();
        if left.is_empty() {
            // nouveau tour : tout revient, sauf le stage qu'on quitte
            let last = self.seen.pop();
            self.seen.clear();
            left = all.iter().filter(|s| Some(*s) != last.as_ref()).collect();
        }
        let pick = left[self.rng(0x57A6E).below(left.len() as u32) as usize].clone();
        self.seen.push(pick.clone());
        pick
    }

    /// Modificateurs de la partie qui vient. `base` : ceux du profil de la quete (`rules`) pour ce heros.
    pub fn mods(&self, base: sim::mods::RunMods) -> sim::mods::RunMods {
        let quest = Quest { game: self.game(), carry: self.carry.clone() };
        let mut m = base;
        // la mort est definitive : aucune fee
        m.revives = 0;
        m.enemy_hp *= quest.step();
        m.spawn_rate *= quest.step();
        m.stats.extend(self.extra.iter().copied());
        m.quest = Some(Box::new(quest));
        m
    }

    /// Partie gagnee : le heros `w` est garde, l'arbre lui doit une fusion ou un bonus. Rend les rubis rouges de la victoire.
    pub fn win(&mut self, w: &World, base: usize) -> u64 {
        self.carry = Some(w.carry());
        self.extra = w.mods.stats.get(base..).unwrap_or_default().to_vec();
        self.wins += 1;
        self.owed = true;
        if let Some(s) = self.stage.take() {
            self.total.stages.push(s);
        }
        let p = prize(self.wins);
        self.total.red += p;
        p
    }

    pub fn die(&mut self) {
        self.total.fell = self.stage.take();
        self.dead = true;
        self.owed = false;
    }

    /// Trois bonus au hasard parmi les statistiques pas au plafond ; vie, armure et regeneration n'en ont pas : il en reste toujours.
    pub fn gifts(&self, w: &World) -> Vec<(Stat, f32)> {
        let mut pool: Vec<(Stat, f32)> = crate::reward::BLESSINGS.iter().copied().filter(|b| w.has_room(b.0)).collect();
        let mut rng = self.rng(0x61F7);
        let mut out = Vec::new();
        while out.len() < 3 && !pool.is_empty() {
            out.push(pool.swap_remove(rng.below(pool.len() as u32) as usize));
        }
        out
    }
}

/// Vie et nombre des monstres a la `n`e partie, par rapport a la premiere.
pub fn power(n: u32) -> f32 {
    Quest { game: n, carry: None }.step()
}

/// Quete finie, gardee pour les classements : stages gagnes, puis le temps tenu.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Done {
    pub character: String,
    /// Graine de la quete : elle la reconnait d'un appareil a l'autre.
    pub seed: u64,
    pub wins: u32,
    pub time: f64,
    pub kills: u64,
    pub level: u32,
    /// Jour et heure (s, comme `ScoreRecord::at`).
    pub at: u64,
    pub stages: Vec<String>,
    pub fell: Option<String>,
    /// Armes (et leur niveau) et reliques du heros a sa mort.
    pub weapons: Vec<(String, u32)>,
    pub items: Vec<(String, u32)>,
    pub relics: Vec<String>,
    /// Recue par le classement en ligne.
    pub sent: bool,
}

/// Quetes gardees dans le profil.
pub const KEPT: usize = 10;

impl Done {
    pub fn of(q: &Run, at: u64) -> Done {
        let c = q.carry.as_ref();
        Done {
            character: q.character.clone(),
            seed: q.seed,
            wins: q.wins,
            time: q.total.time,
            kills: q.total.kills,
            level: q.total.level,
            at,
            stages: q.total.stages.clone(),
            fell: q.total.fell.clone(),
            weapons: c.map(|c| c.weapons.iter().map(|w| (w.0.clone(), w.1)).collect()).unwrap_or_default(),
            items: c.map(|c| c.passives.clone()).unwrap_or_default(),
            relics: q.relics.clone(),
            sent: false,
        }
    }

    pub fn build(&self) -> crate::profile::Build {
        crate::profile::Build { weapons: self.weapons.clone(), items: self.items.clone(), relics: self.relics.clone(), skin: String::new() }
    }

    /// Ordre du classement : le plus de stages gagnes, puis celui qui a tenu le plus longtemps.
    pub fn better(&self, o: &Done) -> bool {
        (self.wins, self.time) > (o.wins, o.time)
    }
}

/// Stages de la quete : ceux d'A Link to the Past (sans le Boss Rush) puis ceux de The Minish Cap.
pub fn stages(c: &Content) -> Vec<String> {
    let mut v = crate::stages::stage_ids(c);
    v.retain(|s| s != crate::stages::RUSH);
    v.extend(crate::stages::dlc_ids(c));
    v
}

/// Ganon et Vaati battus au moins une fois chacun ; un prestige n'y change rien.
pub fn open(p: &Profile) -> bool {
    p.quest_open || ((p.won("pyramid") || p.ending || p.prestige > 0) && (p.won(sim::quest::STRENGTH) || p.ending_minish))
}

/// Profil des regles : toute la boutique, toutes les benedictions, les six Sceaux, la difficulte la plus dure, les reliques choisies.
pub fn rules(meta: &Meta, p: &Profile, relics: &[String]) -> Profile {
    Profile {
        difficulty: DIFFICULTY,
        seals: meta.seals.iter().map(|s| s.id.clone()).collect(),
        equipped: relics.to_vec(),
        relics: relics.iter().cloned().collect(),
        weapons: p.weapons.clone(),
        ..meta.all_bought()
    }
}

/// Heros : la quete s'adresse a ceux qui ont tout battu.
pub const DIFFICULTY: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;
    use sim::quest::{crowd, match_strength, STRENGTH};

    fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Chaque stage, a chaque minute, a la force du dernier (vie a abattre par seconde, degats) ; les ecarts restent jouables.
    #[test]
    fn every_stage_has_the_last_strength() {
        let c = crate::content::load_content(&root());
        let all = stages(&c);
        assert_eq!(all.len(), 18);
        for id in &all {
            let m = &c.maps[id];
            let mut line = format!("{id:17}");
            for t in [0.0f32, 30.0, 60.0, 120.0, 240.0, 400.0, 569.0, 899.0] {
                let (own, goal, k) = (crowd(&c, m, t), crowd(&c, &c.maps[STRENGTH], t), match_strength(&c, m, t));
                line += &format!(" {:4.1}/{:4.2}/{:4.2}", k.rate, k.hp, k.damage);
                assert!((own.rate * own.hp * k.rate * k.hp / (goal.rate * goal.hp) - 1.0).abs() < 1e-3, "{id} a {t}");
                assert!((own.damage * k.damage / goal.damage - 1.0).abs() < 1e-3, "{id} a {t}");
                assert!(k.rate < 6.0 && k.hp < 12.0 && k.hp > 0.2 && k.damage < 4.0, "{id} a {t} : {k:?}");
            }
            println!("{line}");
        }
    }

    /// Premiere partie : l'heure du stage. Ensuite de la 5e minute a la fin, sans saut ; la 11e partie a le double de monstres et de vie.
    #[test]
    fn later_games_climb_from_the_fifth_minute() {
        use sim::quest::{AGAIN, LENGTH};
        let at = |game, t| Quest { game, carry: None }.clock(t);
        assert_eq!((at(1, 0.0), at(1, 200.0)), (0.0, 200.0));
        for game in [2, 7] {
            assert_eq!(at(game, 0.0), AGAIN);
            assert!((0..700).all(|t| (0.0..1.01).contains(&(at(game, t as f32 + 1.0) - at(game, t as f32)))));
            assert_eq!(at(game, LENGTH), LENGTH);
        }
        assert!(power(1) == 1.0 && (power(2) - 1.1).abs() < 1e-5 && (power(11) - 2.0).abs() < 1e-5);
    }

    /// Essai : des quetes entieres jouees par un robot (mortel, `QUEST_GOD=1` : invincible), fusions de l'arbre comprises.
    /// `QUEST_SEEDS`, `QUEST_DIFF` (rangs de difficulte), `QUEST_GAMES`, `QUEST_MAPS` (premier stage impose).
    #[test]
    #[ignore]
    fn quest_pace() {
        let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
        let (seeds, games): (u64, u32) = (env("QUEST_SEEDS", "3").parse().unwrap(), env("QUEST_GAMES", "3").parse().unwrap());
        let (diffs, maps, god) = (env("QUEST_DIFF", "3"), env("QUEST_MAPS", ""), env("QUEST_GOD", "") == "1");
        let c = crate::content::load_content(&root());
        let meta = Meta::load(&root());
        let all = stages(&c);
        let firsts: Vec<String> = if maps.is_empty() { all.clone() } else { maps.split(',').map(String::from).collect() };
        let jobs: Vec<(usize, String, u64)> = diffs.split(',').map(|d| d.parse().unwrap()).flat_map(|d| firsts.iter().flat_map(move |m| (0..seeds).map(move |s| (d, m.clone(), s)))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![String::new(); jobs.len()]);
        std::thread::scope(|sc| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
                sc.spawn(|| loop {
                    let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((d, m, s)) = jobs.get(j) else { break };
                    let relics = ["crystal_ball", "pendant_wisdom", "emerald", "green_tunic", "magic_jar", "big_key"].map(String::from).to_vec();
                    let p = Profile { difficulty: *d, ..rules(&meta, &Profile::default(), &relics) };
                    let base = meta.run_mods(&p);
                    let mut q = Run::new("link", 900 + s);
                    let mut line = format!("d{d} {m:17} {s}");
                    for g in 0..games {
                        let map = if g == 0 { m.clone() } else { q.draw_stage(&all) };
                        q.stage = Some(map.clone());
                        let mods = q.mods(base.clone());
                        let n = mods.stats.len() - q.extra.len();
                        let end = std::cell::RefCell::new(None);
                        let r = crate::soak::play_out(&c, "link", &map, 70 + s * 13 + g as u64, |w| { w.set_mods(mods.clone()); w.player.god = god; }, |w| *end.borrow_mut() = Some(w.clone()));
                        line += &format!(" | {map:.12} {:3.0}s niv {:3} tues {:5} boss {}/{} {:3.0}s {}", r.survived, r.level, r.kills, r.bosses, r.spawned, r.boss_time, if r.won { "OK" } else { "mort" });
                        if !r.won { break; }
                        let mut w = end.into_inner().unwrap();
                        let f = w.tree_fusions();
                        if let Some(&(slot, into)) = f.first() { w.tree_fuse(slot, into); } else { let b = q.gifts(&w)[0]; w.add_run_stats(&[b]); }
                        q.win(&w, n);
                    }
                    println!("{line}");
                    out.lock().unwrap()[j] = line;
                });
            }
        });
        println!("----");
        out.into_inner().unwrap().iter().for_each(|l| println!("{l}"));
    }
}
