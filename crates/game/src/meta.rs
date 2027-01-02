//! Progression entre les parties (`data/meta.ron`) : Boutique de Kakariko, Grande Fee, reliques,
//! difficultes et Sceaux de Ganon. Transforme le profil du joueur en modificateurs de partie.
use crate::profile::Profile;
use serde::Deserialize;
use sim::defs::Stat;
use sim::mods::RunMods;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
pub struct Difficulty {
    pub id: String,
    pub enemy_hp: f32,
    pub enemy_damage: f32,
    pub spawn_rate: f32,
    pub rupees: f32,
    /// Multiplicateur du score (classement).
    pub score: f32,
    /// 1.4.1 : rythme d'attaque des boss (pauses entre deux attaques divisees ; annonces inchangees).
    #[serde(default = "one")]
    pub boss_tempo: f32,
    /// 1.5.0 : experience gagnee, et apparitions en plus par minute de partie.
    #[serde(default = "one")]
    pub xp: f32,
    #[serde(default)]
    pub spawn_ramp: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ShopItem {
    pub id: String,
    pub icon: String,
    /// Statistique amelioree (None : Avarice, plus de rubis en banque).
    pub stat: Option<Stat>,
    /// Relances ou passes en plus a la montee de niveau (per_level par niveau achete).
    #[serde(default)]
    pub perk: Option<Perk>,
    pub per_level: f32,
    pub max: u32,
    pub cost: u32,
    pub growth: f32,
}

/// Bonus de boutique hors statistiques : choix de la montee de niveau.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Perk {
    Reroll,
    Skip,
    /// 1.4.0 : Triforce, emplacement de relique en plus ; en vente une fois tout le reste au maximum.
    RelicSlot,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub enum BlessingEffect {
    /// Une fee en bouteille de plus.
    Revive,
    /// Soin des coeurs en plus (+0.5 = +50 %).
    Heal(f32),
    /// La sorciere passe une fois par chaque partie et vend ses potions.
    Witch,
    /// 1.5.0 : la caverne du Mad Batter s'ouvre une fois par partie.
    Cave,
    /// Bonus de statistique pour toutes les parties.
    Stat(Stat, f32),
    /// 1.5.5 : deux a la fois (velocite, amour).
    Stats([(Stat, f32); 2]),
    /// 1.5.2 : chance en plus qu'un partenaire de fusion soit propose (`RunMods::kin`).
    Kin(f32),
    /// 1.5.2 : parties en plus a chaque jeu de la diseuse, en fin de partie.
    Gamble(u32),
}

impl BlessingEffect {
    /// Ses bonus de statistiques.
    pub fn stats(&self) -> Vec<(Stat, f32)> {
        match *self {
            BlessingEffect::Stat(s, v) => vec![(s, v)],
            BlessingEffect::Stats(a) => a.to_vec(),
            _ => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Blessing {
    pub id: String,
    pub icon: String,
    pub cost: u32,
    pub effect: BlessingEffect,
    #[serde(default)]
    pub requires: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Relic {
    pub id: String,
    pub icon: String,
    /// Stage dont la premiere victoire donne la relique (vide pour une relique de rencontre).
    #[serde(default)]
    pub stage: String,
    /// Proposee par les champions errants ; gardee si la partie est gagnee.
    #[serde(default)]
    pub encounter: bool,
    pub stats: Vec<(Stat, f32)>,
    /// Relances / passes en plus a la montee de niveau.
    #[serde(default)]
    pub rerolls: u32,
    #[serde(default)]
    pub skips: u32,
    /// Prix a la boutique (rubis rouges) ; 0 : pas a vendre, trouvee dans les stages.
    #[serde(default)]
    pub cost: u64,
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
pub struct Seal {
    pub id: String,
    /// Vide : « Tentez votre chance », une case a cocher.
    #[serde(default)]
    pub icon: String,
    #[serde(default = "one")]
    pub enemy_hp: f32,
    #[serde(default = "one")]
    pub enemy_damage: f32,
    #[serde(default = "one")]
    pub enemy_speed: f32,
    #[serde(default = "one")]
    pub spawn_rate: f32,
    #[serde(default = "one")]
    pub heal: f32,
    /// 1.5.1 : Croissance en moins (Sceau de la horde : plus d'ennemis, moins d'experience par ennemi).
    #[serde(default)]
    pub growth: f32,
    /// 1.5.0 : armes et objets en moins (Sceau de la negativite).
    #[serde(default)]
    pub slots: u32,
    /// Rubis en banque en plus (+0.25 = +25 %).
    pub bonus: f32,
    /// Score en plus (+0.5 = +50 %).
    pub score: f32,
    /// « Tentez votre chance » (`Meta::luck`) : avantages et defauts possibles, un de chaque tire par `chance_draw`.
    #[serde(default)]
    pub good: Vec<(Stat, f32)>,
    #[serde(default)]
    pub bad: Vec<(Stat, f32)>,
}

/// Duree de jeu avec « Tentez votre chance » avant un nouveau tirage (secondes).
pub const CHANCE_RUN_TIME: f32 = 90.0;
/// Duree minimale d'une partie du Defi du jour envoyee au serveur (secondes, = MIN_TIME de worker/daily.js).
pub const DAILY_RUN_TIME: f32 = 180.0;

/// Tirage de « Tentez votre chance » pour cette graine du profil : un avantage, puis un defaut sur une autre stat.
pub fn chance_draw(s: &Seal, seed: u64) -> Option<[(Stat, f32); 2]> {
    let mut r = sim::rng::Rng::new(seed);
    let good = *s.good.get(r.below(s.good.len() as u32) as usize)?;
    let bad: Vec<_> = s.bad.iter().filter(|b| b.0 != good.0).collect();
    Some([good, **bad.get(r.below(bad.len() as u32) as usize)?])
}

/// Garde-robe (0.6.3) : tenue achetee une fois, choisie ensuite comme une couleur du personnage.
/// `sprite` est une entree de `skins` du personnage.
#[derive(Clone, Debug, Deserialize)]
pub struct WardrobeItem {
    pub character: String,
    pub sprite: String,
    /// Icone de la ligne ; vide : la tenue elle-meme (0.6.4).
    #[serde(default)]
    pub icon: String,
    pub cost: u64,
    /// Ajoutee au chargement (couleur d'un personnage sans entree dans meta.ron) : nom et description
    /// faits du nom du personnage et de la couleur.
    #[serde(skip)]
    pub auto: bool,
}

/// Juke-box (0.6.3) : musique a acheter, puis a choisir pour l'ecran titre.
#[derive(Clone, Debug, Deserialize)]
pub struct Track {
    pub id: String,
    pub cost: u64,
    /// 1.5.0 : musique cachee, offerte a ce prestige ; elle n'apparait pas avant. En fin de liste.
    #[serde(default)]
    pub prestige: u32,
    /// 1.7.1 : jeu d'ou elle vient, quand ce n'est ni A Link to the Past ni The Minish Cap.
    #[serde(default)]
    pub from: String,
}

impl Track {
    /// Colonne de droite du juke-box : The Minish Cap, puis les autres jeux.
    pub fn right(&self) -> bool {
        self.minish() || !self.from.is_empty()
    }

    /// 1.6.0 : musique de The Minish Cap.
    pub fn minish(&self) -> bool {
        self.id.starts_with("mc_")
    }
}

/// Offrande a la Grande Fee (0.6.3) : titre affiche au classement en ligne (pseudo en couleur).
/// Les titres s'achetent dans l'ordre ; seul le plus haut compte.
#[derive(Clone, Debug, Deserialize)]
pub struct Title {
    pub id: String,
    pub cost: u64,
}

/// 1.5.1 : Personnalisation : prix d'un lot de statistiques ou d'une arme de depart, et les lots.
#[derive(Clone, Debug, Deserialize, Default)]
pub struct Custom {
    pub price: u64,
    pub stats: Vec<StatSet>,
}

/// Lot de statistiques, a la place de celles du personnage ; `id` : l'ennemi qui le represente (dessin, texte `custom.<id>`).
#[derive(Clone, Debug, Deserialize)]
pub struct StatSet {
    pub id: String,
    pub stats: Vec<(Stat, f32)>,
    /// Dessin (sprite, animation) a la place de celui de l'ennemi.
    #[serde(default)]
    pub icon: Option<(String, String)>,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct Meta {
    pub difficulties: Vec<Difficulty>,
    pub shop: Vec<ShopItem>,
    pub blessings: Vec<Blessing>,
    pub max_relics: usize,
    pub relics: Vec<Relic>,
    pub seals: Vec<Seal>,
    /// 1.5.0 : « Tentez votre chance » (Sceau du hasard avant) : a cocher a gauche de « Partir ! ». Range dans
    /// `Profile::seals` comme un Sceau, mais n'en est pas un : ni score, ni rubis, pas compte.
    pub luck: Option<Seal>,
    #[serde(default)]
    pub wardrobe: Vec<WardrobeItem>,
    #[serde(default)]
    pub jukebox: Vec<Track>,
    #[serde(default)]
    pub titles: Vec<Title>,
    /// Figurines du bestiaire : prix d'un ennemi, d'un boss, du boss final (Ganon).
    #[serde(default)]
    pub figurines: (u64, u64, u64),
    /// 0.7.1 : prix des autres couleurs des personnages (toutes a acheter a la garde-robe).
    #[serde(default)]
    pub skin_cost: u64,
    #[serde(default)]
    pub custom: Custom,
}

impl Meta {
    pub fn load(root: &Path) -> Meta {
        let p = root.join("data/meta.ron");
        match engine::vfs::read_string(&p) {
            Some(t) => ron::from_str(&t).unwrap_or_else(|e| panic!("{} : {e}", p.display())),
            None => {
                log::warn!("{} illisible : pas de progression", p.display());
                Meta::default()
            }
        }
    }

    /// 0.7.1 : seule la premiere couleur d'un personnage est offerte ; chaque autre devient une tenue
    /// de la garde-robe (au prix `skin_cost`, sauf celles deja decrites dans meta.ron).
    pub fn complete_wardrobe(&mut self, content: &sim::defs::Content) {
        for id in crate::chars::roster(content) {
            let def = &content.characters[&id];
            for (sprite, _) in def.skins.iter().skip(1) {
                if !self.wardrobe.iter().any(|w| w.sprite == *sprite) {
                    self.wardrobe.push(WardrobeItem { character: id.clone(), sprite: sprite.clone(), icon: String::new(), cost: self.skin_cost, auto: true });
                }
            }
        }
    }

    /// Tenue de la garde-robe pas encore achetee (sprite d'une couleur de personnage).
    /// Reliques de la plus forte a la plus faible (indices dans `relics`).
    pub fn relic_order(&self) -> Vec<usize> {
        let mut o: Vec<usize> = (0..self.relics.len()).collect();
        o.sort_by(|&a, &b| relic_power(&self.relics[b]).total_cmp(&relic_power(&self.relics[a])));
        o
    }

    pub fn skin_locked(&self, profile: &Profile, sprite: &str) -> bool {
        self.wardrobe.iter().any(|w| w.sprite == sprite) && !profile.wardrobe.contains(sprite)
    }

    /// Prix de la figurine d'un ennemi.
    pub fn figurine_cost(&self, enemy: &sim::defs::EnemyDef, id: &str) -> u64 {
        let (normal, boss, last) = self.figurines;
        if id == "ganon" {
            last
        } else if enemy.boss {
            boss
        } else {
            normal
        }
    }

    /// 1.3.3 : la plus dure des difficultes et tous les Sceaux : le maximum (effet sur « Partir ! »).
    pub fn is_max(&self, profile: &Profile) -> bool {
        profile.difficulty + 1 >= self.difficulties.len() && self.all_seals(profile)
    }

    /// Tous les Sceaux choisis (1.5.0 : la pluie des Preparatifs double).
    pub fn all_seals(&self, profile: &Profile) -> bool {
        self.seals.iter().all(|s| profile.seals.contains(&s.id))
    }

    /// « Tentez votre chance » s'il est coche.
    pub fn luck_on(&self, profile: &Profile) -> Option<&Seal> {
        self.luck.as_ref().filter(|l| profile.seals.contains(&l.id))
    }

    pub fn difficulty(&self, profile: &Profile) -> Option<&Difficulty> {
        self.difficulties.get(profile.difficulty.min(self.difficulties.len().saturating_sub(1)))
    }

    /// Prix du prochain niveau (None : niveau maximum atteint).
    /// Emplacements de relique du profil : `max_relics`, plus la Triforce de Kakariko (1.4.0).
    pub fn relic_slots(&self, p: &Profile) -> usize {
        self.max_relics + self.shop.iter().filter(|i| i.perk == Some(Perk::RelicSlot)).map(|i| p.shop_level(&i.id) as usize).sum::<usize>()
    }

    /// Objet de Kakariko en vente : la Triforce attend que tout le reste soit au maximum.
    pub fn shop_open(&self, item: &ShopItem, p: &Profile) -> bool {
        item.perk != Some(Perk::RelicSlot) || self.shop.iter().filter(|i| i.perk != Some(Perk::RelicSlot)).all(|i| p.shop_level(&i.id) >= i.max)
    }

    pub fn shop_cost(&self, item: &ShopItem, level: u32) -> Option<u64> {
        if level >= item.max {
            return None;
        }
        let c = item.cost as f32 * item.growth.powi(level as i32);
        Some(((c / 10.0).round() * 10.0) as u64)
    }

    /// Benediction achetable : pas encore obtenue et prerequis rempli.
    pub fn blessing_open(&self, b: &Blessing, profile: &Profile) -> bool {
        b.requires.as_ref().is_none_or(|r| profile.blessings.contains(r))
    }

    /// Parties a chaque jeu de la diseuse.
    pub fn fortune_plays(&self, profile: &Profile) -> u32 {
        1 + self.blessings.iter().filter(|b| profile.blessings.contains(&b.id)).map(|b| if let BlessingEffect::Gamble(n) = b.effect { n } else { 0 }).sum::<u32>()
    }

    /// Modificateurs de la prochaine partie.
    pub fn run_mods(&self, profile: &Profile) -> RunMods {
        let mut m = RunMods::default();
        for item in &self.shop {
            let lv = profile.shop_level(&item.id);
            if let (Some(s), true) = (item.stat, lv > 0) {
                m.stats.push((s, item.per_level * lv as f32));
            }
            let n = (item.per_level * lv as f32).round() as u32;
            match item.perk {
                Some(Perk::Reroll) => m.rerolls += n,
                Some(Perk::Skip) => m.skips += n,
                Some(Perk::RelicSlot) | None => {}
            }
        }
        for b in &self.blessings {
            if !profile.blessings.contains(&b.id) {
                continue;
            }
            match b.effect {
                BlessingEffect::Revive => m.revives += 1,
                BlessingEffect::Heal(h) => m.heal += h,
                BlessingEffect::Witch => m.witch = true,
                BlessingEffect::Cave => m.cave = true,
                BlessingEffect::Stat(..) | BlessingEffect::Stats(_) => m.stats.extend(b.effect.stats()),
                BlessingEffect::Kin(v) => m.kin += v,
                BlessingEffect::Gamble(_) => {}
            }
        }
        for k in self.active_relics(profile) {
            let r = &self.relics[k];
            m.stats.extend(r.stats.iter().copied());
            m.rerolls += r.rerolls;
            m.skips += r.skips;
        }
        if let Some(d) = self.difficulty(profile) {
            m.enemy_hp *= d.enemy_hp;
            m.enemy_damage *= d.enemy_damage;
            m.spawn_rate *= d.spawn_rate;
            m.boss_tempo *= d.boss_tempo;
            m.xp_rate *= d.xp;
            m.spawn_ramp = d.spawn_ramp;
        }
        for s in &self.seals {
            if !profile.seals.contains(&s.id) {
                continue;
            }
            m.enemy_hp *= s.enemy_hp;
            m.enemy_damage *= s.enemy_damage;
            m.enemy_speed *= s.enemy_speed;
            m.spawn_rate *= s.spawn_rate;
            m.heal *= s.heal;
            m.seal_growth += s.growth;
            m.slots_off += s.slots;
        }
        if let Some(l) = self.luck_on(profile) {
            m.stats.extend(chance_draw(l, profile.chance_seed).into_iter().flatten());
        }
        m
    }

    /// Toute la boutique de Cocorico et toutes les benedictions de la Grande Fee (celles du defi du jour, pour tous).
    pub fn all_bought(&self) -> Profile {
        Profile {
            shop: self.shop.iter().map(|i| (i.id.clone(), i.max)).collect(),
            blessings: self.blessings.iter().map(|b| b.id.clone()).collect(),
            ..Default::default()
        }
    }

    /// Modificateurs qu'un joueur peut avoir (`--verify`) : pas mieux que toute la boutique et toutes les
    /// benedictions, avec les reliques `relics` ; None (coop : reliques inconnues) : les six meilleures par stat.
    /// Les ennemis se comparent a part (`Game::verify_report`).
    pub fn mods_possible(&self, m: &RunMods, seals: &std::collections::BTreeSet<String>, relics: Option<&[String]>) -> bool {
        let mut best = self.all_bought();
        if let Some(r) = relics {
            best.equipped = r.to_vec();
            best.relics = r.iter().cloned().collect();
            best.seals = seals.iter().filter(|id| self.luck.as_ref().is_none_or(|l| l.id != **id)).cloned().collect();
        }
        let top = self.run_mods(&best);
        let sum = |v: &[(Stat, f32)], s: Stat| v.iter().filter(|x| x.0 == s).map(|x| x.1).sum::<f32>();
        // recharges : plus bas est mieux
        let sign = |s: Stat| if stat_good(s, 1.0) { 1.0 } else { -1.0 };
        let stats_ok = m.stats.iter().all(|&(s, v)| {
            let mut cap = sum(&top.stats, s) * sign(s);
            // en coop chacun coche ou non « Tentez votre chance »
            if let Some(c) = self.luck.as_ref().filter(|c| relics.is_none() || seals.contains(&c.id)) {
                cap += c.good.iter().filter(|g| g.0 == s).map(|g| g.1 * sign(s)).fold(0.0, f32::max);
            }
            if relics.is_none() {
                let mut all: Vec<f32> = self.relics.iter().map(|r| sum(&r.stats, s) * sign(s)).filter(|&x| x > 0.0).collect();
                all.sort_by(|a, b| b.total_cmp(a));
                cap += all.iter().take(self.relic_slots(&best)).sum::<f32>();
            }
            v.is_finite() && sum(&m.stats, s) * sign(s) <= cap + 1e-3
        });
        let extra = |f: fn(&Relic) -> u32| if relics.is_none() { self.relics.iter().map(f).sum::<u32>() } else { 0 };
        stats_ok
            && m.boss_hp == 1.0
            && m.heal <= top.heal + 1e-3
            && m.revives <= top.revives
            && m.kin <= top.kin + 1e-3
            && m.rerolls <= top.rerolls + extra(|r| r.rerolls)
            && m.skips <= top.skips + extra(|r| r.skips)
    }

    /// Multiplicateur des rubis mis en banque (difficulte, Sceaux, Avarice).
    pub fn bank_mult(&self, profile: &Profile) -> f32 {
        self.rupee_mult(profile) * (1.0 + self.greed(profile))
    }

    /// 1.5.0 : part de la difficulte et des Sceaux, montree dans les Preparatifs (x20 au maximum).
    pub fn rupee_mult(&self, profile: &Profile) -> f32 {
        let d = self.difficulty(profile).map(|d| d.rupees).unwrap_or(1.0);
        d * (1.0 + self.seals.iter().filter(|s| profile.seals.contains(&s.id)).map(|s| s.bonus).sum::<f32>())
    }

    /// Medaille des rubis de Kakariko (0.5 : +50 % de rubis en banque).
    pub fn greed(&self, profile: &Profile) -> f32 {
        self.shop.iter().filter(|i| i.stat.is_none() && i.perk.is_none()).map(|i| i.per_level * profile.shop_level(&i.id) as f32).sum()
    }

    /// Poids d'un ennemi tue dans le score : sa vie par rapport au Normal (difficulte, Sceau de la Force). Quand les
    /// degats du joueur limitent le nombre d'ennemis tues, ce nombre est divise par la vie des ennemis ;
    /// le poids l'annule : les points suivent alors exactement le multiplicateur.
    pub fn kill_weight(&self, profile: &Profile) -> f32 {
        self.kill_weight_of(profile.difficulty, |s| profile.seals.contains(s))
    }

    /// Le meme, pour une partie des classements.
    pub fn kill_weight_of(&self, difficulty: usize, sealed: impl Fn(&String) -> bool) -> f32 {
        let d = self.difficulties.get(difficulty.min(self.difficulties.len().saturating_sub(1))).map_or(1.0, |d| d.enemy_hp);
        d * self.seals.iter().filter(|s| sealed(&s.id)).map(|s| s.enemy_hp).product::<f32>()
    }

    /// 1.4.1 : Sceaux de Ganon choisis (points des boss et de la victoire en Heros, `profile::boss_bonus`).
    pub fn seal_count(&self, profile: &Profile) -> usize {
        self.seals.iter().filter(|s| profile.seals.contains(&s.id)).count()
    }

    /// Multiplicateur de score : difficulte et Sceaux de Ganon (1.0 : leur propre bareme, plus fort que
    /// celui des rubis ; sans l'Avarice, achetee en boutique). Le serveur refait le meme (multAllowed).
    pub fn score_mult(&self, profile: &Profile) -> f32 {
        let d = self.difficulty(profile).map(|d| d.score).unwrap_or(1.0);
        let seals: f32 = self.seals.iter().filter(|s| profile.seals.contains(&s.id)).map(|s| s.score).sum();
        d * (1.0 + seals)
    }

    /// Reliques equipees qui comptent (indices de `relics`) : dans l'ordre d'equipement, tant que les
    /// limites le permettent (`max_relics` emplacements, `TIER_MAX` legendaires et rares). Une ancienne
    /// sauvegarde au-dela des limites garde ses choix, seules les premieres comptent.
    pub fn active_relics(&self, p: &Profile) -> Vec<usize> {
        let mut out = Vec::new();
        let mut used = [0usize; 3];
        for id in &p.equipped {
            let Some(k) = self.relics.iter().position(|r| r.id == *id) else { continue };
            let t = relic_tier(&self.relics[k]);
            if p.relics.contains(id) && out.len() < self.relic_slots(p) && TIER_MAX.get(t).is_none_or(|&m| used[t] < m) {
                used[t] += 1;
                out.push(k);
            }
        }
        out
    }

    /// Equiper la relique `id` : refus (cle du message) si les emplacements ou la limite de son rang sont
    /// atteints, sinon None.
    pub fn equip_refusal(&self, p: &Profile, id: &str) -> Option<&'static str> {
        let r = self.relics.iter().find(|r| r.id == id)?;
        let t = relic_tier(r);
        let active = self.active_relics(p);
        if active.len() >= self.relic_slots(p) {
            return Some("ui.slots_full");
        }
        let same = active.iter().filter(|&&k| relic_tier(&self.relics[k]) == t).count();
        match TIER_MAX.get(t) {
            Some(&m) if same >= m => Some(if t == 0 { "ui.slots_legendary" } else { "ui.slots_rare" }),
            _ => None,
        }
    }

    /// Reliques du defi du jour, tirees de sa graine (les memes pour tous) : `max_relics`, dans les
    /// limites de rang (`TIER_MAX`).
    pub fn daily_relics(&self, seed: u64) -> Vec<String> {
        let mut r = sim::rng::Rng::new(seed ^ 0x007e_11c5);
        let mut order: Vec<usize> = (0..self.relics.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, r.below(i as u32 + 1) as usize);
        }
        let mut used = [0usize; 3];
        let mut out = Vec::new();
        for k in order {
            let t = relic_tier(&self.relics[k]);
            if out.len() < self.max_relics && TIER_MAX.get(t).is_none_or(|&m| used[t] < m) {
                used[t] += 1;
                out.push(self.relics[k].id.clone());
            }
        }
        out
    }

    /// Relique gagnee par la premiere victoire de ce stage.
    pub fn relic_of(&self, stage: &str) -> Option<&Relic> {
        self.relics.iter().find(|r| !r.encounter && r.stage == stage)
    }
}

/// Effets d'une relique : statistiques, puis relances et passes.
/// Force d'une relique : chaque statistique ramenee a un meme bareme (environ « % de puissance »),
/// relances et passes comprises. Sert a trier et classer les reliques.
pub fn relic_power(r: &Relic) -> f32 {
    use sim::defs::Stat::*;
    // 1.5.0 : poids mesures en jeu (`POINTS` de research/tools/char_dna.py, x 10) ; la regeneration, que le robot sous-estime, x 4
    let stats: f32 = r
        .stats
        .iter()
        .map(|&(s, v)| match s {
            Might => v * 60.0,
            Cooldown => -v * 80.0,
            Amount => v * 19.0,
            Area => v * 65.0,
            Duration => v * 25.0,
            Speed => v * 12.0,
            MaxHp => v * 0.85,
            Armor => v * 2.0,
            MoveSpeed => v * 45.0,
            Regen => v * 20.0,
            Magnet => v * 12.0,
            Growth => v * 50.0,
            Luck => v * 10.0,
            DashCooldown => -v * 15.0,
        })
        .sum();
    stats + 5.0 * (r.rerolls + r.skips) as f32
}

/// Essais d'affichage : les `n` reliques qui ont le plus de bonus ; `worn` : seulement ce qu'on peut equiper ensemble.
pub fn longest_relics(all: &[Relic], n: usize, worn: bool) -> Vec<String> {
    let mut v: Vec<&Relic> = all.iter().collect();
    v.sort_by_key(|r| std::cmp::Reverse(r.stats.len()));
    let mut used = [0; 3];
    v.retain(|r| {
        let t = relic_tier(r);
        used[t] += 1;
        !worn || TIER_MAX.get(t).is_none_or(|&m| used[t] <= m)
    });
    v.into_iter().take(n).map(|r| r.id.clone()).collect()
}

/// Reliques equipees a la fois, au plus, par rang : une legendaire, deux rares (communes : sans limite).
pub const TIER_MAX: [usize; 2] = [1, 2];

/// Rang d'une relique : 0 legendaire, 1 rare, 2 commune.
pub fn relic_tier(r: &Relic) -> usize {
    match relic_power(r) {
        p if p >= 25.0 => 0,
        p if p > 10.0 => 1,
        _ => 2,
    }
}

/// Bonus avantageux ? Une recharge plus courte (valeur negative) en est un.
pub fn stat_good(s: Stat, v: f32) -> bool {
    if matches!(s, Stat::Cooldown | Stat::DashCooldown) { v < 0.0 } else { v > 0.0 }
}

/// 1.4.1 : un bonus dans la couleur de sa caracteristique, un malus en rouge (Sorciere, Sceau du hasard).
pub fn stat_fx(lang: &crate::lang::Lang, s: Stat, v: f32) -> String {
    stat_mark(s, v, &stat_text(lang, s, v))
}

/// `t` dans la couleur de la caracteristique, en rouge si `v` est un malus.
pub fn stat_mark(s: Stat, v: f32, t: &str) -> String {
    if stat_good(s, v) { crate::hud::tag(crate::card::stat_code(s), t) } else { crate::hud::hl_bad(t) }
}

/// Effets d'une relique, chacun dans sa couleur ; 1.3.1 : les malus en rouge (en jeu et dans les menus).
pub fn relic_fx(lang: &crate::lang::Lang, r: &Relic) -> Vec<String> {
    let mut fx: Vec<String> = r.stats.iter().map(|&(s, v)| stat_fx(lang, s, v)).collect();
    if r.rerolls > 0 {
        fx.push(perk_text(lang, Perk::Reroll, r.rerolls));
    }
    if r.skips > 0 {
        fx.push(perk_text(lang, Perk::Skip, r.skips));
    }
    fx
}

/// « +1 Relance », « +1 Passe ».
pub fn perk_text(lang: &crate::lang::Lang, p: Perk, n: u32) -> String {
    let key = match p {
        Perk::Reroll => "stat.rerolls",
        Perk::Skip => "stat.skips",
        Perk::RelicSlot => "stat.relic_slot",
    };
    format!("+{n} {}", lang.get(key))
}

/// Pourcentage signe, avec une decimale seulement si elle compte (« +10 % », « -2.5 % »).
fn percent(v: f32) -> String {
    let p = (v * 1000.0).round() / 10.0;
    if (p - p.round()).abs() < 0.05 {
        format!("{:+} %", p.round() as i32)
    } else {
        format!("{p:+.1} %")
    }
}

/// Texte court d'un bonus de statistique (« +10 % Puissance »), noms `stat.<nom>`.
pub fn stat_text(lang: &crate::lang::Lang, s: Stat, v: f32) -> String {
    let (key, val) = match s {
        Stat::MaxHp => ("stat.max_hp", format!("{:+}", v / 10.0)),
        Stat::Armor => ("stat.armor", format!("{v:+}")),
        Stat::Amount => ("stat.amount", format!("{v:+}")),
        Stat::Regen => ("stat.regen", format!("{v:+.1}")),
        Stat::Luck | Stat::Growth => (if s == Stat::Luck { "stat.luck" } else { "stat.growth" }, percent(v)),
        _ => {
            let k = match s {
                Stat::Area => "stat.area",
                Stat::Cooldown => "stat.cooldown",
                Stat::Duration => "stat.duration",
                Stat::Speed => "stat.speed",
                Stat::MoveSpeed => "stat.move_speed",
                Stat::Magnet => "stat.magnet",
                Stat::DashCooldown => "stat.dash_cd",
                _ => "stat.might",
            };
            (k, percent(v))
        }
    };
    format!("{val} {}", lang.get(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.5.2 : toutes les armes et tous les objets sortent aussi souvent ; la benediction d'harmonie ajoute sa chance aux seuls
    /// partenaires de fusion de l'equipement (arc : carquois).
    #[test]
    fn harmony_brings_fusion_partners() {
        use sim::upgrades::Offer;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        const N: usize = 20_000;
        let rates = |kin: f32| {
            let mut w = sim::world::World::new(crate::content::load_content(&root), "link", "hyrule_field", 3);
            w.set_mods(RunMods { kin, ..Default::default() });
            w.apply_offer(Offer::NewWeapon(w.content.weapon_index("bow").unwrap()));
            let mut n: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for _ in 0..N {
                let o = w.roll_offers();
                assert_eq!(o.len(), w.content.rules.choices);
                assert!((1..o.len()).all(|k| !o[..k].contains(&o[k])), "deux fois la meme carte");
                o.iter().for_each(|o| *n.entry(format!("{o:?}")).or_default() += 1);
            }
            let q = format!("{:?}", Offer::NewPassive(w.content.passive_index("quiver").unwrap()));
            (n.values().map(|&v| v as f32 / N as f32).collect::<Vec<_>>(), n[&q] as f32 / N as f32)
        };
        let (all, base) = rates(0.0);
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        assert!(all.iter().all(|v| (v / mean - 1.0).abs() < 0.12), "tirages inegaux : {all:?}");
        let (_, more) = rates(0.15);
        assert!((more - base - 0.15).abs() < 0.03, "carquois : {base} puis {more}");
    }

    /// Effet des benedictions de la 1.5.2 et de la 1.5.5, et leur place.
    #[test]
    fn harmony_and_gambling_blessings() {
        let meta = Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let mut p = Profile::default();
        assert_eq!(meta.fortune_plays(&p), 1);
        assert_eq!(meta.run_mods(&p).kin, 0.0);
        p.blessings.insert("harmony".into());
        assert_eq!(meta.run_mods(&p).kin, 0.1);
        // 1.5.5 : vent (vitesse des tirs), eternite (duree), velocite (course, dash) et amour (chance, attraction)
        #[allow(clippy::type_complexity)]
        let new: Vec<(&str, u32, Vec<(Stat, f32)>)> = meta.blessings.iter().skip_while(|b| b.id != "plenty").skip(1).take_while(|b| b.id != "harmony").map(|b| (b.id.as_str(), b.cost, b.effect.stats())).collect();
        let want = [
            ("wind", 20000, vec![(Stat::Speed, 0.25)]),
            ("eternity", 25000, vec![(Stat::Duration, 0.2)]),
            ("swift", 25000, vec![(Stat::MoveSpeed, 0.05), (Stat::DashCooldown, -0.1)]),
            ("love", 25000, vec![(Stat::Luck, 0.2), (Stat::Magnet, 0.3)]),
        ];
        assert_eq!(new, want);
        p.blessings.insert("love".into());
        assert!(meta.run_mods(&p).stats.contains(&(Stat::Magnet, 0.3)));
        p.blessings.insert("gambling".into());
        assert_eq!(meta.fortune_plays(&p), 3);
    }

    /// 1.5.2 : defi du jour : chaque objet au maximum (jamais au-dela) et chaque benediction, une seule fois.
    #[test]
    fn all_bought_is_the_whole_shop() {
        let meta = Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let p = meta.all_bought();
        assert!(meta.shop.iter().all(|i| p.shop_level(&i.id) == i.max && meta.shop_cost(i, i.max).is_none()));
        assert!(meta.blessings.iter().all(|b| p.blessings.contains(&b.id)));
        let m = meta.run_mods(&p);
        let base = meta.run_mods(&Profile::default());
        assert_eq!((m.revives, m.rerolls - base.rerolls, m.skips - base.skips, m.witch, m.cave, m.kin), (2, 3, 3, true, true, 0.1));
        assert_eq!(meta.fortune_plays(&p), 3);
    }

    /// `--verify` : la progression la plus complete passe (chaque relique, chaque tirage du Sceau du hasard) ; un
    /// bonus de trop est refuse.
    #[test]
    fn only_reachable_mods_are_possible() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let mut p = Profile {
            shop: meta.shop.iter().map(|i| (i.id.clone(), i.max)).collect(),
            blessings: meta.blessings.iter().map(|b| b.id.clone()).collect(),
            relics: meta.relics.iter().map(|r| r.id.clone()).collect(),
            seals: meta.seals.iter().chain(&meta.luck).map(|s| s.id.clone()).collect(),
            ..Default::default()
        };
        let mut rng = sim::rng::Rng::new(5);
        for k in 0..3000 {
            p.chance_seed = k;
            if k % 2 == 0 {
                p.shop.values_mut().for_each(|v| *v = rng.below(*v + 1));
            } else {
                p.shop = meta.shop.iter().map(|i| (i.id.clone(), i.max)).collect();
            }
            p.equipped = (0..6).map(|_| meta.relics[rng.below(meta.relics.len() as u32) as usize].id.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            let active: Vec<String> = meta.active_relics(&p).into_iter().map(|r| meta.relics[r].id.clone()).collect();
            let m = meta.run_mods(&p);
            assert!(meta.mods_possible(&m, &p.seals, Some(&active)), "{m:?}");
            assert!(meta.mods_possible(&m, &Default::default(), None), "coop {m:?}");
        }
        let m = meta.run_mods(&p);
        let bad = |f: fn(&mut RunMods)| {
            let mut x = m.clone();
            f(&mut x);
            assert!(!meta.mods_possible(&x, &p.seals, Some(&p.equipped)) && !meta.mods_possible(&x, &p.seals, None), "{x:?}");
        };
        bad(|x| x.stats.push((Stat::Might, 5.0)));
        bad(|x| x.stats.push((Stat::Cooldown, -2.0)));
        bad(|x| x.stats.push((Stat::MaxHp, f32::NAN)));
        bad(|x| x.boss_hp = 0.1);
        bad(|x| x.rerolls = 99);
        bad(|x| x.revives = 9);
        bad(|x| x.kin = 0.5);
        bad(|x| x.stats.push((Stat::Growth, 2.0)));
    }

    /// 1.5.1 : un bonus de trop ne compte pas mais rattrape un malus ; l'experience retiree par les Sceaux se regagne avec la
    /// Croissance, jusqu'a repasser au-dessus de zero.
    #[test]
    fn bonuses_stop_at_their_maximum_and_make_up_for_penalties() {
        use sim::upgrades::{Bonus, Stats};
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (meta, rules) = (Meta::load(&root), crate::content::load_content(&root).rules.clone());
        let near = |a: f32, b: f32, what: &str| assert!((a - b).abs() < 1e-4, "{what} : {a} au lieu de {b}");
        let total = |s: Stat, all: &[f32]| {
            let mut b = Bonus::default();
            all.iter().for_each(|&x| b.add((s, x)));
            let t = Stats::new(&b, &rules);
            match s {
                Stat::Might => t.might - 1.0 - rules.damage_bonus,
                Stat::Area => t.area - 1.0,
                Stat::Cooldown => t.cooldown - 1.0,
                Stat::Amount => t.amount as f32,
                Stat::Duration => t.duration - 1.0,
                Stat::Speed => t.speed - 1.0,
                Stat::MoveSpeed => t.move_speed - 1.0,
                Stat::DashCooldown => t.dash_cd - 1.0,
                Stat::Magnet => t.magnet - 1.0,
                Stat::Luck => t.luck - 1.0,
                Stat::Growth => t.growth - 1.0,
                Stat::MaxHp => t.max_hp,
                Stat::Armor => t.armor,
                Stat::Regen => t.regen,
            }
        };
        assert_eq!(rules.caps.len(), 11);
        for &(s, c) in &rules.caps {
            let what = format!("{s:?}");
            near(total(s, &[c]), c, &what);
            near(total(s, &[c, c, c]), c, &what);
            // malus de deux fois le maximum, bonus de deux fois et un tiers : il reste un tiers
            near(total(s, &[-c * 2.0, c, c, c / 3.0]), c / 3.0, &what);
            near(total(s, &[-c, c, c]), c, &what);
        }
        for s in [Stat::MaxHp, Stat::Armor, Stat::Regen] {
            near(total(s, &[100.0, 100.0]), 200.0, "sans maximum");
        }
        let growth = |relics: &[&str], seals: &[&str]| {
            let ids = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            let p = Profile { relics: ids(relics).into_iter().collect(), equipped: ids(relics), seals: ids(seals).into_iter().collect(), ..Default::default() };
            Stats::new(&Bonus::start(&[], &meta.run_mods(&p)), &rules).growth
        };
        let both = ["seal_swarm", "seal_negativity"];
        near(growth(&[], &both), 0.6, "deux Sceaux");
        near(growth(&["pendant_wisdom", "shovel"], &both), 0.9, "deux Sceaux, deux reliques");
        near(growth(&["pendant_wisdom", "shovel", "green_tunic"], &both[..1]), 1.1, "un Sceau, trois reliques");
    }

    /// Sceau du hasard : deux profils neufs n'ont pas la meme graine, et les tirages couvrent tous les
    /// avantages et defauts (aucun ne sort plus de deux fois sa part).
    #[test]
    fn chance_draws_are_random() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let s = meta.luck.as_ref().expect("chance");
        let a = crate::profile::Profile::fresh(0, "a", 0);
        std::thread::sleep(std::time::Duration::from_millis(2));
        let b = crate::profile::Profile::fresh(1, "b", 0);
        assert!(a.chance_seed != 0 && a.chance_seed != b.chance_seed);
        let (mut good, mut bad) = (std::collections::HashMap::new(), std::collections::HashMap::new());
        let mut seed = a.chance_seed;
        let n = 6000u64;
        for k in 0..n {
            let [g, x] = chance_draw(s, seed).unwrap();
            *good.entry(format!("{:?}", g.0)).or_insert(0u64) += 1;
            *bad.entry(format!("{:?}", x.0)).or_insert(0u64) += 1;
            // meme suite qu'en fin de partie (temps et ennemis vaincus varient)
            seed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add((300.0f32 + k as f32 * 0.37).to_bits() as u64 ^ (k * 13));
        }
        let kinds: std::collections::HashSet<_> = s.good.iter().map(|g| format!("{:?}", g.0)).collect();
        assert_eq!(good.len(), kinds.len());
        assert!(good.values().all(|&c| c <= 2 * n / good.len() as u64), "{good:?}");
        assert!(bad.values().all(|&c| c <= 2 * n / bad.len() as u64), "{bad:?}");
    }

    /// Le serveur controle les scores avec les regles du jeu (wrangler.jsonc et worker/roster.js, ecrits
    /// par make_site.py) : un ecart refuserait des parties honnetes (« implausible ») ou un nouveau stage.
    #[test]
    fn worker_matches_game_rules() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let cfg = std::fs::read_to_string(root.join("wrangler.jsonc")).unwrap();
        let var = |k: &str| -> String {
            let i = cfg.find(&format!("\"{k}\": \"")).unwrap_or_else(|| panic!("{k} absent de wrangler.jsonc")) + k.len() + 5;
            cfg[i..i + cfg[i..].find('"').unwrap()].to_string()
        };
        let nums = |k: &str| -> Vec<f32> { var(k).split(',').map(|v| v.parse().unwrap()).collect() };
        let msg = "relancer research/tools/make_site.py puis deployer le Worker";
        assert_eq!(nums("DIFF_MULTS"), meta.difficulties.iter().map(|d| d.score).collect::<Vec<_>>(), "{msg}");
        assert_eq!(nums("DIFF_HP"), meta.difficulties.iter().map(|d| d.enemy_hp).collect::<Vec<_>>(), "{msg}");
        assert_eq!(var("SEAL_IDS"), meta.seals.iter().chain(&meta.luck).map(|s| s.id.as_str()).collect::<Vec<_>>().join(","), "{msg}");
        assert_eq!(nums("SEAL_BONUSES"), meta.seals.iter().chain(&meta.luck).map(|s| s.score).collect::<Vec<_>>(), "{msg}");
        assert_eq!(nums("SEAL_HP"), meta.seals.iter().chain(&meta.luck).map(|s| s.enemy_hp).collect::<Vec<_>>(), "{msg}");
        let best = meta.difficulties.iter().map(|d| d.score).fold(0.0, f32::max);
        let max = best * (1.0 + meta.seals.iter().map(|s| s.score).sum::<f32>());
        assert!((nums("MAX_MULT")[0] - max).abs() < 1e-3, "{msg}");
        let content = crate::content::load_content(&root);
        let mut stages: Vec<&str> = var("STAGES").leak().split(',').collect();
        let mut game: Vec<&str> = content.maps.iter().filter(|(id, m)| m.order > 0 || m.dlc > 0 || *id == crate::quest::FIRST).map(|(id, _)| id.as_str()).collect();
        stages.sort();
        game.sort();
        assert_eq!(stages, game, "{msg}");
        // score arrete a l'apparition du boss final : le serveur refuse au-dela
        for (id, m) in content.maps.iter().filter(|(id, m)| (m.order > 0 || m.dlc > 0 || *id == crate::quest::FIRST) && m.rush.is_empty()) {
            // le defi du jour ecarte les stages du DLC par le debut de leur nom
            assert_eq!(id.starts_with("mc_"), m.dlc > 0, "{id}");
            assert_eq!(m.final_boss.as_ref().map(|b| b.at), Some(nums("FINAL_AT")[0]), "{id} : {msg}");
        }
        let daily = std::fs::read_to_string(root.join("worker/daily.js")).unwrap();
        assert!(daily.contains(&format!("MIN_TIME = {};", DAILY_RUN_TIME as u32)), "duree minimale du defi du jour");
    }

    #[test]
    fn element_relics_tiers() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let tier = |id: &str| relic_tier(meta.relics.iter().find(|r| r.id == id).unwrap());
        // deux rares, deux legendaires
        assert_eq!([tier("element_earth"), tier("element_water"), tier("element_fire"), tier("element_wind")], [1, 1, 0, 0]);
        assert_eq!(tier("moon_pearl"), 1, "Ecaille d'argent : rare");
    }

    #[test]
    fn relic_slots_limit_tiers() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let mut p = Profile::new();
        let ids = ["element_fire", "element_wind", "element_earth", "element_water", "apple", "fighter_shield", "magic_jar", "rupee_pouch"];
        p.relics.extend(ids.iter().map(|s| s.to_string()));
        let equip = |p: &mut Profile, id: &str| {
            let why = meta.equip_refusal(p, id);
            if why.is_none() {
                p.equipped.push(id.into());
            }
            why
        };
        assert_eq!(equip(&mut p, "element_fire"), None);
        assert_eq!(equip(&mut p, "element_wind"), Some("ui.slots_legendary"));
        assert_eq!(equip(&mut p, "element_earth"), None);
        assert_eq!(equip(&mut p, "element_water"), None);
        assert_eq!(equip(&mut p, "apple"), None);
        assert_eq!(equip(&mut p, "fighter_shield"), None);
        assert_eq!(equip(&mut p, "magic_jar"), Some("ui.slots_full"));
        // ancienne sauvegarde au-dela des limites : seules les premieres permises comptent
        p.equipped = vec!["element_fire".into(), "element_wind".into(), "apple".into()];
        let active: Vec<&str> = meta.active_relics(&p).into_iter().map(|k| meta.relics[k].id.as_str()).collect();
        assert_eq!(active, ["element_fire", "apple"]);
    }

    /// Reliques du defi du jour : memes pour une graine, toutes actives (emplacements et rangs respectes).
    #[test]
    fn daily_relics_fill_the_slots() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..50u64 {
            let ids = meta.daily_relics(seed);
            assert_eq!(ids, meta.daily_relics(seed));
            assert_eq!(ids.len(), meta.max_relics);
            let mut p = Profile::new();
            p.relics = ids.iter().cloned().collect();
            p.equipped = ids.clone();
            assert_eq!(meta.active_relics(&p).len(), meta.max_relics, "{ids:?}");
            seen.extend(ids);
        }
        assert!(seen.len() > meta.relics.len() / 2);
    }

    #[test]
    fn meta_loads_and_applies() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = Meta::load(&root);
        assert_eq!(meta.difficulties.len(), 4);
        let mut p = Profile::new();
        let base = meta.run_mods(&p);
        assert_eq!(base.enemy_hp, 1.0);
        p.shop.insert("heart".into(), 2);
        p.blessings.insert("fairy".into());
        p.seals.insert("seal_might".into());
        p.difficulty = 3;
        let m = meta.run_mods(&p);
        assert_eq!(m.revives, 1);
        // benedictions de bonus : degats, recharge, +1 projectile
        p.blessings.extend(["power".into(), "batter".into(), "plenty".into()]);
        let b = meta.run_mods(&p);
        for st in [(Stat::Might, 0.1), (Stat::Amount, 1.0)] {
            assert!(b.stats.contains(&st));
        }
        p.blessings.retain(|b| b == "fairy");
        // Sceau du hasard : un avantage et un defaut sur deux stats differentes, sans score
        let chance = meta.luck.as_ref().expect("chance");
        assert!(chance.good.iter().chain(&chance.bad).all(|x| x.0 != Stat::Amount), "pas de projectile au hasard");
        for seed in 0..200 {
            let [g, b] = chance_draw(chance, seed).expect("tirage");
            assert!(g.0 != b.0 && chance.good.contains(&g) && chance.bad.contains(&b));
        }
        let mut q = p.clone();
        q.seals.insert("luck".into());
        q.chance_seed = 7;
        assert_eq!(meta.run_mods(&q).stats.len(), m.stats.len() + 2);
        assert_eq!((meta.score_mult(&q), meta.bank_mult(&q), meta.seal_count(&q)), (meta.score_mult(&p), meta.bank_mult(&p), 1));
        // Heros et les six Sceaux : score x10, rubis x20 ; chaque Sceau ajoute un nombre entier ; 5 armes, 5 objets
        let mut all = Profile { difficulty: 3, ..Profile::new() };
        assert_eq!((meta.score_mult(&all), meta.rupee_mult(&all)), (4.0, 4.0));
        for s in &meta.seals {
            all.seals.insert(s.id.clone());
            assert_eq!((meta.score_mult(&all).fract(), meta.rupee_mult(&all).fract()), (0.0, 0.0), "{}", s.id);
        }
        assert_eq!((meta.score_mult(&all), meta.rupee_mult(&all), meta.bank_mult(&all)), (10.0, 20.0, 20.0));
        assert_eq!(meta.run_mods(&all).slots_off, 1);
        assert!(meta.is_max(&all));
        assert!(m.stats.iter().any(|&(s, v)| s == Stat::MaxHp && v == 20.0));
        assert!((m.enemy_hp - 2.6).abs() < 1e-4);
        assert!(meta.bank_mult(&p) > 2.0);
        // relances / passes : 2 de base, plus la boutique et les reliques equipees
        assert_eq!((base.rerolls, base.skips), (2, 2));
        let g = meta.bank_mult(&p);
        p.shop.insert("reroll".into(), 2);
        p.shop.insert("skip".into(), 1);
        for id in ["lens_of_truth", "kinstone"] {
            p.relics.insert(id.into());
            p.equipped.push(id.into());
        }
        let m = meta.run_mods(&p);
        assert_eq!((m.rerolls, m.skips), (5, 4));
        assert_eq!(meta.bank_mult(&p), g, "les relances ne comptent pas comme Avarice");
        assert_eq!(meta.shop_cost(&meta.shop[0], 0), Some(150));
        assert_eq!(meta.shop_cost(&meta.shop[0], 5), None);
        // une seule source par relique : un stage, les rencontres ou la boutique (0.7.1)
        for r in &meta.relics {
            let sources = [!r.stage.is_empty(), r.encounter, r.cost > 0].iter().filter(|&&b| b).count();
            assert_eq!(sources, 1, "relique {} : une seule source", r.id);
            if !r.stage.is_empty() {
                assert!(root.join(format!("data/maps/{}.ron", r.stage)).exists(), "relique {} : stage inconnu", r.id);
            }
        }
        // un quart environ des reliques a vendre (6 sur 21), les autres a trouver
        let sold = meta.relics.iter().filter(|r| r.cost > 0).count() as f32 / meta.relics.len() as f32;
        assert!((0.15..=0.3).contains(&sold), "reliques a vendre : {sold}");
    }
}
