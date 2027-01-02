//! Definitions de contenu, lues depuis `data/*.ron`. Ajouter un ennemi, une arme, un objet
//! ou une vague = modifier ces fichiers, sans toucher au code.
use serde::Deserialize;
use std::collections::BTreeMap;

fn one() -> f32 {
    1.0
}
fn one_u() -> u32 {
    1
}

/// Personnage jouable.
#[derive(Clone, Debug, Deserialize)]
pub struct CharacterDef {
    pub name: String,
    /// Nom du sprite dans l'atlas (animations idle_*/walk_*).
    pub sprite: String,
    /// Points de vie (1 coeur = 10).
    pub max_hp: f32,
    /// Vitesse de marche (pixels/s).
    pub speed: f32,
    /// Rayon de collision.
    #[serde(default = "default_player_radius")]
    pub radius: f32,
    /// Rayon d'attraction des objets.
    pub magnet: f32,
    pub dash: DashDef,
    /// Arme de depart (cle de `weapons.ron`).
    pub weapon: String,
    /// Sprite de l'epee pour l'affichage (ex. "sword1").
    #[serde(default)]
    pub weapon_sprite: String,
    /// Les images de profil regardent a gauche (retournees pour aller a droite).
    #[serde(default)]
    pub side_faces_left: bool,
    /// Son ombre est deja sur ses images : le jeu n'ajoute la sienne que quand il quitte le sol.
    #[serde(default)]
    pub own_shadow: bool,
    /// Bonus de depart (meme format que les objets passifs).
    #[serde(default)]
    pub stats: Vec<(Stat, f32)>,
    /// Rang dans le choix du personnage.
    #[serde(default)]
    pub order: u32,
    /// Condition de deblocage (aucune : disponible des le depart).
    #[serde(default)]
    pub unlock: Option<UnlockDef>,
    /// En boutique seulement une fois le jeu fini (Ganon vaincu, `Profile::ending`), sans annonce.
    #[serde(default)]
    pub after_ending: bool,
    /// Couleurs au choix (meme personnage, planches identiques) : (sprite, couleur) ; la cle de texte
    /// est `skin.<couleur>`. Le choix est garde dans le profil et remplace `sprite`.
    #[serde(default)]
    pub skins: Vec<(String, String)>,
    /// Univers (page de l'ecran des personnages, cle `group.<univers>`) ; vide : Zelda.
    #[serde(default)]
    pub group: String,
    /// Auteur du sprite (personnages du Randomizer, 0.6.5).
    #[serde(default)]
    pub credit: String,
    /// Serie (tri des pages par serie, 1.3.3), remplie au chargement depuis `data/series.ron` ; vide : sans serie.
    #[serde(skip)]
    pub series: String,
    /// Identifiant (nom du fichier ou cle), rempli au chargement.
    #[serde(skip)]
    pub id: String,
    /// Secret pas encore debloque : absent des listes (rempli par le jeu d'apres le profil).
    #[serde(skip)]
    pub hidden: bool,
    /// Avis de recherche du jour (rempli par le jeu d'apres le profil) : page a part, rubis en plus.
    #[serde(skip)]
    pub wanted: bool,
}

/// Condition de deblocage d'un personnage (verifiee par le jeu, d'apres le profil).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub enum UnlockDef {
    /// Gagner ce stage.
    Win(String),
    /// Vaincre n ennemis au total.
    Kills(u64),
    /// Vaincre n boss au total.
    Bosses(u32),
    /// Atteindre ce niveau dans une partie.
    Level(u32),
    /// Vaincre cet ennemi (identifiant de `enemies.ron`) au moins une fois.
    Slain(String),
    /// Debloquer tous les autres personnages d'origine (rang < 1000, hors boutique) : reste le dernier.
    AllOthers,
    /// Acheter a la boutique (onglet des personnages) pour ce prix en rubis rouges.
    Shop(u64),
    /// Personnage secret : tous les trophees obtenus. Absent des listes avant (`CharacterDef::hidden`).
    AllTrophies,
}

fn default_player_radius() -> f32 {
    5.0
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct DashDef {
    pub speed: f32,
    pub duration: f32,
    pub cooldown: f32,
}

/// Statistiques du joueur modifiees par les objets passifs.
#[derive(Clone, Copy, Debug, Deserialize, serde::Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stat {
    /// Degats (+0.1 = +10 %).
    Might,
    /// Taille des attaques (+0.1 = +10 %).
    Area,
    /// Temps de recharge (-0.08 = -8 %).
    Cooldown,
    /// Projectiles supplementaires.
    Amount,
    /// Duree des effets (+0.1 = +10 %).
    Duration,
    /// Vitesse des projectiles (+0.1 = +10 %).
    Speed,
    /// Vitesse de marche (+0.1 = +10 %).
    MoveSpeed,
    /// Vie maximale (points ; 10 = 1 coeur).
    MaxHp,
    /// Degats recus en moins (points).
    Armor,
    /// Rayon d'attraction des objets (+0.3 = +30 %).
    Magnet,
    /// Recharge du dash (-0.1 = -10 %).
    DashCooldown,
    /// Vie rendue par seconde.
    Regen,
    /// Chance (+0.1 = +10 %) : coups critiques, butin du decor.
    Luck,
    /// Croissance (+0.1 = +10 % d'experience).
    Growth,
}

impl Stat {
    pub const COUNT: usize = Stat::Growth as usize + 1;
}

/// Objet passif : bonus de statistiques par niveau.
#[derive(Clone, Debug, Deserialize)]
pub struct PassiveDef {
    /// Icone (sprite de l'atlas).
    pub icon: String,
    /// Arme qui doit etre debloquee pour que cet objet soit propose (sa seule fusion).
    #[serde(default)]
    pub needs: Option<String>,
    /// Bonus ajoutes a chaque niveau (entree 0 = niveau 1).
    pub levels: Vec<Vec<(Stat, f32)>>,
}

impl PassiveDef {
    pub fn max_level(&self) -> u32 {
        self.levels.len() as u32
    }
}

/// Famille d'arme (comportement).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum WeaponKind {
    /// Coup en arc autour du joueur (epee).
    Swing,
    /// Projectiles vers les ennemis proches (arc, baguettes).
    Projectile,
    /// Aller-retour (boomerang).
    Boomerang,
    /// Lancer en cloche qui explose (bombes).
    Lob,
    /// Frappe au sol autour du joueur (marteau, Quake).
    Slam,
    /// Objets en orbite (Canne de Byrna, fees).
    Orbit,
    /// Colonnes qui frappent des ennemis a l'ecran (Bombos).
    Pillars,
    /// Nuage autour du joueur qui blesse en continu (Poudre magique).
    Aura,
    /// Bloc pose au sol qui eclate en rayons (Canne de Somaria).
    Somaria,
    /// Projectiles qui poursuivent les ennemis (abeilles).
    Bees,
    /// Saut invincible, onde de choc a l'atterrissage (Plume de Roc). `duration` = duree du saut.
    Jump,
    /// Tornades qui errent lentement et traversent les ennemis (Ocarina).
    Tornado,
    /// Oiseau qui traverse l'ecran en ligne droite sur la ligne d'un ennemi (Flute).
    Flyby,
}

/// Effet d'etat inflige au contact.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum StatusDef {
    /// Brulure : degats par seconde pendant `time`.
    Burn { dps: f32, time: f32 },
    /// Gel : immobile (et teinte bleue).
    Freeze { time: f32 },
    /// Etourdi : immobile.
    Stun { time: f32 },
}

/// Zone au sol laissee par un projectile (flammes).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct ZoneDef {
    pub radius: f32,
    pub time: f32,
    pub dps: f32,
}

/// Caracteristiques de base d'une arme (niveau 1).
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct WeaponStats {
    pub damage: f32,
    /// Temps entre deux declenchements (s).
    pub cooldown: f32,
    #[serde(default = "one_u")]
    pub amount: u32,
    /// Taille : portee du coup, rayon d'explosion, d'orbite, de colonne.
    pub area: f32,
    /// Vitesse des projectiles (pixels/s) ou de rotation (radians/s).
    #[serde(default)]
    pub speed: f32,
    /// Duree : balayage, vie du projectile, meche, orbite active.
    #[serde(default)]
    pub duration: f32,
    /// Ennemis traverses (projectile) ou touches par coup (epee) ; 0 = illimite.
    #[serde(default)]
    pub pierce: u32,
    #[serde(default)]
    pub knockback: f32,
    #[serde(default)]
    pub crit_chance: f32,
    #[serde(default = "crit_mult_default")]
    pub crit_mult: f32,
    /// Delai minimal entre deux touches de cette arme sur un meme ennemi (s).
    #[serde(default = "hit_interval_default")]
    pub hit_interval: f32,
}

fn crit_mult_default() -> f32 {
    1.5
}
fn hit_interval_default() -> f32 {
    0.4
}

/// Amelioration apportee par un niveau d'arme.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum Mod {
    /// Degats de base (+valeur).
    Damage(f32),
    /// Recharge (-0.1 = -10 %).
    Cooldown(f32),
    /// Projectiles (+n).
    Amount(u32),
    /// Taille (+0.1 = +10 %).
    Area(f32),
    /// Vitesse (+0.1 = +10 %).
    Speed(f32),
    /// Duree (+0.1 = +10 %).
    Duration(f32),
    /// Ennemis traverses ou touches (+n).
    Pierce(u32),
    /// Recul (+0.1 = +10 %).
    Knockback(f32),
    /// Chance de critique (+0.05 = +5 points).
    Crit(f32),
}

/// Evolution : arme au niveau maximal + objet passif possede -> nouvelle arme (dans un coffre).
#[derive(Clone, Debug, Deserialize)]
pub struct EvolutionDef {
    pub passive: String,
    pub into: String,
}

/// Faisceau tire a chaque coup (Epee de legende).
#[derive(Clone, Debug, Deserialize)]
pub struct BeamDef {
    pub sprite: String,
    /// Part des degats du coup.
    pub damage: f32,
    pub speed: f32,
    pub life: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WeaponDef {
    pub kind: WeaponKind,
    /// Icone (sprite de l'atlas).
    pub icon: String,
    /// Sprite du projectile ou de l'effet.
    #[serde(default)]
    pub sprite: String,
    pub base: WeaponStats,
    /// Ameliorations des niveaux 2, 3...
    #[serde(default)]
    pub levels: Vec<Vec<Mod>>,
    #[serde(default)]
    pub evolution: Option<EvolutionDef>,
    /// Fusion ultime (Master Sword : epee + bouclier) : possible seulement une fois l'arme evoluee
    /// debloquee (son `unlock`).
    #[serde(default)]
    pub ultimate: Option<EvolutionDef>,
    /// Arme evoluee : obtenue seulement par evolution.
    #[serde(default)]
    pub evolved: bool,
    /// Arme a debloquer : identifiant de l'ennemi (mini-boss) a vaincre une premiere fois. Avant,
    /// elle n'est jamais proposee ; ensuite, elle peut l'etre dans toutes les parties.
    #[serde(default)]
    pub unlock: Option<String>,
    #[serde(default)]
    pub status: Option<StatusDef>,
    #[serde(default)]
    pub zone: Option<ZoneDef>,
    #[serde(default)]
    pub beam: Option<BeamDef>,
    /// Epee : ouverture de l'arc (degres). Projectiles, boomerangs lances devant : ecart entre deux (degres).
    #[serde(default)]
    pub arc: f32,
    /// Portee de visee automatique.
    #[serde(default = "range_default")]
    pub range: f32,
    /// Rotation du sprite (radians/s ; 0 = oriente selon la vitesse).
    #[serde(default)]
    pub spin: f32,
    /// Son de declenchement (cle d'evenement de `audio.ron`).
    #[serde(default)]
    pub sfx: String,
    /// Chaine dessinee entre le joueur et le projectile (grappin).
    #[serde(default)]
    pub chain: bool,
    /// Canne de Somaria : nombre de rayons a l'eclatement du bloc.
    #[serde(default = "rays_default")]
    pub rays: u32,
    /// Projectiles : toute la volee vers la cible la plus proche (lance-pierre, arcs), dans une ouverture de `arc`
    /// degres au plus (1.5.0 : jamais plus large, meme avec beaucoup de projectiles).
    #[serde(default)]
    pub fan: bool,
    /// Projectile qui eclate a l'impact au lieu de traverser (1.5.0, lance-pierre, blizzard) : `area` = rayon de l'eclat,
    /// `status` pour tous ceux qu'il touche.
    #[serde(default)]
    pub burst: bool,
    /// Rebonds d'un projectile a eclat (1.5.5, lance-pierre) : apres l'eclat, il repart vers un ennemi a barre de vie, sinon
    /// vers le plus gros groupe (`World::bounce`).
    #[serde(default)]
    pub bounce: u8,
    /// Teinte de l'effet (nuage des armes Aura : grains et bord), RVB 0..1.
    #[serde(default)]
    pub tint: Option<(f32, f32, f32)>,
    /// Boomerang : les siens partent dans la direction de marche, en eventail ; ceux des bonus de
    /// quantite du joueur (carquois, personnage) gardent leur cible.
    #[serde(default)]
    pub forward: bool,
    /// Projectile qui detruit les tirs ennemis qu'il croise (fleches, graines).
    #[serde(default)]
    pub parry: bool,
    /// Multiplicateur de degats contre les boss (1.5.0) : les armes de foule restent utiles face a un boss seul
    /// (au-dessus de 1), les volees groupees n'y excellent pas (en dessous).
    #[serde(default = "one")]
    pub boss: f32,
    /// Projectile qui traverse : part des degats pour chaque ennemi apres le premier (1.5.1, Baguette de glace).
    #[serde(default = "one")]
    pub pierced: f32,
    /// Agrandissement du projectile a l'ecran (boomerang).
    #[serde(default = "one")]
    pub scale: f32,
}

fn rays_default() -> u32 {
    4
}

fn range_default() -> f32 {
    140.0
}

impl WeaponDef {
    pub fn max_level(&self) -> u32 {
        self.levels.len() as u32 + 1
    }

    /// Part du bonus de cette statistique que l'arme utilise vraiment, de 0 a 1 (1.5.0). Le reste devient de la
    /// puissance (`upgrades::idle_power`) : aucun objet n'est inutile. Verifie par `abuse_matrix`.
    pub fn share(&self, s: Stat) -> f32 {
        use WeaponKind::*;
        let k = self.kind;
        let yes = |b: bool| if b { 1.0 } else { 0.0 };
        match s {
            // fleches, boules et abeilles sont trop fines pour que leur taille compte
            Stat::Area => yes(k != Bees && !(k == Projectile && self.base.pierce != 0 && !self.burst)),
            // epee : seulement son faisceau
            Stat::Duration | Stat::Speed if k == Swing => yes(self.beam.is_some()),
            // rayons plus rapides : moins longtemps sur l'ennemi
            Stat::Speed if k == Somaria => 0.5,
            // bombes : la meche ; boomerangs : ils reviendraient plus tard (deux malus) ; Plume : le saut (intouchable)
            Stat::Duration => yes(matches!(k, Orbit | Pillars | Somaria | Bees | Tornado)),
            Stat::Speed => yes(matches!(k, Boomerang | Orbit | Bees | Tornado)),
            // Baril de poudre : un seul enorme baril, chacun de plus en vaut beaucoup
            Stat::Amount if k == Lob && self.evolved && self.base.amount == 1 => 0.5,
            Stat::Amount => yes(!matches!(k, Slam | Aura | Jump)),
            Stat::Might | Stat::Cooldown => 1.0,
            _ => 0.0,
        }
    }

    /// Toutes les fusions de cette arme : la normale puis l'ultime.
    pub fn recipes(&self) -> impl Iterator<Item = &EvolutionDef> {
        self.evolution.iter().chain(self.ultimate.iter())
    }
}

/// Projectile ennemi.
#[derive(Clone, Debug, Deserialize)]
pub struct ShotDef {
    pub sprite: String,
    pub speed: f32,
    pub damage: f32,
    /// Lance en cloche, explose a l'arrivee (rayon `radius`).
    #[serde(default)]
    pub lob: bool,
    #[serde(default = "shot_radius_default")]
    pub radius: f32,
    #[serde(default = "one_u")]
    pub count: u32,
    /// Ecart entre les tirs (degres).
    #[serde(default)]
    pub spread: f32,
    /// Tir en couronne : `count` projectiles repartis tout autour (ignore `spread`).
    #[serde(default)]
    pub ring: bool,
    /// Bouche d'une tete au bout d'un cou (Trinexx) : (dx, dy) depuis les pieds au repos, puis `reach`
    /// pixels vers le joueur. Doit suivre la tete dessinee par game/src/trinexx.rs.
    #[serde(default)]
    pub muzzle: Option<(f32, f32, f32)>,
    /// 1.4.1 : tombe du ciel (glace de Kholdstare) : `count` impacts, le premier sur le joueur, les autres
    /// a moins de `fall` pixels ; une ombre annonce chaque impact (rayon `radius`).
    #[serde(default)]
    pub fall: f32,
    /// 1.4.1 : eclair (Vitreous, Agahnim) : comme `fall`, sans image (l'eclair est dessine).
    #[serde(default)]
    pub bolt: bool,
    /// 1.4.1 : revient vers le lanceur apres ce temps (trident de Ganon).
    #[serde(default)]
    pub returns: f32,
    /// 1.4.1 : eclate apres un court vol en `split` petits tirs tout autour (feu du Roi Helmasaure).
    #[serde(default)]
    pub split: u32,
}

fn shot_radius_default() -> f32 {
    4.0
}

/// Action d'un patron de boss.
#[derive(Clone, Debug, Deserialize)]
pub enum BossAction {
    /// Poursuite pendant n secondes.
    Walk(f32),
    /// Arret (annonce), puis charge en ligne droite.
    Charge { windup: f32, speed: f32, time: f32 },
    /// Arret (annonce), puis tir.
    Throw { windup: f32, shot: ShotDef },
    /// Appelle des renforts autour de lui.
    Summon { enemy: String, count: u32 },
    /// Bond sur la position du joueur ; onde de choc a l'atterrissage (rayon, degats).
    Leap { windup: f32, time: f32, radius: f32, damage: f32 },
    /// Disparait (annonce) puis reapparait a `range` pixels du joueur.
    Teleport { windup: f32, range: f32 },
    /// 1.4.1 : s'enfouit (annonce), file sous terre vers le joueur pendant `time` (ni touche ni touchable),
    /// puis jaillit : ses degats de contact autour de lui (Lanmola). `still` (1.5.2) : arrete sous le sable, juste avant de
    /// jaillir, le temps de s'ecarter.
    Burrow {
        windup: f32,
        time: f32,
        speed: f32,
        #[serde(default)]
        still: f32,
    },
    /// 1.4.1 : fait tourner son fleau autour de lui pendant `time` (rayon, degats, tours par seconde en
    /// radians, negatif : sens inverse) en avancant lentement (Chevalier au fleau).
    Flail { windup: f32, time: f32, radius: f32, damage: f32, spin: f32 },
    /// 1.6.0 : a l'arret, `shots` tirs l'un apres l'autre pendant `time`, en balayant `sweep` degres autour de la direction visee au
    /// depart (souffle de Gleerok, rayons de Mazaal).
    Breath { windup: f32, time: f32, shots: u32, sweep: f32, shot: ShotDef },
    /// 1.6.0 : aspire les joueurs a moins de `radius`, `pull` pixels par seconde (Gros Octorok).
    Inhale { windup: f32, time: f32, pull: f32, radius: f32 },
    /// 1.6.0 : l'electricite court autour de lui : la toucher blesse (Gros Chuchu bleu, Vaati).
    Shock { windup: f32, time: f32, radius: f32, damage: f32 },
    /// 1.6.0 : renverse ou a bout de souffle pendant n secondes : immobile, ne blesse pas au contact.
    Rest(f32),
}

impl BossAction {
    /// Ce qu'il tire, si cette action tire.
    pub fn shot(&self) -> Option<&ShotDef> {
        match self {
            BossAction::Throw { shot, .. } | BossAction::Breath { shot, .. } => Some(shot),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub enum Behavior {
    /// Fonce droit sur le joueur.
    Chase,
    /// Vole en zigzag vers le joueur (Keese) : ignore la separation.
    Flutter { amp: f32, freq: f32 },
    /// Bonds periodiques vers le joueur (Tektite).
    Hop { rest: f32, jump: f32, speed: f32 },
    /// Bonds periodiques pour fuir le joueur quand il est a moins de `range`, sinon flane (Pikit).
    Flee { rest: f32, jump: f32, speed: f32, range: f32 },
    /// Avance en flanant (Popo, Buzz Blob) : direction qui derive.
    Wander { turn: f32 },
    /// S'approche, s'arrete (annonce), puis charge en ligne droite.
    Charger { range: f32, windup: f32, speed: f32, time: f32, rest: f32 },
    /// Garde ses distances et tire.
    Shooter { range: f32, keep: f32, cooldown: f32, windup: f32, shot: ShotDef },
    /// Patron de boss : enchaine les actions en boucle.
    Boss {
        actions: Vec<BossAction>,
    },
    /// 1.5.2 : mouvements decides ailleurs (Kammy, `kammy`) : suit sa vitesse propre.
    Guided,
}

impl EnemyDef {
    /// Ennemi ordinaire qui attaque a distance : toujours seul, jamais dans un gros groupe.
    pub fn shoots(&self) -> bool {
        matches!(self.behavior, Behavior::Shooter { .. })
    }
}

/// Facon d'animer un ennemi (rendu uniquement).
#[derive(Clone, Debug, Deserialize)]
pub enum EnemyAnims {
    /// Animations directionnelles `<prefix>_down/_side/_up` (le cote est retourne pour l'autre sens).
    /// `attack` : prefixe des animations d'attaque (annonce, tir).
    Dir4 {
        prefix: String,
        side_faces_left: bool,
        #[serde(default)]
        attack: Option<String>,
    },
    /// Une seule animation.
    Single(String),
    /// 1.4.2 : une seule animation de profil (oiseau), retournee quand l'ennemi va dans l'autre sens.
    /// `attack` : pendant l'annonce d'un coup.
    Side {
        anim: String,
        faces_left: bool,
        #[serde(default)]
        attack: Option<String>,
    },
    /// Repos / saut ; `faces_left` : de profil, retourne quand l'ennemi va dans l'autre sens.
    Hop {
        idle: String,
        jump: String,
        #[serde(default)]
        faces_left: Option<bool>,
    },
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize)]
pub struct EnemyDef {
    pub sprite: String,
    pub anims: EnemyAnims,
    pub hp: f32,
    pub speed: f32,
    /// Degats au contact (1 coeur = 10).
    pub damage: f32,
    pub radius: f32,
    /// Resistance au recul (1 = normal).
    #[serde(default = "one")]
    pub mass: f32,
    /// Valeur en rubis lachee a la mort.
    pub xp: u32,
    pub behavior: Behavior,
    /// Vole (pas de separation).
    #[serde(default)]
    pub flying: bool,
    /// Taille de l'ombre (0 petite, 1 moyenne, 2 grande).
    #[serde(default)]
    pub shadow: u8,
    /// Boss : barre de vie, jamais recycle, grand coffre.
    #[serde(default)]
    pub boss: bool,
    /// Agrandissement a l'affichage (entier pour rester net : 2 = boss geant).
    #[serde(default = "one")]
    pub scale: f32,
    /// Faux : absent du bestiaire tant qu'il n'a pas ete vaincu (ennemi qu'aucun stage n'utilise), et
    /// jamais exige par les trophees. Ceux de The Minish Cap (`mc_`) y sont quand meme des le debut (records.rs).
    #[serde(default = "yes")]
    pub bestiary: bool,
    /// 1.4.1 : sous une part de sa vie, le boss se separe (tete de Blind, yeux de Kholdstare).
    #[serde(default)]
    pub split: Option<SplitDef>,
    /// 1.5.2 : a la moitie de sa vie (une fois), le boss reste etourdi n secondes : immobile, ne blesse pas au contact.
    #[serde(default)]
    pub daze: f32,
    /// 1.6.0 : sous cette part de sa vie, le boss devient celui-ci (Vaati) ; sa vie continue.
    #[serde(default)]
    pub turns: Option<(f32, String)>,
    /// 1.6.0 : sa gueule vue de face, de profil (a droite) et de dos, en pixels depuis ses pieds : ses tirs vises en sortent.
    #[serde(default)]
    pub mouth: Option<[(f32, f32); 3]>,
}

/// 1.4.1 : sous `at` (part de sa vie ; 1 : des son arrivee), `count` x `enemy` sortent du boss, chacun avec `hp` x sa vie
/// totale ; ils meurent avec lui.
#[derive(Clone, Debug, Deserialize)]
pub struct SplitDef {
    pub at: f32,
    pub enemy: String,
    pub count: u32,
    pub hp: f32,
    /// Mains de Mazaal : un sur deux est celui-ci ; ils se rangent a gauche et a droite du boss, et sa `daze` attend qu'ils soient tous tombes.
    #[serde(default)]
    pub other: Option<String>,
    /// 1.6.0 : ils tournent autour de lui a cette distance (yeux et perles de Vaati).
    #[serde(default)]
    pub orbit: f32,
}

impl SplitDef {
    /// Ils arrivent avec lui et le gardent : sa `daze` attend qu'ils soient tous tombes.
    pub fn guards(&self) -> bool {
        self.at >= 1.0
    }
}

/// Flux continu d'apparition entre deux instants.
#[derive(Clone, Debug, Deserialize)]
pub struct WaveDef {
    pub enemy: String,
    /// Debut et fin (secondes de partie).
    pub from: f32,
    pub to: f32,
    /// Ennemis par seconde au debut et a la fin (interpolation lineaire).
    pub rate: (f32, f32),
    /// Maximum d'ennemis de ce type en vie.
    pub cap: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum Pattern {
    /// Cercle complet autour du joueur.
    Ring,
    /// Groupe compact hors de l'ecran.
    Pack,
}

/// Evenement ponctuel : une vague d'un coup.
#[derive(Clone, Debug, Deserialize)]
pub struct BurstDef {
    pub at: f32,
    pub enemy: String,
    pub count: u32,
    pub pattern: Pattern,
}

/// Apparition unique a un instant donne.
#[derive(Clone, Debug, Deserialize)]
pub struct SpawnAt {
    pub at: f32,
    pub enemy: String,
    /// Boss : vie de base pour ce stage (remplace celle de la fiche ; un meme boss peut revenir plus
    /// fort dans un stage plus avance).
    #[serde(default)]
    pub hp: Option<f32>,
    /// Boss : degats sur ce stage (1.5.0 : Hinox de la Pyramid of WTF?).
    #[serde(default = "one")]
    pub power: f32,
}

/// 1.5.0 : etape du Boss Rush : le decor d'un stage, ses monstres, puis un boss ; sa mort emmene a la suivante.
#[derive(Clone, Debug, Deserialize)]
pub struct RushStep {
    /// Stage dont viennent le sol, le decor, la meteo et la musique.
    pub map: String,
    /// Le boss arrive `at` secondes apres le debut de l'etape.
    pub boss: SpawnAt,
    /// Ennemis par seconde, partages entre `mobs` : (ennemi, part).
    pub rate: f32,
    pub mobs: Vec<(String, f32)>,
    /// Chevalier d'elite de l'etape.
    pub elite: String,
    /// Degats et vie des ennemis ordinaires (comme `MapDef`).
    pub power: f32,
    pub enemy_hp: f32,
}

/// Element de decor place au hasard (voir `props.rs`).
#[derive(Clone, Debug, Deserialize)]
pub struct PropDef {
    /// Sprite (rendu) ; `variants` > 1 : animations "0", "1"... choisies au hasard.
    pub sprite: String,
    #[serde(default = "one_u32")]
    pub variants: u32,
    /// Probabilite d'un element par case de 48 px.
    pub density: f32,
    /// Rayon de collision (pixels).
    #[serde(default)]
    pub radius: f32,
    /// Bloque le joueur et la horde.
    #[serde(default)]
    pub solid: bool,
    /// Teinte (rouge, vert, bleu, force) : arbre givre, rocher sombre...
    #[serde(default)]
    pub tint: Option<(f32, f32, f32, f32)>,
    /// Se casse au moindre coup (buissons, pots) et peut laisser un objet.
    #[serde(default)]
    pub breakable: bool,
    /// Animation jouee a la casse (sprite de l'atlas).
    #[serde(default)]
    pub break_fx: String,
}

fn one_u32() -> u32 {
    1
}

/// Meteo d'une carte (rendu et ambiance).
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Eq)]
pub enum Weather {
    #[default]
    Clear,
    /// Pluie et eclairs.
    Rain,
    /// Brouillard qui derive.
    Fog,
    /// Neige.
    Snow,
    /// Vent de sable.
    Sand,
    /// Obscurite : seul un halo autour du joueur reste clair.
    Dark,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MapDef {
    pub name: String,
    /// Rang dans le choix des stages (1 = premier) ; 0 = hors selection (arene d'essai).
    #[serde(default)]
    pub order: u32,
    /// Boss final : a sa mort, la porte de sortie s'ouvre. Sans boss final, elle s'ouvre a `duration`.
    #[serde(default)]
    pub final_boss: Option<SpawnAt>,
    /// 1.5.2 : mini-boss de passage (`rules.guests`) ; aucun au Boss Rush.
    #[serde(default)]
    pub guest: String,
    /// Musique du boss final (sinon `boss_music`).
    #[serde(default)]
    pub final_music: String,
    /// 1.6.0 : quand le boss final change de forme (`EnemyDef::turns`).
    #[serde(default)]
    pub turn_music: String,
    /// Decor : arbres, rochers...
    #[serde(default)]
    pub props: Vec<PropDef>,
    #[serde(default)]
    pub weather: Weather,
    /// Ambiance sonore (cle de `audio.ron`).
    #[serde(default)]
    pub ambience: Option<String>,
    /// Teinte multiplicative du monde (nuit, crepuscule...).
    #[serde(default)]
    pub tint: Option<(f32, f32, f32, f32)>,
    /// Musique (cle de `audio.ron`).
    pub music: String,
    /// Musique du boss.
    #[serde(default)]
    pub boss_music: String,
    /// Jeu de tuiles du sol.
    pub ground: String,
    #[serde(default)]
    pub waves: Vec<WaveDef>,
    #[serde(default)]
    pub bursts: Vec<BurstDef>,
    /// Ennemis d'elite (contour dore, lachent un coffre).
    #[serde(default)]
    pub elites: Vec<SpawnAt>,
    /// Boss de la carte.
    #[serde(default)]
    pub boss: Option<SpawnAt>,
    /// Plafond global d'ennemis en vie.
    pub max_enemies: u32,
    /// Duree de la partie (s).
    #[serde(default = "default_duration")]
    pub duration: f32,
    /// Difficulte du stage : degats des ennemis ordinaires (`stage_damage` ; x1 au premier stage).
    #[serde(default = "one")]
    pub power: f32,
    /// 1.5.0 : vie des ennemis ordinaires (multiplie celle de leur fiche).
    #[serde(default = "one")]
    pub enemy_hp: f32,
    /// 1.5.0 : Boss Rush : ses etapes (`World::enter_step`) ; vide : stage normal.
    #[serde(default)]
    pub rush: Vec<RushStep>,
    /// 1.5.0 : armes de depart de tous les personnages (vide : la leur) ; il n'y a alors pas de marchand.
    #[serde(default)]
    pub start: Vec<String>,
    /// 1.5.0 : experience gagnee.
    #[serde(default = "one")]
    pub xp: f32,
    /// 1.5.0 : les ennemis ordinaires prennent l'apparence des personnages jouables (affichage seulement).
    #[serde(default)]
    pub cast: bool,
    /// 1.5.2 : degats de certains ennemis de ce stage (identifiant, part).
    #[serde(default)]
    pub soft: Vec<(String, f32)>,
    /// 1.6.0 : rang parmi les stages du « DLC » (The Minish Cap) ; ils ont `order: 0` : ni classements, ni prestige, ni trophees.
    #[serde(default)]
    pub dlc: u32,
    /// 1.6.0 : qui tient le role de qui dans ce stage : visiteurs, champion, sorciere (identifiant ou sprite du jeu -> le sien).
    #[serde(default)]
    pub roles: std::collections::BTreeMap<String, String>,
}

/// Ou mene l'entree qui s'ouvre a 3 min 30 (`cave`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Den {
    /// Caverne du Mad Batter.
    Batter,
    /// 1.6.0 : crypte des stages du DLC.
    Crypt,
    /// 1.7.0 : repaire du Like Like, sous le plancher de l'arbre Mojo.
    Nest,
}

impl MapDef {
    pub fn den(&self) -> Den {
        if self.dlc > 0 {
            Den::Crypt
        } else if self.role("chain_chomp") == "like_like" {
            Den::Nest
        } else {
            Den::Batter
        }
    }

    /// Celui qui joue `who` dans ce stage (lui-meme, presque partout).
    pub fn role<'a>(&'a self, who: &'a str) -> &'a str {
        self.roles.get(who).map_or(who, |r| r)
    }
}

fn default_duration() -> f32 {
    600.0
}

/// Regles globales de progression.
#[derive(Clone, Debug, Deserialize)]
pub struct RulesDef {
    /// Experience pour passer du niveau 1 au 2, puis increment par niveau.
    pub xp_first: f32,
    pub xp_step: f32,
    /// Increment supplementaire apres le niveau 20.
    pub xp_step_late: f32,
    /// Degats de toutes les armes en plus (0.15 = +15 %).
    #[serde(default)]
    pub damage_bonus: f32,
    /// Onde de choc a la montee de niveau (repousse sans blesser).
    pub levelup_wave_radius: f32,
    pub levelup_wave_force: f32,
    /// Invulnerabilite apres un coup recu (s).
    pub hurt_iframes: f32,
    /// Chance qu'un ennemi lache un petit coeur.
    pub heart_drop: f32,
    pub heart_heal: f32,
    /// Au-dela, les nouveaux rubis s'ajoutent aux anciens (perf).
    pub max_pickups: u32,
    /// Apparitions (vagues et groupes) : multiplicateur commun a tous les stages (1.5.0).
    #[serde(default = "one")]
    pub spawn_rate: f32,
    /// Attente entre deux tirs des tireurs ordinaires (pas les boss) : multiplicateur commun (1.5.0).
    #[serde(default = "one")]
    pub shooter_cooldown: f32,
    /// Vie des ennemis : +x par minute de partie.
    #[serde(default)]
    pub hp_growth: f32,
    /// Elites : multiplicateurs de vie et de degats, rubis lâches.
    pub elite_hp: f32,
    pub elite_damage: f32,
    pub elite_xp: u32,
    /// Emplacements d'armes et d'objets passifs.
    pub max_weapons: usize,
    pub max_passives: usize,
    /// Nombre de choix a chaque niveau.
    pub choices: usize,
    /// Coffre sans evolution possible : nombre d'ameliorations (min, max).
    pub chest_upgrades: (u32, u32),
    /// Soin propose quand tout est au maximum (points).
    pub fallback_heal: f32,
    /// Rubis proposes quand tout est au maximum.
    pub fallback_rupees: u32,
    /// 1.6.1 : rubis verts d'une fusion, comptes au score mais pas mis en banque : elle prend un choix de niveau, qui aurait
    /// pu donner `fallback_rupees`.
    pub fusion_rupees: u32,
    pub combo: ComboDef,
    /// Bob-omb : ennemi rare qui, vaincu, souffle tous les ennemis a l'ecran (hors boss).
    #[serde(default)]
    pub bomb_enemy: String,
    /// Delai entre deux Bob-ombs (s, minimum et maximum) ; la premiere arrive apres un delai tire de meme.
    #[serde(default = "bomb_every_default")]
    pub bomb_every: (f32, f32),
    /// Butin du decor cassable : (objet, poids).
    #[serde(default)]
    pub prop_drops: Vec<(DropDef, f32)>,
    /// 1.5.1 : instants (s) ou le decor peut laisser des rubis bleus, puis rouges (avant : verts).
    #[serde(default)]
    pub prop_rupees: (f32, f32),
    /// Chance : points de critique ajoutes par +1 de chance (0.3 : +10 % de chance = +3 points).
    #[serde(default = "luck_crit_default")]
    pub luck_crit: f32,
    /// 1.5.1 : maximum de chaque bonus du joueur, toutes sources additionnees (personnage, boutique, Grande Fee, reliques, objets,
    /// gains de la partie, malus compris). Ce qui depasse ne compte pas ; absent : sans maximum.
    #[serde(default)]
    pub caps: Vec<(Stat, f32)>,
    /// Rencontres : champion errant (elite renforcee) a aller chercher ; vaincu, il donne une recompense.
    #[serde(default)]
    pub encounter: EncounterRules,
    /// Tirs ennemis : vitesse (multiplicateur des vitesses de enemies.ron) et zone de contact
    /// (part de la taille visible du projectile : 0.9 = 10 % plus petite que ce qu'on voit).
    #[serde(default = "one_f")]
    pub shot_speed: f32,
    #[serde(default = "one_f")]
    pub shot_hitbox: f32,
    /// 1.4.1 : vitesse des boss de fin de stage (et de leurs morceaux : tete de Blind, yeux de Kholdstare).
    #[serde(default = "one_f")]
    pub final_boss_speed: f32,
    /// Pikit voleur : ennemi rare qui fuit ; vaincu, il rapporte au joueur tous les rubis au sol.
    #[serde(default)]
    pub thief: ThiefRules,
    /// 1.5.0 : caverne du Mad Batter (benediction de la Grande Fee).
    #[serde(default)]
    pub cave: CaveRules,
    /// 1.5.0 : Hyu, le visiteur de la fin de partie.
    #[serde(default)]
    pub hyu: HyuRules,
    /// 1.5.2 : mini-boss de chaque stage (`MapDef::guest`), entre le boss de mi-parcours et Hyu.
    #[serde(default)]
    pub guests: GuestRules,
    #[serde(default)]
    pub kammy: KammyRules,
}

impl RulesDef {
    pub fn cap(&self, s: Stat) -> Option<f32> {
        self.caps.iter().find(|c| c.0 == s).map(|c| c.1)
    }

    /// `v` arrete a son maximum (recharges : un maximum negatif, elles descendent).
    pub fn capped(&self, s: Stat, v: f32) -> f32 {
        match self.cap(s) {
            Some(c) if c < 0.0 => v.max(c),
            Some(c) => v.min(c),
            None => v,
        }
    }

    /// `v` est-il au maximum ?
    pub fn maxed(&self, s: Stat, v: f32) -> bool {
        self.cap(s).is_some_and(|c| if c < 0.0 { v < c + 1e-4 } else { v > c - 1e-4 })
    }
}

/// Reglages de Hyu (sim/hyu.rs).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct HyuRules {
    pub enemy: String,
    /// Il est la entre ces deux instants (s de partie).
    pub at: f32,
    pub leave: f32,
    /// Vie, en ennemis ordinaires du stage.
    pub hp: f32,
    /// 1.5.2 : vaincu, rubis rouges : `red` x rang du stage (10 au plus) ; Boss Rush : `rush_red` a chaque fois.
    pub red: u32,
    pub rush_red: u32,
}

/// Mini-boss de passage (sim/guest.rs) : arrivee, fin des recompenses, depart (s de partie), et chacun d'eux par son ennemi.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GuestRules {
    /// Il arrive entre ces deux instants (des que le boss de mi-parcours est vaincu), et s'en va au troisieme.
    pub at: f32,
    pub last: f32,
    pub leave: f32,
    pub list: BTreeMap<String, GuestDef>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GuestDef {
    pub who: crate::guest::Who,
    /// Vie, en part de celle du boss de mi-parcours du stage.
    pub hp: f32,
    /// Musique jouee par-dessus celle du stage.
    pub music: String,
    /// Secondes entre deux attaques, et leurs degats (10 : un coeur).
    pub every: f32,
    pub damage: f32,
}

/// Magie de Kammy Koopa (sim/kammy.rs).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct KammyRules {
    /// Sorts : vitesse, duree du vol, virage vers le joueur (radians par seconde),
    /// ecart entre les trois sorts lances a pied (degres).
    pub speed: f32,
    pub life: f32,
    pub homing: f32,
    pub fan: f32,
    /// Cercle au sol : rayon, duree, degats toutes les demi-secondes.
    pub zone: (f32, f32, f32),
}

/// Reglages de la caverne du Mad Batter (sim/cave.rs).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CaveRules {
    /// Entree ouverte entre ces deux instants (s de partie).
    pub open: f32,
    pub close: f32,
    /// Bonus possibles (un, tire de la graine de la partie, pour le reste de celle-ci).
    pub gifts: Vec<(Stat, f32)>,
    /// Choc du retour sur le stage (rayon, degats).
    pub land: (f32, f32),
    /// Entree ignoree : l'ennemi qui en sort, sa vie (en ennemis ordinaires du stage), les coeurs qu'il lache
    /// (avec un filet et le bonus de la caverne) et son explosion (rayon, degats).
    pub enemy: String,
    pub hp: f32,
    pub hearts: u32,
    pub blast: (f32, f32),
}

fn one_f() -> f32 {
    1.0
}

/// Reglages du Pikit voleur de rubis.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ThiefRules {
    /// Ennemi utilise (vide : pas de Pikit).
    pub enemy: String,
    /// Premiere apparition (s de partie), puis delai entre deux (s, minimum et maximum).
    pub first: f32,
    pub every: (f32, f32),
    /// Temps avant qu'il ne reparte s'il n'est pas vaincu (s).
    pub life: f32,
    /// Vie, en ennemis ordinaires du stage.
    pub hp: f32,
    /// Il s'enfuit quand le joueur est plus pres que cette distance (pixels).
    pub flee: f32,
    /// Part des rubis de la partie volee sur toute sa presence (rendue s'il est vaincu).
    pub steal: f32,
}

impl Default for ThiefRules {
    fn default() -> Self {
        ThiefRules { enemy: String::new(), first: 120.0, every: (150.0, 200.0), life: 45.0, hp: 3.0, flee: 110.0, steal: 0.3 }
    }
}

/// Reglages des rencontres (champions errants).
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct EncounterRules {
    /// Le champion : toujours le meme (1.5.0).
    pub enemy: String,
    /// Premiere rencontre (s de partie).
    pub first: f32,
    /// Delai entre deux rencontres (s, minimum et maximum), compte apres la fin de la precedente.
    pub every: (f32, f32),
    /// Temps pour l'atteindre avant qu'il ne reparte (s).
    pub life: f32,
    /// Distance d'apparition au-dela du bord de l'ecran (pixels, minimum et maximum) : toujours hors champ.
    pub dist: (f32, f32),
    /// Le champion attend sur place tant que le joueur est plus loin que cette distance.
    pub engage: f32,
    /// Vie (en chevaliers d'elite du stage, 1.5.2 ; avant : 3 fois celle d'une elite) et degats de contact (multiplicateur d'elite).
    pub hp: f32,
    pub damage: f32,
    /// Pas de rencontre dans les dernieres secondes du stage.
    pub quiet_end: f32,
}

impl Default for EncounterRules {
    fn default() -> Self {
        EncounterRules {
            enemy: "force_gem_knight".into(),
            first: 75.0,
            every: (100.0, 150.0),
            life: 70.0,
            dist: (60.0, 180.0),
            engage: 170.0,
            hp: 1.1,
            damage: 1.3,
            quiet_end: 40.0,
        }
    }
}

/// 1.6.1 : jauge de combo (secondes).
#[derive(Clone, Debug, Deserialize)]
pub struct ComboDef {
    /// Temps le plus long entre deux ennemis vaincus sans qu'elle redescende : une valeur par minute de partie, la derniere ensuite.
    pub every: Vec<f32>,
    /// Secondes perdues par seconde quand elle redescend.
    pub drain: f32,
    /// Secondes du premier palier (ennemis x1,25), puis de la jauge pleine (x1,5), ou elle reste.
    pub half: f32,
    pub full: f32,
}

impl ComboDef {
    pub fn every_at(&self, time: f32) -> f32 {
        self.every.get((time / 60.0) as usize).or(self.every.last()).copied().unwrap_or(f32::INFINITY)
    }
}

fn bomb_every_default() -> (f32, f32) {
    (70.0, 110.0)
}

fn luck_crit_default() -> f32 {
    0.3
}

/// Objet laisse par un element de decor casse.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum DropDef {
    Nothing,
    RupeeGreen,
    RupeeBlue,
    RupeeRed,
    Heart,
    /// Filet : attire tous les rubis.
    Magnet,
    /// Fee : soigne entierement.
    Fairy,
    /// Medaillon : gele les ennemis a l'ecran.
    Medallion,
    /// Etoile : invincibilite et degats au contact.
    Star,
    /// Marteau, deux fleches, bouclier, Puffshroom (voir `PickupKind`).
    Hammer,
    Arrows,
    Shield,
    Puff,
}

impl DropDef {
    /// Objet special (ni rubis, ni coeur).
    pub fn is_special(self) -> bool {
        !matches!(self, DropDef::Nothing | DropDef::RupeeGreen | DropDef::RupeeBlue | DropDef::RupeeRed | DropDef::Heart)
    }
}

/// Tout le contenu charge, indexe pour la simulation.
#[derive(Clone, Debug)]
pub struct Content {
    pub rules: RulesDef,
    pub characters: BTreeMap<String, CharacterDef>,
    pub weapons: Vec<WeaponDef>,
    pub weapon_ids: Vec<String>,
    pub passives: Vec<PassiveDef>,
    pub passive_ids: Vec<String>,
    pub enemies: Vec<EnemyDef>,
    pub enemy_ids: Vec<String>,
    pub maps: BTreeMap<String, MapDef>,
}

impl Content {
    pub fn enemy_index(&self, id: &str) -> Option<u16> {
        self.enemy_ids.iter().position(|e| e == id).map(|i| i as u16)
    }
    pub fn weapon_index(&self, id: &str) -> Option<u16> {
        self.weapon_ids.iter().position(|e| e == id).map(|i| i as u16)
    }
    pub fn passive_index(&self, id: &str) -> Option<u16> {
        self.passive_ids.iter().position(|e| e == id).map(|i| i as u16)
    }
}
