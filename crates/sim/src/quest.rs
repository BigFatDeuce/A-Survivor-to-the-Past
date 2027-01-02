//! Master Quest : des stages a la suite avec le meme heros. Chaque stage garde ses monstres et ses boss, mais prend la force
//! d'un stage d'A Link to the Past (`LADDER`) : le 7e a la premiere partie, puis le 8e, le 9e, et le 10e ensuite. Des la deuxieme partie, la difficulte monte en douceur de celle de la
//! 5e minute (`AGAIN`) a celle de la fin, etalee sur toute la partie.
use crate::defs::{Content, MapDef, Stat};
use crate::upgrades::{PassiveSlot, WeaponBoost};
use crate::world::{stage_damage, World};

/// Stages dont la premiere partie, la deuxieme... prennent la force ; le dernier vaut pour toutes les suivantes.
pub const LADDER: [&str; 4] = ["lost_woods", "thieves_town", "ice_lake", "pyramid"];

/// Stage dont la `game`e partie (1 : la premiere) prend la force, en plus des `STEP` de chaque partie.
pub fn goal(game: u32) -> &'static str {
    LADDER[(game.max(1) as usize - 1).min(LADDER.len() - 1)]
}

/// Duree d'une partie jusqu'au boss final (s).
pub const LENGTH: f32 = 570.0;
/// Difficulte au debut des parties suivantes : celle de ce moment (s) d'une partie normale.
pub const AGAIN: f32 = 300.0;
/// Les vagues des stages s'arretent a 900 s : elles restent a leur maximum.
const WAVE_END: f32 = 899.0;
/// Vie et nombre de monstres en plus a chaque partie (5 % de la premiere : la 21e les double).
pub const STEP: f32 = 0.05;
/// Partie a partir de laquelle le mini-boss du stage vient ; avant, Morshu passe a sa place (`npc`).
pub const GUEST_FROM: u32 = 6;

/// Heros garde d'une partie a l'autre (noms et pas rangs : la sauvegarde survit a une mise a jour).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Carry {
    pub level: u32,
    pub xp: f32,
    /// Niveaux gagnes pas encore choisis.
    #[serde(default)]
    pub pending: u32,
    pub weapons: Vec<(String, u32, WeaponBoost)>,
    pub passives: Vec<(String, u32)>,
    /// Objets deja pris par une fusion.
    #[serde(default)]
    pub used: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Quest {
    /// Partie de la quete (1 : la premiere).
    pub game: u32,
    #[serde(default)]
    pub carry: Option<Carry>,
}

impl Quest {
    /// Vie et apparitions en plus de cette partie.
    pub fn step(&self) -> f32 {
        1.0 + STEP * self.game.saturating_sub(1) as f32
    }

    /// Heure de la difficulte a l'instant `t` de la partie.
    pub fn clock(&self, t: f32) -> f32 {
        if self.game > 1 && t < LENGTH { AGAIN + t * (1.0 - AGAIN / LENGTH) } else { t }
    }
}

/// Horde d'un stage a un moment : monstres par seconde, vie et degats moyens d'un monstre (stage compris).
#[derive(Clone, Copy, Debug, Default)]
pub struct Crowd {
    pub rate: f32,
    pub hp: f32,
    pub damage: f32,
}

/// Vagues du stage `m` a l'instant `t`, sans la croissance de la vie avec le temps.
pub fn crowd(c: &Content, m: &MapDef, t: f32) -> Crowd {
    let mut s = Crowd::default();
    for w in m.waves.iter().filter(|w| t >= w.from && t < w.to) {
        let Some(e) = c.enemy_index(&w.enemy).map(|k| &c.enemies[k as usize]) else { continue };
        let r = w.rate.0 + (w.rate.1 - w.rate.0) * ((t - w.from) / (w.to - w.from).max(0.001));
        let soft = m.soft.iter().find(|s| s.0 == w.enemy).map_or(1.0, |s| s.1);
        s.rate += r;
        s.hp += r * e.hp;
        s.damage += r * e.damage * soft;
    }
    if s.rate > 0.0 {
        s.hp *= m.enemy_hp / s.rate;
        s.damage *= stage_damage(m.power) / s.rate;
    }
    s
}

/// Multiplicateurs qui donnent a la horde du stage la force du stage `goal` au meme moment.
pub fn match_strength(c: &Content, m: &MapDef, goal: &str, t: f32) -> Crowd {
    let one = Crowd { rate: 1.0, hp: 1.0, damage: 1.0 };
    let Some(goal) = c.maps.get(goal) else { return one };
    let (a, b) = (crowd(c, m, t), crowd(c, goal, t));
    let by = |x: f32, y: f32| if x > 0.0 && y > 0.0 { y / x } else { 1.0 };
    Crowd { rate: by(a.rate, b.rate), hp: by(a.hp, b.hp), damage: by(a.damage, b.damage) }
}

impl World {
    /// Heure des vagues et de la croissance de la vie (`Quest::clock`).
    pub fn quest_clock(&self) -> f32 {
        self.mods.quest.as_ref().map_or(self.time, |q| q.clock(self.time))
    }

    /// Vie des monstres ordinaires, qui monte avec le temps.
    pub fn growth(&self) -> f32 {
        1.0 + self.quest_clock() / 60.0 * self.content.rules.hp_growth
    }

    pub(crate) fn wave_clock(&self) -> f32 {
        if self.mods.quest.is_some() { self.quest_clock().min(WAVE_END) } else { self.time - self.step_t0 }
    }

    /// Force de la horde en ce moment (1 hors de la Master Quest), refaite chaque seconde.
    pub(crate) fn update_strength(&mut self) {
        if self.ticks.is_multiple_of(60) {
            self.set_strength();
        }
    }

    fn set_strength(&mut self) {
        if let Some(q) = &self.mods.quest {
            self.strength = match_strength(&self.content, &self.map, goal(q.game), self.wave_clock());
        }
    }

    /// Debut d'une partie de la Master Quest (`set_mods`) : boss a la force de `goal`, mini-boss, heros garde.
    pub(crate) fn start_quest(&mut self) {
        let Some(q) = self.mods.quest.clone() else { return };
        if let Some(goal) = self.content.maps.get(goal(q.game)).cloned() {
            let c = self.content.clone();
            let touch = |e: &str| c.enemy_index(e).map_or(1.0, |k| c.enemies[k as usize].damage.max(1.0));
            for (own, goal) in [(&mut self.map.boss, &goal.boss), (&mut self.map.final_boss, &goal.final_boss)] {
                if let (Some(b), Some(g)) = (own, goal) {
                    b.hp = g.hp;
                    b.power = b.power.max(touch(&g.enemy) / touch(&b.enemy)).clamp(1.0, 2.0);
                }
            }
            self.map.max_enemies = self.map.max_enemies.max(goal.max_enemies);
        }
        if q.game < GUEST_FROM {
            self.guest_kind = None;
            let g = &self.content.rules.guests;
            let (a, b) = (g.at, g.last);
            self.morshu_at = Some(self.rng.range(a, b));
        }
        if let Some(k) = &q.carry {
            self.wear_carry(k);
        }
        self.set_strength();
    }

    /// Rend au heros ses armes, objets et niveaux.
    pub fn wear_carry(&mut self, k: &Carry) {
        let c = self.content.clone();
        self.weapons.clear();
        for (id, level, boost) in &k.weapons {
            let Some(i) = c.weapon_index(id) else { continue };
            self.add_weapon(i);
            if let Some(w) = self.weapons.last_mut() {
                w.level = (*level).clamp(1, c.weapons[i as usize].max_level());
                w.boost = *boost;
            }
        }
        self.passives = k
            .passives
            .iter()
            .filter_map(|(id, level)| c.passive_index(id).map(|i| PassiveSlot { id: i, level: (*level).clamp(1, c.passives[i as usize].max_level()) }))
            .collect();
        self.used_partners = k.used.iter().filter_map(|id| c.passive_index(id)).collect();
        self.player.level = k.level.max(1);
        self.player.xp = k.xp;
        self.player.xp_next = self.xp_for(self.player.level);
        self.pending_levels = k.pending;
    }

    /// Ce que le heros emporte a la partie suivante.
    pub fn carry(&self) -> Carry {
        let c = &self.content;
        Carry {
            level: self.player.level,
            xp: self.player.xp,
            pending: self.pending_levels,
            weapons: self.weapons.iter().map(|w| (c.weapon_ids[w.id as usize].clone(), w.level, w.boost)).collect(),
            passives: self.passives.iter().map(|p| (c.passive_ids[p.id as usize].clone(), p.level)).collect(),
            used: self.used_partners.iter().map(|&p| c.passive_ids[p as usize].clone()).collect(),
        }
    }

    /// Fusions que l'arbre peut faire (en partie, `evolutions_ready` n'en rend aucune).
    pub fn tree_fusions(&self) -> Vec<(usize, u16)> {
        self.fusions().into_iter().map(|(slot, into, _)| (slot, into)).collect()
    }

    /// L'arbre fusionne l'arme de l'emplacement `slot` en `into`.
    pub fn tree_fuse(&mut self, slot: usize, into: u16) -> bool {
        let ok = self.fusions().iter().any(|e| e.0 == slot && e.1 == into);
        if ok {
            self.evolve_slot(slot, into);
            self.recompute_stats();
        }
        ok
    }

    /// Cette statistique peut-elle encore monter (pas a son plafond) ?
    pub fn has_room(&self, s: Stat) -> bool {
        !self.content.rules.maxed(s, self.bonus().get(s))
    }

}
