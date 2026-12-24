//! Le labo (1.5.1) : banc d'essai complet du jeu. Une seule mesure partout (`bench`) : a l'ecran avec les vraies images du jeu
//! (`live`, feature `banc`), dans un fil du navigateur pour les chiffres d'une panoplie, et ici, sans fenetre, sur tous les
//! coeurs pour les grands tableaux. `python research/tools/lab.py` lance, calcule les verdicts, compare deux versions et sert
//! la page. Voir `research/lab/README.md`.
//!
//! - `bench` : une panoplie dans une situation, et son compteur de degats ; `pilots` : joueurs simules ;
//! - `power` : force de chaque arme, effet de chaque bonus, duos, personnages ; `games` : parties entieres (stages, butin,
//!   objets, habitudes des vrais joueurs) ; `trace` : mouchard d'une partie ; `bugs` : anomalies et failles.
//!
//! Variables : `LAB` (sections, separees par des virgules), `LAB_SEEDS` (min,max), `LAB_GOAL` (precision visee),
//! `LAB_ONLY` (noms, morceaux de noms), `LAB_ROOT` (autre dossier contenant `data/`), `LAB_OUT` (fichier de resultats),
//! `LAB_REPLAYS` (dossier de vrais replays).
pub mod bench;
#[cfg(test)]
mod bugs;
#[cfg(test)]
mod games;
#[cfg(feature = "banc")]
pub mod live;
pub mod pilots;
#[cfg(test)]
mod power;
#[cfg(test)]
mod run;
#[cfg(test)]
mod trace;

use crate::meta::{relic_tier, stat_good, Meta, Perk, TIER_MAX};
use sim::defs::{Content, Stat};

/// Copie du contenu avec ces personnages seulement : un monde copie tout son contenu, 368 personnages compris.
pub fn lite(c: &Content, keep: &[&str]) -> Content {
    let characters = keep.iter().filter_map(|k| c.characters.get_key_value(*k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    Content {
        characters,
        rules: c.rules.clone(),
        weapons: c.weapons.clone(),
        weapon_ids: c.weapon_ids.clone(),
        passives: c.passives.clone(),
        passive_ids: c.passive_ids.clone(),
        enemies: c.enemies.clone(),
        enemy_ids: c.enemy_ids.clone(),
        maps: c.maps.clone(),
    }
}

/// Demi-taille visible de chaque tir ennemi, comme en jeu ; `atlas` : le texte de `assets/gen/atlas.ron`.
pub fn shot_sizes(c: &Content, atlas: &str) -> Vec<f32> {
    let atlas: assetkit::meta::AtlasMeta = ron::from_str(atlas).expect("atlas");
    let size = |s: &String| atlas.sprites.get(s).and_then(|a| a.values().next()).map_or(0.0, |a| 0.5 * a.frames[0].w.min(a.frames[0].h) as f32);
    sim::enemies::collect_shot_sprites(c).iter().map(size).collect()
}

/// Ce que le jeu peut donner de mieux si rien ne l'arretait : toute la boutique, les benedictions, autant d'objets et de reliques
/// que d'emplacements. Chaque caracteristique a part : aucune partie ne les a toutes a la fois.
pub fn most(c: &Content, m: &Meta) -> Vec<(Stat, f32)> {
    let slots = m.max_relics + m.shop.iter().filter(|i| i.perk == Some(Perk::RelicSlot)).map(|i| i.max as usize).sum::<usize>();
    let of = |v: &[(Stat, f32)], s: Stat| v.iter().filter(|x| x.0 == s && stat_good(s, x.1)).map(|x| x.1).sum::<f32>();
    let total = |s: Stat| {
        let shop: f32 = m.shop.iter().filter(|i| i.stat == Some(s)).map(|i| i.per_level * i.max as f32).sum();
        let fairy: f32 = m.blessings.iter().map(|b| if let crate::meta::BlessingEffect::Stat(x, v) = b.effect { of(&[(x, v)], s) } else { 0.0 }).sum();
        let mut items: Vec<f32> = c.passives.iter().map(|p| of(&p.levels.concat(), s)).collect();
        items.sort_by(|a, b| b.abs().total_cmp(&a.abs()));
        let mut relics: Vec<(f32, usize)> = m.relics.iter().map(|r| (of(&r.stats, s), relic_tier(r))).collect();
        relics.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        let mut used = [0; 3];
        relics.retain(|r| {
            used[r.1] += 1;
            TIER_MAX.get(r.1).is_none_or(|&m| used[r.1] <= m)
        });
        shop + fairy + items.iter().take(c.rules.max_passives).sum::<f32>() + relics.iter().take(slots).map(|r| r.0).sum::<f32>()
    };
    bench::STATS.iter().map(|&s| (s, total(s))).filter(|x| x.1 != 0.0).collect()
}
