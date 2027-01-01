//! Progression d'une partie : statistiques du joueur, armes et objets passifs possedes,
//! choix de niveau (1 parmi 3) et coffres (evolutions).
use crate::defs::{Mod, RulesDef, Stat, WeaponDef, WeaponKind, WeaponStats};
use crate::mods::RunMods;
use crate::world::World;

/// 1.5.1 : somme des bonus et des malus d'un joueur, avant les maximums (`RulesDef::caps`) : ce qui depasse d'un cote
/// rattrape un malus de l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bonus([f32; Stat::COUNT]);

impl Bonus {
    /// Au depart d'une partie : le personnage, la progression du joueur et les Sceaux.
    pub fn start(own: &[(Stat, f32)], mods: &RunMods) -> Bonus {
        let mut b = Bonus::default();
        own.iter().chain(&mods.stats).for_each(|&x| b.add(x));
        b.add((Stat::Growth, mods.seal_growth));
        b
    }

    pub fn add(&mut self, (s, v): (Stat, f32)) {
        self.0[s as usize] += v;
    }

    pub fn get(&self, s: Stat) -> f32 {
        self.0[s as usize]
    }
}

/// Statistiques du joueur : la somme de ses bonus, chacune arretee a son maximum.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub might: f32,
    pub area: f32,
    pub cooldown: f32,
    pub amount: u32,
    pub duration: f32,
    pub speed: f32,
    pub move_speed: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub magnet: f32,
    pub dash_cd: f32,
    pub regen: f32,
    pub luck: f32,
    pub growth: f32,
    /// Deux fleches ramassees : projectiles et vitesse d'attaque doubles.
    pub rapid: bool,
}

impl Default for Stats {
    fn default() -> Self {
        Stats {
            might: 1.0,
            area: 1.0,
            cooldown: 1.0,
            amount: 0,
            duration: 1.0,
            speed: 1.0,
            move_speed: 1.0,
            max_hp: 0.0,
            armor: 0.0,
            magnet: 1.0,
            dash_cd: 1.0,
            regen: 0.0,
            luck: 1.0,
            growth: 1.0,
            rapid: false,
        }
    }
}

impl Stats {
    pub fn new(b: &Bonus, rules: &RulesDef) -> Stats {
        let v = |s| rules.capped(s, b.get(s));
        Stats {
            might: 1.0 + rules.damage_bonus + v(Stat::Might),
            area: 1.0 + v(Stat::Area),
            cooldown: 1.0 + v(Stat::Cooldown),
            amount: v(Stat::Amount).max(0.0) as u32,
            duration: 1.0 + v(Stat::Duration),
            speed: 1.0 + v(Stat::Speed),
            move_speed: 1.0 + v(Stat::MoveSpeed),
            max_hp: v(Stat::MaxHp),
            armor: v(Stat::Armor),
            magnet: 1.0 + v(Stat::Magnet),
            dash_cd: 1.0 + v(Stat::DashCooldown),
            regen: v(Stat::Regen),
            luck: 1.0 + v(Stat::Luck),
            // tous les malus d'experience a la fois : jamais moins d'un dixieme
            growth: (1.0 + v(Stat::Growth)).max(0.1),
            rapid: false,
        }
    }
}

/// Amelioration speciale d'une arme (recompense de rencontre) : suit l'arme quand elle evolue.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeaponBoost {
    /// Degats en plus (+0.25 = +25 %).
    pub damage: f32,
    /// Projectiles / coups en plus.
    pub amount: u32,
    /// Zone en plus (+0.2 = +20 %).
    pub area: f32,
    /// Recharge en moins (0.15 = -15 %).
    pub cooldown: f32,
}

impl WeaponBoost {
    pub fn apply(&self, w: &mut WeaponStats) {
        w.damage *= 1.0 + self.damage;
        w.amount += self.amount;
        w.area *= 1.0 + self.area;
        w.cooldown *= (1.0 - self.cooldown).max(0.3);
    }

    pub fn add(&mut self, o: WeaponBoost) {
        self.damage += o.damage;
        self.amount += o.amount;
        self.area += o.area;
        self.cooldown += o.cooldown;
    }
}

/// Arme possedee.
#[derive(Clone, Copy, Debug)]
pub struct WeaponSlot {
    pub id: u16,
    /// Ameliorations speciales cumulees (rencontres).
    pub boost: WeaponBoost,
    pub level: u32,
    /// Recharge restante (s).
    pub cd: f32,
    /// Caracteristiques effectives (niveau + statistiques du joueur).
    pub stats: WeaponStats,
    /// Orbite : temps actif restant et angle. Flute : `phase` = secondes avant la prochaine petite fee.
    pub active: f32,
    pub phase: f32,
    /// Projectiles tires (numero du prochain).
    pub shots: u8,
}

impl WeaponSlot {
    /// Rayon de touche d'un objet en orbite (zone du joueur et carte de champion).
    pub fn orb_radius(&self, area: f32) -> f32 {
        ORB_RADIUS * area * (1.0 + self.boost.area)
    }

    /// Positions des objets en orbite de cette arme (angle `phase`).
    pub fn orbit_points(&self, center: glam::Vec2, phase: f32) -> Vec<glam::Vec2> {
        let n = self.stats.amount.max(1);
        (0..n).map(|k| center + glam::Vec2::from_angle(phase + k as f32 * std::f32::consts::TAU / n as f32) * self.stats.area).collect()
    }
}

/// Objet passif possede.
#[derive(Clone, Copy, Debug)]
pub struct PassiveSlot {
    pub id: u16,
    pub level: u32,
}

/// Une proposition de niveau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Offer {
    NewWeapon(u16),
    UpgradeWeapon(u16),
    NewPassive(u16),
    UpgradePassive(u16),
    /// Tout est au maximum : soin.
    Heal,
    /// Tout est au maximum : rubis.
    Rupees,
    /// Fusion prete (arme et objet partenaire au maximum) : l'arme evoluee (toujours proposee).
    Evolve(u16),
}

/// Contenu d'un coffre ouvert.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ChestReward {
    /// (arme d'origine, arme evoluee)
    pub evolution: Option<(u16, u16)>,
    pub upgrades: Vec<Offer>,
}

/// Puissance donnee par un bonus que l'arme ne peut pas utiliser (`WeaponDef::share`) : la moitie de sa valeur
/// pour la zone, la duree et la vitesse, `IDLE_AMOUNT` par projectile en plus.
pub const IDLE_SHARE: f32 = 0.5;
pub const IDLE_AMOUNT: f32 = 0.15;
/// 1.5.0 : pause minimale entre deux lancers (s) des armes qui protegent ou entourent le joueur (orbites, saut).
pub const MIN_PAUSE: f32 = 0.25;
/// Rayon de touche d'un objet en orbite, sans bonus (1.5.1 : 7 -> 7,7), et son agrandissement a l'ecran.
pub const ORB_RADIUS: f32 = 7.7;
pub const ORB_SCALE: f32 = 1.1;

/// Projectiles que l'arme gagne vraiment avec la quantite du joueur.
fn extra_shots(def: &WeaponDef, st: &Stats) -> u32 {
    (st.amount as f32 * def.share(Stat::Amount)) as u32
}

fn idle_power(def: &WeaponDef, st: &Stats) -> f32 {
    let mut p = 0.0;
    for (s, v) in [(Stat::Area, st.area), (Stat::Duration, st.duration), (Stat::Speed, st.speed)] {
        p += (v - 1.0) * IDLE_SHARE * (1.0 - def.share(s));
    }
    p + (st.amount - extra_shots(def, st)) as f32 * IDLE_AMOUNT
}

/// Caracteristiques d'une arme a un niveau donne, avec les statistiques du joueur et les ameliorations speciales.
pub fn resolve(def: &WeaponDef, level: u32, st: &Stats, boost: &WeaponBoost) -> WeaponStats {
    let mut w = def.base;
    let (mut cdm, mut aream, mut spm, mut durm, mut kbm) = (1.0f32, 1.0f32, 1.0f32, 1.0f32, 1.0f32);
    for lv in def.levels.iter().take(level.saturating_sub(1) as usize) {
        for m in lv {
            match *m {
                Mod::Damage(d) => w.damage += d,
                Mod::Cooldown(c) => cdm += c,
                Mod::Amount(n) => w.amount += n,
                Mod::Area(a) => aream += a,
                Mod::Speed(s) => spm += s,
                Mod::Duration(d) => durm += d,
                Mod::Pierce(p) => w.pierce += p,
                Mod::Knockback(k) => kbm += k,
                Mod::Crit(c) => w.crit_chance += c,
            }
        }
    }
    // 1.5.0 : fees et tornades touchent plus souvent quand elles vont plus vite (sinon elles s'affaiblissaient)
    if matches!(def.kind, WeaponKind::Orbit | WeaponKind::Tornado) {
        w.hit_interval /= st.speed.max(0.5);
    }
    // et un bonus que l'arme ne peut pas utiliser devient de la puissance
    w.damage *= (st.might + idle_power(def, st)).max(0.1);
    w.cooldown *= cdm.max(0.2) * st.cooldown.max(0.2);
    w.amount += extra_shots(def, st);
    // orbite : le bonus grossit les objets (`update_orbits`) et les eloigne un peu ; tout en distance, un ennemi
    // colle au joueur passait dessous
    w.area *= aream * if def.kind == WeaponKind::Orbit { st.area.sqrt().sqrt() } else { st.area };
    // tornade : la moitie du bonus seulement en deplacement, sinon elle s'eloigne de sa cible plus vite qu'elle ne la touche
    w.speed *= spm * if def.kind == WeaponKind::Tornado { st.speed.sqrt() } else { st.speed };
    w.duration *= durm * (1.0 + (st.duration - 1.0) * def.share(Stat::Duration));
    let own = w.amount - extra_shots(def, st);
    boost.apply(&mut w);
    if def.kind == WeaponKind::Orbit {
        // la carte de zone grossit aussi les objets (`orb_radius`), comme le bonus du joueur
        let up = 1.0 + boost.area;
        w.area *= up.sqrt().sqrt() / up;
    }
    if st.rapid {
        w.cooldown *= 0.5;
        if def.share(Stat::Amount) > 0.0 {
            w.amount *= 2;
        }
    }
    // 1.5.1 : chaque objet en orbite de plus touche plus souvent (avant : une fee de plus passait pendant le delai des autres)
    if def.kind == WeaponKind::Orbit {
        w.hit_interval *= (own.max(1) as f32 / w.amount.max(1) as f32).sqrt();
    }
    // 1.5.0 : ni saut ni orbite permanents : la recharge laisse toujours `MIN_PAUSE` apres la fin de l'effet ; la recharge
    // en trop fait frapper plus fort
    let floor = match def.kind {
        WeaponKind::Jump | WeaponKind::Orbit => w.duration + MIN_PAUSE,
        _ => 0.0,
    };
    if w.cooldown < floor {
        let spare = floor / w.cooldown.max(0.05);
        // orbite : puissance 3/4 (recharge, duree, vitesse et quantite se multipliaient toutes)
        w.damage *= if def.kind == WeaponKind::Orbit { spare.sqrt() * spare.sqrt().sqrt() } else { spare };
        w.cooldown = floor;
    }
    w.knockback *= kbm;
    w
}

impl World {
    pub fn add_weapon(&mut self, id: u16) {
        let def = &self.content.weapons[id as usize];
        let stats = resolve(def, 1, &self.player.stats, &WeaponBoost::default());
        self.weapons.push(WeaponSlot { id, boost: WeaponBoost::default(), level: 1, cd: 0.4, stats, active: 0.0, phase: 0.0, shots: 0 });
    }

    /// Marchand (1.3.0) : l'arme `slot` remplacee par `id`, au meme niveau (borne au dernier de la nouvelle).
    pub fn swap_weapon(&mut self, slot: usize, id: u16) {
        let def = &self.content.weapons[id as usize];
        let level = self.weapons[slot].level.min(def.levels.len() as u32 + 1);
        let stats = resolve(def, level, &self.player.stats, &WeaponBoost::default());
        self.weapons[slot] = WeaponSlot { id, boost: WeaponBoost::default(), level, cd: 0.4, stats, active: 0.0, phase: 0.0, shots: 0 };
    }

    fn add_passive(&mut self, id: u16) {
        self.passives.push(PassiveSlot { id, level: 1 });
        self.recompute_stats();
    }

    /// Tous les bonus du joueur en ce moment, avant les maximums.
    pub fn bonus(&self) -> Bonus {
        let mut b = Bonus::start(&self.char_stats, &self.mods);
        for p in &self.passives {
            let def = &self.content.passives[p.id as usize];
            def.levels.iter().take(p.level as usize).flatten().for_each(|&x| b.add(x));
        }
        b
    }

    /// Recalcule les statistiques du joueur et des armes.
    pub fn recompute_stats(&mut self) {
        let st = Stats { rapid: self.player.rapid > 0.0, ..Stats::new(&self.bonus(), &self.content.rules) };
        let pl = &mut self.player;
        let old_max = pl.max_hp;
        pl.stats = st;
        pl.max_hp = pl.base_hp + st.max_hp;
        if pl.max_hp > old_max {
            pl.hp += pl.max_hp - old_max;
        }
        pl.hp = pl.hp.min(pl.max_hp);
        pl.speed = pl.base_speed * st.move_speed;
        pl.magnet = pl.base_magnet * st.magnet;
        for w in &mut self.weapons {
            w.stats = resolve(&self.content.weapons[w.id as usize], w.level, &st, &w.boost);
        }
    }

    /// Bonus de statistiques gagnes pendant la partie (benedictions, reliques de rencontre).
    pub fn add_run_stats(&mut self, stats: &[(Stat, f32)]) {
        self.mods.stats.extend_from_slice(stats);
        self.recompute_stats();
    }

    /// Amelioration speciale d'une arme possedee.
    pub fn boost_weapon(&mut self, slot: usize, b: WeaponBoost) {
        if let Some(w) = self.weapons.get_mut(slot) {
            w.boost.add(b);
        }
        self.recompute_stats();
    }

    /// Armes et objets portes au plus (Sceau de la negativite : un de moins).
    pub fn weapon_slots(&self) -> usize {
        self.content.rules.max_weapons - self.mods.slots_off as usize
    }

    pub fn passive_slots(&self) -> usize {
        self.content.rules.max_passives - self.mods.slots_off as usize
    }

    pub fn weapon_level(&self, id: u16) -> Option<u32> {
        self.weapons.iter().find(|w| w.id == id).map(|w| w.level)
    }

    pub fn passive_level(&self, id: u16) -> Option<u32> {
        self.passives.iter().find(|p| p.id == id).map(|p| p.level)
    }

    /// Toutes les propositions possibles, toutes a egalite (1.5.2 ; avant : ameliorations favorisees, Carquois et Poudre magique plus rares).
    fn candidates(&self) -> Vec<Offer> {
        let c = &self.content;
        let mut out = Vec::new();
        for w in &self.weapons {
            let def = &c.weapons[w.id as usize];
            if w.level < def.max_level() {
                out.push(Offer::UpgradeWeapon(w.id));
            }
        }
        if self.weapons.len() < self.weapon_slots() {
            for (i, def) in c.weapons.iter().enumerate() {
                let id = i as u16;
                if def.evolved || self.locked_weapons.contains(&id) || self.weapons.iter().any(|w| w.id == id) {
                    continue;
                }
                // une arme dont l'evolution est deja possedee n'est plus proposee
                if self.weapons.iter().any(|w| def.recipes().any(|e| c.weapon_ids[w.id as usize] == e.into)) {
                    continue;
                }
                out.push(Offer::NewWeapon(id));
            }
        }
        for p in &self.passives {
            let def = &c.passives[p.id as usize];
            if p.level < def.max_level() {
                out.push(Offer::UpgradePassive(p.id));
            }
        }
        if self.passives.len() < self.passive_slots() {
            for i in 0..c.passives.len() {
                let id = i as u16;
                let waits = c.passives[i].needs.as_ref().and_then(|w| c.weapon_index(w)).is_some_and(|w| self.locked_weapons.contains(&w));
                if !waits && !self.passives.iter().any(|p| p.id == id) {
                    out.push(Offer::NewPassive(id));
                }
            }
        }
        // fusions pretes (une est toujours proposee, voir `draw_offers`)
        for (_, into, _) in self.evolutions_ready() {
            if !out.contains(&Offer::Evolve(into)) {
                out.push(Offer::Evolve(into));
            }
        }
        out
    }

    /// Nouveaute qui fusionne avec l'equipement : objet partenaire d'une arme en main, arme dont le partenaire est en main.
    fn is_kin(&self, o: Offer) -> bool {
        let c = &self.content;
        let pairs = |w: u16, p: u16| self.recipes_of(w).iter().any(|e| c.passive_index(&e.passive) == Some(p));
        match o {
            Offer::NewPassive(p) => self.partner_free(p) && self.weapons.iter().any(|w| pairs(w.id, p)),
            Offer::NewWeapon(w) => self.passives.iter().any(|p| self.partner_free(p.id) && pairs(w, p.id)),
            _ => false,
        }
    }

    /// Tire `n` propositions differentes.
    fn draw_offers(&mut self, n: usize, owned_only: bool) -> Vec<Offer> {
        let mut pool = self.candidates();
        if owned_only {
            pool.retain(|o| matches!(o, Offer::UpgradeWeapon(_) | Offer::UpgradePassive(_)));
        }
        let mut out = Vec::new();
        // 1.5.0 : une fusion prete est toujours proposee, en premier (avant : une chance sur plusieurs niveaux)
        if let Some(k) = pool.iter().position(|o| matches!(o, Offer::Evolve(_))) {
            out.push(pool.swap_remove(k));
        }
        // 1.5.2 : benediction d'harmonie : chaque partenaire de fusion a cette chance de venir d'office, le reste au hasard
        let kin = self.mods.kin;
        if kin > 0.0 {
            for o in pool.clone() {
                if out.len() < n && self.is_kin(o) && self.menu_rng().chance(kin) {
                    pool.retain(|&x| x != o);
                    out.push(o);
                }
            }
        }
        while out.len() < n && !pool.is_empty() {
            let pick = self.menu_rng().below(pool.len() as u32) as usize;
            out.push(pool.swap_remove(pick));
        }
        out
    }

    /// Hasard des choix (niveaux, coffres) : celui de la partie en solo, celui du joueur en coop (rejoue
    /// a l'identique dans chaque jeu sans toucher au hasard commun).
    pub fn menu_rng(&mut self) -> &mut crate::rng::Rng {
        if self.others.is_empty() {
            &mut self.rng
        } else {
            &mut self.player.menu_rng
        }
    }

    /// Propositions pour un niveau gagne.
    pub fn roll_offers(&mut self) -> Vec<Offer> {
        let n = self.content.rules.choices;
        let mut out = self.draw_offers(n, false);
        if out.is_empty() {
            out = vec![Offer::Heal, Offer::Rupees];
        }
        out
    }

    /// Carte que le jeu pourrait proposer maintenant.
    pub fn can_take(&self, o: Offer) -> bool {
        matches!(o, Offer::Heal | Offer::Rupees) || self.candidates().contains(&o)
    }

    pub fn apply_offer(&mut self, o: Offer) {
        match o {
            Offer::NewWeapon(id) => {
                if self.weapons.len() < self.weapon_slots() {
                    self.add_weapon(id);
                }
            }
            Offer::UpgradeWeapon(id) => {
                // (jamais au-dela du maximum : replay d'une version d'avant, ou les coffres ont donne autre chose)
                let max = self.content.weapons[id as usize].max_level();
                if let Some(w) = self.weapons.iter_mut().find(|w| w.id == id && w.level < max) {
                    w.level += 1;
                }
                self.recompute_stats();
            }
            Offer::NewPassive(id) => self.add_passive(id),
            Offer::UpgradePassive(id) => {
                let max = self.content.passives[id as usize].max_level();
                if let Some(p) = self.passives.iter_mut().find(|p| p.id == id && p.level < max) {
                    p.level += 1;
                }
                self.recompute_stats();
            }
            Offer::Heal => {
                let h = self.content.rules.fallback_heal;
                self.player.hp = (self.player.hp + h).min(self.player.max_hp);
            }
            Offer::Rupees => {
                let r = self.content.rules.fallback_rupees;
                self.player.rupees += r;
                // 1.5.2 : autant de rouges
                self.player.red += r;
            }
            Offer::Evolve(into) => {
                if let Some((slot, _, _)) = self.evolutions_ready().into_iter().find(|e| e.1 == into) {
                    self.evolve_slot(slot, into);
                }
            }
        }
    }

    /// Fait evoluer l'arme de l'emplacement `slot` en `into` (l'objet partenaire est alors utilise).
    /// Rend l'arme d'origine.
    pub(crate) fn evolve_slot(&mut self, slot: usize, into: u16) -> u16 {
        let from = self.weapons[slot].id;
        let boost = self.weapons[slot].boost;
        let def = &self.content.weapons[into as usize];
        let stats = resolve(def, 1, &self.player.stats, &boost);
        self.weapons[slot] = WeaponSlot { id: into, boost, level: 1, cd: 0.2, stats, active: 0.0, phase: 0.0, shots: 0 };
        let into_id = &self.content.weapon_ids[into as usize];
        let recipe = self.content.weapons[from as usize].recipes().find(|e| &e.into == into_id);
        if let Some(pid) = recipe.and_then(|e| self.content.passive_index(&e.passive)) {
            self.used_partners.push(pid);
        }
        let gain = self.fusion_gain();
        self.player.rupees += gain;
        self.player.fused += gain;
        from
    }

    /// Rubis verts d'une fusion (Boss Rush : son score est un temps, aucun).
    pub fn fusion_gain(&self) -> u32 {
        if self.map.rush.is_empty() { self.content.rules.fusion_rupees } else { 0 }
    }

    /// Fusions possibles pour l'arme `k` dans cette partie : la normale, et l'ultime si elle est
    /// debloquee.
    pub fn recipes_of(&self, k: u16) -> Vec<&crate::defs::EvolutionDef> {
        let c = &self.content;
        c.weapons[k as usize]
            .recipes()
            .filter(|e| c.weapon_index(&e.into).is_some_and(|i| !self.locked_weapons.contains(&i)))
            .collect()
    }

    /// L'objet partenaire `pid` peut-il encore servir a une fusion (pas deja utilise dans cette partie) ?
    pub fn partner_free(&self, pid: u16) -> bool {
        !self.used_partners.contains(&pid)
    }

    /// 1.1.4 : objet de la fusion ultime de l'arme `k` en main (pas encore utilise) : sa fusion normale
    /// attend, sans prendre son objet (Sac de bombes en main : le Bouclier miroir reste pour la Master Sword).
    pub fn ultimate_first(&self, k: u16) -> bool {
        let c = &self.content;
        let Some(u) = c.weapons[k as usize].ultimate.as_ref() else { return false };
        self.recipes_of(k).iter().any(|e| e.into == u.into)
            && c.passive_index(&u.passive).is_some_and(|p| self.partner_free(p) && self.passive_level(p).is_some())
    }

    /// 1.1.4 : l'objet `pid` est celui de la fusion ultime d'une autre arme possedee (`k` exclue) : il lui est
    /// garde (epee et Bouclier miroir en main : la Super bombe ne prend pas le bouclier).
    pub fn kept_for_ultimate(&self, k: u16, pid: u16) -> bool {
        let c = &self.content;
        self.weapons.iter().any(|w| {
            w.id != k
                && c.weapons[w.id as usize].ultimate.as_ref().is_some_and(|u| {
                    c.passive_index(&u.passive) == Some(pid) && self.recipes_of(w.id).iter().any(|e| e.into == u.into)
                })
        })
    }

    /// 1.4.2 (affichage seulement) : la fusion normale de l'arme `k` avec `pid` est mise de cote, car sa fusion
    /// ultime reste possible (debloquee, objet pas encore utilise) alors que `pid` est deja pris ou garde
    /// ailleurs (bombe + Sac de bombes : le Bouclier miroir n'est plus le sien, il va a l'epee).
    pub fn normal_set_aside(&self, k: u16, pid: u16) -> bool {
        let c = &self.content;
        let Some(u) = c.weapons[k as usize].ultimate.as_ref() else { return false };
        let Some(up) = c.passive_index(&u.passive) else { return false };
        up != pid && self.partner_free(up) && self.recipes_of(k).iter().any(|e| e.into == u.into) && (!self.partner_free(pid) || self.fusion_waits(k, pid))
    }

    /// Normale (pas ultime) fusion de l'arme `k` avec l'objet `pid` en attente : la fusion ultime passe toujours
    /// d'abord quand ses objets sont pris (celle de cette arme, ou une autre arme qui veut cet objet).
    pub fn fusion_waits(&self, k: u16, pid: u16) -> bool {
        let c = &self.content;
        let ultimate = c.weapons[k as usize].ultimate.as_ref().is_some_and(|u| c.passive_index(&u.passive) == Some(pid));
        !ultimate && (self.ultimate_first(k) || self.kept_for_ultimate(k, pid))
    }

    /// Evolution possible : (emplacement, arme evoluee). Retour 0.6.1 : l'arme ET son objet
    /// partenaire doivent etre tous deux au niveau maximal.
    pub fn evolution_ready(&self) -> Option<(usize, u16)> {
        self.evolutions_ready().first().map(|&(slot, into, _)| (slot, into))
    }

    /// Choix a proposer au joueur : les armes pretes qui partagent l'objet partenaire de la
    /// premiere (un seul fusionnera). Moins de deux : rien a choisir.
    pub fn evolution_choices(&self) -> Vec<(usize, u16)> {
        let all = self.evolutions_ready();
        let Some(&(_, _, pid)) = all.first() else { return Vec::new() };
        all.into_iter().filter(|e| e.2 == pid).map(|(slot, into, _)| (slot, into)).collect()
    }

    /// Toutes les evolutions possibles : (emplacement, arme evoluee).
    pub fn evolution_choices_all(&self) -> Vec<(usize, u16)> {
        self.evolutions_ready().into_iter().map(|(slot, into, _)| (slot, into)).collect()
    }

    /// Toutes les evolutions possibles : (emplacement, arme evoluee, objet partenaire). Master Quest : aucune en partie, l'arbre
    /// les fait (`quest.rs`).
    fn evolutions_ready(&self) -> Vec<(usize, u16, u16)> {
        if self.mods.quest.is_some() { Vec::new() } else { self.fusions() }
    }

    pub(crate) fn fusions(&self) -> Vec<(usize, u16, u16)> {
        let c = &self.content;
        let mut out = Vec::new();
        for (slot, w) in self.weapons.iter().enumerate() {
            let def = &c.weapons[w.id as usize];
            if w.level < def.max_level() {
                continue;
            }
            // fusion ultime d'abord : elle passe avant la fusion normale quand les deux sont pretes
            let mut recipes = self.recipes_of(w.id);
            recipes.reverse();
            for evo in recipes {
                let Some(pid) = c.passive_index(&evo.passive) else { continue };
                if self.fusion_waits(w.id, pid) {
                    continue;
                }
                // un objet partenaire ne sert qu'a une seule fusion par partie
                if self.used_partners.contains(&pid) {
                    continue;
                }
                if self.passive_level(pid).is_none_or(|l| l < c.passives[pid as usize].max_level()) {
                    continue;
                }
                if let Some(into) = c.weapon_index(&evo.into) {
                    out.push((slot, into, pid));
                }
            }
        }
        out
    }

    /// Ouvre un coffre : evolution si possible, sinon des ameliorations.
    pub fn open_chest(&mut self, big: bool) -> ChestReward {
        self.open_chest_choice(big, None)
    }

    /// Ouvre un coffre en faisant evoluer l'arme de l'emplacement `pick` (choisie par le joueur
    /// parmi `evolution_choices`) ; sans choix, la premiere arme prete.
    pub fn open_chest_choice(&mut self, big: bool, pick: Option<usize>) -> ChestReward {
        let mut r = ChestReward::default();
        let chosen = pick.and_then(|s| self.evolution_choices().into_iter().find(|e| e.0 == s));
        if let Some((slot, into)) = chosen.or_else(|| self.evolution_ready()) {
            let from = self.evolve_slot(slot, into);
            r.evolution = Some((from, into));
        }
        let (lo, hi) = self.content.rules.chest_upgrades;
        let n = if big {
            hi
        } else if r.evolution.is_some() {
            0
        } else {
            // 1 le plus souvent, parfois plus
            let roll = self.menu_rng().f();
            let k = if roll < 0.7 {
                lo
            } else if roll < 0.93 {
                lo + 1
            } else {
                hi
            };
            k.clamp(lo, hi)
        };
        for _ in 0..n {
            // une amelioration a la fois : la suivante tient compte de la precedente
            let pick = self.draw_offers(1, true);
            match pick.first() {
                Some(&o) => {
                    self.apply_offer(o);
                    r.upgrades.push(o);
                }
                None => {
                    self.apply_offer(Offer::Rupees);
                    r.upgrades.push(Offer::Rupees);
                }
            }
        }
        self.recompute_stats();
        r
    }

    /// Coop : contenu d'un coffre tire sans l'ouvrir (seul le hasard des choix avance) ; il s'ouvre plus
    /// tard, au meme pas dans tous les jeux, avec `apply_chest`.
    pub fn roll_chest(&mut self, big: bool, pick: Option<usize>) -> ChestReward {
        let keep = (self.player.clone(), self.weapons.clone(), self.passives.clone(), self.used_partners.clone());
        let r = self.open_chest_choice(big, pick);
        let rng = self.player.menu_rng.clone();
        (self.player, self.weapons, self.passives, self.used_partners) = keep;
        self.player.menu_rng = rng;
        r
    }

    /// Coop : rejoue un coffre ouvert par un autre joueur (joueur au premier plan), d'apres son contenu.
    pub fn apply_chest(&mut self, r: &ChestReward) {
        if let Some((from, into)) = r.evolution {
            if let Some(slot) = self.weapons.iter().position(|w| w.id == from) {
                self.evolve_slot(slot, into);
            }
        }
        for &o in &r.upgrades {
            self.apply_offer(o);
        }
        self.recompute_stats();
    }
}
