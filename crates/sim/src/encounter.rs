//! Rencontres : de temps en temps, un champion errant (elite renforcee : `encounter.enemy`) attend loin du joueur.
//! Une annonce et une fleche indiquent ou il se trouve ; il reste sur place jusqu'a ce que le joueur
//! approche, puis se bat. Vaincu, il laisse une recompense a choisir (benediction, amelioration speciale
//! d'une arme ou relique) ; ignore trop longtemps, il repart.
use crate::world::{Event, World, DT};
use glam::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    /// Identifiant stable de l'ennemi dans la horde.
    pub uid: u32,
    /// Point ou il attend.
    pub anchor: Vec2,
    /// Temps restant avant son depart (tant qu'il n'est pas engage).
    pub t: f32,
    /// Le joueur l'a rejoint : il se bat jusqu'au bout.
    pub engaged: bool,
}

impl World {
    /// L'ennemi `i` est le champion de la rencontre en cours.
    pub fn is_champion(&self, i: usize) -> bool {
        self.encounter.as_ref().is_some_and(|e| self.horde.uid.get(i) == Some(&e.uid))
    }

    /// Position du champion en cours (pour la fleche).
    pub fn champion_pos(&self) -> Option<Vec2> {
        let e = self.encounter.as_ref()?;
        let i = self.horde.uid.iter().position(|&u| u == e.uid)?;
        Some(self.horde.pos[i])
    }

    pub(crate) fn update_encounter(&mut self) {
        let r = self.content.rules.encounter.clone();
        if let Some(mut e) = self.encounter {
            let Some(i) = self.horde.uid.iter().position(|&u| u == e.uid) else {
                self.encounter = None;
                return;
            };
            if !e.engaged {
                let d = (self.horde.pos[i] - self.player.pos).length();
                if d < r.engage {
                    e.engaged = true;
                } else {
                    // attend sur place
                    self.horde.pos[i] = e.anchor;
                    self.horde.prev[i] = e.anchor;
                    self.horde.knock[i] = Vec2::ZERO;
                    e.t -= DT;
                    if e.t <= 0.0 {
                        self.horde.remove(i);
                        self.encounter = None;
                        self.encounter_t = self.rng.range(r.every.0, r.every.1);
                        self.events.push(Event::EncounterFled { pos: e.anchor });
                        return;
                    }
                }
            }
            self.encounter = Some(e);
            return;
        }
        if self.boss_uid.is_some() || self.time > self.map.duration - r.quiet_end || !self.player.alive {
            return;
        }
        self.encounter_t -= DT;
        if self.encounter_t > 0.0 {
            return;
        }
        let Some(k) = self.content.enemy_index(self.map.role(&r.enemy)) else {
            self.encounter_t = f32::INFINITY;
            return;
        };
        let edge = self.view_half.length();
        let at = self.player.pos + self.rng.dir() * (edge + self.rng.range(r.dist.0, r.dist.1));
        let i = self.spawn_enemy(k, at);
        let rules = &self.content.rules;
        self.horde.elite[i] = true;
        // 1.5.2 : un peu plus de vie que le plus robuste des chevaliers d'elite du stage au meme instant, moins que son mini-boss
        let hp_of = |k: u16| self.content.enemies[k as usize].hp;
        let best = self.map.elites.iter().filter_map(|e| self.content.enemy_index(&e.enemy)).map(hp_of).fold(0.0, f32::max);
        let best = if best > 0.0 { best / hp_of(k).max(0.1) } else { 1.0 };
        let hp = self.horde.hp[i] * rules.elite_hp * r.hp * best;
        self.horde.hp[i] = self.guest_life().map_or(hp, |g| hp.min(g * 0.95));
        self.horde.max_hp[i] = self.horde.hp[i];
        self.horde.power[i] = rules.elite_damage * r.damage * self.mods.enemy_damage * crate::world::stage_damage(self.map.power) * self.strength.damage;
        self.encounter = Some(Encounter { uid: self.horde.uid[i], anchor: at, t: r.life, engaged: false });
        self.events.push(Event::EncounterSpawned { pos: at, kind: k });
    }
}
