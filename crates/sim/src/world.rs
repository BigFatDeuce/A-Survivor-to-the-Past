//! Le monde d'une partie et son pas de simulation (1/60 s).
//! Les armes sont dans `arsenal.rs`, les comportements ennemis dans `enemies.rs`,
//! les choix de niveau et coffres dans `upgrades.rs`.
use crate::arsenal::{EnemyShot, Projectile, Zone};
use crate::defs::{CharacterDef, Content, DashDef, DropDef, MapDef, Pattern, Stat, StatusDef, WeaponKind};
use crate::grid::{Grid, BODY};
use crate::horde::{face_from, HitBy, Horde, FACE_DOWN, HIT_SLOTS, MAX_HEROES, SAME_TARGET, ST_MOVE};
use crate::pickups::{PickupKind, Pickups};
use crate::rng::Rng;
use crate::upgrades::{PassiveSlot, Stats, WeaponSlot};
use glam::Vec2;

/// Au-dela de cet ecart au joueur (axe par axe), un ennemi est replace devant lui (ecran de reference : 320 x 180).
/// 1.5.0 : 1024 x 720 au total (920 x 640 avant), les ennemis semes reviennent moins souvent.
pub const RECYCLE_HALF: Vec2 = Vec2::new(512.0, 360.0);
/// Distance (hors de l'ecran) au-dela de laquelle un rubis attire accelere avec son eloignement.
/// Mains de Mazaal : distance au milieu du boss, de chaque cote.
pub(crate) const HAND: f32 = 118.0;
const PULL_FAR: f32 = 600.0;
/// 1.5.0 : recharge du dash la plus courte (s), quels que soient les bonus.
pub const MIN_DASH: f32 = 1.0;

/// Temps entre deux dashs (s) : `m`, recharge du dash du joueur (1 : sans bonus). La jauge sous le heros et les fiches
/// montrent ce nombre. 1.5.1 : le bonus compte en entier, son maximum (`RulesDef::caps`) empeche le dash permanent.
pub fn dash_delay(base: f32, m: f32) -> f32 {
    (base * m).max(MIN_DASH)
}
/// 1.5.0 : part des apparitions en petit groupe (`PACK` ennemis), et ecart entre voisins (pixels).
const PACK_CHANCE: f32 = 0.75;
const PACK: (u32, u32) = (3, 6);
const PACK_GAP: f32 = 15.0;

/// Groupe d'ennemis semes en train de revenir : ecart au joueur `slot`, places prises, taille, pas du premier.
#[derive(Clone, Copy, Default)]
struct Returning {
    slot: u8,
    off: Vec2,
    taken: u32,
    size: u32,
    at: u64,
}
use std::collections::HashSet;

pub const DT: f32 = 1.0 / 60.0;

/// Commandes du joueur pour un pas.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerInput {
    /// Deplacement (longueur <= 1).
    pub move_dir: Vec2,
    /// Visee explicite (souris, stick droit), sinon la direction du regard.
    pub aim: Option<Vec2>,
    /// Bouton d'attaque maintenu.
    pub attack: bool,
    /// Dash demande.
    pub dash: bool,
    /// Bascule attaque manuelle / automatique.
    pub toggle_auto: bool,
}

/// Ce qui s'est passe pendant le pas (pour le son et les effets).
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Swing { pos: Vec2, angle: f32, weapon: u16 },
    /// Une arme s'est declenchee (son).
    Fire { pos: Vec2, weapon: u16 },
    Dash { pos: Vec2, dir: Vec2 },
    EnemyHit { pos: Vec2, kind: u16, damage: f32, crit: bool, dir: Vec2, weapon: u16 },
    /// `seed` : celle de l'ennemi (son apparence, dessin seulement).
    EnemyKilled { pos: Vec2, kind: u16, dir: Vec2, elite: bool, seed: u32 },
    PlayerHurt { pos: Vec2, damage: f32, slot: u8 },
    PlayerDied { pos: Vec2, slot: u8 },
    Pickup { pos: Vec2, kind: PickupKind, value: u32 },
    LevelUp { level: u32, pos: Vec2, slot: u8 },
    AutoToggled { auto: bool },
    Explosion { pos: Vec2, radius: f32, weapon: u16 },
    /// Eclat d'un projectile a l'impact (`burst`, 1.5.0) : graine de lance-pierre, glace du blizzard.
    Pop { pos: Vec2, radius: f32, weapon: u16 },
    Slam { pos: Vec2, radius: f32, weapon: u16 },
    Pillar { pos: Vec2, radius: f32, weapon: u16 },
    /// Un ennemi se prepare (annonce visuelle et sonore).
    Windup { pos: Vec2, kind: u16 },
    /// Un ennemi tire.
    EnemyShot { pos: Vec2, kind: u16 },
    /// Bombe ennemie qui explose.
    ShotBlast { pos: Vec2, radius: f32 },
    /// Atterrissage d'un boss apres un bond (onde de choc).
    BossSlam { pos: Vec2, radius: f32 },
    /// Boss qui disparait puis reapparait ailleurs.
    Teleport { from: Vec2, to: Vec2, kind: u16 },
    /// 1.4.1 : un boss s'enfouit (`down`) ou jaillit du sol.
    Burrow { pos: Vec2, kind: u16, down: bool },
    EliteSpawned { pos: Vec2 },
    /// `last` : boss final de la carte.
    BossSpawned { pos: Vec2, kind: u16, last: bool },
    BossDied { pos: Vec2, kind: u16, last: bool },
    /// 1.4.1 : le boss se separe (`SplitDef`) : sa tete ou ses yeux sortent.
    BossSplit { pos: Vec2, kind: u16 },
    /// 1.6.0 : le boss change de forme (`kind` : la nouvelle).
    BossTurned { pos: Vec2, kind: u16 },
    /// Une fee (`fairy`) ou un allie, en coop, releve le joueur.
    Revived { pos: Vec2, slot: u8, fairy: bool },
    /// La porte de sortie apparait.
    PortalOpened { pos: Vec2 },
    /// Le joueur a franchi la porte : stage gagne.
    Victory { pos: Vec2 },
    ChestDropped { pos: Vec2, big: bool },
    Frozen { pos: Vec2 },
    /// Une fleche ou une graine a detruit un tir ennemi.
    ShotParried { pos: Vec2 },
    /// Une Bob-omb arrive (annonce).
    BombSpawned { pos: Vec2 },
    /// Rencontre : un champion errant attend quelque part (annonce et fleche).
    EncounterSpawned { pos: Vec2, kind: u16 },
    /// Le champion est reparti sans etre vaincu.
    EncounterFled { pos: Vec2 },
    /// Champion vaincu : une recompense est a choisir.
    EncounterWon { pos: Vec2 },
    /// 1.6.1 : la jauge de combo atteint un palier (1 : ennemis x1,25, 2 : x1,5), ou un coup la vide.
    Combo { slot: u8, tier: u8 },
    ComboLost { slot: u8 },
    /// Bob-omb vaincue : les ennemis a l'ecran sont souffles.
    ScreenClear { pos: Vec2, count: u32 },
    /// Element de decor casse (indice dans `MapDef::props`).
    PropBroken { pos: Vec2, kind: u16 },
    /// Bloc de Somaria qui eclate en rayons.
    Burst { pos: Vec2, weapon: u16 },
    /// Medaillon ramasse : ennemis a l'ecran geles.
    Medallion { pos: Vec2 },
    /// Etoile ramassee par le joueur `slot` (invincible `star_time` s).
    Star { pos: Vec2, slot: u8 },
    /// 1.5.0 : Boss Rush : nouvelle etape (decor, monstres et musique changent).
    Warped { step: usize },
    /// Pikit voleur : arrive (annonce et fleche), repart sans etre vaincu, ou vaincu (rubis rendus).
    ThiefSpawned { pos: Vec2 },
    ThiefFled { pos: Vec2 },
    ThiefLooted { pos: Vec2, count: u32 },
    /// PNJ de passage (diseuse de bonne aventure, sorciere) : arrive, touche par le joueur, repart.
    NpcArrived { kind: crate::npc::NpcKind, pos: Vec2 },
    NpcMet { kind: crate::npc::NpcKind },
    NpcLeft { kind: crate::npc::NpcKind, pos: Vec2 },
    /// Caverne du Mad Batter : entree ouverte, refermee (le Chain Chomp en sort), etape de la visite, retour sur le stage.
    CaveOpened { pos: Vec2 },
    CaveClosed { pos: Vec2 },
    CaveStep { step: crate::cave::CaveStep, pos: Vec2 },
    CaveLanded { pos: Vec2, radius: f32 },
    /// Chain Chomp vaincu, et marteau ramasse.
    ChompBlast { pos: Vec2, radius: f32, gift: Option<(crate::defs::Stat, f32)> },
    HammerBlow { pos: Vec2 },
    /// Hyu : arrive, laisse un objet, s'en va, ou vaincu (etoile).
    HyuSpawned { pos: Vec2 },
    HyuGift { pos: Vec2 },
    HyuLeft { pos: Vec2 },
    HyuDefeated { pos: Vec2, red: u32 },
    /// 1.5.2 : Kammy Koopa : arrive, lance un sort, tombe de son balai, s'envole, ou vaincue (`refund` : rubis
    /// de potion rendus).
    GuestSpawned { pos: Vec2 },
    KammyCast { pos: Vec2 },
    /// Coup d'epee, bond, tourbillon, estoc ou sort d'un mini-boss (au moment ou il part), tir du laser, feu qui eclate.
    GuestStrike { pos: Vec2, act: crate::guest::Act },
    BeamFired { pos: Vec2, dir: Vec2 },
    BlazeBurst { pos: Vec2 },
    GuestTurned { pos: Vec2 },
    /// Un boss a la moitie de sa vie reste etourdi.
    BossDazed { pos: Vec2, secs: f32 },
    GuestLeft { pos: Vec2 },
    GuestDefeated { pos: Vec2, refund: u32 },
    /// Cercle de magie au sol, et joueur blesse en y restant.
    HexOpened { pos: Vec2, radius: f32 },
    Stung { pos: Vec2, damage: f32, slot: u8 },
    /// Coup arrete par le bouclier ramasse.
    Blocked { pos: Vec2 },
    /// 1.5.1 : coup d'un ennemi aveugle par les spores, passe a cote du joueur `slot`.
    Missed { pos: Vec2, slot: u8 },
}

/// Coup d'epee en cours.
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    pub id: u32,
    /// Emplacement d'arme et arme.
    pub slot: u8,
    pub weapon: u16,
    pub t: f32,
    pub dur: f32,
    /// Direction centrale (radians).
    pub dir: f32,
    pub arc: f32,
    pub radius: f32,
    /// Sens du balayage (+1 / -1), alterne a chaque coup.
    pub sign: f32,
    /// Ennemis deja touches par ce coup.
    pub hits: u32,
}

impl Swing {
    /// Angle de la lame au temps t.
    pub fn angle_at(&self, t: f32) -> f32 {
        let u = (t / self.dur).clamp(0.0, 1.0);
        // depart vif, fin amortie
        let e = 1.0 - (1.0 - u) * (1.0 - u);
        self.dir + self.sign * (-self.arc * 0.5 + self.arc * e)
    }
}

#[derive(Clone)]
pub struct Player {
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    /// Direction du regard (unitaire).
    pub facing: Vec2,
    pub face: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub base_hp: f32,
    pub speed: f32,
    pub base_speed: f32,
    pub radius: f32,
    pub magnet: f32,
    pub base_magnet: f32,
    pub dash: DashDef,
    pub dash_t: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub invuln: f32,
    /// Etoile : secondes d'invincibilite restantes (degats aux ennemis touches).
    pub star: f32,
    /// Deux fleches et bouclier : secondes restantes.
    pub rapid: f32,
    pub guard: f32,
    /// Puffshroom : secondes pendant lesquelles il seme encore sa trainee, et ou il a seme la derniere fois.
    pub spores: f32,
    pub(crate) sown: Vec2,
    /// Morshu : secondes pendant lesquelles son filet attire encore tous les rubis ; objet de lui dont l'effet dure `World::GIFT_TIME`.
    pub pull: f32,
    pub boost: Option<PickupKind>,
    /// Temps depuis le dernier coup recu.
    pub hurt_t: f32,
    pub auto_attack: bool,
    pub swing: Option<Swing>,
    /// Coups supplementaires a enchainer (Carquois).
    pub(crate) swing_queue: u32,
    pub(crate) next_swing: u32,
    pub(crate) swing_sign: f32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub rupees: u32,
    /// 1.5.2 : rubis rouges gagnes tels quels (bourse de rubis) : ils vont en banque avec ceux de la partie.
    pub red: u32,
    /// 1.6.1 : part de `rupees` donnee par les fusions : au score, pas en banque.
    pub fused: u32,
    /// 1.6.1 : combo (`ComboDef`) : jauge, palier (1 : ennemis x1,25, 2 : x1,5), et ce qu'il a rapporte, en quarts d'ennemi.
    pub combo_t: f32,
    pub combo_tier: u8,
    pub combo: u32,
    /// Temps depuis le dernier ennemi vaincu.
    pub kill_t: f32,
    /// 1.5.2 : prix de la potion achetee a la sorciere : Kammy, vaincue a temps, le rend.
    pub potion: u32,
    pub kills: u32,
    /// Chutes de la partie (vie a 0, relevee par une fee ou non) : bonus du score sans chute (1.2.3).
    pub falls: u32,
    pub alive: bool,
    /// Invincible (tests de charge).
    pub god: bool,
    /// Temps de marche cumule (animation).
    pub walk_t: f32,
    pub moving: bool,
    pub stats: Stats,
    /// Saut (Plume de Roc) : temps restant, duree totale et arme qui le donne.
    pub jump: f32,
    pub jump_dur: f32,
    pub(crate) jump_slot: u8,
    /// Place dans la partie (coop : 0 = hote ; solo : 0).
    pub slot: u8,
    /// Tirages des choix de ce joueur (niveaux, coffres) en coop : chaque jeu rejoue les choix des autres
    /// avec le meme generateur, sans toucher au hasard commun de la partie.
    pub menu_rng: Rng,
    /// Coop : temps passe a etre releve par un allie (a terre), voir `REVIVE_TIME`.
    pub revive: f32,
    /// Coop : joueur parti (deconnecte) ; il ne se releve plus.
    pub gone: bool,
    /// Coop : secondes depuis le debut de ses choix en attente (niveau, coffre) ; 0 sans choix.
    pub choose_t: f32,
}

impl Player {
    /// Duree de l'effet `kind` en cours (`base` : celle d'un objet au sol) ; dix secondes s'il vient de Morshu.
    pub fn span(&self, kind: PickupKind, base: f32) -> f32 {
        if self.boost == Some(kind) { World::GIFT_TIME } else { base }
    }

    fn new(c: &CharacterDef) -> Player {
        Player {
            pos: Vec2::ZERO,
            prev: Vec2::ZERO,
            vel: Vec2::ZERO,
            facing: Vec2::Y,
            face: FACE_DOWN,
            hp: c.max_hp,
            max_hp: c.max_hp,
            base_hp: c.max_hp,
            speed: c.speed,
            base_speed: c.speed,
            radius: c.radius,
            magnet: c.magnet,
            base_magnet: c.magnet,
            dash: c.dash,
            dash_t: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec2::Y,
            invuln: 0.0,
            star: 0.0,
            rapid: 0.0,
            guard: 0.0,
            spores: 0.0,
            sown: Vec2::ZERO,
            pull: 0.0,
            boost: None,
            hurt_t: 99.0,
            auto_attack: true,
            swing: None,
            swing_queue: 0,
            next_swing: 0,
            swing_sign: 1.0,
            level: 1,
            xp: 0.0,
            xp_next: 1.0,
            rupees: 0,
            red: 0,
            fused: 0,
            combo_t: 0.0,
            combo_tier: 0,
            combo: 0,
            kill_t: 99.0,
            potion: 0,
            kills: 0,
            falls: 0,
            alive: true,
            god: false,
            walk_t: 0.0,
            moving: false,
            stats: Stats::default(),
            jump: 0.0,
            jump_dur: 0.0,
            jump_slot: 0,
            slot: 0,
            menu_rng: Rng::new(0),
            revive: 0.0,
            gone: false,
            choose_t: 0.0,
        }
    }

    /// Coop : choix en cours (la partie continue pour les autres) : il n'attaque pas.
    pub fn choosing(&self) -> bool {
        self.choose_t > 0.0
    }

    /// Coop : ennemis et tirs l'ignorent pendant les `CHOICE_SHIELD` premieres secondes de son choix.
    pub fn shielded(&self) -> bool {
        self.choosing() && self.choose_t <= CHOICE_SHIELD
    }

    pub fn dashing(&self) -> bool {
        self.dash_t > 0.0
    }

    /// Recharge effective du dash.
    pub fn dash_cooldown(&self) -> f32 {
        dash_delay(self.dash.cooldown, self.stats.dash_cd)
    }
}

/// Un autre joueur de la partie (coop) : son personnage et tout ce qui lui est propre. Le joueur local
/// est toujours dans `World::player` et les champs voisins ; les autres attendent ici. Le pas de
/// simulation fait passer chaque joueur au premier plan, dans l'ordre des places : tous les jeux
/// calculent la meme chose, quel que soit le joueur local.
#[derive(Clone)]
pub struct Hero {
    pub player: Player,
    pub weapons: Vec<WeaponSlot>,
    pub passives: Vec<PassiveSlot>,
    pub projectiles: Vec<Projectile>,
    pub zones: Vec<Zone>,
    pub char_stats: Vec<(Stat, f32)>,
    pub mods: crate::mods::RunMods,
    pub pending_levels: u32,
    pub pending_chests: Vec<bool>,
    pub used_partners: Vec<u16>,
    pub locked_weapons: Vec<u16>,
}

/// Coop : secondes aupres d'un allie a terre pour le relever, et distance maximale entre deux joueurs.
pub const REVIVE_TIME: f32 = 3.0;
pub const REVIVE_RANGE: f32 = 26.0;
pub const LEASH: f32 = 520.0;
/// Coop : secondes de protection d'un joueur qui choisit (niveau, coffre).
pub const CHOICE_SHIELD: f32 = 10.0;
/// Coups des joueurs sur le decor pendant un pas : (avant les evenements, apres), (centre, rayon).
type PropHits = (Vec<(Vec2, f32)>, Vec<(Vec2, f32)>);
/// Coop : vie et flux d'apparition des ennemis en plus, par joueur au-dela du premier.
pub const COOP_HP: f32 = 0.5;
pub const COOP_SPAWN: f32 = 0.3;

/// 1.5.3 : se copie (points de reprise des replays) ; le contenu, qui ne change pas en partie, est partage.
#[derive(Clone)]
pub struct World {
    pub content: std::sync::Arc<Content>,
    /// Identifiant de la carte (nom du fichier).
    pub map_id: String,
    pub map: MapDef,
    pub time: f32,
    pub ticks: u64,
    pub player: Player,
    pub horde: Horde,
    pub pickups: Pickups,
    pub grid: Grid,
    pub rng: Rng,
    pub events: Vec<Event>,
    /// Demi-taille de la vue (pixels logiques) : apparition juste hors ecran.
    pub view_half: Vec2,
    /// Apparitions automatiques actives.
    pub spawning: bool,
    /// Armes et objets passifs possedes.
    pub weapons: Vec<WeaponSlot>,
    pub passives: Vec<PassiveSlot>,
    pub projectiles: Vec<Projectile>,
    pub zones: Vec<Zone>,
    pub shots: Vec<EnemyShot>,
    /// Spores du Puffshroom posees au sol, de tous les joueurs (`spores`).
    pub spores: Vec<crate::spores::Spore>,
    /// Sprites des projectiles ennemis (index de `EnemyShot::sprite`).
    pub shot_sprites: Vec<String>,
    /// Demi-taille visible de chaque sprite de tir (pixels, 0 = inconnue : rayon de enemies.ron),
    /// fournie par le jeu d'apres l'atlas ; la zone de contact en est une part (`shot_hitbox`).
    pub shot_hit: Vec<f32>,
    /// Niveaux gagnes en attente de choix.
    pub pending_levels: u32,
    /// Objets partenaires deja utilises par une fusion : chacun ne sert qu'a une seule par partie.
    pub used_partners: Vec<u16>,
    /// Armes pas encore debloquees par le joueur : jamais proposees (rempli par le jeu).
    pub locked_weapons: Vec<u16>,
    /// Progression du joueur appliquee a la partie (voir `set_mods`).
    pub mods: crate::mods::RunMods,
    /// Coffres ramasses en attente d'ouverture (vrai = grand coffre).
    pub pending_chests: Vec<bool>,
    /// Boss en vie (identifiant unique).
    pub boss_uid: Option<u32>,
    /// 1.4.1 : boss separes (`SplitDef`) : (son identifiant, ceux qui sont sortis de lui).
    /// Boss deja etourdis a mi-vie (`daze`).
    pub dazed: Vec<u32>,
    /// Vie retiree aux ennemis par chaque arme de chaque joueur (place x nombre d'armes + arme), pour l'ecran de fin.
    pub dealt: Vec<f64>,
    pub splits: Vec<(u32, Vec<u32>)>,
    pub boss_defeated: bool,
    /// Boss final (identifiant) et etat de la fin de partie.
    pub final_uid: Option<u32>,
    /// 1.1.4 : apparition du boss final (temps, ennemis vaincus par l'equipe) et instant de sa chute ;
    /// le score s'arrete a l'apparition, puis un bonus recompense la vitesse.
    pub final_at: Option<(f32, u32)>,
    pub final_down: Option<f32>,
    /// 1.6.1 : boss du milieu : son apparition, et le temps qu'il a fallu pour le vaincre (au centieme : le serveur refait le calcul).
    pub mid_at: Option<f32>,
    pub mid_fight: Option<f32>,
    final_done: bool,
    /// Porte de sortie et temps depuis son apparition.
    pub portal: Option<Vec2>,
    pub portal_t: f32,
    /// Porte annoncee : position et secondes avant qu'elle s'ouvre (apres le boss final).
    pub portal_pending: Option<(Vec2, f32)>,
    /// Stage gagne (porte franchie).
    pub won: bool,
    /// 1.5.0 : Boss Rush : etape en cours, heure de son debut (0 ailleurs), secondes avant de partir a la suivante.
    pub step: usize,
    pub step_t0: f32,
    pub warp: Option<f32>,
    /// Graine du decor (placement des arbres, rochers...).
    pub prop_seed: u32,
    /// Cases du decor dont l'element a ete casse.
    pub broken: HashSet<(i32, i32)>,
    /// La carte a du decor cassable.
    breakables: bool,
    /// Bonus du personnage (appliques avec les objets passifs).
    pub char_stats: Vec<(Stat, f32)>,
    /// Bob-omb : type d'ennemi et temps avant la prochaine.
    pub bomb_kind: Option<u16>,
    bomb_t: f32,
    /// Rencontre en cours (champion errant) et temps avant la prochaine.
    pub encounter: Option<crate::encounter::Encounter>,
    pub encounter_t: f32,
    /// Champions vaincus dont la recompense reste a choisir.
    pub pending_rewards: u32,
    /// Pikit voleur de rubis : type d'ennemi, Pikit en cours et temps avant le prochain.
    pub thief_kind: Option<u16>,
    pub thief: Option<crate::thief::Thief>,
    pub thief_t: f32,
    /// PNJ presents, et heure d'arrivee de la sorciere (si elle doit passer).
    pub npcs: Vec<crate::npc::Npc>,
    pub witch_at: Option<f32>,
    /// Master Quest : heure d'arrivee de Morshu (`quest::GUEST_FROM`) et ses trois objets.
    pub morshu_at: Option<f32>,
    pub morshu_offer: Vec<PickupKind>,
    /// Caverne du Mad Batter en cours, deja venue ; type du Chain Chomp qui en sort si on l'ignore.
    pub cave: Option<crate::cave::Cave>,
    pub(crate) cave_done: bool,
    pub chomp_kind: Option<u16>,
    /// Hyu : type d'ennemi, Hyu en cours, deja venu.
    pub hyu_kind: Option<u16>,
    pub hyu: Option<crate::hyu::Hyu>,
    pub(crate) hyu_done: bool,
    /// 1.5.2, mini-boss du stage : type d'ennemi, celui en cours, reglages, deja venu, vaincu a temps (points) ; cercles de Kammy.
    pub guest_kind: Option<u16>,
    /// Master Quest : ce qui donne a la horde du stage la force du dernier (1 partout ailleurs).
    pub strength: crate::quest::Crowd,
    pub guest: Option<crate::guest::Guest>,
    pub guest_def: crate::defs::GuestDef,
    pub(crate) guest_done: bool,
    pub guest_won: bool,
    pub hexes: Vec<crate::kammy::Hex>,
    /// Feux de Shadow Zelda et lasers du Gardien.
    pub blazes: Vec<crate::duel::Blaze>,
    pub beams: Vec<crate::guardian::Beam>,
    /// Premier evenement du pas en cours.
    ev0: usize,
    wave_acc: Vec<f32>,
    /// Taille du prochain groupe de chaque vague.
    wave_pack: Vec<u32>,
    recycled: Returning,
    wave_kind: Vec<Option<u16>>,
    bursts_done: Vec<bool>,
    elites_done: Vec<bool>,
    boss_done: bool,
    pub(crate) accel: Vec<Vec2>,
    /// Coop : les autres joueurs (vide en solo) et la place du joueur local.
    pub others: Vec<Hero>,
    pub local: u8,
    /// Coop : rubis ramasses pendant le pas, partages entre tous les joueurs a la fin du pas.
    shared_xp: u32,
}

impl World {
    pub fn new(content: impl Into<std::sync::Arc<Content>>, character: &str, map_id: &str, seed: u64) -> World {
        let content = content.into();
        let c = content.characters.get(character).unwrap_or_else(|| panic!("personnage inconnu : {character}")).clone();
        let map = content.maps.get(map_id).unwrap_or_else(|| panic!("carte inconnue : {map_id}")).clone();
        let mut player = Player::new(&c);
        player.xp_next = content.rules.xp_first;
        let wave_kind = map
            .waves
            .iter()
            .map(|wv| {
                let k = content.enemy_index(&wv.enemy);
                if k.is_none() {
                    eprintln!("vague : ennemi inconnu {}", wv.enemy);
                }
                k
            })
            .collect();
        let n_kinds = content.enemies.len();
        let shot_sprites = crate::enemies::collect_shot_sprites(&content);
        let mut w = World {
            wave_acc: vec![0.0; map.waves.len()],
            wave_pack: vec![1; map.waves.len()],
            recycled: Returning::default(),
            wave_kind,
            bursts_done: vec![false; map.bursts.len()],
            elites_done: vec![false; map.elites.len()],
            boss_done: false,
            map_id: map_id.to_string(),
            map,
            time: 0.0,
            ticks: 0,
            player,
            horde: Horde::with_kinds(n_kinds),
            pickups: Pickups::default(),
            grid: Grid::new(192, 192),
            rng: Rng::new(seed),
            events: Vec::with_capacity(1024),
            view_half: Vec2::new(320.0, 180.0),
            spawning: true,
            weapons: Vec::new(),
            passives: Vec::new(),
            projectiles: Vec::new(),
            zones: Vec::new(),
            shots: Vec::new(),
            spores: Vec::new(),
            shot_sprites,
            shot_hit: Vec::new(),
            pending_levels: 0,
            used_partners: Vec::new(),
            locked_weapons: Vec::new(),
            mods: crate::mods::RunMods::default(),
            strength: crate::quest::Crowd { rate: 1.0, hp: 1.0, damage: 1.0 },
            pending_chests: Vec::new(),
            boss_uid: None,
            splits: Vec::new(),
            dazed: Vec::new(),
            dealt: vec![0.0; content.weapons.len() * MAX_HEROES],
            boss_defeated: false,
            final_uid: None,
            final_at: None,
            final_down: None,
            mid_at: None,
            mid_fight: None,
            final_done: false,
            portal: None,
            portal_t: 0.0,
            portal_pending: None,
            won: false,
            step: 0,
            step_t0: 0.0,
            warp: None,
            prop_seed: (seed as u32) ^ ((seed >> 32) as u32).wrapping_mul(0x9e37_79b9) ^ 0x2545_f491,
            broken: HashSet::new(),
            breakables: false,
            char_stats: c.stats.clone(),
            bomb_kind: None,
            bomb_t: 0.0,
            encounter: None,
            encounter_t: 0.0,
            pending_rewards: 0,
            thief_kind: None,
            thief: None,
            thief_t: 0.0,
            npcs: Vec::new(),
            witch_at: None,
            morshu_at: None,
            morshu_offer: Vec::new(),
            cave: None,
            cave_done: false,
            chomp_kind: None,
            hyu_kind: None,
            hyu: None,
            hyu_done: false,
            guest_kind: None,
            guest: None,
            guest_def: Default::default(),
            guest_done: false,
            guest_won: false,
            hexes: Vec::new(),
            blazes: Vec::new(),
            beams: Vec::new(),
            ev0: 0,
            accel: Vec::new(),
            others: Vec::new(),
            local: 0,
            shared_xp: 0,
            content,
        };
        w.breakables = w.map.props.iter().any(|p| p.breakable);
        let bomb = w.content.rules.bomb_enemy.clone();
        if !bomb.is_empty() {
            w.bomb_kind = w.content.enemy_index(&bomb);
            if w.bomb_kind.is_none() {
                eprintln!("bob-omb : ennemi inconnu {bomb}");
            }
        }
        let (a, b) = w.content.rules.bomb_every;
        w.bomb_t = w.rng.range(a, b) * 0.6;
        w.encounter_t = w.content.rules.encounter.first;
        let thief = w.map.role(&w.content.rules.thief.enemy).to_string();
        if !thief.is_empty() {
            w.thief_kind = w.content.enemy_index(&thief);
            if w.thief_kind.is_none() {
                eprintln!("pikit : ennemi inconnu {thief}");
            }
        }
        w.thief_t = w.content.rules.thief.first;
        w.chomp_kind = w.content.enemy_index(w.map.role(&w.content.rules.cave.enemy));
        w.hyu_kind = w.content.enemy_index(w.map.role(&w.content.rules.hyu.enemy));
        if let Some(d) = w.content.rules.guests.list.get(&w.map.guest) {
            w.guest_def = d.clone();
            w.guest_kind = w.content.enemy_index(&w.map.guest);
        }
        w.recompute_stats();
        w.player.hp = w.player.max_hp;
        w.arm(&c.weapon);
        if !w.map.rush.is_empty() {
            w.enter_step(0);
        }
        w
    }

    /// Armes de depart du joueur au premier plan : la sienne, ou celles de la carte.
    fn arm(&mut self, own: &str) {
        let ids = if self.map.start.is_empty() { vec![own.to_string()] } else { self.map.start.clone() };
        for id in ids {
            match self.content.weapon_index(&id) {
                Some(k) => self.add_weapon(k),
                None => eprintln!("arme de depart inconnue : {id}"),
            }
        }
    }

    /// 1.5.0 : Boss Rush : debut de l'etape `k` : decor de son stage, ses monstres, son boss. Le joueur garde sa place, ce
    /// qui est au sol aussi.
    pub fn enter_step(&mut self, k: usize) {
        let rush = self.map.rush.clone();
        let (Some(s), Some(own)) = (rush.get(k).cloned(), self.content.maps.get(&self.map_id).cloned()) else { return };
        let Some(look) = self.content.maps.get(&s.map).cloned() else { return };
        let parts: f32 = s.mobs.iter().map(|m| m.1).sum();
        let wave = |(e, w): &(String, f32)| crate::defs::WaveDef { enemy: e.clone(), from: 0.0, to: f32::MAX, rate: (s.rate * w / parts, s.rate * w / parts), cap: 300 };
        let ring = crate::defs::BurstDef { at: s.boss.at * 0.6, enemy: s.mobs[0].0.clone(), count: (s.rate * 6.0) as u32, pattern: Pattern::Ring };
        let last = k + 1 == rush.len();
        self.map = MapDef {
            waves: s.mobs.iter().map(wave).collect(),
            bursts: vec![ring],
            elites: vec![crate::defs::SpawnAt { at: s.boss.at * 0.35, enemy: s.elite.clone(), hp: None, power: 1.0 }],
            boss: (!last).then(|| s.boss.clone()),
            final_boss: last.then(|| s.boss.clone()),
            power: s.power,
            enemy_hp: s.enemy_hp,
            name: own.name,
            order: own.order,
            duration: own.duration,
            max_enemies: own.max_enemies,
            rush,
            start: own.start,
            xp: own.xp,
            cast: own.cast,
            ..look
        };
        self.step = k;
        self.step_t0 = self.time;
        self.warp = None;
        self.wave_kind = self.map.waves.iter().map(|w| self.content.enemy_index(&w.enemy)).collect();
        self.wave_acc = vec![0.0; self.map.waves.len()];
        self.wave_pack = vec![1; self.map.waves.len()];
        self.bursts_done = vec![false; 1];
        self.elites_done = vec![false; 1];
        self.boss_done = false;
        self.final_done = false;
        self.spawning = true;
        // Hyu vient trois fois : 3e, 7e et 11e etapes
        self.hyu_done = k % 4 != 2;
        self.broken.clear();
        self.shots.clear();
        self.spores.clear();
        self.breakables = self.map.props.iter().any(|p| p.breakable);
        // rien ne reste coince dans un arbre du nouveau decor
        for i in (0..self.pickups.len()).filter(|&i| self.pickups.kind[i].is_chest()) {
            self.pickups.pos[i] = crate::props::resolve(&self.map.props, self.prop_seed, self.pickups.pos[i], 8.0, Vec2::ZERO, 1.0);
        }
        for s in 0..self.hero_count() {
            self.front(s as u8);
            let p = crate::props::resolve(&self.map.props, self.prop_seed, self.player.pos, self.player.radius, Vec2::ZERO, 1.0);
            self.player.pos = p;
            self.player.prev = p;
        }
        self.front(self.local);
    }

    /// Heure du stage pour ce qui y vient a heure fixe. Boss Rush : `at` tombe 10 s apres le debut des etapes `on`.
    pub(crate) fn clock(&self, at: f32, on: impl Fn(usize) -> bool) -> f32 {
        if self.map.rush.is_empty() {
            self.time
        } else if on(self.step) && self.warp.is_none() {
            self.time - self.step_t0 + at - 10.0
        } else {
            0.0
        }
    }

    /// Boss Rush : quelques secondes apres la mort d'un boss, le temps de ramasser ses rubis, l'etape suivante.
    fn update_warp(&mut self) {
        let Some(t) = self.warp else { return };
        self.vacuum();
        let t = t - DT;
        self.warp = Some(t);
        if t <= 0.0 {
            self.enter_step(self.step + 1);
            let step = self.step;
            self.events.push(Event::Warped { step });
        }
    }

    /// Avance l'horloge de partie sans simuler (essais : commencer a une minute donnee).
    pub fn skip_to(&mut self, t: f32) {
        self.time = t;
        if !self.map.rush.is_empty() {
            // une etape toutes les 100 s environ
            let k = ((t / 100.0) as usize).min(self.map.rush.len() - 1);
            self.time = k as f32 * 100.0;
            self.enter_step(k);
            self.time = t;
            return;
        }
        for (i, b) in self.map.bursts.iter().enumerate() {
            self.bursts_done[i] = b.at < t;
        }
        for (i, e) in self.map.elites.iter().enumerate() {
            self.elites_done[i] = e.at < t;
        }
        self.boss_done = self.map.boss.as_ref().is_some_and(|b| b.at < t);
    }

    /// Experience requise pour passer du niveau `level` au suivant.
    pub fn xp_for(&self, level: u32) -> f32 {
        let r = &self.content.rules;
        let l = level as f32;
        r.xp_first + r.xp_step * (l - 1.0) + r.xp_step_late * (l - 20.0).max(0.0)
    }

    /// Fait apparaitre un ennemi (vie croissante avec le temps).
    pub fn spawn_enemy(&mut self, kind: u16, pos: Vec2) -> usize {
        let def = &self.content.enemies[kind as usize];
        let grow = if def.boss { self.mods.boss_hp } else { self.growth() };
        let seed = self.rng.next_u32();
        // difficulte du stage : ennemis ordinaires plus resistants (`enemy_hp`) et plus dangereux (`power` ;
        // 1.1.4 : moitie de la puissance pour les degats ; en Heros avec tous les Sceaux, les derniers
        // stages frappaient 7 fois plus fort qu'en Normal)
        let (stage, life) = if def.boss { (1.0, 1.0) } else { (stage_damage(self.map.power) * self.strength.damage, self.map.enemy_hp * self.strength.hp) };
        let i = self.horde.spawn(kind, pos, def.hp * grow * self.mods.enemy_hp * life, def.radius, seed);
        let soft = self.map.soft.iter().find(|s| s.0 == self.content.enemy_ids[kind as usize]).map_or(1.0, |s| s.1);
        self.horde.power[i] = self.mods.enemy_damage * stage * soft;
        self.horde.born[i] = self.ticks;
        i
    }

    /// Boss du stage : vie de base fixee par la carte (sinon celle de la fiche).
    fn spawn_boss(&mut self, b: &crate::defs::SpawnAt, kind: u16, pos: Vec2) -> usize {
        let i = self.spawn_enemy(kind, pos);
        self.horde.power[i] *= b.power;
        if let Some(hp) = b.hp {
            self.horde.hp[i] = hp * self.mods.boss_hp * self.mods.enemy_hp;
            self.horde.max_hp[i] = self.horde.hp[i];
        }
        if self.content.enemies[kind as usize].split.as_ref().is_some_and(|s| s.guards()) {
            self.try_split(i);
        }
        i
    }

    /// Applique la progression du joueur (a faire juste apres `World::new`).
    pub fn set_mods(&mut self, m: crate::mods::RunMods) {
        let (a, b) = crate::npc::WITCH_WINDOW;
        self.witch_at = m.witch.then(|| self.rng.range(a, b));
        self.mods = m;
        self.refit();
        self.start_quest();
        self.recompute_stats();
        self.player.hp = self.player.max_hp;
    }

    /// 1.5.1 : personnage modifie par son joueur : ses caracteristiques et son arme de depart (au debut de la partie).
    fn refit(&mut self) {
        if let Some(s) = &self.mods.own_stats {
            self.char_stats = s.clone();
        }
        // stage qui impose ses armes (Boss Rush) : elles restent
        let own = self.mods.own_weapon.as_ref().and_then(|w| self.content.weapon_index(w));
        if let Some(k) = own.filter(|_| self.map.start.is_empty() && !self.weapons.is_empty()) {
            self.swap_weapon(0, k);
        }
    }

    /// Point aleatoire juste hors de l'ecran (dans la direction `bias` si fournie).
    pub(crate) fn offscreen_point(&mut self, bias: Option<Vec2>) -> Vec2 {
        let center = self.spawn_center();
        self.offscreen_from(center, bias)
    }

    fn offscreen_from(&mut self, center: Vec2, bias: Option<Vec2>) -> Vec2 {
        let h = self.view_half + Vec2::splat(24.0);
        let d = match bias {
            Some(b) if b.length_squared() > 0.01 && self.rng.chance(0.7) => {
                let a = libm::atan2f(b.y, b.x) + self.rng.range(-0.9, 0.9);
                Vec2::new(libm::cosf(a), libm::sinf(a))
            }
            _ => self.rng.dir(),
        };
        // projection du rayon sur le bord du rectangle
        let tx = if d.x.abs() > 1e-4 { h.x / d.x.abs() } else { f32::MAX };
        let ty = if d.y.abs() > 1e-4 { h.y / d.y.abs() } else { f32::MAX };
        center + d * tx.min(ty) + self.rng.dir() * self.rng.range(0.0, 12.0)
    }

    /// Place `k` d'un groupe autour de `c` (point hors de l'ecran, a `off` du joueur) : en spirale, espaces, jamais
    /// a l'ecran (une place qui y tomberait passe de l'autre cote de `c`).
    fn pack_place(&self, c: Vec2, off: Vec2, k: u32) -> Vec2 {
        let a = k as f32 * 2.4;
        let d = Vec2::new(libm::cosf(a), libm::sinf(a)) * PACK_GAP * (k as f32).sqrt();
        let (q, h) = ((off + d).abs(), self.view_half + Vec2::splat(14.0));
        if q.x < h.x && q.y < h.y { c - d } else { c + d }
    }

    /// Taille du prochain groupe d'une espece : les tireurs viennent toujours seuls.
    fn next_pack(&mut self, kind: u16) -> u32 {
        let alone = self.content.enemies[kind as usize].shoots();
        if self.rng.chance(PACK_CHANCE) && !alone { PACK.0 + self.rng.below(PACK.1 - PACK.0 + 1) } else { 1 }
    }

    /// Centre des apparitions : le joueur (solo) ou un joueur debout tire au sort (coop).
    fn spawn_center(&mut self) -> Vec2 {
        if self.others.is_empty() {
            return self.player.pos;
        }
        let alive: Vec<Vec2> = self.heroes().into_iter().filter(|h| h.2).map(|h| h.1).collect();
        if alive.is_empty() {
            return self.player.pos;
        }
        alive[self.rng.below(alive.len() as u32) as usize]
    }

    /// Fait apparaitre `n` ennemis selon un motif.
    pub fn spawn_burst(&mut self, kind: u16, n: u32, pattern: Pattern) {
        match pattern {
            Pattern::Ring => {
                let r = self.view_half.length() * 0.9;
                let a0 = self.rng.f() * std::f32::consts::TAU;
                for i in 0..n {
                    let a = a0 + i as f32 / n as f32 * std::f32::consts::TAU;
                    let p = self.hero_center() + Vec2::new(libm::cosf(a), libm::sinf(a)) * (r + self.rng.range(0.0, 10.0));
                    self.spawn_enemy(kind, p);
                }
            }
            Pattern::Pack => {
                let c = self.offscreen_point(None);
                let spread = 8.0 + (n as f32).sqrt() * 6.0;
                for _ in 0..n {
                    let p = c + self.rng.dir() * self.rng.range(0.0, spread);
                    self.spawn_enemy(kind, p);
                }
            }
        }
    }

    pub fn tick(&mut self, input: &PlayerInput) {
        self.tick_all(std::slice::from_ref(input));
    }

    /// Pas de simulation de tous les joueurs : `inputs[place]` (coop : memes commandes dans tous les jeux).
    pub fn tick_all(&mut self, inputs: &[PlayerInput]) {
        let n = self.hero_count();
        self.ev0 = self.events.len();
        // visite de la caverne : la partie et son horloge attendent
        if self.tick_cave(&inputs.first().copied().unwrap_or_default()) {
            self.ticks += 1;
            return;
        }
        self.time += DT;
        self.ticks += 1;
        for s in 0..n {
            self.front(s as u8);
            self.player.prev = self.player.pos;
            for p in &mut self.projectiles {
                p.prev = p.pos;
            }
        }
        self.front(0);
        self.horde.prev.copy_from_slice(&self.horde.pos);
        self.pickups.prev.copy_from_slice(&self.pickups.pos);
        for s in &mut self.shots {
            s.prev = s.pos;
        }
        for cd in &mut self.horde.hit_cd {
            for c in cd.iter_mut() {
                *c = c.saturating_sub(1);
            }
        }

        // avant la grille : elle peut quitter la horde
        self.update_guest();
        let center = self.hero_center();
        let z = &self.horde.z;
        self.grid.rebuild(center, &self.horde.pos, &self.horde.radius, |i| z[i] < 0.0);
        let mut hits = (Vec::new(), Vec::new());
        for s in 0..n {
            self.front(s as u8);
            if n > 1 {
                let busy = self.pending_levels > 0 || !self.pending_chests.is_empty();
                self.player.choose_t = if busy { self.player.choose_t + DT } else { 0.0 };
            }
            let input = inputs.get(s).copied().unwrap_or_default();
            self.update_player(&input);
            self.leash();
            self.update_weapons(&input);
            self.star_touch();
            self.sow_spores();
            self.update_projectiles();
            self.update_zones();
            if self.breakables {
                self.hero_prop_hits(&mut hits);
            }
            self.update_combo();
        }
        self.front(0);
        if self.breakables {
            self.update_props(hits);
        }
        self.update_spores();
        self.update_horde();
        self.update_statuses();
        self.update_shots();
        self.update_pickups();
        let coop = n > 1;
        if self.spawning && self.any_alive() {
            self.update_spawner();
            self.update_hyu();
            // rencontres, voleur et visiteurs ouvrent des menus : solo seulement
            if !coop {
                self.update_encounter();
                self.update_thief();
                self.update_cave();
            }
        }
        if !coop {
            self.update_npcs();
        }
        if coop {
            self.share_xp();
            self.update_revives();
            self.front(0);
        }
        self.update_warp();
        self.update_portal();
        self.recycle_far();
        self.remove_dead();
        self.front(self.local);
    }

    /// Joueurs de la partie (1 en solo).
    pub fn hero_count(&self) -> usize {
        1 + self.others.len()
    }

    /// Partie a plusieurs.
    pub fn coop(&self) -> bool {
        !self.others.is_empty()
    }

    /// Au moins un joueur debout (coop : la partie continue tant qu'un joueur tient).
    pub fn any_alive(&self) -> bool {
        self.player.alive || self.others.iter().any(|h| h.player.alive)
    }

    /// Joueurs dans l'ordre des places : (place, position, debout).
    pub fn heroes(&self) -> Vec<(u8, Vec2, bool)> {
        let mut v: Vec<(u8, Vec2, bool)> = std::iter::once(&self.player).chain(self.others.iter().map(|h| &h.player)).map(|p| (p.slot, p.pos, p.alive)).collect();
        v.sort_by_key(|h| h.0);
        v
    }

    /// Centre des joueurs debout (solo : le joueur).
    fn hero_center(&self) -> Vec2 {
        if self.others.is_empty() {
            return self.player.pos;
        }
        let alive: Vec<Vec2> = self.heroes().into_iter().filter(|h| h.2).map(|h| h.1).collect();
        if alive.is_empty() {
            return self.player.pos;
        }
        alive.iter().copied().sum::<Vec2>() / alive.len() as f32
    }

    /// Met le joueur de cette place au premier plan (`player`, armes, objets...). Sans effet en solo.
    pub fn front(&mut self, slot: u8) {
        if self.player.slot == slot {
            return;
        }
        let Some(k) = self.others.iter().position(|h| h.player.slot == slot) else { return };
        let h = &mut self.others[k];
        std::mem::swap(&mut self.player, &mut h.player);
        std::mem::swap(&mut self.weapons, &mut h.weapons);
        std::mem::swap(&mut self.passives, &mut h.passives);
        std::mem::swap(&mut self.projectiles, &mut h.projectiles);
        std::mem::swap(&mut self.zones, &mut h.zones);
        std::mem::swap(&mut self.char_stats, &mut h.char_stats);
        std::mem::swap(&mut self.mods, &mut h.mods);
        std::mem::swap(&mut self.pending_levels, &mut h.pending_levels);
        std::mem::swap(&mut self.pending_chests, &mut h.pending_chests);
        std::mem::swap(&mut self.used_partners, &mut h.used_partners);
        std::mem::swap(&mut self.locked_weapons, &mut h.locked_weapons);
    }

    /// Coop : ajoute un joueur (place, personnage, modificateurs de sa progression). Les ennemis gardent les
    /// reglages de la partie (`mods` de l'hote) ; le joueur arrive a cote des autres.
    pub fn add_hero(&mut self, slot: u8, character: &str, mods: crate::mods::RunMods, seed: u64) {
        let c = self.content.characters.get(character).or_else(|| self.content.characters.get("link")).cloned();
        let Some(c) = c else { return };
        let mut player = Player::new(&c);
        player.slot = slot;
        player.xp_next = self.content.rules.xp_first;
        player.menu_rng = Rng::new(seed ^ (slot as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        player.pos = Vec2::new(20.0 * slot as f32, 0.0);
        player.prev = player.pos;
        let mut m = mods;
        // la partie (difficulte, Sceaux) est celle de l'hote
        m.enemy_hp = self.mods.enemy_hp;
        m.enemy_damage = self.mods.enemy_damage;
        m.enemy_speed = self.mods.enemy_speed;
        m.boss_hp = self.mods.boss_hp;
        m.spawn_rate = self.mods.spawn_rate;
        m.spawn_ramp = self.mods.spawn_ramp;
        m.xp_rate = self.mods.xp_rate;
        m.seal_growth = self.mods.seal_growth;
        m.slots_off = self.mods.slots_off;
        m.heal = self.mods.heal;
        m.witch = false;
        self.others.push(Hero {
            player,
            weapons: Vec::new(),
            passives: Vec::new(),
            projectiles: Vec::new(),
            zones: Vec::new(),
            char_stats: c.stats.clone(),
            mods: m,
            pending_levels: 0,
            pending_chests: Vec::new(),
            used_partners: Vec::new(),
            locked_weapons: Vec::new(),
        });
        let back = self.player.slot;
        self.front(slot);
        self.arm(&c.weapon);
        self.refit();
        self.recompute_stats();
        self.player.hp = self.player.max_hp;
        self.front(back);
    }

    /// Coop : le joueur au premier plan ne s'eloigne pas a plus de `LEASH` du centre des autres.
    fn leash(&mut self) {
        if self.others.is_empty() || !self.player.alive {
            return;
        }
        let others: Vec<Vec2> = self.others.iter().filter(|h| h.player.alive).map(|h| h.player.pos).collect();
        if others.is_empty() {
            return;
        }
        let c = others.iter().copied().sum::<Vec2>() / others.len() as f32;
        let d = self.player.pos - c;
        if d.length() > LEASH {
            self.player.pos = c + d.normalize() * LEASH;
        }
    }

    /// Coop : chaque joueur gagne les rubis ramasses par tous (son bonus d'experience compris).
    fn share_xp(&mut self) {
        let v = std::mem::take(&mut self.shared_xp);
        if v == 0 {
            return;
        }
        for s in 0..self.hero_count() {
            self.front(s as u8);
            self.gain_xp(v);
        }
    }

    /// Coop : un joueur a terre se releve (moitie de sa vie) si un allie debout reste pres de lui.
    fn update_revives(&mut self) {
        let heroes = self.heroes();
        for &(s, pos, alive) in &heroes {
            if alive || self.gone(s) {
                continue;
            }
            let helped = heroes.iter().any(|h| h.2 && h.0 != s && (h.1 - pos).length() < REVIVE_RANGE);
            self.front(s);
            let p = &mut self.player;
            p.revive = if helped { p.revive + DT } else { (p.revive - DT * 2.0).max(0.0) };
            if p.revive >= REVIVE_TIME {
                p.revive = 0.0;
                p.alive = true;
                p.hp = p.max_hp * 0.5;
                p.invuln = 2.5;
                self.events.push(Event::Revived { pos, slot: s, fairy: false });
            }
        }
    }

    fn gone(&self, slot: u8) -> bool {
        std::iter::once(&self.player).chain(self.others.iter().map(|h| &h.player)).any(|p| p.slot == slot && p.gone)
    }

    /// Coop : un joueur quitte la partie (meme pas dans tous les jeux) : il tombe pour de bon et ses
    /// choix en attente sont abandonnes.
    pub fn retire(&mut self, slot: u8) {
        let back = self.player.slot;
        self.front(slot);
        if self.player.slot == slot {
            let p = &mut self.player;
            let (was_alive, pos) = (p.alive, p.pos);
            p.gone = true;
            p.alive = false;
            p.swing = None;
            self.pending_levels = 0;
            self.pending_chests.clear();
            // le dernier debout s'en va : c'est la defaite pour tous (sinon aucun bilan ne s'affiche)
            if was_alive && !self.any_alive() {
                self.events.push(Event::PlayerDied { pos, slot });
            }
        }
        self.front(back);
    }

    /// Coop : plus de joueurs, des ennemis plus resistants et plus nombreux (`COOP_HP`, `COOP_SPAWN` par
    /// joueur en plus). A appeler une fois tous les joueurs ajoutes.
    pub fn coop_scale(&mut self) {
        let extra = (self.hero_count() - 1) as f32;
        let (hp, spawn) = (1.0 + COOP_HP * extra, 1.0 + COOP_SPAWN * extra);
        for m in std::iter::once(&mut self.mods).chain(self.others.iter_mut().map(|h| &mut h.mods)) {
            m.enemy_hp *= hp;
            m.spawn_rate *= spawn;
        }
    }

    /// Empreinte de l'etat commun de la partie (coop : comparee entre les jeux pour reperer une
    /// desynchronisation). Les tirages prives des menus n'en font pas partie.
    pub fn checksum(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x0100_0000_01b3);
        };
        mix(self.ticks);
        mix(self.time.to_bits() as u64);
        mix(self.horde.len() as u64);
        for i in 0..self.horde.len() {
            mix(self.horde.pos[i].x.to_bits() as u64 | (self.horde.pos[i].y.to_bits() as u64) << 32);
            mix(self.horde.hp[i].to_bits() as u64);
        }
        mix(self.pickups.len() as u64);
        let mut heroes: Vec<&Player> = std::iter::once(&self.player).chain(self.others.iter().map(|h| &h.player)).collect();
        heroes.sort_by_key(|p| p.slot);
        for p in heroes {
            mix(p.pos.x.to_bits() as u64 | (p.pos.y.to_bits() as u64) << 32);
            mix(p.hp.to_bits() as u64);
            mix(p.level as u64);
            mix(p.xp.to_bits() as u64);
        }
        h
    }

    /// Porte de sortie : apparait a la mort du boss final (ou a la fin du temps s'il n'y en a pas) ;
    /// l'atteindre gagne le stage.
    fn update_portal(&mut self) {
        if self.won {
            return;
        }
        if self.portal.is_none() && self.map.final_boss.is_none() && self.time >= self.map.duration {
            self.open_portal(self.player.pos + self.player.facing * 90.0);
        }
        if let Some((at, t)) = self.portal_pending {
            let t = t - DT;
            // rubis aspires 3 s avant la porte : tout est ramasse quand elle s'ouvre ; 1.5.1 : puis sans arret, ceux des
            // ennemis encore en vie aussi
            if t <= Self::VACUUM_LEAD {
                self.vacuum();
            }
            self.portal_pending = if t <= 0.0 { None } else { Some((at, t)) };
            if t <= 0.0 {
                self.open_portal(at);
            }
        }
        let Some(at) = self.portal else { return };
        self.vacuum();
        self.portal_t += DT;
        let reached = self.heroes().iter().any(|h| h.2 && (h.1 - at).length() < 14.0);
        if reached && self.portal_t > 1.2 {
            self.won = true;
            self.sweep_rupees();
            self.player.invuln = f32::MAX;
            for h in &mut self.others {
                h.player.invuln = f32::MAX;
            }
            self.events.push(Event::Victory { pos: at });
        }
    }

    /// Deux fleches et bouclier : duree de l'effet.
    pub const POWER_TIME: f32 = 5.0;
    /// Etoile : duree, degats et intervalle entre deux touches du meme ennemi.
    pub const STAR_TIME: f32 = 5.0;
    /// Tout objet donne par Morshu.
    pub const GIFT_TIME: f32 = 10.0;
    /// Duree d'une etoile sur ce stage : 20 s dans la Pyramide de WTF ?.
    pub fn star_time(&self) -> f32 {
        if self.map.cast { 20.0 } else { Self::STAR_TIME }
    }
    /// Etoile : vitesse de deplacement x1.25 (regles 1.3.2).
    pub const STAR_SPEED: f32 = 1.25;
    pub const STAR_DAMAGE: f32 = 100.0;
    const STAR_INTERVAL: f32 = 0.25;

    /// Etoile : les ennemis au contact du joueur au premier plan prennent `STAR_DAMAGE`.
    fn star_touch(&mut self) {
        let p = &self.player;
        if p.star <= 0.0 || !p.alive {
            return;
        }
        let (pp, r) = (p.pos, p.radius);
        let mut near = Vec::new();
        self.grid.query(pp, r + BODY, |i| near.push(i));
        for i in near {
            let d = self.horde.pos[i] - pp;
            if self.horde.hp[i] > 0.0 && d.length() < r + self.horde.radius[i] {
                let dir = d.normalize_or_zero();
                self.strike(i, HIT_SLOTS - 1, u16::MAX, Self::STAR_DAMAGE, (0.0, 1.0), dir, 140.0, Self::STAR_INTERVAL, None, HitBy::Weapon);
            }
        }
    }

    /// Boss Rush : secondes entre la mort d'un boss et le stage suivant.
    pub const WARP_DELAY: f32 = 3.0;
    /// Secondes entre la chute du boss final et l'ouverture de la porte de sortie.
    pub const PORTAL_DELAY: f32 = 5.0;
    /// Secondes avant l'ouverture de la porte ou les derniers rubis sont aspires.
    pub const VACUUM_LEAD: f32 = 3.0;

    /// Ouvre la porte de sortie (hors des obstacles) et arrete les apparitions.
    pub fn open_portal(&mut self, at: Vec2) {
        let at = crate::props::resolve(&self.map.props, self.prop_seed, at, 16.0, Vec2::ZERO, 1.0);
        self.portal = Some(at);
        self.portal_t = 0.0;
        self.spawning = false;
        self.events.push(Event::PortalOpened { pos: at });
    }

    fn update_player(&mut self, input: &PlayerInput) {
        let dash_cd = self.player.dash_cooldown();
        if self.player.rapid > 0.0 {
            self.player.rapid = (self.player.rapid - DT).max(0.0);
            if self.player.rapid <= 0.0 {
                self.recompute_stats();
            }
        }
        let star_boost = if self.player.star > 0.0 { Self::STAR_SPEED } else { 1.0 };
        let p = &mut self.player;
        p.invuln = (p.invuln - DT).max(0.0);
        p.star = (p.star - DT).max(0.0);
        p.guard = (p.guard - DT).max(0.0);
        p.spores = (p.spores - DT).max(0.0);
        let pulls = p.pull > 0.0 && p.alive;
        p.pull = (p.pull - DT).max(0.0);
        p.hurt_t += DT;
        p.dash_cd = (p.dash_cd - DT).max(0.0);
        if !p.alive {
            p.vel = Vec2::ZERO;
            p.dash_t = 0.0;
            return;
        }
        if pulls {
            self.vacuum();
        }
        let p = &mut self.player;
        // regeneration
        if p.stats.regen > 0.0 && p.hp < p.max_hp {
            p.hp = (p.hp + p.stats.regen * DT).min(p.max_hp);
        }
        if input.toggle_auto {
            p.auto_attack = !p.auto_attack;
            self.events.push(Event::AutoToggled { auto: p.auto_attack });
        }
        let mv = input.move_dir.clamp_length_max(1.0);
        if input.dash && p.dash_cd <= 0.0 && p.dash_t <= 0.0 {
            p.dash_dir = if mv.length_squared() > 0.01 { mv.normalize() } else { p.facing };
            p.dash_t = p.dash.duration;
            p.dash_cd = dash_cd;
            p.invuln = p.invuln.max(p.dash.duration + 0.06);
            self.events.push(Event::Dash { pos: p.pos, dir: p.dash_dir });
        }
        if p.dash_t > 0.0 {
            p.dash_t -= DT;
            p.vel = p.dash_dir * p.dash.speed;
        } else {
            p.vel = mv * p.speed * star_boost;
        }
        p.pos += p.vel * DT;
        p.pos = crate::props::resolve(&self.map.props, self.prop_seed, p.pos, p.radius, p.vel, 1.0);
        p.moving = mv.length_squared() > 0.01 || p.dash_t > 0.0;
        if p.moving {
            p.walk_t += DT * (p.vel.length() / p.speed).clamp(0.5, 1.6);
        } else {
            p.walk_t = 0.0;
        }
        if p.swing.is_none() && mv.length_squared() > 0.01 {
            p.facing = mv.normalize();
            p.face = face_from(mv, p.face);
        }
    }

    /// Delai de touche d'un emplacement : chaque joueur a les siens (sinon les armes d'un allie bloqueraient les siennes).
    fn hit_slot(&self, slot: usize) -> usize {
        slot.min(HIT_SLOTS - 1) + (self.player.slot as usize % MAX_HEROES) * HIT_SLOTS
    }

    /// Cet ennemi a-t-il deja pris ce coup d'epee ?
    pub(crate) fn had_blow(&self, i: usize, slot: usize, k: u8) -> bool {
        let cd = self.hit_slot(slot);
        self.horde.hit_cd[i][cd] > 0 && self.horde.hit_by[i][cd] == k as u32
    }

    /// Touche un ennemi avec une source (emplacement) : respecte l'intervalle entre deux
    /// touches, tire le critique, applique recul et effet d'etat. Renvoie vrai si touche.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn strike(
        &mut self,
        i: usize,
        slot: usize,
        weapon: u16,
        damage: f32,
        crit: (f32, f32),
        dir: Vec2,
        knockback: f32,
        interval: f32,
        status: Option<StatusDef>,
        by: HitBy,
    ) -> bool {
        let cd = self.hit_slot(slot);
        if self.horde.hp[i] <= 0.0 {
            return false;
        }
        let first = self.horde.hit_cd[i][cd] == 0;
        let seen = &mut self.horde.hit_by[i][cd];
        let mut damage = damage;
        match by {
            HitBy::Weapon if !first => return false,
            HitBy::Weapon => {}
            HitBy::Shot(k) => {
                let bit = 1 << (k & 31);
                if first {
                    *seen = 0;
                } else if *seen & bit != 0 {
                    return false;
                } else {
                    damage *= SAME_TARGET;
                }
                *seen |= bit;
            }
            HitBy::Blow(k) => {
                if !first && *seen == k as u32 {
                    return false;
                }
                *seen = k as u32;
            }
        }
        if first || matches!(by, HitBy::Blow(_)) {
            self.horde.hit_cd[i][cd] = (interval / DT).round().clamp(1.0, 255.0) as u8;
        }
        // la chance ajoute des points de critique aux armes qui peuvent en faire
        let luck = ((self.player.stats.luck - 1.0) * self.content.rules.luck_crit).max(0.0);
        let chance = if crit.1 > 1.0 { crit.0 + luck } else { 0.0 };
        let is_crit = chance > 0.0 && self.rng.chance(chance);
        let dmg = if is_crit { damage * crit.1 } else { damage };
        if let Some(st) = status {
            // 1.5.1 : la carte de degats d'un champion vaut aussi pour la brulure de l'arme
            let up = self.weapons.get(slot).filter(|w| w.id == weapon).map_or(1.0, |w| 1.0 + w.boost.damage);
            // 1.5.5 : une arme affaiblie contre les boss (Baguette de feu) les brule aussi moins fort
            let up = if self.steadfast(i) { up * self.content.weapons.get(weapon as usize).map_or(1.0, |w| w.boss.min(1.0)) } else { up };
            let lit = if self.horde.burn[i] > 0.0 { self.horde.burn_dps[i] } else { 0.0 };
            self.apply_status(i, if let StatusDef::Burn { dps, time } = st { StatusDef::Burn { dps: dps * up, time } } else { st });
            if self.horde.burn_dps[i] > lit {
                self.horde.burn_by[i] = (self.player.slot, weapon);
            }
        }
        self.damage_enemy(i, dmg, is_crit, dir, knockback, weapon);
        true
    }

    /// Resiste au gel et a l'etourdissement comme un boss ; 1.5.2 : les mini-boss aussi (sinon figes jusqu'a 63 % du temps).
    pub(crate) fn steadfast(&self, i: usize) -> bool {
        self.content.enemies[self.horde.kind[i] as usize].boss || self.guest_of(i).is_some()
    }

    pub fn apply_status(&mut self, i: usize, st: StatusDef) {
        if self.guest_safe(i) {
            return;
        }
        let boss = self.steadfast(i);
        let resist = if boss {
            0.25
        } else if self.horde.elite[i] {
            0.6
        } else {
            1.0
        };
        let dur = self.player.stats.duration;
        match st {
            StatusDef::Burn { dps, time } => {
                // en cours : la plus forte reste ; terminee : la nouvelle remplace l'ancienne (la
                // force n'etait remise a zero que si la brulure finissait sur un pas de degats)
                let dps = dps * self.player.stats.might;
                let h = &mut self.horde;
                h.burn_dps[i] = if h.burn[i] > 0.0 { h.burn_dps[i].max(dps) } else { dps };
                h.burn[i] = h.burn[i].max(time * dur);
            }
            StatusDef::Freeze { time } => {
                if !self.can_control(i, boss, time * dur * resist) {
                    return;
                }
                if self.horde.freeze[i] <= 0.0 {
                    self.events.push(Event::Frozen { pos: self.horde.pos[i] });
                }
                self.horde.freeze[i] = self.horde.freeze[i].max(time * dur * resist);
            }
            StatusDef::Stun { time } => {
                if !self.can_control(i, boss, time * dur * resist) {
                    return;
                }
                self.horde.stun[i] = self.horde.stun[i].max(time * dur * resist);
            }
        }
    }

    /// 1.4.1 : immunite d'un boss au gel et a l'etourdissement apres chacun (s), et degats qu'il subit
    /// pendant un controle et en dehors : le controle devient une fenetre a saisir, pas une prison.
    pub const BOSS_CC_IMMUNE: f32 = 4.0;
    pub const BOSS_HELD_DAMAGE: f32 = 1.25;
    pub const BOSS_FREE_DAMAGE: f32 = 0.85;

    /// Un gel ou un etourdissement de `secs` peut-il prendre sur l'ennemi `i` ? Non pendant un controle ni
    /// pendant l'immunite qui le suit : fixe pour un boss, moitie du controle pour les autres (1.5.0 : sinon
    /// le Blizzard et le Seisme figeaient toute la horde en permanence).
    fn can_control(&mut self, i: usize, boss: bool, secs: f32) -> bool {
        // 1.5.1 : un controle nettement plus long passe : un etourdissement d'un dixieme de seconde (Jarre de Vaati) privait
        // l'Ether ou le Seisme de leur fenetre. Jamais deux fois : la barre monte avec lui
        if (self.horde.cc_lock[i] > 0.0 && secs < self.horde.cc_power[i] * 1.5) || self.guest_safe(i) {
            return false;
        }
        self.horde.cc_power[i] = secs;
        self.horde.cc_lock[i] = secs + if boss { Self::BOSS_CC_IMMUNE } else { secs * 0.5 };
        true
    }

    /// Inflige des degats ; la mort est traitee en fin de pas.
    pub fn damage_enemy(&mut self, i: usize, dmg: f32, crit: bool, dir: Vec2, knockback: f32, weapon: u16) {
        // 1.4.1 : sous terre, intouchable ; 1.5.2 : Kammy qui tombe ou s'en va aussi
        if self.horde.hp[i] <= 0.0 || self.horde.z[i] < 0.0 || self.guest_safe(i) {
            return;
        }
        let k = self.horde.kind[i];
        let def = &self.content.enemies[k as usize];
        // 1.5.2 : le mini-boss prend les coups comme un boss
        let boss = def.boss;
        let tough = boss || Some(k) == self.guest_kind;
        let dmg = if tough {
            dmg * if self.horde.held(i) { Self::BOSS_HELD_DAMAGE } else { Self::BOSS_FREE_DAMAGE }
        } else {
            dmg
        };
        let dmg = dmg * self.content.weapons.get(weapon as usize).map_or(1.0, |w| if tough { w.boss } else { 1.0 });
        let mass = if boss { def.mass * 8.0 } else { def.mass * if self.horde.elite[i] { 2.5 } else { 1.0 } };
        let before = self.horde.hp[i];
        self.horde.hp[i] = self.guest_floor(i, before - dmg);
        self.credit((self.player.slot, weapon), before - self.horde.hp[i].max(0.0));
        self.horde.hurt[i] = 0.0;
        self.horde.knock[i] += dir * knockback / mass;
        let pos = self.horde.pos[i];
        self.events.push(Event::EnemyHit { pos, kind: k, damage: dmg, crit, dir, weapon });
        if self.horde.hp[i] <= 0.0 {
            self.on_death(i, dir);
        } else {
            self.try_turn(i);
            self.try_split(i);
            self.try_daze(i);
        }
    }

    /// Vie retiree par l'arme `by` (joueur, arme) ; les degats sans arme (etoile, spores, caverne) ne comptent pour aucune.
    pub(crate) fn credit(&mut self, by: (u8, u16), hp: f32) {
        let n = self.content.weapons.len();
        if (by.1 as usize) < n {
            if let Some(d) = self.dealt.get_mut(by.0 as usize * n + by.1 as usize) {
                *d += hp.max(0.0) as f64;
            }
        }
    }

    /// Degats de chaque arme du joueur au premier plan, de la plus forte a la plus faible. Une arme fusionnee reprend ceux de
    /// l'arme d'origine ; une arme echangee garde les siens.
    pub fn damage_by_weapon(&self) -> Vec<(u16, f64)> {
        let c = &self.content;
        let n = c.weapons.len();
        let held = |id: u16| self.weapons.iter().any(|w| w.id == id);
        let mut out: Vec<(u16, f64)> = Vec::new();
        for (k, &d) in self.dealt.iter().skip(self.player.slot as usize * n).take(n).enumerate().filter(|(_, d)| **d > 0.0) {
            let fused = if held(k as u16) { None } else { c.weapons[k].recipes().filter_map(|e| c.weapon_index(&e.into)).find(|&i| held(i)) };
            let id = fused.unwrap_or(k as u16);
            match out.iter_mut().find(|o| o.0 == id) {
                Some(o) => o.1 += d,
                None => out.push((id, d)),
            }
        }
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// 1.5.2 : boss a la moitie de sa vie (`daze`, une fois) : etourdi, puis il repart de sa premiere action (Lanmola : il marche
    /// au lieu de replonger).
    fn try_daze(&mut self, i: usize) {
        let def = &self.content.enemies[self.horde.kind[i] as usize];
        let hands = def.split.as_ref().is_some_and(|s| s.guards());
        if def.daze > 0.0 && !hands && self.horde.hp[i] <= self.horde.max_hp[i] * 0.5 {
            self.daze(i, def.daze);
        }
    }

    /// Etourdit le boss `i`, une seule fois.
    fn daze(&mut self, i: usize, secs: f32) {
        let h = &mut self.horde;
        if self.dazed.contains(&h.uid[i]) {
            return;
        }
        self.dazed.push(h.uid[i]);
        (h.state[i], h.timer[i], h.step[i]) = (ST_MOVE, 0.0, 0);
        h.stun[i] = h.stun[i].max(secs);
        h.cc_lock[i] = h.cc_lock[i].max(secs + Self::BOSS_CC_IMMUNE);
        h.cc_power[i] = h.cc_power[i].max(secs);
        let pos = h.pos[i];
        self.events.push(Event::BossDazed { pos, secs });
    }

    /// 1.6.0 : boss sous le seuil de `turns` : il change de forme sur place ; ceux qui le gardaient tombent, d'autres arrivent.
    fn try_turn(&mut self, i: usize) {
        let Some((at, into)) = self.content.enemies[self.horde.kind[i] as usize].turns.clone() else { return };
        let Some(k) = self.content.enemy_index(&into).filter(|_| self.horde.hp[i] <= at * self.horde.max_hp[i]) else { return };
        let uid = self.horde.uid[i];
        self.drop_guards(uid, Vec2::Y);
        self.horde.alive[self.horde.kind[i] as usize] -= 1;
        self.horde.alive[k as usize] += 1;
        (self.horde.kind[i], self.horde.radius[i], self.horde.z[i]) = (k, self.content.enemies[k as usize].radius, 0.0);
        self.dazed.retain(|&u| u != uid);
        self.daze(i, 1.5);
        self.dazed.retain(|&u| u != uid);
        let pos = self.horde.pos[i];
        self.events.push(Event::BossTurned { pos, kind: k });
        if self.content.enemies[k as usize].split.as_ref().is_some_and(|s| s.guards()) {
            self.try_split(i);
        }
    }

    /// Ce qui etait sorti du boss `uid` tombe avec lui.
    fn drop_guards(&mut self, uid: u32, dir: Vec2) {
        let Some(at) = self.splits.iter().position(|s| s.0 == uid) else { return };
        for c in self.splits.remove(at).1 {
            if let Some(j) = (0..self.horde.len()).find(|&j| self.horde.uid[j] == c && self.horde.hp[j] > 0.0) {
                self.horde.hp[j] = 0.0;
                self.on_death(j, dir);
            }
        }
    }

    /// Boss que `i` garde (bras de Vaati) : sa place dans la horde, et le rang de `i` parmi ses gardes.
    pub fn owner(&self, i: usize) -> Option<(usize, usize)> {
        let uid = self.horde.uid[i];
        let (boss, rank) = self.splits.iter().find_map(|s| Some((s.0, s.1.iter().position(|&u| u == uid)?)))?;
        (0..self.horde.len()).find(|&j| self.horde.uid[j] == boss).map(|j| (j, rank))
    }

    /// 1.4.1 : boss sous le seuil de sa `SplitDef` (une fois) : ce qui sort de lui apparait autour.
    fn try_split(&mut self, i: usize) {
        let k = self.horde.kind[i];
        let Some(sp) = self.content.enemies[k as usize].split.clone() else { return };
        let uid = self.horde.uid[i];
        if self.horde.hp[i] > sp.at * self.horde.max_hp[i] || self.splits.iter().any(|s| s.0 == uid) {
            return;
        }
        let Some(e) = self.content.enemy_index(&sp.enemy) else { return };
        let other = sp.other.as_ref().and_then(|o| self.content.enemy_index(o));
        let pos = self.horde.pos[i];
        let hp = sp.hp * self.horde.max_hp[i];
        let a0 = if other.is_some() { std::f32::consts::PI } else { self.rng.f() * std::f32::consts::TAU };
        let far = if sp.orbit > 0.0 { sp.orbit } else if other.is_some() { HAND } else { 24.0 };
        let mut out = Vec::new();
        for j in 0..sp.count {
            let a = a0 + j as f32 / sp.count as f32 * std::f32::consts::TAU;
            let c = self.spawn_enemy(if j % 2 == 1 { other.unwrap_or(e) } else { e }, pos + Vec2::from_angle(a) * far);
            self.horde.hp[c] = hp;
            self.horde.max_hp[c] = hp;
            self.horde.power[c] = self.horde.power[i];
            out.push(self.horde.uid[c]);
        }
        self.splits.push((uid, out));
        if sp.at < 1.0 {
            self.events.push(Event::BossSplit { pos, kind: k });
        }
    }

    /// `uid` vient de tomber : si c'etait la derniere main d'un boss, il reste sonne.
    fn hand_down(&mut self, uid: u32) {
        let Some((boss, _)) = self.splits.iter().find(|s| s.1.contains(&uid) && !(0..self.horde.len()).any(|j| s.1.contains(&self.horde.uid[j]) && self.horde.hp[j] > 0.0)) else {
            return;
        };
        let Some(i) = (0..self.horde.len()).find(|&j| self.horde.uid[j] == *boss && self.horde.hp[j] > 0.0) else { return };
        let def = &self.content.enemies[self.horde.kind[i] as usize];
        if def.daze > 0.0 && def.split.as_ref().is_some_and(|s| s.guards()) {
            self.daze(i, def.daze);
        }
    }

    /// Boss `i` separe (sa tete, ses yeux sont sortis) ?
    pub fn has_split(&self, i: usize) -> bool {
        let uid = self.horde.uid[i];
        self.splits.iter().any(|s| s.0 == uid)
    }

    /// Mort d'un ennemi : butin, coffres, fin de boss, souffle de la Bob-omb.
    fn on_death(&mut self, i: usize, dir: Vec2) {
        let k = self.horde.kind[i];
        let pos = self.horde.pos[i];
        let boss = self.content.enemies[k as usize].boss;
        {
            let elite = self.horde.elite[i];
            self.events.push(Event::EnemyKilled { pos, kind: k, dir, elite, seed: self.horde.seed[i] });
            self.player.kills += 1;
            if self.combo_open() {
                self.player.combo += self.player.combo_tier as u32;
            }
            self.player.kill_t = 0.0;
            if !self.splits.is_empty() {
                self.hand_down(self.horde.uid[i]);
            }
            if boss {
                let uid = self.horde.uid[i];
                // ce qui etait sorti de lui meurt avec lui
                self.drop_guards(uid, dir);
                let last = self.final_uid == Some(uid);
                self.events.push(Event::BossDied { pos, kind: k, last });
                if self.boss_uid == Some(uid) {
                    self.boss_uid = None;
                    if let (Some(at), false) = (self.mid_at, last) {
                        self.mid_fight = self.mid_fight.or(Some(((self.time - at) * 100.0).round() / 100.0));
                    }
                }
                self.boss_defeated = true;
                if last {
                    // boss final : la diseuse de bonne aventure remplace le grand coffre ; elle se tient
                    // devant (plus bas a l'ecran), la porte s'ouvre derriere elle quelques secondes apres
                    self.final_uid = None;
                    // 1.5.0 : plus de voleur apres le boss final : il rend ce qu'il a pris
                    if let Some(th) = self.thief.as_mut() {
                        self.player.rupees += std::mem::take(&mut th.stolen);
                    }
                    self.final_down = Some(self.time);
                    self.spawning = false;
                    // coop : elle ne vient pas (menus de passage en solo seulement), donc pas d'annonce non plus
                    if !self.coop() {
                        self.add_npc(crate::npc::NpcKind::Fortune, pos + Vec2::new(0.0, 12.0));
                    }
                    self.portal_pending = Some((pos - Vec2::new(0.0, 30.0), Self::PORTAL_DELAY));
                } else {
                    self.pickups.spawn(PickupKind::BigChest, 0, pos, Vec2::ZERO, 120.0);
                    self.events.push(Event::ChestDropped { pos, big: true });
                }
                // pluie de rubis
                for _ in 0..12 {
                    let v = self.rng.dir() * self.rng.range(40.0, 110.0);
                    self.pickups.spawn(PickupKind::RupeeRed, 20, pos, v, self.rng.range(80.0, 140.0));
                }
                // Boss Rush : ses monstres meurent avec lui, puis on change de stage
                if !self.map.rush.is_empty() && self.boss_uid.is_none() {
                    self.spawning = false;
                    self.warp = (!last).then_some(Self::WARP_DELAY);
                    self.screen_clear(pos);
                }
            } else if self.is_champion(i) {
                self.encounter = None;
                let (a, b) = self.content.rules.encounter.every;
                self.encounter_t = self.rng.range(a, b);
                self.pending_rewards += 1;
                self.events.push(Event::EncounterWon { pos });
                for _ in 0..6 {
                    let v = self.rng.dir() * self.rng.range(40.0, 100.0);
                    self.pickups.spawn(PickupKind::RupeeBlue, 5, pos, v, self.rng.range(80.0, 130.0));
                }
            } else if elite {
                self.pickups.spawn(PickupKind::Chest, 0, pos, dir * 20.0, 110.0);
                self.events.push(Event::ChestDropped { pos, big: false });
                let xp = self.content.rules.elite_xp;
                self.pickups.spawn(PickupKind::rupee_for(xp), xp, pos, self.rng.dir() * 40.0, 90.0);
            } else if Some(k) == self.bomb_kind {
                self.drop_loot(k, pos, dir);
                self.screen_clear(pos);
            } else if Some(k) == self.thief_kind {
                self.drop_loot(k, pos, dir);
                self.thief_defeated(pos);
            } else if Some(k) == self.chomp_kind {
                self.chomp_defeated(pos);
            } else if Some(k) == self.hyu_kind {
                self.drop_loot(k, pos, dir);
                self.hyu_defeated(pos);
            } else if Some(k) == self.guest_kind {
                self.guest_defeated(pos);
            } else {
                self.drop_loot(k, pos, dir);
            }
        }
    }

    /// Ennemi de passage, annonce a l'ecran : voleur, Bob-omb, Chain Chomp, Hyu ou Kammy.
    pub fn is_visitor(&self, kind: u16) -> bool {
        [self.thief_kind, self.bomb_kind, self.chomp_kind, self.hyu_kind, self.guest_kind].contains(&Some(kind))
    }

    /// Ennemi a barre de vie : boss, champion (`elite`) ou visiteur.
    pub fn has_bar(&self, i: usize) -> bool {
        let k = self.horde.kind[i];
        self.content.enemies[k as usize].boss || self.horde.elite[i] || self.is_visitor(k)
    }

    /// Ennemis a barre de vie que le joueur a sous les yeux et peut blesser.
    pub(crate) fn bars_in_view(&self) -> Vec<usize> {
        let (h, pp) = (&self.horde, self.player.pos);
        let seen = |i: usize| (h.pos[i] - pp).abs().cmple(self.view_half + Vec2::splat(h.radius[i])).all();
        (0..h.len()).filter(|&i| h.hp[i] > 0.0 && h.z[i] >= 0.0 && self.has_bar(i) && seen(i)).collect()
    }

    /// Souffle de la Bob-omb : tous les ennemis visibles meurent (sauf les boss, champions et visiteurs) ; en coop, visibles
    /// par au moins un joueur debout.
    pub fn screen_clear(&mut self, at: Vec2) {
        // toute la carte, quel que soit l'ecran
        let lim = Vec2::splat(f32::MAX);
        let mut eyes: Vec<Vec2> = self.heroes().into_iter().filter(|h| h.2).map(|h| h.1).collect();
        if eyes.is_empty() {
            eyes.push(self.player.pos);
        }
        let mut count = 0;
        for j in 0..self.horde.len() {
            if self.horde.hp[j] <= 0.0 {
                continue;
            }
            let k = self.horde.kind[j];
            if self.content.enemies[k as usize].boss || self.is_visitor(k) || self.is_champion(j) {
                continue;
            }
            let e = self.horde.pos[j];
            if !eyes.iter().any(|&p| (e - p).x.abs() <= lim.x && (e - p).y.abs() <= lim.y) {
                continue;
            }
            self.horde.hp[j] = 0.0;
            let dir = (self.horde.pos[j] - at).normalize_or(Vec2::Y);
            self.on_death(j, dir);
            count += 1;
        }
        self.events.push(Event::ScreenClear { pos: at, count });
    }

    /// Medaillon (Fleche de glace) : gele tous les ennemis (les boss un instant seulement ; celle de Morshu les gele autant que les autres).
    fn medallion(&mut self, at: Vec2, gift: bool) {
        let lim = Vec2::splat(f32::MAX);
        let pp = self.player.pos;
        for j in 0..self.horde.len() {
            let d = (self.horde.pos[j] - pp).abs();
            if self.horde.hp[j] <= 0.0 || d.x > lim.x || d.y > lim.y {
                continue;
            }
            let boss = self.steadfast(j);
            let secs = if gift { Self::GIFT_TIME } else if boss { 1.5 } else { 6.0 };
            if self.can_control(j, boss, secs) {
                self.horde.freeze[j] = self.horde.freeze[j].max(secs);
            }
        }
        self.events.push(Event::Medallion { pos: at });
    }

    /// Decor cassable : touche par l'epee, les projectiles, les explosions, les orbites et le dash.
    /// Coups du joueur au premier plan qui cassent le decor : (epee, dash, projectiles), (armes en orbite
    /// et auras). Ordre du solo garde : premiers coups, explosions, puis orbites.
    fn hero_prop_hits(&self, hits: &mut PropHits) {
        let pp = self.player.pos;
        if let Some(sw) = self.player.swing {
            let d = Vec2::from_angle(sw.angle_at(sw.t));
            hits.0.push((pp + d * sw.radius * 0.6, sw.radius * 0.45));
        }
        if self.player.dashing() {
            hits.0.push((pp, self.player.radius + 4.0));
        }
        for p in &self.projectiles {
            if p.radius > 0.0 && p.z < 4.0 {
                hits.0.push((p.pos + Vec2::new(0.0, 6.0), p.radius));
            }
        }
        for slot in 0..self.weapons.len() {
            let w = self.weapons[slot];
            match self.content.weapons[w.id as usize].kind {
                WeaponKind::Orbit if w.active > 0.0 => {
                    for pt in w.orbit_points(pp, w.phase) {
                        hits.1.push((pt, (crate::upgrades::ORB_RADIUS + 1.0) * self.player.stats.area));
                    }
                }
                WeaponKind::Aura => hits.1.push((pp, w.stats.area * 0.8)),
                _ => {}
            }
        }
    }

    fn update_props(&mut self, (first, last): PropHits) {
        let mut hits = first;
        for e in &self.events[self.ev0..] {
            match *e {
                Event::Explosion { pos, radius, .. } | Event::Slam { pos, radius, .. } | Event::Pillar { pos, radius, .. } => {
                    hits.push((pos, radius))
                }
                _ => {}
            }
        }
        hits.extend(last);
        for (at, r) in hits {
            self.hit_props(at, r.min(120.0));
        }
    }

    /// Casse les elements cassables touches par un cercle.
    pub fn hit_props(&mut self, at: Vec2, r: f32) {
        use crate::props::{prop_at, CELL};
        let (x0, y0) = (((at.x - r - 8.0) / CELL).floor() as i32, ((at.y - r - 8.0) / CELL).floor() as i32);
        let (x1, y1) = (((at.x + r + 8.0) / CELL).floor() as i32, ((at.y + r + 8.0) / CELL).floor() as i32);
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if self.broken.contains(&(cx, cy)) {
                    continue;
                }
                let Some(p) = prop_at(&self.map.props, self.prop_seed, cx, cy) else { continue };
                let def = &self.map.props[p.kind as usize];
                if !def.breakable {
                    continue;
                }
                // le centre visuel est un peu au-dessus du pied
                let c = p.pos - Vec2::new(0.0, 4.0);
                if (c - at).length() > r + def.radius.max(6.0) {
                    continue;
                }
                self.broken.insert((cx, cy));
                self.events.push(Event::PropBroken { pos: p.pos, kind: p.kind });
                self.prop_drop(c);
            }
        }
    }

    /// Part la plus haute des objets speciaux dans le decor casse, quelle que soit la Chance.
    const SPECIAL_MAX: f32 = 0.25;

    /// Butin d'un element casse. 1.5.1 : la Chance multiplie le taux des objets speciaux (+100 % = deux fois plus) ;
    /// pour le reste, elle rend le « rien » plus rare.
    fn prop_drop(&mut self, pos: Vec2) {
        let luck = self.player.stats.luck.max(0.1);
        let weight = |d: DropDef, w: f32| if d == DropDef::Nothing { w / luck } else { w };
        let drops = self.content.rules.prop_drops.clone();
        let sum = |special: bool, f: &dyn Fn(DropDef, f32) -> f32| -> f32 { drops.iter().filter(|x| x.0.is_special() == special).map(|&(d, w)| f(d, w)).sum() };
        let rare = sum(true, &|_, w| w);
        let base = rare + sum(false, &|_, w| w);
        if base <= 0.0 {
            return;
        }
        // un seul tirage : sous `p`, un objet special ; au-dela, le reste de la table
        let p = (rare / base * luck).min(Self::SPECIAL_MAX);
        let r = self.rng.f();
        let special = r < p;
        let mut u = if special { r / p * rare } else { (r - p) / (1.0 - p) * sum(false, &weight) };
        let mut pick = DropDef::Nothing;
        for &(d, w) in drops.iter().filter(|x| x.0.is_special() == special) {
            let w = weight(d, w);
            if u < w {
                pick = d;
                break;
            }
            u -= w;
        }
        let (blue, red) = self.content.rules.prop_rupees;
        let pick = match pick {
            DropDef::RupeeBlue if self.time < blue => DropDef::RupeeGreen,
            DropDef::RupeeRed if self.time < red => DropDef::RupeeGreen,
            d => d,
        };
        let (kind, value) = match pick {
            DropDef::Nothing => return,
            DropDef::RupeeGreen => (PickupKind::RupeeGreen, 1),
            DropDef::RupeeBlue => (PickupKind::RupeeBlue, 5),
            DropDef::RupeeRed => (PickupKind::RupeeRed, 20),
            DropDef::Heart => (PickupKind::Heart, 0),
            DropDef::Magnet => (PickupKind::Magnet, 0),
            DropDef::Fairy => (PickupKind::Fairy, 0),
            DropDef::Medallion => (PickupKind::Medallion, 0),
            DropDef::Star => (PickupKind::Star, 0),
            DropDef::Hammer => (PickupKind::Hammer, 0),
            DropDef::Arrows => (PickupKind::Arrows, 0),
            DropDef::Shield => (PickupKind::Shield, 0),
            DropDef::Puff => (PickupKind::Puff, 0),
        };
        let v = self.rng.dir() * 14.0;
        self.pickups.spawn(kind, value, pos, v, 95.0);
    }

    fn drop_loot(&mut self, kind: u16, pos: Vec2, dir: Vec2) {
        let xp = self.content.enemies[kind as usize].xp;
        let rules = &self.content.rules;
        if self.rng.chance(rules.heart_drop) {
            let v = dir * 30.0 + self.rng.dir() * 15.0;
            self.pickups.spawn(PickupKind::Heart, 0, pos, v, 70.0);
        }
        if xp == 0 {
            return;
        }
        if self.pickups.len() as u32 >= rules.max_pickups {
            self.merge_far_rupee();
        }
        let v = dir * 25.0 + self.rng.dir() * 20.0;
        self.pickups.spawn(PickupKind::rupee_for(xp), xp, pos, v, self.rng.range(50.0, 80.0));
    }

    /// Trop d'objets au sol : le rubis le plus loin du joueur rejoint son plus proche voisin (rien n'est perdu, et les
    /// rubis pres du joueur restent).
    fn merge_far_rupee(&mut self) {
        let pp = self.player.pos;
        let pk = &mut self.pickups;
        let gap = |pk: &Pickups, i: usize, at: Vec2| (pk.pos[i] - at).length_squared();
        let rupees: Vec<usize> = (0..pk.len()).filter(|&i| pk.kind[i].is_rupee()).collect();
        let Some(&far) = rupees.iter().max_by(|&&a, &&b| gap(pk, a, pp).total_cmp(&gap(pk, b, pp))) else { return };
        let at = pk.pos[far];
        let Some(&to) = rupees.iter().filter(|&&i| i != far).min_by(|&&a, &&b| gap(pk, a, at).total_cmp(&gap(pk, b, at))) else { return };
        pk.value[to] += pk.value[far];
        pk.kind[to] = PickupKind::rupee_for(pk.value[to]);
        pk.remove(far);
    }

    /// 1.4.0 : armure en pourcentage, degats x K / (K + armure) : chaque point ajoute la meme part de vie
    /// effective (1/K) du debut a la fin de la partie (1 point : -6 % ; 5 : -25 % ; 15 : -50 %, jamais 100 %).
    /// Avant : un nombre fixe de points de degats en moins, beaucoup au debut, presque rien contre les gros coups.
    pub const ARMOR_K: f32 = 15.0;

    /// Repousse les ennemis autour de `at`, de moins en moins fort jusqu'a `radius`.
    fn push_back(&mut self, at: Vec2, radius: f32, force: f32) {
        for i in 0..self.horde.len() {
            let d = self.horde.pos[i] - at;
            let l = d.length();
            if l < radius && l > 0.01 {
                self.horde.knock[i] += d / l * force * (1.0 - l / radius);
            }
        }
    }

    /// Degats subis par le joueur (armure deduite).
    pub(crate) fn hurt_player(&mut self, dmg: f32) {
        let p = &mut self.player;
        if !p.alive || p.invuln > 0.0 || p.god || p.star > 0.0 {
            return;
        }
        // bouclier ramasse : le coup rebondit, l'attaquant recule
        if p.guard > 0.0 {
            p.invuln = 0.3;
            let pos = p.pos;
            self.push_back(pos, 60.0, 220.0);
            self.events.push(Event::Blocked { pos });
            return;
        }
        // armure negative (Sceau du hasard) : degats en plus, bornes a x2
        let dmg = (dmg * Self::ARMOR_K / (Self::ARMOR_K + p.stats.armor.max(-Self::ARMOR_K * 0.5))).max(1.0);
        p.hp = (p.hp - dmg).max(0.0);
        if p.hp <= 0.0 {
            p.falls += 1;
        }
        p.invuln = self.content.rules.hurt_iframes;
        p.hurt_t = 0.0;
        let pos = p.pos;
        let slot = p.slot;
        self.break_combo();
        self.events.push(Event::PlayerHurt { pos, damage: dmg, slot });
        // repousse les ennemis proches pour laisser respirer
        self.push_back(pos, 40.0, 160.0);
        self.fall();
    }

    /// 1.5.2 : degats d'un cercle de magie : petits et reguliers, sans l'invulnerabilite d'un coup (sinon y rester protegerait).
    pub(crate) fn sting_player(&mut self, dmg: f32) {
        let p = &mut self.player;
        if !p.alive || p.invuln > 0.0 || p.god || p.star > 0.0 || p.guard > 0.0 || p.shielded() {
            return;
        }
        let dmg = (dmg * Self::ARMOR_K / (Self::ARMOR_K + p.stats.armor.max(-Self::ARMOR_K * 0.5))).max(1.0);
        p.hp = (p.hp - dmg).max(0.0);
        if p.hp <= 0.0 {
            p.falls += 1;
        }
        let (pos, slot) = (p.pos, p.slot);
        self.break_combo();
        self.events.push(Event::Stung { pos, damage: dmg, slot });
        self.fall();
    }

    /// 1.6.1 : un coup recu vide la jauge ; ce qu'elle a deja rapporte reste.
    fn break_combo(&mut self) {
        let p = &mut self.player;
        if p.combo_t > 0.0 {
            self.events.push(Event::ComboLost { slot: p.slot });
        }
        (p.combo_t, p.combo_tier) = (0.0, 0);
    }

    /// 1.6.1 : le combo compte jusqu'au boss final, comme les ennemis vaincus (pas au Boss Rush, sans score).
    pub fn combo_open(&self) -> bool {
        self.final_at.is_none() && self.spawning && self.map.rush.is_empty()
    }

    /// 1.6.1 : jauge de combo du joueur au premier plan (`ComboDef`).
    fn update_combo(&mut self) {
        let open = self.combo_open();
        let c = &self.content.rules.combo;
        let p = &mut self.player;
        p.kill_t += DT;
        if !open || !p.alive {
            return;
        }
        if p.kill_t > c.every_at(self.time) {
            p.combo_t = (p.combo_t - DT * c.drain).max(0.0);
            // un palier tient jusqu'au repere d'en dessous
            let most = if p.combo_t <= 0.0 { 0 } else if p.combo_t <= c.half { 1 } else { 2 };
            p.combo_tier = p.combo_tier.min(most);
            return;
        }
        p.combo_t = (p.combo_t + DT).min(c.full);
        let tier = if p.combo_t >= c.full { 2 } else { (p.combo_t >= c.half) as u8 };
        if tier > p.combo_tier {
            p.combo_tier = tier;
            self.events.push(Event::Combo { slot: p.slot, tier });
        }
    }

    /// Le joueur n'a plus de vie : une fee en bouteille le releve, sinon il tombe.
    fn fall(&mut self) {
        let p = &mut self.player;
        let (pos, slot) = (p.pos, p.slot);
        if p.hp <= 0.0 && self.mods.revives > 0 {
            // fee en bouteille : Link se releve
            self.mods.revives -= 1;
            p.hp = p.max_hp * 0.5;
            p.invuln = 2.5;
            self.events.push(Event::Revived { pos, slot, fairy: true });
            for i in 0..self.horde.len() {
                let d = self.horde.pos[i] - pos;
                let l = d.length();
                if l < 90.0 && l > 0.01 {
                    self.horde.knock[i] += d / l * 420.0 * (1.0 - l / 90.0);
                }
            }
        } else if p.hp <= 0.0 {
            p.alive = false;
            p.swing = None;
            self.events.push(Event::PlayerDied { pos, slot });
        }
    }

    fn update_pickups(&mut self) {
        // joueurs : (place, position, aimant, debout) ; chaque objet va au plus proche (solo : le joueur)
        let mut heroes: Vec<(u8, Vec2, f32, bool)> = std::iter::once(&self.player)
            .chain(self.others.iter().map(|h| &h.player))
            .map(|p| (p.slot, p.pos, p.magnet, p.alive))
            .collect();
        heroes.sort_by_key(|h| h.0);
        let mut i = 0;
        while i < self.pickups.len() {
            let at = self.pickups.pos[i];
            let near = heroes
                .iter()
                .filter(|h| h.3)
                .min_by(|a, b| (a.1 - at).length_squared().total_cmp(&(b.1 - at).length_squared()))
                .or(heroes.first())
                .copied();
            let Some((slot, pp, magnet, alive)) = near else { break };
            let pk = &mut self.pickups;
            pk.age[i] += DT;
            // petit rebond
            if pk.z[i] > 0.0 || pk.vz[i] > 0.0 {
                pk.vz[i] -= 420.0 * DT;
                pk.z[i] += pk.vz[i] * DT;
                if pk.z[i] <= 0.0 {
                    pk.z[i] = 0.0;
                    pk.vz[i] = if pk.vz[i] < -50.0 { -pk.vz[i] * 0.35 } else { 0.0 };
                }
            }
            let d = pp - pk.pos[i];
            let dist = d.length();
            let chest = pk.kind[i].is_chest();
            if chest {
                pk.vel[i] *= 0.9;
                pk.pos[i] += pk.vel[i] * DT;
                if alive && dist < 12.0 && pk.age[i] > 0.4 {
                    let (kind, value, pos) = (pk.kind[i], pk.value[i], pk.pos[i]);
                    pk.remove(i);
                    self.front(slot);
                    self.collect(kind, value, pos);
                    continue;
                }
                i += 1;
                continue;
            }
            if alive && pk.pull[i] < 0.0 && dist < magnet && pk.age[i] > 0.25 {
                pk.pull[i] = 0.0;
            }
            if pk.pull[i] >= 0.0 {
                pk.pull[i] += DT;
                // 1.5.1 : hors de l'ecran, d'autant plus vite qu'il est loin (tout le stage arrive en 3 s au plus)
                let sp = (40.0 + pk.pull[i] * 520.0).max((dist - PULL_FAR) * 3.0);
                let dir = d / dist.max(0.001);
                // depart en arriere (anticipation), puis aspiration
                let back = if pk.pull[i] < 0.08 { -60.0 } else { 0.0 };
                pk.vel[i] = dir * (sp + back);
                if back == 0.0 && sp * DT >= dist {
                    pk.vel[i] = d / DT;
                }
            } else {
                pk.vel[i] *= 0.9;
            }
            pk.pos[i] += pk.vel[i] * DT;
            if alive && pk.pull[i] >= 0.0 && (pp - pk.pos[i]).length() < 6.0 {
                let (kind, value, pos) = (pk.kind[i], pk.value[i], pk.pos[i]);
                pk.remove(i);
                self.front(slot);
                self.collect(kind, value, pos);
                continue;
            }
            i += 1;
        }
        self.front(0);
    }

    /// Porte franchie : les rubis encore au sol ou en vol rejoignent les bourses, sans experience (la partie est finie).
    fn sweep_rupees(&mut self) {
        let pk = &mut self.pickups;
        let mut left = 0;
        for i in (0..pk.len()).rev().filter(|&i| pk.kind[i].is_rupee()).collect::<Vec<_>>() {
            left += pk.value[i];
            pk.remove(i);
        }
        self.player.rupees += left;
        for h in &mut self.others {
            h.player.rupees += left;
        }
    }

    /// Attire tous les rubis vers le joueur (fin de boss).
    pub fn vacuum(&mut self) {
        for i in 0..self.pickups.len() {
            if self.pickups.kind[i].is_rupee() && self.pickups.pull[i] < 0.0 {
                self.pickups.pull[i] = 0.0;
            }
        }
    }

    fn collect(&mut self, kind: PickupKind, value: u32, pos: Vec2) {
        self.take_up(kind, value, pos, false);
    }

    /// Duree d'un effet pris quand il lui reste `left` : `time`, `GIFT_TIME` s'il vient de Morshu (`gift`) ; il n'est jamais raccourci.
    fn hold(&mut self, kind: PickupKind, left: f32, time: f32, gift: bool) -> f32 {
        if gift {
            self.player.boost = Some(kind);
            return Self::GIFT_TIME.max(left);
        }
        if left > time {
            return left;
        }
        if self.player.boost == Some(kind) {
            self.player.boost = None;
        }
        time
    }

    /// Effet d'un objet au sol, ou donne par Morshu (`gift`).
    pub(crate) fn take_up(&mut self, kind: PickupKind, value: u32, pos: Vec2, gift: bool) {
        self.events.push(Event::Pickup { pos, kind, value });
        match kind {
            PickupKind::Heart => {
                let p = &mut self.player;
                p.hp = (p.hp + self.content.rules.heart_heal * self.mods.heal).min(p.max_hp);
            }
            PickupKind::Chest => self.pending_chests.push(false),
            PickupKind::BigChest => self.pending_chests.push(true),
            PickupKind::Magnet => {
                self.vacuum();
                if gift {
                    self.player.pull = self.hold(kind, 0.0, 0.0, true);
                }
            }
            // fee du decor : soin complet ; petite fee du Grand Envol (`value` > 0) : `value` pv
            PickupKind::Fairy => {
                let heal = value as f32 * self.mods.heal;
                let p = &mut self.player;
                p.hp = if value > 0 { (p.hp + heal).min(p.max_hp) } else { p.max_hp };
            }
            PickupKind::Medallion => self.medallion(pos, gift),
            PickupKind::Hammer => self.hammer_blow(gift),
            PickupKind::Arrows => {
                self.player.rapid = self.hold(kind, self.player.rapid, Self::POWER_TIME, gift);
                self.weapons.iter_mut().for_each(|w| w.cd *= 0.5);
                self.recompute_stats();
            }
            PickupKind::Shield => self.player.guard = self.hold(kind, self.player.guard, Self::POWER_TIME, gift),
            PickupKind::Puff => {
                let time = self.hold(kind, self.player.spores, Self::POWER_TIME, gift);
                self.open_spores(pos, time);
            }
            PickupKind::Star => {
                self.player.star = self.hold(kind, self.player.star, self.star_time(), gift);
                let slot = self.player.slot;
                self.events.push(Event::Star { pos, slot });
            }
            // coop : tous les joueurs en profitent, a la fin du pas (`share_xp`)
            _ if self.coop() => self.shared_xp += value,
            _ => self.gain_xp(value),
        }
    }

    pub(crate) fn gain_xp(&mut self, value: u32) {
        self.player.rupees += value;
        self.player.xp += value as f32 * self.mods.xp_rate * self.map.xp * self.player.stats.growth;
        while self.player.xp >= self.player.xp_next {
            self.player.xp -= self.player.xp_next;
            self.player.level += 1;
            self.player.xp_next = self.xp_for(self.player.level);
            self.pending_levels += 1;
            self.level_wave();
        }
    }

    /// Montee de niveau : onde qui repousse (sans blesser) et courte invulnerabilite.
    fn level_wave(&mut self) {
        let r = self.content.rules.clone();
        let p = &mut self.player;
        p.invuln = p.invuln.max(0.6);
        let pos = p.pos;
        self.events.push(Event::LevelUp { level: p.level, pos, slot: p.slot });
        let rad = r.levelup_wave_radius;
        for i in 0..self.horde.len() {
            let d = self.horde.pos[i] - pos;
            let l = d.length();
            if l < rad && l > 0.01 {
                let f = 1.0 - l / rad;
                let mass = self.content.enemies[self.horde.kind[i] as usize].mass;
                self.horde.knock[i] += d / l * r.levelup_wave_force * f / mass;
            }
        }
    }

    fn update_spawner(&mut self) {
        self.update_strength();
        let t = self.time - self.step_t0;
        // Master Quest : les vagues ont leur propre heure ; foules, elites et boss gardent l'heure du stage
        let clock = self.wave_clock();
        let more = self.strength.rate.max(1.0) * self.mods.quest.as_ref().map_or(1.0, |q| q.step());
        let max = self.map.max_enemies as usize;
        // pendant le boss, la horde se calme
        let calm = if self.boss_uid.is_some() { 0.35 } else { 1.0 };
        // 1.5.0 : en Difficile et en Heros, la horde grossit un peu plus chaque minute
        let flow = self.mods.spawn_rate * (1.0 + self.mods.spawn_ramp * if self.mods.quest.is_some() { clock } else { self.time } / 60.0) * self.content.rules.spawn_rate * self.strength.rate;
        for w in 0..self.map.waves.len() {
            let (from, to, rate, cap) = {
                let wv = &self.map.waves[w];
                (wv.from, wv.to, wv.rate, wv.cap)
            };
            let Some(kind) = self.wave_kind[w] else { continue };
            if clock < from || clock >= to {
                continue;
            }
            let cap = (cap as f32 * more) as u32;
            let u = ((clock - from) / (to - from).max(0.001)).clamp(0.0, 1.0);
            self.wave_acc[w] += (rate.0 + (rate.1 - rate.0) * u) * DT * calm * flow;
            while self.wave_acc[w] >= self.wave_pack[w] as f32 {
                let n = self.wave_pack[w];
                self.wave_acc[w] -= n as f32;
                self.wave_pack[w] = self.next_pack(kind);
                let center = self.spawn_center();
                let c = self.offscreen_from(center, Some(self.player.vel));
                for k in 0..n {
                    if self.horde.alive[kind as usize] < cap && self.horde.len() < max {
                        let p = self.pack_place(c, c - center, k);
                        self.spawn_enemy(kind, p);
                    }
                }
            }
        }
        if let Some(bk) = self.bomb_kind {
            self.bomb_t -= DT;
            if self.bomb_t <= 0.0 {
                let (a, b) = self.content.rules.bomb_every;
                self.bomb_t = self.rng.range(a, b);
                if self.horde.alive[bk as usize] == 0 && self.horde.len() < max {
                    let bias = Some(self.player.vel);
                    let p = self.offscreen_point(bias);
                    let i = self.spawn_enemy(bk, p);
                    self.toughen_encounter(i, 3.0);
                    self.events.push(Event::BombSpawned { pos: p });
                }
            }
        }
        for b in 0..self.map.bursts.len() {
            if self.bursts_done[b] || t < self.map.bursts[b].at {
                continue;
            }
            self.bursts_done[b] = true;
            let (enemy, count, pattern) = {
                let bd = &self.map.bursts[b];
                (bd.enemy.clone(), bd.count, bd.pattern)
            };
            if let Some(k) = self.content.enemy_index(&enemy) {
                let n = (count as f32 * flow).round() as u32;
                self.spawn_burst(k, n, pattern);
            }
        }
        for e in 0..self.map.elites.len() {
            if self.elites_done[e] || t < self.map.elites[e].at {
                continue;
            }
            self.elites_done[e] = true;
            let enemy = self.map.elites[e].enemy.clone();
            if let Some(k) = self.content.enemy_index(&enemy) {
                let p = self.offscreen_point(None);
                let i = self.spawn_enemy(k, p);
                let r = &self.content.rules;
                self.horde.elite[i] = true;
                self.horde.hp[i] *= r.elite_hp;
                self.horde.max_hp[i] = self.horde.hp[i];
                self.horde.power[i] = r.elite_damage * self.mods.enemy_damage * stage_damage(self.map.power) * self.strength.damage;
                self.events.push(Event::EliteSpawned { pos: p });
            }
        }
        if !self.boss_done {
            if let Some(b) = self.map.boss.clone() {
                if t >= b.at {
                    self.boss_done = true;
                    if let Some(k) = self.content.enemy_index(&b.enemy) {
                        let dir = if self.player.facing.length_squared() > 0.1 { self.player.facing } else { Vec2::Y };
                        let p = self.player.pos + dir * 150.0;
                        let i = self.spawn_boss(&b, k, p);
                        self.boss_uid = Some(self.horde.uid[i]);
                        self.mid_at = Some(self.time);
                        self.events.push(Event::BossSpawned { pos: p, kind: k, last: false });
                    }
                }
            }
        }
        if !self.final_done {
            if let Some(b) = self.map.final_boss.clone() {
                if t >= b.at {
                    self.final_done = true;
                    if let Some(k) = self.content.enemy_index(&b.enemy) {
                        let dir = if self.player.facing.length_squared() > 0.1 { self.player.facing } else { Vec2::Y };
                        let p = self.player.pos + dir * 160.0;
                        let i = self.spawn_boss(&b, k, p);
                        let uid = self.horde.uid[i];
                        self.boss_uid = Some(uid);
                        self.final_uid = Some(uid);
                        let kills = self.player.kills + self.others.iter().map(|h| h.player.kills).sum::<u32>();
                        self.final_at = Some((self.time, kills));
                        self.events.push(Event::BossSpawned { pos: p, kind: k, last: true });
                    }
                }
            }
        }
    }

    /// Visiteurs (Bob-omb, voleur, Chain Chomp, Hyu) : `times` fois la vie d'un ennemi ordinaire du stage (moyenne des
    /// vagues), avec la meme progression (temps, difficulte, puissance du stage).
    pub(crate) fn toughen_encounter(&mut self, i: usize, times: f32) {
        let base = self.content.enemies[self.horde.kind[i] as usize].hp;
        let hps: Vec<f32> = self.map.waves.iter().filter_map(|w| self.content.enemy_index(&w.enemy)).map(|k| self.content.enemies[k as usize].hp).collect();
        let mob = if hps.is_empty() { base } else { hps.iter().sum::<f32>() / hps.len() as f32 };
        self.horde.hp[i] *= times * mob / base.max(0.1);
        self.horde.max_hp[i] = self.horde.hp[i];
    }

    /// Les ennemis distances sont replaces devant le joueur (la pression reste constante).
    fn recycle_far(&mut self) {
        let lim = RECYCLE_HALF;
        let pp = self.player.pos;
        let heroes: Vec<(u8, Vec2)> = self.heroes().into_iter().map(|h| (h.0, h.1)).collect();
        // ecart au joueur le plus proche, axe par axe (solo : au joueur)
        let gap = |p: Vec2| heroes.iter().map(|h| (p - h.1).abs()).fold(Vec2::splat(f32::MAX), |m, d| if d.x.max(d.y) < m.x.max(m.y) { d } else { m });
        for i in 0..self.horde.len() {
            let d = gap(self.horde.pos[i]);
            if d.x > lim.x || d.y > lim.y {
                if self.content.enemies[self.horde.kind[i] as usize].boss || self.is_champion(i) || [self.thief_kind, self.hyu_kind, self.guest_kind].contains(&Some(self.horde.kind[i])) {
                    continue;
                }
                // 1.5.0 : ils reviennent aussi par petits groupes
                let r = self.recycled;
                let now = heroes.iter().find(|h| h.0 == r.slot).map(|h| h.1);
                if r.taken >= r.size || self.ticks > r.at + 60 || now.is_none() {
                    let center = self.spawn_center();
                    let off = self.offscreen_from(center, Some(self.player.vel)) - center;
                    let slot = heroes.iter().find(|h| h.1 == center).map_or(self.player.slot, |h| h.0);
                    let size = self.next_pack(self.horde.kind[i]);
                    self.recycled = Returning { slot, off, taken: 0, size, at: self.ticks };
                }
                let r = self.recycled;
                self.recycled.taken += 1;
                let from = heroes.iter().find(|h| h.0 == r.slot).map_or(pp, |h| h.1);
                let p = self.pack_place(from + r.off, r.off, r.taken);
                self.horde.pos[i] = p;
                self.horde.prev[i] = p;
                self.horde.knock[i] = Vec2::ZERO;
                self.horde.born[i] = self.ticks;
            }
        }
    }

    fn remove_dead(&mut self) {
        let mut i = 0;
        while i < self.horde.len() {
            if self.horde.hp[i] <= 0.0 {
                self.horde.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// Index du boss en vie.
    pub fn boss_index(&self) -> Option<usize> {
        let uid = self.boss_uid?;
        self.horde.uid.iter().position(|&u| u == uid)
    }
}

/// Part de la puissance d'un stage appliquee aux degats des ennemis ordinaires (la vie la prend entiere).
pub fn stage_damage(power: f32) -> f32 {
    1.0 + (power - 1.0) * 0.5
}
