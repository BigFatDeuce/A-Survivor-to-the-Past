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

/// Premier stage de chaque quete, qui n'existe que dans ce mode (`data/maps`, ordre 0).
pub const FIRST: &str = "inside_deku";
/// Fees de chaque partie : le heros se releve deux fois.
pub const FAIRIES: u32 = 2;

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
    /// Stages deja tires dans ce tour (les 18 passent avant qu'un seul revienne) ; le tour continue d'une quete a l'autre
    /// (`Profile::quest_bag`).
    pub seen: Vec<String>,
    pub carry: Option<Carry>,
    /// Bonus gagnes en route (champions, sorciere, arbre), en plus de ceux du depart.
    pub extra: Vec<(Stat, f32)>,
    /// Stage en cours : le jeu s'est ferme pendant la partie s'il est encore la au lancement.
    pub stage: Option<String>,
    /// Le heros est parti dans ce stage et n'en est pas revenu (`came_back`).
    pub started: bool,
    /// La partie interrompue a deja ete rejouee une fois : la prochaine compte comme une mort.
    pub retried: bool,
    /// L'arbre doit encore une fusion ou un bonus.
    pub owed: bool,
    /// Le heros est mort : clairiere grise, puis plus rien.
    pub dead: bool,
    pub seed: u64,
    pub total: Totals,
    /// Replay de la derniere partie finie (cle de son fichier) et version du jeu qui l'a enregistre.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay: Option<(String, String)>,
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

    /// Stage suivant : l'interieur de l'arbre d'abord, puis au hasard parmi ceux pas encore joues dans ce tour.
    pub fn draw_stage(&mut self, all: &[String]) -> String {
        if self.wins == 0 {
            return FIRST.into();
        }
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
        m.revives = FAIRIES;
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
        self.started = false;
        if let Some(s) = self.stage.take() {
            self.total.stages.push(s);
        }
        let p = prize(self.wins);
        self.total.red += p;
        p
    }

    /// De retour a la clairiere sans avoir fini le stage (jeu ferme, stage quitte) : `Some(true)` la partie recommence, une
    /// seule fois par quete ; `Some(false)` la quete est perdue. Revenir sans etre reparti ne coute rien.
    pub fn came_back(&mut self) -> Option<bool> {
        if !std::mem::take(&mut self.started) || self.stage.is_none() || self.dead {
            return None;
        }
        Some(!std::mem::replace(&mut self.retried, true))
    }

    pub fn die(&mut self) {
        self.started = false;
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
    /// Replay de la derniere partie, celle de la mort (`Run::replay`) : envoye avec la quete, le serveur le rejoue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay: Option<(String, String)>,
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
            replay: q.replay.clone(),
        }
    }

    pub fn build(&self) -> crate::profile::Build {
        crate::profile::Build { weapons: self.weapons.clone(), items: self.items.clone(), relics: self.relics.clone(), skin: String::new() }
    }

    /// Peut partir en ligne : au moins un stage gagne, et un replay que le verificateur sait rejouer.
    pub fn publishable(&self) -> bool {
        !self.sent && self.wins > 0 && self.replay.as_ref().is_some_and(|r| crate::replay::exact(&r.1, crate::title::VERSION))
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

/// Ganon et Vaati battus au moins une fois chacun, ou un prestige : il efface les victoires, et avant la 1.7.0 celle sur Vaati
/// n'etait pas retenue.
pub fn open(p: &Profile) -> bool {
    p.quest_open || p.prestige > 0 || ((p.won("pyramid") || p.ending) && (p.won("mc_dark_castle") || p.ending_minish))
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

/// Partie de Master Quest qu'un joueur a pu faire (`--verify`) ? `m` : ses modificateurs, `relics` : ses reliques. Les regles
/// (`rules`), la force de cette partie, et un heros que les parties d'avant ont pu donner.
pub fn possible(c: &Content, meta: &Meta, m: &sim::mods::RunMods, relics: &[String]) -> bool {
    /// Bonus d'armes et de heros gagnes par partie : large, une vraie quete en gagne bien moins.
    const PER_GAME: f32 = 30.0;
    let Some(q) = &m.quest else { return false };
    let rules = rules(meta, &Profile::default(), relics);
    let want = Run { wins: q.game.saturating_sub(1), carry: q.carry.clone(), ..Default::default() }.mods(meta.run_mods(&rules));
    let same = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let fixed = [
        (m.enemy_hp, want.enemy_hp), (m.enemy_damage, want.enemy_damage), (m.enemy_speed, want.enemy_speed), (m.boss_hp, want.boss_hp), (m.spawn_rate, want.spawn_rate),
        (m.spawn_ramp, want.spawn_ramp), (m.xp_rate, want.xp_rate), (m.seal_growth, want.seal_growth), (m.boss_tempo, want.boss_tempo), (m.heal, want.heal), (m.kin, want.kin),
    ];
    let whole = (m.revives, m.rerolls, m.skips, m.slots_off, m.witch, m.cave) == (want.revives, want.rerolls, want.skips, want.slots_off, want.witch, want.cave);
    if !fixed.iter().all(|&(a, b)| same(a, b)) || !whole || m.own_stats.is_some() || m.own_weapon.is_some() || meta.active_relics(&rules).len() != relics.len() {
        return false;
    }
    // bonus gagnes en route : ceux du depart d'abord, puis au plus `PER_GAME` par partie finie ; seuls ceux sans plafond comptent
    let past = q.game.saturating_sub(1) as f32;
    let sum = |v: &[(Stat, f32)], s: Stat| v.iter().filter(|x| x.0 == s).map(|x| x.1).sum::<f32>();
    let stats = m.stats.iter().all(|x| x.1.is_finite())
        && m.stats.len() as f32 <= want.stats.len() as f32 + past * PER_GAME
        && want.stats.iter().zip(&m.stats).all(|(a, b)| a.0 == b.0 && same(a.1, b.1))
        && [(Stat::MaxHp, 20.0), (Stat::Armor, 1.0), (Stat::Regen, 0.5)].iter().all(|&(s, v)| sum(&m.stats, s) - sum(&want.stats, s) <= v * past * PER_GAME + 1e-3);
    let hero = match &q.carry {
        None => q.game == 1,
        Some(k) => {
            let arms: Vec<_> = k.weapons.iter().map(|w| c.weapon_index(&w.0).map(|i| (i, w.1, w.2))).collect();
            let items: Vec<_> = k.passives.iter().map(|p| c.passive_index(&p.0).map(|i| (i, p.1))).collect();
            let once = |v: Vec<u16>| v.iter().collect::<std::collections::BTreeSet<_>>().len() == v.len();
            let gains: f32 = arms.iter().flatten().map(|w| w.2.damage / 0.3 + w.2.area / 0.2 + w.2.cooldown / 0.08 + w.2.amount as f32).sum();
            q.game > 1
                && arms.len() <= c.rules.max_weapons
                && items.len() <= c.rules.max_passives
                && arms.iter().all(|w| w.is_some_and(|(i, l, _)| (1..=c.weapons[i as usize].max_level()).contains(&l)))
                && items.iter().all(|p| p.is_some_and(|(i, l)| (1..=c.passives[i as usize].max_level()).contains(&l)))
                && once(arms.iter().flatten().map(|w| w.0).collect())
                && once(items.iter().flatten().map(|p| p.0).collect())
                // l'arbre fusionne une arme par victoire
                && arms.iter().flatten().filter(|w| c.weapons[w.0 as usize].evolved).count() as f32 <= past
                && gains <= past * PER_GAME
        }
    };
    stats && hero
}

/// Heros : la quete s'adresse a ceux qui ont tout battu.
pub const DIFFICULTY: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;
    use sim::quest::{crowd, goal, match_strength, LADDER};

    fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Chaque stage, a chaque minute et a chaque partie, a la force voulue (vie a abattre par seconde, degats) : celle du 7e stage,
    /// puis du 8e, du 9e, du 10e ; les ecarts restent jouables.
    #[test]
    fn every_stage_has_the_wanted_strength() {
        let c = crate::content::load_content(&root());
        let all = stages(&c);
        assert_eq!(all.len(), 18);
        assert_eq!([1, 2, 3, 4, 5, 30].map(|g| c.maps[goal(g)].order), [7, 8, 9, 10, 10, 10]);
        for (game, to) in LADDER.iter().enumerate() {
            let mut line = format!("partie {} : {to:12}", game + 1);
            for t in [0.0f32, 60.0, 120.0, 240.0, 300.0, 400.0, 569.0] {
                let k = crowd(&c, &c.maps[*to], t);
                line += &format!(" {:5.0}/{:3.0}", k.rate * k.hp, k.damage);
            }
            println!("{line}");
            for id in all.iter().chain([&FIRST.to_string()]) {
                let m = &c.maps[id];
                for t in [0.0f32, 30.0, 60.0, 120.0, 240.0, 400.0, 569.0, 899.0] {
                    let (own, goal, k) = (crowd(&c, m, t), crowd(&c, &c.maps[*to], t), match_strength(&c, m, to, t));
                    assert!((own.rate * own.hp * k.rate * k.hp / (goal.rate * goal.hp) - 1.0).abs() < 1e-3, "{id} a {t}");
                    assert!((own.damage * k.damage / goal.damage - 1.0).abs() < 1e-3, "{id} a {t}");
                    assert!(k.rate < 6.0 && k.hp < 12.0 && k.hp > 0.15 && k.damage < 4.0, "{id} a {t} : {k:?}");
                }
            }
        }
        let boss = |id: &str| (c.maps[id].boss.as_ref().unwrap().hp, c.maps[id].final_boss.as_ref().unwrap().hp);
        assert!(LADDER.windows(2).all(|w| boss(w[0]) < boss(w[1])), "boss de plus en plus forts");
        println!("chateau noir : {:?}", [0.0f32, 60.0, 120.0, 240.0, 300.0, 400.0, 569.0].map(|t| { let k = crowd(&c, &c.maps["mc_dark_castle"], t); ((k.rate * k.hp) as u32, k.damage as u32) }));
    }

    /// Premiere partie : l'heure du stage. Ensuite de la 5e minute a la fin, sans saut ; la 21e partie a le double de monstres et de vie.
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
        assert!(power(1) == 1.0 && (power(2) - 1.05).abs() < 1e-5 && (power(21) - 2.0).abs() < 1e-5);
    }

    /// Une partie coupee recommence une seule fois par quete ; aller et venir au menu sans repartir ne coute rien.
    #[test]
    fn a_closed_game_is_forgiven_once() {
        let mut q = Run::new("link", 1);
        assert_eq!(q.came_back(), None);
        (q.stage, q.started) = (Some(FIRST.into()), true);
        assert_eq!(q.came_back(), Some(true));
        assert_eq!((q.came_back(), q.came_back()), (None, None));
        q.started = true;
        assert_eq!(q.came_back(), Some(false));
        q.die();
        assert!(q.dead && q.came_back().is_none());
    }

    /// L'interieur de l'arbre d'abord, puis le sac : aucun stage ne revient avant tous les autres, meme d'une quete a l'autre, et
    /// jamais deux fois de suite.
    #[test]
    fn stages_take_turns() {
        let c = crate::content::load_content(&root());
        let all = stages(&c);
        assert!(!all.contains(&FIRST.to_string()) && c.maps[FIRST].order == 0 && c.maps[FIRST].dlc == 0);
        let (mut bag, mut drawn) = (Vec::new(), Vec::new());
        for seed in 1..60 {
            let mut q = Run { seen: bag.clone(), ..Run::new("link", seed * 7919) };
            assert_eq!(q.draw_stage(&all), FIRST);
            for w in 1..=(seed as u32 % 7) {
                q.wins = w;
                drawn.push(q.draw_stage(&all));
            }
            bag = q.seen.clone();
        }
        assert!(drawn.len() > 150);
        assert!(drawn.windows(2).all(|d| d[0] != d[1]));
        for round in drawn.chunks(all.len()) {
            assert_eq!(round.iter().collect::<std::collections::BTreeSet<_>>().len(), round.len());
        }
    }

    /// Morshu passe aux cinq premieres parties, une fois, a 7:00 pile (meme si un boss est encore la), et repart au bout de 30 s ; l'objet choisi agit
    /// dix secondes. Ensuite c'est le mini-boss qui vient.
    #[test]
    fn morshu_comes_until_the_guests_do() {
        use sim::npc::{NpcKind, MORSHU_GOODS, MORSHU_LIFE};
        use sim::pickups::PickupKind;
        let (c, meta) = (crate::content::load_content(&root()), Meta::load(&root()));
        let base = meta.run_mods(&rules(&meta, &Profile::default(), &[]));
        let input = sim::PlayerInput::default();
        let here = |w: &World| w.npcs.iter().any(|n| n.kind == NpcKind::Morshu);
        let start = |game: u32, seed| {
            let mut w = World::new(c.clone(), "link", "desert", seed);
            w.set_mods(Run { wins: game - 1, carry: (game > 1).then(Carry::default), ..Run::new("link", 1) }.mods(base.clone()));
            (w.player.god, w.spawning) = (true, false);
            assert_eq!(w.mods.revives, FAIRIES);
            w.map.boss = None;
            w.skip_to(419.0);
            w
        };
        let come = |w: &mut World| (0..62 * 60).any(|_| { w.tick(&input); here(w) });
        assert!(!come(&mut start(6, 3)), "a la place du mini-boss");
        let (mut w, mut goods) = (start(5, 1), std::collections::BTreeSet::new());
        assert!(come(&mut w) && (w.time - 420.0).abs() < 0.05);
        let mut busy = start(2, 4);
        let boss = busy.spawn_enemy(c.enemy_index("gohma").unwrap(), busy.player.pos + engine::Vec2::new(200.0, 0.0));
        busy.boss_uid = Some(busy.horde.uid[boss]);
        assert!(come(&mut busy) && (busy.time - 420.0).abs() < 0.05 && busy.boss_uid.is_some(), "pendant un boss");
        let t = w.time;
        while here(&w) { w.tick(&input); }
        assert!((w.time - t - MORSHU_LIFE).abs() < 0.1);
        assert!(!come(&mut w), "une seule visite");
        for seed in 0..60 {
            let mut w = start(1, seed);
            assert!(come(&mut w));
            let offer = w.morshu_offer.clone();
            assert!(offer.len() == 3 && offer[0] != offer[1] && offer[1] != offer[2] && offer[0] != offer[2]);
            let kind = offer[seed as usize % 3];
            let boss = w.spawn_enemy(c.enemy_index("gohma").unwrap(), w.player.pos + engine::Vec2::new(150.0, 0.0));
            goods.insert(kind as u8);
            w.morshu_gives(seed as usize % 3);
            assert!(!here(&w) && w.morshu_offer.is_empty());
            let left = |w: &World| match kind {
                PickupKind::Star => w.player.star,
                PickupKind::Arrows => w.player.rapid,
                PickupKind::Shield => w.player.guard,
                PickupKind::Puff => w.player.spores,
                PickupKind::Magnet => w.player.pull,
                _ => 0.0,
            };
            if kind == PickupKind::Medallion {
                assert!(w.horde.freeze[boss] > 9.9, "boss gele aussi longtemps que les autres");
            }
            if left(&w) > 0.0 {
                (0..599).for_each(|_| { w.tick(&input); });
                assert!(left(&w) > 0.0, "{kind:?}");
                (0..3).for_each(|_| { w.tick(&input); });
                assert_eq!(left(&w), 0.0, "{kind:?}");
            }
        }
        assert_eq!(goods.len(), MORSHU_GOODS.len());
    }

    /// Ouverte apres Ganon et Vaati ; un profil d'avant la 1.7.0 deja en prestige, sans aucune victoire gardee, y joue aussi.
    #[test]
    fn open_after_both_or_a_prestige() {
        let mut p = Profile::default();
        assert!(!open(&p));
        p.ending = true;
        assert!(!open(&p));
        p.ending_minish = true;
        assert!(open(&p));
        assert!(open(&Profile { prestige: 1, ..Profile::default() }));
    }

    /// Une vraie partie de quete passe la verification ; un heros, des bonus ou des monstres changes a la main, non.
    #[test]
    fn only_real_quests_are_possible() {
        let (c, meta) = (crate::content::load_content(&root()), Meta::load(&root()));
        let relics = ["crystal_ball", "pendant_wisdom", "emerald"].map(String::from).to_vec();
        let base = meta.run_mods(&rules(&meta, &Profile::default(), &relics));
        let carry = Carry { level: 60, weapons: vec![("sword".into(), 4, sim::upgrades::WeaponBoost { damage: 0.6, ..Default::default() })], passives: vec![("heart_container".into(), 1)], ..Default::default() };
        assert!(c.passive_index("heart_container").is_some(), "{:?}", c.passive_ids);
        let first = Run::new("link", 1).mods(base.clone());
        let third = Run { wins: 2, carry: Some(carry.clone()), extra: vec![(Stat::MaxHp, 20.0), (Stat::Might, 0.12)], ..Run::new("link", 1) }.mods(base);
        let ok = |m: &sim::mods::RunMods| possible(&c, &meta, m, &relics);
        assert!(ok(&first) && ok(&third));
        let cheat = |f: &dyn Fn(&mut sim::mods::RunMods)| { let mut m = third.clone(); f(&mut m); !ok(&m) };
        assert!(cheat(&|m| m.enemy_hp *= 0.5) && cheat(&|m| m.spawn_rate *= 0.9) && cheat(&|m| m.revives = 1) && cheat(&|m| m.quest = None));
        assert!(cheat(&|m| m.stats.push((Stat::MaxHp, 9000.0))) && cheat(&|m| m.stats[0].1 += 1.0) && cheat(&|m| m.stats.push((Stat::Might, f32::NAN))));
        let hero = |f: &dyn Fn(&mut Carry)| cheat(&|m| f(m.quest.as_mut().unwrap().carry.as_mut().unwrap()));
        assert!(hero(&|k| k.weapons[0].1 = 99) && hero(&|k| k.weapons[0].2.damage = 50.0) && hero(&|k| k.weapons.push(k.weapons[0].clone())) && hero(&|k| k.weapons[0].0 = "nope".into()));
        // ensuite, leurs bonus se confondent avec ceux gagnes en route (bornes par `PER_GAME`)
        assert!(!possible(&c, &meta, &first, &[]), "reliques cachees");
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
