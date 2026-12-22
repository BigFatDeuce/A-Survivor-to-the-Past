//! Le jeu : relie la simulation, le rendu, l'audio, les menus et le juice.
use crate::chars;
use crate::daily_intro;
use crate::content::{load_bindings, load_content, AudioConfig};
use crate::director::{Director, Moment};
use crate::fairy_tip;
use crate::ending;
use crate::offering;
use crate::gallery;
use crate::hub;
use crate::hud::{Hud, GOLD};
use crate::juice::{Juice, NumKind};
use crate::lang::{Lang, LANGS};
use crate::menus::{self, Nav, NavIn, Opt, OptAction, OptValues};
use crate::meta::Meta;
use crate::online::{self, CloudOp, CloudReply, Online, Status as NetStatus, Submission};
use crate::players;
use crate::profile::{self as profiles, Profile, ScoreRecord};
use crate::scores;
use crate::settings::Settings;
use crate::replay::{self, Act, LevelAct, Replay};
use crate::reward::{self, Reward};
use crate::{clipboard, controls, records, shop, storage};
use crate::stages;
use crate::title::{self, Links, TitleItem, TitleVis};
use crate::update::{self, Status as UpdateStatus, UpdateMode, Updater};
use crate::visuals::{Orient, Vis};
use crate::weather::{self, WeatherVis};
use engine::app::{Ctx, Frame, Game as GameTrait};
use engine::audio::AudioFilter;
use engine::draw::{rgb, with_alpha, Color, Params, WHITE};
use engine::gfx::{Aspect, Blend, DrawList, Space, VideoFilter};
use engine::input::{Bindings, Device, KeyCode};
use engine::Vec2;
use sim::arsenal::ProjKind;
use sim::defs::{Content, Pattern, WeaponKind};
use sim::horde::{FACE_DOWN, ST_WINDUP};
use sim::pickups::PickupKind;
use sim::rng::Rng;
use sim::upgrades::{ChestReward, Offer};
use sim::{Event, PlayerInput, World, DT};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

// Outil de developpement (--uicheck) : a part, il a acces aux champs prives du jeu.
mod coop_play;
mod npcs;
mod uicheck_screens;

#[derive(Clone, Debug)]
pub struct Options {
    /// Test de charge : nombre d'ennemis maintenus en permanence.
    pub bench: Option<u32>,
    /// Link invincible (essais : fin du jeu, boss).
    pub god: bool,
    /// Essais : PV des boss multiplies (`--boss-hp 0.3` : videos de boss plus courtes).
    pub boss_hp: Option<f32>,
    /// Essais : vagues de monstres multipliees (`--spawn 0.1` : le boss presque seul a l'ecran).
    pub spawn: Option<f32>,
    /// Essais : dessine les vraies zones de touche des armes (rouge) et les pieds des ennemis (jaune).
    pub hits: bool,
    /// Deplacement et choix automatiques (captures, essais).
    pub demo: bool,
    /// Bande-annonce : le pilote automatique lisse sa direction (pas d'allers-retours a chaque image).
    pub cinematic: bool,
    pub seed: u64,
    /// `--seed` donne : la graine reste la meme a chaque partie (essais).
    pub seed_fixed: bool,
    pub map: String,
    pub character: String,
    /// Essais : couleur du personnage (indice dans `skins`), sans toucher au profil.
    pub skin: Option<usize>,
    /// Commencer la partie a cet instant (s) : essais de fin de partie, du boss.
    pub start_time: f32,
    /// Armes et objets donnes au depart (essais) : identifiants de `weapons.ron` / `passives.ron`.
    pub give: Vec<String>,
    /// Ouvrir un ecran des le depart (captures) : title, about, pause, options, gameover.
    pub menu: Option<String>,
    /// Langue imposee pour cette session (non enregistree).
    pub lang: Option<String>,
    /// Lancer directement une partie (sans ecran titre).
    pub play: bool,
    /// Verifier les placements de l'interface puis quitter.
    pub uicheck: bool,
    /// Mises a jour lues dans un dossier local (essais) au lieu de GitHub.
    pub update_source: Option<std::path::PathBuf>,
    /// Filtre video impose pour cette session (essais, non enregistre).
    pub video: Option<VideoFilter>,
    /// Session pilotee par un script (`--seconds`, captures) : la fermeture n'enregistre pas la partie.
    pub scripted: bool,
    /// Essai des replays : partie (demo comprise) enregistree dans ce fichier jusqu'a ce pas, puis fermeture.
    pub replay_out: Option<(std::path::PathBuf, u64)>,
    /// Essai des replays : ce fichier rejoue des le lancement, au plus vite, puis fermeture.
    pub replay_in: Option<std::path::PathBuf>,
    /// 1.4.1 : `--verify` : `replay_in` rejoue sans fenetre, sans saut, puis ecrit son bilan (JSON) et ferme.
    pub verify: bool,
    /// `--rules <difficulte> <sceaux,...>` : ceux de l'envoi, pour les replays qui ne les gardent pas (1.4.0).
    pub verify_rules: Option<(usize, Vec<String>)>,
}

/// Niveaux de zoom en partie : la vue la plus large (celle d'avant la 0.8) puis deux plus proches.
pub const ZOOMS: [f32; 4] = [1.0, 1.25, 1.5, 1.75];

/// Demi-vue de la simulation (apparitions juste hors de cette vue, Boo, champions, oiseaux...) : celle de
/// l'ecran de reference 640x360 au zoom le plus large, la meme sur tous les ecrans (1.2.3 : classements
/// equitables entre PC, telephone et ecran large ; avant, la taille de l'ecran du joueur). Sur un ecran
/// plus large, les monstres apparaissent parfois a l'image : fondu d'apparition (`ENEMY_FADE`).
pub const SIM_HALF: Vec2 = Vec2::new(320.0, 180.0);
/// Fondu d'apparition d'un ennemi (pas de la simulation, 0,3 s).
const ENEMY_FADE: f32 = 18.0;
/// Trinexx entier (queue, carapace, cous, pattes) a l'echelle 1, et ecart de son ancrage au bas des pattes
/// (fenetre d'achat de sa figurine).
const TRINEXX_SIZE: f32 = 124.0;
const TRINEXX_FEET: f32 = -14.0;
/// Duree de l'ecran de resurrection (la partie est en pause pendant ce temps, hors coop).
const REVIVE_FX: f32 = 2.0;
/// 1.3.1 : duree (s reelles) de l'animation d'un champion vaincu avant son menu (ralenti `Moment::Reward`).
const REWARD_FX: f32 = 0.8;
/// Pas de simulation (pendant le ralenti) avant le menu du champion : environ `REWARD_FX` en temps reel.
const REWARD_TICKS: u64 = 17;

/// Points de reprise de la partie en cours (profil enregistre comme si elle etait abandonnee) la ou
/// le jeu peut etre ferme sans prevenir : navigateur, Android.
/// Replay : pas joues par image pendant un saut (30 s = 1800 pas, en quelques images).
const SEEK_STEPS: usize = 300;
/// Replay : un ecran de choix reste visible ce temps avant le choix enregistre.
const WATCH_MENU: f32 = 0.45;
/// 1.4.1 : pas de temps des ecrans et animations pendant un saut dans un replay (s) : tout finit dans l'image.
const SEEK_DT: f32 = 60.0;

const RUN_CHECKPOINTS: bool = cfg!(any(target_arch = "wasm32", target_os = "android"));

enum State {
    /// Ecran titre (hors partie).
    Title { sel: usize },
    /// Ecran « A propos » ; `toast` = confirmation d'ouverture d'un lien.
    About { sel: usize, toast: f32 },
    /// 1.2.1 : Nouveautes de chaque version ; `scroll` : premiere ligne visible.
    Changelog { scroll: usize },
    Playing,
    Paused { sel: usize },
    /// 1.4.1 : « vraiment quitter ? » avant Recommencer (`item` 2) ou Ecran titre (3) ; `sel` 0 : non.
    QuitAsk { item: usize, sel: usize },
    /// Options, ouvertes depuis l'ecran titre ou depuis la pause.
    Options { sel: usize, from_title: bool },
    LevelUp { offers: Vec<Offer>, sel: usize, t: f32 },
    Chest { reward: ChestReward, big: bool, t: f32 },
    /// Fin de partie : personnages et armes debloques, montres l'un apres l'autre, puis `next`.
    Unlocks { items: Vec<menus::Unlock>, t: f32, next: menus::AfterUnlock },
    /// Discours de la fee (page, temps de la page, question « passer ? ») : sur l'ecran titre, ou en
    /// partie pour les bases du jeu (`Talk::Intro`).
    Fairy { talk: fairy_tip::Talk, page: usize, t: f32, ask: Option<usize> },
    /// Plusieurs armes pretes pour le meme objet partenaire : le joueur choisit celle qui evolue.
    EvoChoice { options: Vec<(usize, u16)>, big: bool, sel: usize, t: f32 },
    /// Champion errant vaincu : recompense au choix.
    Reward { offers: Vec<Reward>, sel: usize, t: f32 },
    /// Diseuse de bonne aventure (0.6.3, apres le boss final) : jeux de hasard, partie en pause.
    Fortune { phase: crate::fortune::Phase, sel: usize, t: f32 },
    /// Sorciere (0.6.3) : potions de `Game::witch_offer` a acheter, ou rien.
    Witch { sel: usize, t: f32 },
    Dying(f32),
    Dead { t: f32, sel: usize },
    /// Ganon vaincu une premiere fois : mort epique (partie figee), `pos` : Ganon (monde).
    GanonDeath { t: f32, pos: Vec2 },
    /// Generique de fin (portail franchi apres la premiere victoire sur Ganon).
    /// `wait` : temps passe au bout du rouleau (il faut un nouvel appui pour continuer).
    Credits { t: f32, scroll: f32, wait: f32 },
    /// 1.1.5 : offrande a la Grande Fee pour un cadre dore (`tier` 1 a 5) ; `before` : rubis rouges avant
    /// l'achat, `price` : son prix ; `sel` : ligne de la boutique au retour.
    Offering { tier: u32, t: f32, before: u64, price: u64, sel: usize },
    /// 1.3.0 : roulette du Sceau du hasard avant une partie (`chance_roll`) ; `t` : temps depuis le debut du
    /// tour en cours, `sel` : bouton (chance_roll::PLAY, SPIN, BACK).
    Chance { t: f32, sel: usize },
    /// 1.3.0 : arrivee du heros en debut de partie, puis `after_arrival`
    Arrival { t: f32 },
    /// 1.3.0 : marchand d'armes (grille de six armes) ; `warn` : message « pas assez de rubis »
    Merchant { sel: usize, t: f32, warn: f32 },
    /// 1.3.0 : echange d'arme (jet de l'ancienne, lancer de la nouvelle), puis la partie reprend
    Swap { t: f32, slot: usize, old: u16, new: u16 },
    /// Choix du personnage, puis du stage (sur le decor du titre).
    /// `page` : univers (chars::GROUPS) ; `sel` : rang dans la page (n : Retour, n + 1 : univers).
    CharSelect { page: usize, sel: usize },
    /// Achat d'une couleur depuis le choix du personnage : question « Tu la prends ? » (0 = Non).
    SkinBuy { page: usize, sel: usize, skin: usize, ans: usize },
    StageSelect { sel: usize },
    /// Porte franchie : stage gagne.
    Victory { t: f32, sel: usize },
    /// Defi du jour : resume des regles (partie prete, figee) avant le depart.
    /// `sel` : relique dont le detail s'affiche, `held` : depuis quand (elles defilent seules).
    DailyIntro { t: f32, sel: usize, held: f32 },
    /// Sceau du hasard porte : son tirage tourne et s'affiche avant le depart (partie prete, figee).
    ChanceReveal { t: f32 },
    /// Boutique (Kakariko, Grande Fee, reliques, defis).
    Shop { tab: usize, sel: usize },
    /// Preparatifs (0.8), entre le choix du stage et la partie : ligne 0 = « Partir ! », puis les
    /// onglets Reliques et Defis (`shop::PREP`).
    Prep { tab: usize, sel: usize },
    /// Profil (bestiaire, armurerie, statistiques, sauvegarde) ; `armed` : import a confirmer.
    Records { tab: usize, sel: usize, armed: bool },
    /// Commandes (depuis les options) ; `wait` : action en attente d'une touche et temps restant.
    Controls { tab: usize, sel: usize, wait: Option<(usize, f32)>, from_title: bool },
    /// Joueurs (5 emplacements) ; `armed` : suppression du joueur actif a confirmer.
    Players { sel: usize, armed: bool },
    /// Saisie d'un nom (nouveau joueur, renommage, code de salle ou de liaison).
    NameEntry { purpose: NamePurpose, text: String, sel: usize },
    /// Choix du portrait ; `setup` : creation du profil au premier lancement (rien d'enregistre avant).
    /// `from_title` (1.4.2) : ouvert depuis le portrait de l'ecran titre, on y revient.
    Avatars { sel: usize, setup: bool, from_title: bool },
    /// Galerie (salle dans `Game::gallery`) ; `wing` : ligne de l'onglet au retour ; `from_title` : ouverte
    /// depuis l'ecran titre (retour au titre).
    Gallery { wing: usize, from_title: bool },
    /// Coop en ligne : creer ou rejoindre une salle.
    Coop { sel: usize },
    /// Salon de la coop (salle dans `Game::coop`).
    Lobby { sel: usize },
    /// Classements : onglet, ligne, stage choisi, version choisie (vide : la plus recente).
    /// `players` : 1 (solo) ou 2 a 4 (classement de la coop).
    Scores { tab: usize, sel: usize, stage: usize, players: usize },
}

/// Ce que valide la saisie d'un nom.
enum NamePurpose {
    /// Nouveau joueur dans cet emplacement.
    Create(usize),
    Rename,
    /// Premier lancement : nom du joueur, puis son portrait (obligatoires).
    Setup,
    /// Publication d'une partie ; retour a la ligne `sel` du stage `stage`.
    /// Code d'une salle de coop a rejoindre.
    Room,
    /// Code de liaison d'une sauvegarde en ligne (remplace le joueur actif).
    Link,
    /// Recherche d'un personnage ou d'un article ; retour a l'ecran d'origine.
    Search(SearchIn),
}

#[derive(Clone, Copy)]
enum SearchIn {
    Chars { page: usize, sel: usize },
    Shop { tab: usize, sel: usize },
}

/// Longueur imposee d'un code a saisir (salle de coop, liaison), None pour un nom.
fn code_len(p: &NamePurpose) -> Option<usize> {
    match p {
        NamePurpose::Room => Some(crate::coop::CODE_LEN),
        NamePurpose::Link => Some(6),
        _ => None,
    }
}

impl State {
    /// Etats ou le jeu est fige (menus).
    fn frozen(&self) -> bool {
        !matches!(self, State::Playing | State::Dying(_))
    }

    /// Ecrans hors partie (le decor du titre remplace le monde).
    fn in_title(&self) -> bool {
        matches!(
            self,
            State::Title { .. }
                | State::About { .. }
                | State::Changelog { .. }
                | State::CharSelect { .. }
                | State::SkinBuy { .. }
                | State::StageSelect { .. }
                | State::Shop { .. }
                | State::Prep { .. }
                | State::Records { .. }
                | State::Players { .. }
                | State::NameEntry { .. }
                | State::Avatars { .. }
                | State::Gallery { .. }
                | State::Coop { .. }
                | State::Lobby { .. }
                | State::Scores { .. }
                | State::Controls { from_title: true, .. }
                | State::Options { from_title: true, .. }
                | State::Fairy { talk: fairy_tip::Talk::Shop | fairy_tip::Talk::Victory | fairy_tip::Talk::Daily | fairy_tip::Talk::Keg | fairy_tip::Talk::Roamer, .. }
        )
    }
}

/// Coop : regles de l'hote pour toute la partie (difficulte, multiplicateurs de la banque et du score,
/// poids de vie des ennemis).
#[derive(Clone, Copy)]
pub(super) struct CoopRules {
    pub difficulty: usize,
    pub bank: f32,
    pub score: f32,
    pub kw: f32,
    /// 1.4.1 : Sceaux de Ganon de l'hote (points des boss et de la victoire en Heros).
    pub seals: u8,
}

/// Defi du jour en cours (1.1.1) : son jour et les regles communes a tous (profil neuf, sans amelioration
/// permanente : Heros, le Sceau et les reliques du jour).
pub(super) struct DailyRun {
    pub day: u32,
    pub rules: Profile,
}

/// Cocotte qui suit un joueur (affichage seulement).
#[derive(Clone, Copy)]
struct Cucco {
    pos: Vec2,
    flip: bool,
    moving: bool,
    flying: bool,
    t: f32,
}

pub struct Game {
    opts: Options,
    content: Content,
    audio_cfg: AudioConfig,
    world: World,
    vis: Vis,
    juice: Juice,
    hud: Hud,
    director: Director,
    state: State,
    settings: Settings,
    /// Touches d'origine (`data/input.ron`), base de l'ecran Commandes.
    base_bindings: Bindings,
    bindings: Bindings,
    lang: Lang,
    lang_names: Vec<String>,
    nav: Nav,
    cam: Option<Vec2>,
    frame_dt: f32,
    debug: bool,
    rupee_chain: u32,
    rupee_chain_t: f32,
    /// Etoile du joueur local : effets en cours (jingle, musique baissee) et teinte de l'arc-en-ciel.
    star_fx: bool,
    star_hue: f32,
    /// Cocotte (objet passif) qui suit chaque joueur qui la possede (0 = joueur local, puis les allies).
    cucco: Vec<Option<Cucco>>,
    low_hp_t: f32,
    ghost_t: f32,
    /// Petits nuages de poussiere sous les pas.
    dust_t: f32,
    rng: Rng,
    sort: Vec<(u32, u32)>,
    bench_angle: f32,
    /// Direction lissee du pilote automatique (`opts.cinematic`).
    demo_mv: Vec2,
    /// coop : dash / bascule appuyes pendant une attente du reseau, joues au prochain pas (une seule fois)
    coop_press: (bool, bool),
    report_t: f32,
    events: Vec<Event>,
    /// Coups des armes de zone pendant le pas (pour les « gros impacts »).
    tick_area_hits: u32,
    mass_fx_cd: f32,
    /// Ignore les appuis (dash, bascule) juste apres la fermeture d'un menu.
    suppress: bool,
    /// Commandes tactiles en partie.
    touch: crate::touch::Touch,
    /// Tout est au maximum : bonus de niveau choisi une fois (Fee ou Rubis), repris ensuite sans ecran ;
    /// se change dans le menu Pause. Remis a zero a chaque partie.
    fallback: Option<Offer>,
    /// Couleur regardee dans le choix du personnage (personnage, indice) : peut ne pas etre achetee.
    skin_browse: Option<(String, usize)>,
    /// Zoom du monde (glisse vers `ZOOMS[settings.zoom]`), puis celui affiche : arrondi pour que les
    /// tuiles de 16 pixels tombent sur des pixels entiers de l'ecran (pas de jointures pendant le glissement).
    zoom: f32,
    view_zoom: f32,
    /// Reste de molette pour le zoom (pave tactile : fractions de cran).
    zoom_wheel: f32,
    boss_music: bool,
    /// Ganon vaincu pour la premiere fois dans cette partie : generique au portail.
    ending_run: bool,
    /// Generique vu : la fee felicite le joueur au retour sur l'ecran titre.
    congrats: bool,
    /// Generique mis en page, et l'ordre des personnages du defile.
    credits: Option<(ending::Credits, Vec<String>)>,
    /// Generique relance depuis l'ecran A propos (retour a cet ecran a la fin).
    credits_replay: bool,
    /// Cadre dore qui vient d'etre achete : (palier, rubis avant, prix), scene a lancer.
    offering_next: Option<(u32, u64, u64)>,
    /// 1.3.0 : roulette du Sceau du hasard en cours (relances, tirages sortis).
    chance_roll: Option<crate::chance_roll::Roll>,
    /// ecran qui suit l'arrivee (roulette, tirage, fee, ou la partie)
    after_arrival: Option<State>,
    title_vis: TitleVis,
    links: Links,
    /// Temps des animations de l'ecran titre (s).
    menu_t: f32,
    /// --uicheck en cours : pas de curseur de souris
    hide_cursor: bool,
    /// 1.2.3 : personnage montre dans l'ecran des personnages (page, choix) et l'instant ou on y est arrive.
    char_turn: (usize, usize, f32),
    /// 1.3.0 : onglet Palmares : Legendes d'Hyrule (records des stages) plutot que le Defi du jour.
    updater: Updater,
    /// Telechargement automatique deja lance.
    update_started: bool,
    /// Dernier eclair de l'ecran titre dont le tonnerre a ete joue.
    thunder: Option<u32>,
    weather_vis: WeatherVis,
    /// Decor visible (rempli a chaque image).
    prop_buf: Vec<sim::props::Prop>,
    /// Progression entre les parties.
    profile: Profile,
    /// Stages proposes, dans l'ordre.
    stage_ids: Vec<String>,
    /// 1.4.1 : onglet Monde : classement d'un stage ouvert (sinon la grille des stages), premiere ligne visible.
    world_open: bool,
    world_top: usize,
    /// Partie en cours pas encore comptee dans le profil.
    run_open: bool,
    /// Ennemis vaincus par type pendant la partie (bestiaire).
    run_kills: Vec<u32>,
    run_bosses: u32,
    run_elites: u32,
    run_chests: u32,
    /// Bilan de la derniere victoire : rubis mis en banque, stage debloque.
    last_banked: u64,
    /// 1.4.0 : personnage recherche capture par cette victoire (scene du tampon avant l'ecran de victoire)
    caught: Option<String>,
    last_unlocked: Option<String>,
    /// Reliques gagnees par la derniere victoire (stage et rencontres).
    last_relics: Vec<String>,
    /// Reliques de rencontre choisies pendant la partie (gardees si elle est gagnee).
    run_relics: Vec<String>,
    /// Personnages debloques par la derniere partie.
    last_chars: Vec<String>,
    /// Armes debloquees pendant la partie en cours (mini-boss vaincus pour la premiere fois).
    run_new_weapons: Vec<u16>,
    /// 0.6.3 : potions de la sorciere en visite, jeux deja faits chez la diseuse (coffres, quitte ou
    /// double), multiplicateur de banque du quitte ou double, PNJ touche (menu a ouvrir) et potion
    /// bue (couleur, instant en temps reel).
    witch_offer: Vec<crate::witch::Potion>,
    /// 1.3.0 : armes du marchand (tirees quand on lui parle)
    merchant_offer: Vec<u16>,
    fortune_played: [bool; 2],
    run_bank_mult: f32,
    npc_met: Option<sim::npc::NpcKind>,
    drink: Option<(usize, f64)>,
    /// Navigateur : prochain enregistrement de la partie en cours (temps reel) et focus precedent.
    checkpoint_at: f64,
    /// Sauvegarde de la partie en cours (navigateur, Android) : rien n'est envoye, le replay continue.
    checkpointing: bool,
    was_focused: bool,
    /// Deblocages a montrer apres la partie (rempli a la fin d'une partie).
    pending_unlocks: Vec<menus::Unlock>,
    meta: Meta,
    /// Message de la boutique / du profil et son temps restant (s).
    hub_toast: (String, f32),
    /// Bestiaire : fiche ouverte (ennemi, instant d'ouverture en temps reel), et instant du dernier
    /// achat de figurine (eclat dore).
    beast: Option<(usize, f64)>,
    trinexx: crate::trinexx::Pose,
    /// shortcut: un seul etat pour tous les boss montes (un boss a la fois en jeu), a dedoubler si deux coexistent.
    boss_parts: crate::bossvis::State,
    beast_bought: f64,
    /// Achat de la figurine de la fiche ouverte : question posee (reponse choisie, 0 = non).
    fig_ask: Option<usize>,
    /// Ecran de resurrection : (temps ecoule, fee ou allie, texte) ; voir `draw_revive`.
    revive_fx: Option<(f32, bool, String)>,
    /// 1.3.1 : champion vaincu (position du cadavre, temps reel ecoule) : ralenti, lumiere, puis le menu
    reward_fx: Option<(Vec2, f32, u64)>,
    /// 1.3.1 : tirage du marchand propre a chaque partie (la graine de la partie solo ne change pas)
    merchant_salt: u64,
    /// 1.4.0 : potions de la sorciere tirees de la graine et du numero de sa visite (defi du jour : les memes
    /// pour tous, quels que soient les coffres ouverts avant).
    witch_visits: u64,
    /// Demi-taille visible des sprites de tirs ennemis (zone de contact, voir `World::shot_hit`).
    shot_hit: Vec<f32>,
    /// Classement en ligne (requetes en arriere-plan).
    online: Online,
    /// Sauvegarde en ligne : code de liaison affiche (et sa fin de validite), emplacement deja relu
    /// depuis le serveur, sauvegarde visee par la derniere requete, prochain essai apres un echec.
    cloud_code: Option<(String, f64)>,
    cloud_checked: Option<usize>,
    cloud_id: String,
    cloud_retry: f64,
    /// Profil envoye a la sauvegarde en ligne (code, rubis) : `dirty` reste si le profil a change depuis
    cloud_sent: Option<(String, u64)>,
    /// Score de la derniere partie et record du stage battu.
    last_score: Option<(u64, bool)>,
    /// Detail du dernier score (bilan de fin de partie).
    last_parts: Option<profiles::ScoreParts>,
    /// Les 5 emplacements de joueurs (relus a l'ouverture des ecrans Joueurs et Classements).
    slots: Vec<Option<Profile>>,
    /// Partie en cours de publication (stage, partie).
    publishing: Option<(String, ScoreRecord)>,
    /// Victoire a publier d'office (stage, partie, pseudo), envoyee des que le reseau est libre.
    auto_publish: Option<(String, ScoreRecord, String)>,
    /// Juke-box : derniere musique ecoutee en extrait (ligne, debut en temps reel) ; un second appui
    /// sur la meme ligne l'achete. `jukebox_playing` : l'extrait passe encore.
    jukebox_try: Option<(usize, f64)>,
    jukebox_playing: bool,
    /// Collection : fiche ouverte (onglet armes / fusions / objets, element, instant d'ouverture).
    card: Option<(usize, usize, f64)>,
    /// Salle de la galerie (ouverte depuis la Collection).
    gallery: Option<gallery::Room>,
    /// Coop en ligne : salle rejointe (salon ou partie).
    coop: Option<crate::coop::Session>,
    /// Personnage et preparatifs choisis dans le salon.
    coop_ready: bool,
    /// Partie de coop : difficulte de l'hote et multiplicateur de banque (au lieu de ceux du joueur).
    coop_rules: Option<CoopRules>,
    /// 1.4.1 : Sceaux de l'hote en coop (score envoye : le serveur recompte les points des boss).
    coop_seals: Vec<String>,
    /// Defi du jour en cours (None : partie normale).
    daily: Option<DailyRun>,
    /// Message de l'ecran titre (recompenses du defi du jour, place du jour) et son temps restant.
    title_note: (String, f32),
    /// 1.3.3 : recompenses du defi du jour au centre de l'ecran titre, et l'instant de leur arrivee.
    daily_party: Option<(crate::dailyparty::Party, f64)>,
    /// Renommage en ligne : secondes avant le prochain essai (infini : reponse attendue, ou nom deja
    /// pris), nom et anciennes cles envoyes.
    rename_wait: f32,
    rename_name: String,
    rename_old: Vec<String>,
    /// Recompenses du defi du jour deja demandees depuis le lancement.
    daily_claimed: bool,
    /// Relances utilisees sur l'ecran de niveau en cours (envoyees avec le choix).
    coop_rerolls: u32,
    /// Allies : visuels (par heros) et noms.
    others_vis: Vec<crate::visuals::CharVis>,
    coop_names: Vec<String>,
    /// Coop : personnages des heros, separes par des virgules (score de l'equipe).
    coop_chars: String,
    /// Pendant le dessin, `world.projectiles` contient ceux du joueur local puis ceux de chaque allie : fin
    /// de chaque groupe (joueur local, puis allies dans l'ordre de `world.others`).
    proj_ends: Vec<usize>,
    /// Choix du personnage : premiere ligne visible de la grille ; personnage valide, choix de sa couleur.
    char_top: usize,
    /// Recherche en cours dans le choix du personnage / la Boutique (vide : aucune).
    char_query: String,
    shop_query: String,
    /// 1.3.3 : Boutique, Personnages et Garde-robe : seulement ce qui n'est pas encore achete.
    shop_unowned: bool,
    char_lock: bool,
    /// 1.2.1 : onglet du panneau du titre (0 defi du jour, 1 records du monde) et dernier rafraichissement.
    title_panel: usize,
    /// 1.2.2 : empreinte des lignes du panneau du titre et instant ou elles ont change (leur animation d'arrivee).
    panel_anim: (u64, f64),
    title_fetch: f64,
    /// Fenetre d'une partie ouverte depuis les Classements (1.2.1) et sa ligne.
    build_view: Option<(crate::buildview::BuildView, usize)>,
    /// Partie solo enregistree (replay) et sa derniere taille d'ecran.
    rec: Option<Replay>,
    rec_view: Vec2,
    /// Tirages de la partie faits hors simulation (recompenses, sorciere) : reproductibles au replay.
    run_rng: Rng,
    /// Replay en lecture, et ce qu'il faut retrouver a sa fin.
    watch: Option<replay::Player>,
    watch_back: Option<WatchBack>,
    /// Replay demande au serveur : le joueur et l'ecran des Classements.
    replay_wait: Option<(String, (usize, usize, usize, usize))>,
    /// Essai --replay-in : sauts faits (en avant au 1/5, en arriere aux 3/4).
    seek_test: u8,
}

/// Avant un replay : le profil du spectateur (jamais touche), ses options et l'ecran des classements.
struct WatchBack {
    profile: Profile,
    opts: Options,
    daily: Option<DailyRun>,
    fallback: Option<Offer>,
    scores: (usize, usize, usize, usize),
    /// Joueur regarde.
    name: String,
}

/// Musique de la galerie (fournie pour elle).
const GALLERY_MUSIC: &str = "great_fairys_fountain";

/// Position des entrees fixes du menu titre (retour depuis un sous-ecran).
const TITLE_DAILY: usize = 1;
/// 1.2.2 : onglet de retour d'un replay lance depuis le panneau du titre (retour au titre, pas aux Classements).
const BACK_TO_TITLE: usize = usize::MAX;
const TITLE_COOP: usize = 2;
const TITLE_PLAYERS: usize = 3;
const TITLE_SHOP: usize = 4;
const TITLE_COLLECTION: usize = 5;
const TITLE_GALLERY: usize = 6;
const TITLE_EXPLOITS: usize = 7;
const TITLE_SCORES: usize = 8;
const TITLE_OPTIONS: usize = 9;
const TITLE_ABOUT: usize = 10;
/// Entree de mise a jour (apres les 11 entrees fixes).
const TITLE_UPDATE: usize = 11;
/// Defi du jour : difficulte Normal pour tous.
const DAILY_DIFFICULTY: usize = 3;
/// 1.1.2 : defi du jour ferme tant que ce stage (5e, Palais des Tenebres) n'est pas gagne.
const DAILY_UNLOCK_STAGE: usize = 4;
/// Extrait du juke-box : environ 5 s entendues (depart differe et fondu d'entree compris), puis fondu
/// de sortie vers la musique du menu.
const JUKEBOX_PREVIEW: f64 = 5.5;
/// Fichier de repli de l'export du profil (presse-papiers indisponible).
const CODE_FILE: &str = "profile_code.txt";

/// Marque des elements de decor dans le tri par profondeur.
const PROP_BIT: u32 = 0x8000_0000;
const DUST: [f32; 4] = [0.86, 0.8, 0.58, 1.0];
const FIRE: [f32; 4] = [1.0, 0.6, 0.2, 1.0];
const ICE: [f32; 4] = [0.7, 0.88, 1.0, 1.0];
/// Couleur des champions errants (rencontres).
const CHAMPION: [f32; 4] = [0.85, 0.5, 1.0, 1.0];
/// Couleur du voleur de rubis (Boo).
const THIEF: [f32; 4] = [0.47, 1.0, 0.63, 1.0];

impl Game {
    pub fn new(ctx: &mut Ctx, opts: Options) -> Game {
        let content = load_content(&ctx.root);
        let audio_cfg = AudioConfig::load(&ctx.root);
        for (name, r) in &audio_cfg.sfx {
            ctx.audio.set_rule(
                name,
                engine::audio::SfxRule {
                    max_voices: r.max_voices,
                    min_interval: r.min_interval,
                    volume: r.volume,
                    pitch_jitter: r.pitch_jitter,
                },
            );
        }
        let settings = Settings::load(&ctx.root);
        let updater = Updater::new(&ctx.root, opts.update_source.clone());
        settings.apply_audio(&mut ctx.audio);
        ctx.perf = settings.perf;
        let base_bindings = load_bindings(&ctx.root);
        let bindings = settings.bindings(&base_bindings);
        let lang = Lang::load(&ctx.root, opts.lang.as_deref().unwrap_or(&settings.lang));
        let lang_names = LANGS.iter().map(|c| Lang::name_of(&ctx.root, c)).collect();
        let ch = content.characters.get(&opts.character).unwrap_or_else(|| panic!("personnage {}", opts.character));
        let map = content.maps.get(&opts.map).unwrap_or_else(|| panic!("carte {}", opts.map));
        let vis = Vis::new(&ctx.atlas, &content, ch, map);
        let world = Self::make_world(&content, &opts);
        let mut g = Game {
            debug: opts.bench.is_some(),
            opts,
            content,
            audio_cfg,
            world,
            vis,
            juice: Juice::new(),
            hud: Hud::new(),
            director: Director::new(),
            state: State::Playing,
            settings,
            base_bindings,
            bindings,
            lang,
            lang_names,
            nav: Nav::new(),
            cam: None,
            frame_dt: 0.0,
            rupee_chain: 0,
            star_fx: false,
            star_hue: 0.0,
            rupee_chain_t: 0.0,
            cucco: Vec::new(),
            low_hp_t: 0.0,
            ghost_t: 0.0,
            dust_t: 0.0,
            // 1.4.0 : graine d'horloge (fixe, elle donnait les memes tirages a chaque lancement du jeu)
            rng: Rng::new(web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(99, |d| d.as_nanos() as u64)),
            sort: Vec::with_capacity(8192),
            bench_angle: 0.0,
            demo_mv: Vec2::ZERO,
            coop_press: (false, false),
            report_t: 0.0,
            events: Vec::with_capacity(1024),
            tick_area_hits: 0,
            mass_fx_cd: 0.0,
            suppress: false,
            touch: crate::touch::Touch::default(),
            zoom: 1.0,
            skin_browse: None,
            fallback: None,
            view_zoom: 1.0,
            zoom_wheel: 0.0,
            boss_music: false,
            ending_run: false,
            congrats: false,
            credits: None,
            credits_replay: false,
            offering_next: None,
            chance_roll: None,
            after_arrival: None,
            title_vis: TitleVis::new(ctx),
            weather_vis: WeatherVis::new(&ctx.atlas),
            prop_buf: Vec::new(),
            links: Links::load(&ctx.root),
            menu_t: 0.0,
            hide_cursor: false,
            char_turn: (0, 0, 0.0),
            updater,
            update_started: false,
            thunder: None,
            profile: Profile::load(&ctx.root),
            stage_ids: Vec::new(),
            world_open: false,
            world_top: 0,
            run_open: false,
            run_kills: Vec::new(),
            run_bosses: 0,
            run_elites: 0,
            run_chests: 0,
            last_banked: 0,
            caught: None,
            last_unlocked: None,
            last_relics: Vec::new(),
            run_relics: Vec::new(),
            last_chars: Vec::new(),
            run_new_weapons: Vec::new(),
            witch_offer: Vec::new(),
            merchant_offer: Vec::new(),
            fortune_played: [false; 2],
            run_bank_mult: 1.0,
            npc_met: None,
            drink: None,
            checkpoint_at: 0.0,
            checkpointing: false,
            was_focused: true,
            pending_unlocks: Vec::new(),
            meta: Meta::load(&ctx.root),
            hub_toast: (String::new(), 0.0),
            beast: None,
            trinexx: Default::default(),
            boss_parts: Default::default(),
            beast_bought: f64::MIN,
            fig_ask: None,
            revive_fx: None,
            reward_fx: None,
            merchant_salt: 0,
            witch_visits: 0,
            shot_hit: Vec::new(),
            online: Online::default(),
            cloud_code: None,
            cloud_checked: None,
            cloud_id: String::new(),
            cloud_retry: 0.0,
            cloud_sent: None,
            last_score: None,
            last_parts: None,
            slots: Vec::new(),
            publishing: None,
            auto_publish: None,
            jukebox_try: None,
            jukebox_playing: false,
            card: None,
            gallery: None,
            coop: None,
            coop_ready: false,
            coop_rules: None,
            coop_seals: Vec::new(),
            daily: None,
            title_note: (String::new(), 0.0),
            daily_party: None,
            rename_wait: 0.0,
            rename_name: String::new(),
            rename_old: Vec::new(),
            daily_claimed: false,
            coop_rerolls: 0,
            others_vis: Vec::new(),
            coop_names: Vec::new(),
            coop_chars: String::new(),
            proj_ends: Vec::new(),
            char_top: 0,
            char_query: String::new(),
            shop_query: String::new(),
            shop_unowned: false,
            char_lock: false,
            title_panel: 0,
            panel_anim: (0, 0.0),
            title_fetch: f64::NEG_INFINITY,
            build_view: None,
            rec: None,
            rec_view: Vec2::ZERO,
            run_rng: Rng::new(1),
            watch: None,
            watch_back: None,
            replay_wait: None,
            seek_test: 0,
        };
        #[cfg(feature = "test_unlock")]
        unlock_everything(&mut g.profile, &g.content, &g.meta);
        g.shot_hit = g
            .vis
            .shots
            .iter()
            .map(|&(a, _)| {
                let f = ctx.atlas.frame(a, 0.0);
                0.5 * f.w.min(f.h) as f32
            })
            .collect();
        g.world.shot_hit = g.shot_hit.clone();
        g.stage_ids = stages::stage_ids(&g.content);
        g.meta.complete_wardrobe(&g.content);
        g.slots = profiles::all_slots(&ctx.root);
        g.run_kills = vec![0; g.content.enemies.len()];
        if let Some(v) = g.opts.video {
            g.settings.video = v;
        }
        // essais (demo, charge, depart avance) : directement en partie, sinon ecran titre
        // couleurs choisies (profil, ou --skin pour les essais) : sprite du personnage
        let mut skins = g.profile.clone();
        if let Some(k) = g.opts.skin {
            skins.skins.insert(g.opts.character.clone(), k);
            // essai d'une couleur : portee meme sans l'avoir achetee (profil copie, pas enregistre)
            if let Some(s) = g.content.characters.get(&g.opts.character).and_then(|d| d.skins.get(k)) {
                skins.wardrobe.insert(s.0.clone());
            }
        }
        chars::apply_skins(&mut g.content, &skins, &g.meta);
        let map = g.opts.map.clone();
        g.set_map(ctx, &map);
        g.hud.relics = g.relic_icons(&ctx.atlas);
        if g.opts.give.iter().any(|i| i == "relics") {
            // captures : trois reliques dans le HUD, sans toucher au profil
            g.hud.relics = g.meta.relics.iter().take(3).filter_map(|r| ctx.atlas.find(&r.icon, "0")).collect();
        }
        let o = &g.opts;
        // essai --replay-in : par l'ecran titre (le replay s'y lance), meme avec --give
        let direct = (o.play || o.demo || o.bench.is_some() || o.start_time > 0.0 || !o.give.is_empty()) && o.replay_in.is_none();
        // premier lancement (aucun joueur enregistre) : nom et portrait avant tout le reste
        let first_run = !direct && g.opts.menu.is_none() && !g.opts.uicheck && !g.opts.scripted && g.opts.replay_in.is_none() && profiles::all_slots(&ctx.root).iter().all(Option::is_none);
        g.state = match g.opts.menu.as_deref() {
            None if first_run => State::NameEntry { purpose: NamePurpose::Setup, text: String::new(), sel: 0 },
            Some("setup") => State::NameEntry { purpose: NamePurpose::Setup, text: String::new(), sel: 0 },
            // 1.4.2 : curseur sur le portrait de l'ecran titre
            Some("title_avatar") => State::Title { sel: title::AVATAR },
            Some("avatars") => State::Avatars { sel: g.profile.avatar, setup: false, from_title: false },
            // essais avec --demo : --menu coop_auto cree une salle, coop_auto_<CODE> la rejoint (pret d'office)
            Some(m) if m.starts_with("coop_auto") => {
                let room = m.strip_prefix("coop_auto_").unwrap_or("new").to_owned();
                g.coop_open(&room);
                g.coop_ready = true;
                State::Lobby { sel: 0 }
            }
            // --menu coop_menu, coop_salon, coop_partie... : ecrans de la coop avec une salle factice
            Some(m) if m.starts_with("coop_") => {
                let m = m.to_owned();
                let st = match m.as_str() {
                    "coop_menu" => State::Coop { sel: 0 },
                    m if m.starts_with("coop_partie") => State::Playing,
                    _ => State::Lobby { sel: 1 },
                };
                let _ = g.coop_screen(ctx, &m);
                st
            }
            // --menu gallery (aile des armes), gallery_<aile>, gallery_trophy_<n> (fiche du trophee n) ou
            // gallery_char_<id> (fiche d'un personnage)
            Some(m) if m.starts_with("gallery") => {
                let trophy = m.strip_prefix("gallery_trophy_").and_then(|k| k.parse().ok()).map(|k| (records::TAB_TROPHIES, k));
                let ch = m.strip_prefix("gallery_char_").and_then(|id| chars::roster(&g.content).iter().position(|r| r == id)).map(|k| (records::CARD_CHARS, k));
                let card = trophy.or(ch);
                let wing = if card.is_some() { 0 } else { m.strip_prefix("gallery_").and_then(|k| k.parse().ok()).unwrap_or(1) };
                g.card = card.map(|(t, k)| (t, k, ctx.real_time - 10.0));
                g.gallery = Some(gallery::Room::new(&g.content, &g.meta, &g.profile, wing));
                State::Gallery { wing, from_title: false }
            }
            Some("title") => State::Title { sel: 0 },
            // logo du champion (captures)
            Some("champion") => State::Title { sel: 0 },
            Some("about") => State::About { sel: 0, toast: 0.0 },
            Some("pause") => State::Paused { sel: 1 },
            Some("quit_restart") => State::QuitAsk { item: 2, sel: 0 },
            Some("quit_title") => State::QuitAsk { item: 3, sel: 0 },
            // tirage du Sceau du hasard : arrete, ou en train de tourner
            Some(m @ ("chance_reveal" | "chance_reveal_spin")) => {
                g.profile.seals.insert("seal_chance".into());
                State::ChanceReveal { t: if m == "chance_reveal" { 9.0 } else { 0.9 } }
            }
            // 1.3.0 : roulette du Sceau du hasard (profil en memoire) : chance_roll:<relances deja faites>
            Some(m) if m.starts_with("chance_roll") => {
                g.profile.seals.insert("seal_chance".into());
                let draw = g.chance().map(|c| c.1);
                let mut roll = crate::chance_roll::Roll::new(draw.expect("tirage"));
                roll.spins = m[11..].trim_start_matches(':').parse().unwrap_or(0);
                g.chance_roll = Some(roll);
                State::Chance { t: 0.0, sel: crate::chance_roll::PLAY }
            }
            // reliques gagnees en partie, montrees dans la pause
            Some("pause_relics") => {
                // deux reliques a malus (en rouge) parmi elles
                g.run_relics = g.meta.relics.iter().take(4).map(|r| r.id.clone()).chain(["red_mail".into(), "golden_sword".into()]).collect();
                State::Paused { sel: 1 }
            }
            Some("options") => State::Options { sel: 1, from_title: false },
            Some("title_options") => State::Options { sel: 1, from_title: true },
            Some("gameover") => State::Dead { t: 1.0, sel: 0 },
            Some("stages") => State::StageSelect { sel: 0 },
            Some("chars") => g.char_select(),
            // 1.4.0 : page des personnages recherches, avec l'affiche (captures)
            Some("chars_wanted") => State::CharSelect { page: chars::WANTED_PAGE, sel: 0 },
            // couleurs toutes achetees (profil en memoire seulement, pas enregistre) : bouton des couleurs
            Some("chars_skins") => {
                let all: Vec<String> = g.meta.wardrobe.iter().map(|w| w.sprite.clone()).collect();
                g.profile.wardrobe.extend(all);
                g.char_select()
            }
            // 1.4.0 : scene du tampon « Capture » (capture_<personnage>), figee 1 s apres le coup de tampon
            Some(m) if m.starts_with("capture_") => {
                g.caught = Some(m["capture_".len()..].to_string());
                State::Victory { t: -chars::CAPTURE_LEN, sel: 0 }
            }
            Some("victory") => {
                g.world.final_at = Some((540.0, 0));
                g.world.final_down = Some(572.0);
                State::Victory { t: 3.0, sel: 0 }
            }
            // fiche de la Collection (captures) : card_<arme ou objet>, beast_<ennemi>, buy_<ennemi> (question
            // d'achat de sa figurine)
            Some(m) if m.starts_with("card_") || m.starts_with("beast_") || m.starts_with("buy_") => {
                let (kind, id) = m.split_once('_').unwrap_or_default();
                let c = &g.content;
                let at = ctx.real_time - 10.0;
                g.fig_ask = (kind == "buy").then_some(0);
                let tab = if kind == "beast" || kind == "buy" {
                    g.beast = c.enemy_index(id).map(|k| (k as usize, at));
                    records::TAB_BESTIARY
                } else if let Some(k) = c.weapon_index(id) {
                    let tab = if c.weapons[k as usize].evolved { records::TAB_FUSIONS } else { records::TAB_WEAPONS };
                    g.card = Some((tab, k as usize, at));
                    tab
                } else {
                    g.card = c.passive_index(id).map(|k| (records::TAB_ITEMS, k as usize, at));
                    records::TAB_ITEMS
                };
                State::Records { tab, sel: 1, armed: false }
            }
            Some("levelup") => State::LevelUp { offers: g.world.roll_offers(), sel: 0, t: 1.0 },
            // fusion proposee (et fusion ultime) au milieu de choix ordinaires (captures)
            Some(m @ ("levelup_fusion" | "levelup_ultimate" | "levelup_keg")) => {
                let c = g.world.content.clone();
                let into = match m {
                    "levelup_ultimate" => "master_sword",
                    "levelup_keg" => "powder_keg",
                    _ => "combat_sword",
                };
                let mut offers: Vec<Offer> = c.weapon_index(into).map(Offer::Evolve).into_iter().collect();
                let extra: &[&str] = if m == "levelup_keg" { &["bomb_bag", "lamp"] } else { &["quiver", "lamp"] };
                offers.extend(extra.iter().filter_map(|id| c.passive_index(id)).map(Offer::NewPassive));
                State::LevelUp { offers, sel: 1, t: 1.0 }
            }
            // 1.1.4, captures : objet de fusion vise par deux armes possedees (epee et bombes), puis deja pris
            Some(m @ ("levelup_share" | "levelup_taken" | "levelup_prio")) => {
                let c = g.world.content.clone();
                g.world.locked_weapons.clear();
                g.profile.weapons.extend(c.weapon_ids.iter().cloned());
                let mut offers = Vec::new();
                let own = |g: &mut Game, id: &str| {
                    if let Some(k) = c.weapon_index(id) {
                        if g.world.weapon_level(k).is_none() {
                            g.world.add_weapon(k);
                        }
                        g.world.apply_offer(Offer::UpgradeWeapon(k));
                    }
                };
                if m == "levelup_prio" {
                    // epee et Bouclier miroir en main : la Master Sword passe avant l'Epee du chevalier
                    own(&mut g, "sword");
                    if let Some(p) = c.passive_index("mirror_shield") {
                        g.world.apply_offer(Offer::NewPassive(p));
                    }
                    offers.extend(c.passive_index("heart_container").map(Offer::NewPassive));
                    offers.extend(c.weapon_index("sword").map(Offer::UpgradeWeapon));
                    offers.extend(c.passive_index("lamp").map(Offer::NewPassive));
                } else if m == "levelup_share" {
                    own(&mut g, "sword");
                    own(&mut g, "bombs");
                    offers.extend(c.passive_index("mirror_shield").map(Offer::NewPassive));
                    offers.extend(["bombs", "sword"].iter().filter_map(|id| c.weapon_index(id)).map(Offer::UpgradeWeapon));
                } else {
                    own(&mut g, "sword");
                    own(&mut g, "super_bomb");
                    own(&mut g, "slingshot");
                    g.world.used_partners.extend(c.passive_index("mirror_shield"));
                    offers.extend(c.weapon_index("sword").map(Offer::UpgradeWeapon));
                    offers.extend(c.weapon_index("bow").map(Offer::NewWeapon));
                    offers.extend(c.passive_index("heart_container").map(Offer::NewPassive));
                }
                State::LevelUp { offers, sel: 0, t: 1.0 }
            }
            // objets dont un partenaire de fusion n'est pas encore debloque : « ??? » (captures)
            Some("levelup_locked") => {
                let c = g.world.content.clone();
                let offers = ["quiver", "lamp", "pegasus_boots"].iter().filter_map(|id| c.passive_index(id)).map(Offer::NewPassive).collect();
                State::LevelUp { offers, sel: 0, t: 1.0 }
            }
            // deblocages de fin de partie : 3 personnages et 2 armes (captures)
            Some("fairy") => State::Fairy { talk: fairy_tip::Talk::Shop, page: 0, t: 3.0, ask: None },
            Some("fairy_skip") => State::Fairy { talk: fairy_tip::Talk::Shop, page: 1, t: 3.0, ask: Some(0) },
            // fairy_<discours>[:page], page comptee a partir de 1 (captures)
            Some(m) if m.starts_with("fairy_") && m != "fairy_skip" => {
                let (name, page) = m[6..].split_once(':').unwrap_or((&m[6..], "1"));
                let talk = match name {
                    "win" => fairy_tip::Talk::Victory,
                    "intro" => fairy_tip::Talk::Intro,
                    "daily" => fairy_tip::Talk::Daily,
                    "keg" => fairy_tip::Talk::Keg,
                    "roamer" => fairy_tip::Talk::Roamer,
                    _ => fairy_tip::Talk::Shop,
                };
                let page = page.parse::<usize>().unwrap_or(1).clamp(1, talk.pages()) - 1;
                State::Fairy { talk, page, t: 30.0, ask: None }
            }
            Some("credits") => State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 },
            // scene de l'offrande d'un cadre dore, palier 1 a 5 (captures)
            Some(m) if m.starts_with("offering") => {
                let tier = m[8..].parse().unwrap_or(1u32).clamp(1, 5);
                let price = g.meta.titles.get(tier as usize + 2).map_or(0, |t| t.cost);
                g.profile.title = tier + 3;
                State::Offering { tier, t: 0.0, before: price + 284_350, price, sel: 0 }
            }
            // les cinq cadres a la boutique de la Grande Fee (captures ; profil en memoire seulement)
            Some("frames") => {
                g.profile.title = 3 + 5;
                State::Shop { tab: shop::TAB_FAIRY, sel: g.meta.blessings.len() + 7 }
            }
            Some("shop_search") => State::Shop { tab: shop::TAB_FAIRY, sel: hub::SEARCH_ROW },
            // tout le roster d'un coup : plusieurs pages (captures)
            Some("unlocks_all") => State::Unlocks { items: chars::roster(&g.content).into_iter().map(menus::Unlock::Char).collect(), t: 0.0, next: menus::AfterUnlock::Title },
            Some(m @ ("unlocks" | "unlocks_keg")) => {
                let mut items: Vec<menus::Unlock> = ["sheik", "mario", "vivi"].iter().map(|s| menus::Unlock::Char(s.to_string())).collect();
                let weapons: &[&str] = if m == "unlocks_keg" { &["slingshot", "powder_keg"] } else { &["slingshot", "ocarina"] };
                items.extend(weapons.iter().filter_map(|id| g.content.weapon_index(id)).map(menus::Unlock::Weapon));
                State::Unlocks { items, t: 0.0, next: menus::AfterUnlock::Title }
            }
            // fusion : arc et carquois au maximum, le coffre fait evoluer l'arc (captures)
            Some("evolution") => {
                let c = g.world.content.clone();
                if let (Some(bow), Some(q)) = (c.weapon_index("bow"), c.passive_index("quiver")) {
                    g.world.add_weapon(bow);
                    while g.world.weapon_level(bow).unwrap_or(99) < c.weapons[bow as usize].max_level() {
                        g.world.apply_offer(Offer::UpgradeWeapon(bow));
                    }
                    g.world.apply_offer(Offer::NewPassive(q));
                    while g.world.passive_level(q).unwrap_or(99) < c.passives[q as usize].max_level() {
                        g.world.apply_offer(Offer::UpgradePassive(q));
                    }
                }
                let reward = g.world.open_chest(false);
                State::Chest { reward, big: false, t: 0.0 }
            }
            // choix d'evolution : arc et lance-pierre partagent le carquois (captures)
            Some("evochoice") => {
                let pairs: Vec<(u16, u16)> = [("bow", "silver_bow"), ("slingshot", "hyper_slingshot")]
                    .iter()
                    .filter_map(|(a, b)| Some((g.world.content.weapon_index(a)?, g.world.content.weapon_index(b)?)))
                    .collect();
                let mut options = Vec::new();
                for (from, into) in pairs {
                    g.world.add_weapon(from);
                    options.push((g.world.weapons.len() - 1, into));
                }
                State::EvoChoice { options, big: false, sel: 0, t: 1.0 }
            }
            // PNJ de passage (captures) : diseuse, ses coffres, son quitte ou double, sorciere
            Some("fortune") => State::Fortune { phase: crate::fortune::Phase::Menu, sel: 0, t: 0.0 },
            Some("chests") => State::Fortune { phase: crate::fortune::Phase::Opened { stake: 500, mults: [1, 3, 0], pick: 1 }, sel: 1, t: 0.0 },
            Some("double") => State::Fortune { phase: crate::fortune::Phase::Double { win: true }, sel: 0, t: 0.0 },
            // 1.3.1 : perte aux coffres et au quitte ou double, choix de la mise (captures)
            Some("chests_lose") => State::Fortune { phase: crate::fortune::Phase::Opened { stake: 500, mults: [1, 3, 0], pick: 2 }, sel: 2, t: 0.0 },
            Some("double_lose") => State::Fortune { phase: crate::fortune::Phase::Double { win: false }, sel: 0, t: 0.0 },
            Some("stake") => State::Fortune { phase: crate::fortune::Phase::Stake, sel: 1, t: 0.0 },
            Some("witch") => {
                g.world.player.rupees = 260;
                g.witch_offer = crate::witch::roll(&mut Rng::new(99), 1.0, 1.0, 200.0);
                g.world.add_npc(sim::npc::NpcKind::Witch, g.world.player.pos + Vec2::new(40.0, 0.0));
                State::Witch { sel: 0, t: 0.0 }
            }
            Some("npcs") => {
                g.world.add_npc(sim::npc::NpcKind::Witch, g.world.player.pos + Vec2::new(-50.0, -10.0));
                g.world.add_npc(sim::npc::NpcKind::Fortune, g.world.player.pos + Vec2::new(50.0, -10.0));
                State::Playing
            }
            // butin de champion avec au moins une relique (captures)
            Some("reward" | "reward_malus") => {
                let mut offers = reward::roll(&g.world, &g.meta, &g.profile, &[], true, &mut Rng::new(99));
                if !offers.iter().any(|o| matches!(o, Reward::Relic(_))) && !g.meta.relics.is_empty() {
                    offers[0] = Reward::Relic(0);
                }
                // --menu reward_malus : une relique a malus (en rouge)
                if let (Some("reward_malus"), Some(k)) = (g.opts.menu.as_deref(), g.meta.relics.iter().position(|r| r.id == "golden_sword")) {
                    offers[0] = Reward::Relic(k);
                }
                State::Reward { offers, sel: 1, t: 1.0 }
            }
            Some("shop") => State::Shop { tab: 0, sel: 0 },
            // onglets de la boutique et fiche du bestiaire (captures)
            Some("prep") => State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW },
            // 1.3.3 : recompenses du defi du jour (captures) : podium (2e) ou participation (daily_party_0)
            Some(m) if m.starts_with("daily_party") => {
                let podium = if m.ends_with("_0") { None } else { Some(2) };
                let who = g.content.characters.keys().find(|k| k.as_str() == "zelda").cloned().unwrap_or_else(|| g.opts.character.clone());
                let p = g.party(ctx, if podium.is_some() { 75_000 } else { 20_000 }, podium, &who);
                g.daily_party = Some((p, ctx.real_time));
                State::Title { sel: 0 }
            }
            Some("prep_seals") => State::Prep { tab: shop::TAB_CHALLENGES, sel: g.meta.difficulties.len() },
            // 1.3.3 : effet du maximum (Heros et tous les Sceaux) sur « Partir ! » (captures)
            Some("prep_max") => {
                g.profile.difficulty = g.meta.difficulties.len() - 1;
                g.profile.seals = g.meta.seals.iter().map(|s| s.id.clone()).collect();
                State::Prep { tab: shop::TAB_CHALLENGES, sel: g.meta.difficulties.len() - 1 }
            }
            // Sceau du hasard selectionne, page de l'Avis de recherche (captures)
            Some("chance") => State::Prep { tab: shop::TAB_CHALLENGES, sel: g.meta.difficulties.len() + g.meta.seals.iter().position(|s| !s.good.is_empty()).unwrap_or(0) },
            Some("wanted") => {
                chars::refresh_wanted(&g.content, &mut g.profile, crate::profile::today());
                chars::apply_skins(&mut g.content, &g.profile, &g.meta);
                State::CharSelect { page: chars::WANTED_PAGE, sel: 0 }
            }
            Some(m) if m.starts_with("prep") => State::Prep { tab: shop::PREP.start + m[4..].parse::<usize>().unwrap_or(0).min(shop::PREP.len() - 1), sel: 0 },
            Some(m) if m.starts_with("shop") => State::Shop { tab: m[4..].parse::<usize>().unwrap_or(0).min(shop::SHOP.len() - 1), sel: 1 },
            Some(m) if m.starts_with("beast") => {
                let k = m[5..].parse().unwrap_or(0);
                g.beast = Some((k, 0.0));
                State::Records { tab: 0, sel: 0, armed: false }
            }
            Some("profile") => State::Records { tab: 0, sel: 0, armed: false },
            Some("trophies") => State::Records { tab: records::TAB_TROPHIES, sel: 0, armed: false },
            // trophees_<rang> : liste descendue jusqu'a ce trophee (captures)
            Some(m) if m.starts_with("trophies_") => State::Records { tab: records::TAB_TROPHIES, sel: m["trophies_".len()..].parse().unwrap_or(0), armed: false },
            Some("save") => State::Records { tab: records::TAB_SAVE, sel: records::SAVE_CLOUD, armed: false },
            // fiche du bestiaire ouverte (captures) : le plus grand boss, pour tester le cadre
            Some("beast") => {
                g.beast = g.content.enemy_ids.iter().position(|e| e == "trinexx").map(|k| (k, 0.0));
                State::Records { tab: 0, sel: 0, armed: false }
            }
            Some("players") => State::Players { sel: 0, armed: false },
            Some("name") => State::NameEntry { purpose: NamePurpose::Rename, text: "DooS".into(), sel: 19 },
            Some("scores") => State::Scores { tab: 0, sel: 0, stage: 0, players: 1 },
            // 1.4.2 : « Mes parties », entree des defis du jour (apres le dernier stage)
            Some("scores_daily") => State::Scores { tab: scores::MINE, sel: 0, stage: g.stage_ids.len(), players: 1 },
            // explication de l'onglet N (curseur sur les onglets)
            Some(m) if m.starts_with("scores_tab") => State::Scores { tab: m[10..].parse().unwrap_or(0), sel: hub::TABS_ROW, stage: 0, players: 1 },
            Some("scores_world") => State::Scores { tab: scores::WORLD, sel: 0, stage: 0, players: 1 },
            // 1.4.1 : grille des stages (3 premiers d'essai), puis le classement ouvert du 2e stage (en ligne)
            Some("world_grid") => {
                let names = ["Azukari", "Holy C", "JEREY34", "Zelda + Link", "Ganondorf123"];
                let stages = g
                    .stage_ids
                    .iter()
                    .enumerate()
                    .map(|(k, id)| {
                        let list = (0..3)
                            .filter(|j| k + j < 13)
                            .map(|j| online::TopEntry {
                                rank: j as u32 + 1,
                                name: names[(k + j) % names.len()].into(),
                                score: 4_277_258 / (j as u64 + 1) / (k as u64 + 1),
                            })
                            .collect();
                        (id.clone(), list)
                    })
                    .collect();
                g.online.set_tops(1, online::Tops { stages });
                State::Scores { tab: scores::WORLD, sel: crate::worldboard::FIRST + 4, stage: 0, players: 1 }
            }
            Some("world_stage") => {
                g.world_open = true;
                State::Scores { tab: scores::WORLD, sel: crate::worldboard::FIRST, stage: 1, players: 1 }
            }
            // 1.2.1 : Nouveautes, et fenetre d'une partie avec un equipement d'exemple (captures)
            Some("changelog") => State::Changelog { scroll: 0 },
            // panneau du titre rempli : top 5 du jour, puis derniers records (captures)
            Some("title_daily") | Some("title_records") => {
                g.title_fetch = f64::INFINITY;
                let daily = serde_json::json!({"day": 1, "map": "hyrule_castle", "character": "link", "seed": 1, "scores": [
                    {"rank": 1, "name": "Ravio", "score": 3749288, "time": 547.0, "title": 8},
                    {"rank": 2, "name": "Tingle", "score": 2105440, "time": 600.0, "title": 6},
                    {"rank": 3, "name": "Saria", "score": 982310, "time": 498.0, "title": 4},
                    {"rank": 4, "name": "Kokiri_Forever", "score": 455020, "time": 311.0},
                    {"rank": 5, "name": "Malon", "score": 200460, "time": 195.0}]});
                let rec = serde_json::json!({"records": [
                    {"name": "Ravio", "map": "pyramid", "score": 3749288, "title": 8},
                    {"name": "Tingle", "map": "thieves_town", "score": 2105440, "title": 6},
                    {"name": "LINK + ZELDA", "map": "lost_woods", "score": 1544000, "players": 2},
                    {"name": "Saria", "map": "death_mountain", "score": 982310, "title": 4},
                    {"name": "Kokiri_Forever", "map": "hyrule_castle", "score": 455020}]});
                g.online.daily.set(online::Status::Done(serde_json::from_value(daily).expect("defi d'essai")));
                g.online.records.set(online::Status::Done(serde_json::from_value(rec).expect("records d'essai")));
                g.title_panel = (g.opts.menu.as_deref() == Some("title_records")) as usize;
                State::Title { sel: 0 }
            }
            Some("build") => {
                let c = &g.content;
                let build = crate::profile::Build {
                    weapons: ["sword", "bombs", "great_flight", "boomerang", "powder_keg", "flute"].iter().filter(|id| c.weapon_index(id).is_some()).map(|id| (id.to_string(), 8)).collect(),
                    items: c.passive_ids.iter().take(6).map(|id| (id.clone(), 5)).collect(),
                    relics: g.meta.relics.iter().take(5).map(|r| r.id.clone()).collect(),
                    skin: String::new(),
                };
                let seals: Vec<String> = g.meta.seals.iter().map(|s| s.id.clone()).collect();
                g.build_view = Some((
                    crate::buildview::BuildView {
                        name: shop::titled_name(4, "Ravio"),
                        score: 3_749_288,
                        character: "skull_kid".into(),
                        detail: "Skull Kid - 9:07 - Héros".into(),
                        seals: crate::buildview::seals_text(&g.lang, Some(&seals)),
                        parts: Some(crate::profile::ScoreParts {
                            kills: 105_650,
                            time: 5_400,
                            bosses: 5_000,
                            won: 15_000,
                            fast: 46,
                            clean: 250_000,
                            mult: 8.75,
                            flat: false,
                        }),
                        kills: 10_565,
                        build: Some(build),
                        publish: true,
                        replay: Some(replay::Source::Local(String::new())),
                        sel: 0,
                    },
                    0,
                ));
                State::Scores { tab: scores::MINE, sel: 3, stage: 0, players: 1 }
            }
            Some("daily") => State::Scores { tab: scores::DAILY, sel: 0, stage: 0, players: 1 },
            // classement du jour d'essai : sans cadre puis cadres I a V, ligne N choisie (captures du detail)
            Some(m) if m.starts_with("daily_board") => {
                let scores: Vec<_> = (0..6u32)
                    .map(|k| serde_json::json!({"rank": k + 1, "name": format!("Hylia{k}"), "score": 900000 - k * 1000, "time": 540.0, "kills": 9000, "character": "skull_kid", "difficulty": 3, "won": true, "title": if k == 0 { 0 } else { k + 3 }}))
                    .collect();
                let daily = serde_json::json!({"day": 1, "map": "hyrule_castle", "character": "skull_kid", "seed": 1, "ends": 3600, "seals": ["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine"], "scores": scores});
                g.online.daily.set(online::Status::Done(serde_json::from_value(daily).expect("defi d'essai")));
                State::Scores { tab: scores::DAILY, sel: m[11..].trim_start_matches(':').parse().unwrap_or(1), stage: 0, players: 1 }
            }
            Some("medals") => State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 },
            // 1.3.3 : historique des podiums du defi du jour (lu sur le serveur, ASTP_SERVER pour un serveur local)
            Some("history") => State::Scores { tab: scores::HISTORY, sel: 1, stage: 0, players: 1 },
            Some("legends") => State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 },
            // 1.3.0 : Legendes d'essai, le joueur classe 140e (hors de la liste) : sa ligne en tete
            Some("legends_me") => {
                let medal = |rank: u32, name: &str, gold| online::Medal { rank, name: name.into(), gold, silver: 1, bronze: 2, played: 0, title: 0 };
                let legends: Vec<_> = (1..=8u32).map(|k| medal(k, &format!("Hylia{k}"), 20 - k)).collect();
                let coop: Vec<_> = (1..=5u32).map(|k| medal(k, &format!("Knight{k}"), 9 - k)).collect();
                let me = Some(medal(140, &g.profile.name, 0));
                let l = online::Legends { solo: legends, solo_me: me, coop, coop_me: None };
                g.online.legends.set(online::Status::Done(l));
                State::Scores { tab: scores::MEDALS, sel: 0, stage: 0, players: 1 }
            }
            // depart reel d'un defi du jour d'essai : arrivee du heros, puis le resume qui s'ouvre (1.3.0)
            Some("daily_start") => {
                let daily = serde_json::json!({"day": 1, "map": "hyrule_field", "character": "link", "seed": 7, "ends": 3600, "seals": ["seal_might", "seal_fury", "seal_famine"], "scores": []});
                let d: online::Daily = serde_json::from_value(daily).expect("defi d'essai");
                if g.start_daily(ctx, &d) {
                    std::mem::replace(&mut g.state, State::Playing)
                } else {
                    State::Playing
                }
            }
            // 1.4.2 : essai de bout en bout : le defi du jour du serveur (ASTP_DAILY : reponse de /api/daily),
            // joue par --demo --replay-out puis envoye comme une vraie partie
            Some("daily_json") => {
                let d: Option<online::Daily> = std::env::var("ASTP_DAILY").ok().and_then(|j| serde_json::from_str(&j).ok());
                match d {
                    Some(d) if g.start_daily(ctx, &d) => std::mem::replace(&mut g.state, State::Playing),
                    _ => {
                        log::error!("ASTP_DAILY : defi illisible ou inconnu de ce jeu");
                        State::Playing
                    }
                }
            }
            // resume du defi du jour (trois Sceaux, reliques de la graine 7), tout affiche
            Some("daily_intro") => {
                let mut rules = Profile::new();
                rules.difficulty = DAILY_DIFFICULTY;
                rules.seals = ["seal_might", "seal_fury", "seal_famine"].map(String::from).into();
                rules.equipped = g.meta.daily_relics(7);
                g.daily = Some(DailyRun { day: 0, rules });
                State::DailyIntro { t: 9.0, sel: 0, held: 0.0 }
            }
            Some("controls") => State::Controls { tab: 0, sel: 0, wait: None, from_title: true },
            // annonce d'arme debloquee et case d'arme evoluee qui brille, en jeu (captures)
            Some(m @ ("toast" | "toast_keg")) => {
                let wid = if m == "toast_keg" { "powder_keg" } else { "slingshot" };
                if let Some(k) = g.content.weapon_index(wid) {
                    let (title, sub) = if m == "toast_keg" { ("ui.ultimate_unlocked", menus::ultimate_sub_key(&g.lang, wid)) } else { ("ui.weapon_unlocked", "ui.weapon_unlocked_sub".to_string()) };
                    g.hud.toasts.push(crate::hud::Toast {
                        icon: g.vis.weapons[k as usize].icon,
                        title: g.lang.get(title).to_string(),
                        name: g.lang.get(&format!("weapon.{wid}.name")).to_string(),
                        sub: g.lang.get(&sub).to_string(),
                        t: 0.0,
                        life: 60.0,
                    });
                }
                g.hud.evo_flash = g.world.weapons.first().map(|w| (w.id, 60.0));
                State::Playing
            }
            // annonce en jeu (captures : centrage selon la taille de l'ecran)
            Some("banner") => {
                let s = g.lang.get("ui.thief_spawned").to_string();
                g.hud.banner(&s, THIEF, 60.0);
                State::Playing
            }
            // ecran de resurrection (fee, ou allie en coop)
            Some(m @ ("revive" | "revive_ally")) => {
                let fairy = m == "revive";
                let s = g.lang.get(if fairy { "ui.fairy_revive" } else { "ui.coop.revived_me" }).to_string();
                g.revive_fx = Some((0.0, fairy, s));
                State::Playing
            }
            // recueil, onglet des armes, sur le lance-pierre (indice du mini-boss s'il est verrouille)
            Some("armory") => State::Records { tab: records::TAB_WEAPONS, sel: 0, armed: false },
            Some(m) if m.starts_with("fusions") => State::Records { tab: records::TAB_FUSIONS, sel: m[7..].trim_start_matches(':').parse().unwrap_or(0), armed: false },
            _ if direct => State::Playing,
            _ => State::Title { sel: 0 },
        };
        if g.state.in_title() && !g.opts.uicheck && g.settings.updates != UpdateMode::Off {
            g.updater.check();
        }
        if g.state.in_title() {
            g.menu_t = if g.opts.menu.is_some() { 1.0 } else { 0.0 };
            let id = g.menu_music();
            g.play_music(ctx, &id, 0.5);
        } else if g.daily.is_none() {
            // defi du jour d'essai : deja lance par `start_daily` (un second `apply_mods` decalerait le hasard du replay)
            g.start_music(ctx);
            g.run_open = true;
            g.apply_mods();
            g.test_mods();
            g.run_rng = Rng::new(g.opts.seed ^ 0x5eed_7a11);
            g.start_recording();
        }
        g
    }

    /// Bonus de la boutique, reliques, difficulte et Sceaux pour la partie qui commence.
    /// 1.4.1 : marchand de depart debloque (7e stage gagne une fois) : il vient alors sur tous les stages.
    fn merchant_open(&self) -> bool {
        self.stage_ids.get(npcs::MERCHANT_STAGE).is_some_and(|s| self.profile.won(s))
    }

    /// Essais (--boss-hp, --spawn) : par-dessus les modificateurs de la partie, demo comprise.
    fn test_mods(&mut self) {
        if self.opts.boss_hp.is_some() || self.opts.spawn.is_some() {
            let mut m = self.world.mods.clone();
            m.boss_hp *= self.opts.boss_hp.unwrap_or(1.0);
            m.spawn_rate *= self.opts.spawn.unwrap_or(1.0);
            self.world.set_mods(m);
        }
    }

    fn apply_mods(&mut self) {
        // replay : les modificateurs et armes verrouillees de la partie enregistree
        if let Some(w) = &self.watch {
            if let Some(m) = &w.rep.mods {
                self.world.set_mods(m.clone());
            }
            self.world.locked_weapons = w.rep.locked.clone();
            return;
        }
        if (self.opts.demo && self.opts.replay_out.is_none()) || self.opts.bench.is_some() || self.opts.uicheck {
            return;
        }
        let mut m = self.meta.run_mods(self.rules());
        // essai des replays : sorciere ; invincible, assez de force pour les boss (coffres, reliques, diseuse)
        if self.chaos(1).is_some() {
            m.witch = true;
        }
        if self.chaos(1).is_some() && self.opts.god {
            m.stats.extend([(sim::defs::Stat::Might, 4.0), (sim::defs::Stat::Area, 0.6), (sim::defs::Stat::Amount, 2.0)]);
        }
        self.world.set_mods(m);
        // armes a debloquer (mini-boss) : pas proposees tant que le joueur ne les a pas gagnees
        let p = self.rules();
        self.world.locked_weapons = (0..self.content.weapons.len())
            .filter(|&k| self.content.weapons[k].unlock.is_some() && !p.weapons.contains(&self.content.weapon_ids[k]))
            .map(|k| k as u16)
            .collect();
    }

    /// Navigateur et Android : aucun evenement de fermeture n'arrive au jeu (onglet ferme, appli tuee
    /// en arriere-plan). Le profil est donc
    /// enregistre comme si la partie etait abandonnee maintenant (toutes les 10 s et quand la page
    /// perd le focus), sans toucher au profil en memoire : la vraie fin de partie l'ecrase ensuite.
    fn save_run_checkpoint(&mut self, ctx: &Ctx) {
        if !self.run_open || self.opts.scripted {
            return;
        }
        let keep = (self.profile.clone(), self.last_score, std::mem::take(&mut self.last_chars));
        self.checkpointing = true;
        self.commit_run(&ctx.root, false);
        self.checkpointing = false;
        (self.profile, self.last_score, self.last_chars) = keep;
        self.run_open = true;
    }

    /// Mini-boss vaincu : debloque les armes qui l'attendaient, pour cette partie et les suivantes.
    fn unlock_weapons_from(&mut self, ctx: &mut Ctx, kind: u16) {
        let eid = self.content.enemy_ids[kind as usize].clone();
        let ids: Vec<u16> = self
            .world
            .locked_weapons
            .iter()
            .copied()
            .filter(|&w| self.content.weapons[w as usize].unlock.as_deref() == Some(eid.as_str()))
            .collect();
        if ids.is_empty() {
            return;
        }
        for w in ids {
            self.world.locked_weapons.retain(|&x| x != w);
            let wid = self.content.weapon_ids[w as usize].clone();
            self.profile.weapons.insert(wid.clone());
            self.run_new_weapons.push(w);
            // Master Sword : fusion ultime (epee + bouclier), annoncee avec la fanfare de l'epee
            let ultimate = self.content.weapons[w as usize].evolved;
            let (title, sub) = if ultimate { ("ui.ultimate_unlocked", crate::menus::ultimate_sub_key(&self.lang, &wid)) } else { ("ui.weapon_unlocked", "ui.weapon_unlocked_sub".to_string()) };
            if ultimate {
                self.sfx(ctx, "evo_merge");
                self.juice.flash([1.0, 0.8, 1.0, 0.5], 0.4);
            }
            self.hud.toasts.push(crate::hud::Toast {
                icon: self.vis.weapons[w as usize].icon,
                title: self.lang.get(title).to_string(),
                name: self.lang.get(&format!("weapon.{wid}.name")).to_string(),
                sub: self.lang.get(&sub).to_string(),
                t: 0.0,
                life: 6.5,
            });
        }
        self.sfx(ctx, "weapon_unlock");
        let root = ctx.root.clone();
        self.profile.save(&root);
        // cet enregistrement n'a pas les gains de la partie en cours : point de reprise a l'image suivante
        self.checkpoint_at = 0.0;
    }

    /// Deblocages de la partie qui vient de finir : personnages puis armes.
    fn collect_unlocks(&mut self) {
        // 0.6.5 : des centaines de personnages, plusieurs seuils parfois franchis d'un coup : tous
        // montres, page apres page (menus::unlocks_per_page)
        let mut items: Vec<menus::Unlock> = self.last_chars.iter().cloned().map(menus::Unlock::Char).collect();
        items.extend(self.run_new_weapons.drain(..).map(menus::Unlock::Weapon));
        self.pending_unlocks = items;
    }

    /// Icones des reliques actives (equipees et possedees) pour le HUD de la partie.
    /// Reliques actives de la partie : celles equipees, puis celles gagnees en cours de partie (actives
    /// tout de suite). Essais et captures : seulement celles de la partie, pas celles du profil.
    fn active_relics(&self) -> Vec<&crate::meta::Relic> {
        let profile = !((self.opts.demo && self.opts.replay_out.is_none()) || self.opts.bench.is_some());
        let p = self.rules();
        let active: Vec<&String> = if profile { self.meta.active_relics(p).into_iter().map(|k| &self.meta.relics[k].id).collect() } else { vec![] };
        let equipped = |id: &String| active.contains(&id);
        let won = self.meta.relics.iter().filter(|r| !equipped(&r.id) && self.run_relics.contains(&r.id));
        self.meta.relics.iter().filter(|r| equipped(&r.id)).chain(won).collect()
    }

    /// Sceau du hasard porte pour cette partie, et son tirage.
    fn chance(&self) -> Option<(&crate::meta::Seal, [(sim::defs::Stat, f32); 2])> {
        let p = self.rules();
        let s = self.meta.seals.iter().find(|s| !s.good.is_empty() && p.seals.contains(&s.id))?;
        Some((s, crate::meta::chance_draw(s, p.chance_seed)?))
    }

    fn relic_icons(&self, atlas: &engine::assets::Atlas) -> Vec<engine::assets::AnimId> {
        if let Some(w) = &self.watch {
            return w.rep.relics.iter().filter_map(|id| self.meta.relics.iter().find(|r| r.id == *id)).filter_map(|r| atlas.find(&r.icon, "0")).collect();
        }
        self.active_relics().into_iter().filter_map(|r| atlas.find(&r.icon, "0")).collect()
    }

    fn toast(&mut self, key: &str) {
        self.hub_toast = (self.lang.get(key).to_string(), 2.5);
    }

    /// Change de carte (sol et decor suivent).
    fn set_map(&mut self, ctx: &Ctx, id: &str) {
        if !self.content.maps.contains_key(id) {
            log::warn!("carte inconnue : {id}");
            return;
        }
        self.opts.map = id.to_string();
        let ch = self.content.characters.get(&self.opts.character).cloned();
        if let (Some(ch), Some(map)) = (ch, self.content.maps.get(id)) {
            self.vis = Vis::new(&ctx.atlas, &self.content, &ch, map);
        }
    }

    /// Remplace le joueur actif (import, sauvegarde en ligne) : meme emplacement, enregistre aussitot.
    fn adopt_profile(&mut self, ctx: &mut Ctx, mut p: Profile) -> bool {
        p.slot = self.profile.slot;
        p.keep_keys(&self.profile);
        // enregistre d'abord : si l'ecriture echoue, le joueur actuel reste (rien de faux a l'ecran)
        if let Err(e) = p.try_save(&ctx.root) {
            log::warn!("enregistrement du profil impossible : {e}");
            self.sfx(ctx, "error");
            self.toast("ui.save_failed");
            return false;
        }
        self.profile = p;
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        true
    }

    /// Lance une requete de sauvegarde en ligne ; false si une autre est en cours.
    fn cloud_send(&mut self, op: CloudOp, id: &str, key: &str, data: Option<String>) -> bool {
        let sent = self.online.cloud(op, id, key, data).is_some();
        if sent {
            self.cloud_id = id.to_string();
        }
        sent
    }

    /// Sauvegarde en ligne : reponses du serveur (lues hors partie), envoi apres chaque partie,
    /// relecture au lancement (et au changement de joueur). Deux appareils joues en meme temps : le
    /// serveur refuse l'envoi parti d'une version depassee, les deux progressions sont reunies et renvoyees.
    fn cloud_frame(&mut self, ctx: &mut Ctx) {
        // ASTP_CLOUD_TEST : tests de la sauvegarde en ligne pilotes par --script (deux dossiers = deux appareils)
        static CLOUD_TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let test = *CLOUD_TEST.get_or_init(|| std::env::var_os("ASTP_CLOUD_TEST").is_some());
        if self.opts.demo || (self.opts.scripted && !test) || self.opts.bench.is_some() || self.run_open {
            return;
        }
        if let Some((op, r)) = self.online.take_cloud() {
            self.cloud_reply(ctx, op, r);
        }
        let Some(c) = self.profile.cloud.clone() else { return };
        if self.online.cloud_busy() || ctx.real_time < self.cloud_retry {
            return;
        }
        if c.dirty {
            let code = self.profile.export_code();
            if self.cloud_send(CloudOp::Push { base: c.rev }, &c.id, &c.key, Some(code.clone())) {
                // garde sur le disque ce qui part : jeu ferme avant la reponse, le prochain lancement le reconnait
                let rupees = self.profile.rupees;
                if let Some(c) = &mut self.profile.cloud {
                    c.sent = Some((profiles::code_hash(&code), rupees));
                }
                self.profile.save_synced(&ctx.root);
                self.cloud_sent = Some((code, rupees));
            }
        } else if self.cloud_checked != Some(self.profile.slot) {
            self.cloud_checked = Some(self.profile.slot);
            self.cloud_send(CloudOp::Fetch, &c.id, &c.key, None);
        }
    }

    fn cloud_reply(&mut self, ctx: &mut Ctx, op: CloudOp, r: Result<CloudReply, String>) {
        // reponse pour le joueur actif (pas un autre emplacement choisi entre-temps)
        let mine = self.profile.cloud.as_ref().is_some_and(|c| c.id == self.cloud_id);
        match (op, r) {
            (CloudOp::Create, Ok(rep)) => {
                self.profile.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: false, rupees: Some(self.profile.rupees), sent: None });
                self.cloud_checked = Some(self.profile.slot);
                self.profile.save_synced(&ctx.root);
                self.sfx(ctx, "relic");
                self.toast("ui.cloud.enabled");
            }
            (CloudOp::Join, Ok(rep)) => match Profile::import_code(&rep.data) {
                Some(mut p) => {
                    // l'ancien joueur reste a cote, au cas ou
                    let _ = storage::write(&ctx.root, &format!("profile_{}.before_link.ron", self.profile.slot + 1), &self.profile.to_text());
                    p.cloud = Some(profiles::CloudLink { id: rep.id, key: rep.key, rev: rep.rev, dirty: false, rupees: Some(p.rupees), sent: None });
                    if self.adopt_profile(ctx, p) {
                        self.cloud_checked = Some(self.profile.slot);
                        self.sfx(ctx, "relic");
                        self.toast("ui.cloud.linked");
                    }
                }
                None => {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.bad_code");
                }
            },
            (CloudOp::Push { .. }, Ok(rep)) if mine && rep.error.is_some() => {
                // un autre appareil a envoye entre-temps : rien n'est ecrase, les deux sont reunies puis
                // renvoyees (reste `dirty`) sur la version du serveur
                let theirs = Profile::import_code(&rep.data);
                if let Some(o) = &theirs {
                    self.profile.merge_server(o, &rep.data);
                    chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                    self.toast("ui.cloud.merged");
                }
                // deja identique au serveur (notre envoi sans reponse) : rien a renvoyer
                let same = self.profile.export_code() == rep.data;
                if let Some(c) = &mut self.profile.cloud {
                    c.rev = rep.rev;
                    c.sent = None;
                    c.dirty = !same;
                    // base commune desormais : la version du serveur
                    c.rupees = theirs.map(|o| o.rupees).or(c.rupees);
                }
                if same {
                    self.profile.save_synced(&ctx.root);
                } else {
                    self.profile.save(&ctx.root);
                }
            }
            (CloudOp::Push { .. }, Ok(rep)) if mine => {
                // change pendant l'envoi (achat...) : reste a envoyer
                let sent = self.cloud_sent.take();
                let same = sent.as_ref().is_some_and(|s| s.0 == self.profile.export_code());
                if let Some(c) = &mut self.profile.cloud {
                    c.rev = rep.rev;
                    c.sent = None;
                    c.dirty = !same;
                    c.rupees = sent.map(|s| s.1).or(c.rupees);
                }
                self.profile.save_synced(&ctx.root);
            }
            (CloudOp::Fetch, Ok(rep)) if mine => {
                // plus recente sur le serveur (jouee sur un autre appareil) et rien a envoyer ici
                let c = self.profile.cloud.clone().unwrap_or_default();
                if rep.rev > c.rev && !c.dirty {
                    if let Some(mut p) = Profile::import_code(&rep.data) {
                        p.cloud = Some(profiles::CloudLink { rev: rep.rev, rupees: Some(p.rupees), ..c });
                        if self.adopt_profile(ctx, p) {
                            self.toast("ui.cloud.synced");
                        }
                    }
                }
            }
            (CloudOp::Code, Ok(rep)) if mine => {
                self.cloud_code = Some((rep.code, ctx.real_time + 600.0));
                self.sfx(ctx, "save_code");
            }
            (CloudOp::Delete, Ok(_)) if mine => {
                self.profile.cloud = None;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "confirm");
                self.toast("ui.cloud.disabled");
            }
            (_, Ok(_)) => {}
            // sauvegarde effacee depuis un autre appareil : le lien est retire, le joueur reste
            (_, Err(e)) if mine && op != CloudOp::Join && (e == "not_found" || e == "HTTP 404") => {
                self.profile.cloud = None;
                self.cloud_code = None;
                self.profile.save(&ctx.root);
                self.toast("ui.cloud.gone");
            }
            (CloudOp::Join, Err(_)) => {
                self.sfx(ctx, "error");
                self.toast("ui.cloud.bad_code");
            }
            (op, Err(e)) => {
                log::warn!("sauvegarde en ligne ({op:?}) : {e}");
                self.cloud_retry = ctx.real_time + 60.0;
                // demande du joueur : il voit l'echec ; envoi ou relecture automatique : nouvel essai sans bruit
                if matches!(op, CloudOp::Create | CloudOp::Code | CloudOp::Delete) {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.failed");
                }
            }
        }
    }

    /// Ajoute la partie terminee (ou abandonnee) au profil. Renvoie les rubis mis en banque.
    /// 1.4.1 : bilan de `--verify` (verificateur des scores) : la partie rejouee, son score recalcule comme
    /// `commit_run` (solo) avec la difficulte et les Sceaux du replay, et si ses modificateurs d'ennemis sont
    /// bien ceux de cette difficulte et de ces Sceaux (`mods_ok`).
    fn verify_report(&self) -> String {
        let w = &self.world;
        let Some(p) = self.watch.as_ref() else {
            return "{}".into();
        };
        let rep = &p.rep;
        let given = self.opts.verify_rules.clone();
        let rules = Profile {
            difficulty: rep.difficulty.or(given.as_ref().map(|g| g.0)).unwrap_or(1),
            seals: if rep.difficulty.is_some() { rep.seals.clone() } else { given.map(|g| g.1).unwrap_or_default() }.into_iter().collect(),
            ..Default::default()
        };
        let want = self.meta.run_mods(&rules);
        let mods_ok = rep.mods.as_ref().is_some_and(|m| {
            let same = |a: f32, b: f32| (a - b).abs() < 1e-4;
            same(m.enemy_hp, want.enemy_hp)
                && same(m.enemy_damage, want.enemy_damage)
                && same(m.enemy_speed, want.enemy_speed)
                && same(m.spawn_rate, want.spawn_rate)
                && (!rep.rules_141 || same(m.boss_tempo, want.boss_tempo))
        });
        // 1.4.3 : partie qu'un joueur a pu faire : ni essai (--god, --give), ni progression ou choix ecrits a la main
        // shortcut: en coop, les choix (`team_cmds`) ne sont pas compares aux tirages ; a faire si des equipes trichent
        let progress = match &rep.coop {
            Some(c) => c.heroes.iter().all(|h| self.meta.mods_possible(&h.mods, &rules.seals, None)) && c.heroes.first().map(|h| &h.mods) == rep.mods.as_ref(),
            None => {
                rep.mods.as_ref().is_some_and(|m| self.meta.mods_possible(m, &rules.seals, Some(&rep.relics)))
                    && rep.reward_wait == REWARD_TICKS
                    && Vec2::from(rep.view) == SIM_HALF
                    && rep.fallback.is_none()
            }
        };
        let fair = !rep.god && rep.give.is_empty() && !p.forged && rep.rules_141 && progress;
        // bareme 1.4.1 (`boss_bonus`, ennemis a 20 points) seulement pour les parties qui l'ont eu : leurs replays
        // gardent la difficulte (pas ceux de 1.4.0), meme avant que le numero de version change
        let seal_n = rep.difficulty.is_some().then(|| self.meta.seal_count(&rules));
        let boss = w.final_at.map(|(t, k)| (k, t, w.final_down.map_or(0, |d| profiles::speed_bonus(d - t))));
        let falls: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.falls).sum();
        // coop : ennemis de toute l'equipe, regles de l'hote (comme `commit_run`)
        let kills: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.kills).sum();
        let (mult, kw) = (self.meta.score_mult(&rules), self.meta.kill_weight(&rules));
        let score = profiles::score(kills, w.time, self.run_bosses, w.won, mult, Some(kw), boss, Some(falls), rules.difficulty, seal_n);
        serde_json::json!({
            "version": rep.version, "map": rep.map, "character": rep.character, "difficulty": rules.difficulty, "seals": rules.seals,
            "ticks": p.tick, "desync": p.desync, "mods_ok": mods_ok, "fair": fair, "score": score, "kills": kills, "players": rep.heroes(), "time": w.time,
            "bosses": self.run_bosses, "won": w.won, "falls": falls, "mult": mult, "checksum": format!("{:x}", w.checksum()),
        })
        .to_string()
    }

    fn commit_run(&mut self, root: &std::path::Path, won: bool) -> u64 {
        if !self.run_open {
            return 0;
        }
        self.run_open = false;
        self.last_score = None;
        self.last_parts = None;
        // essai des replays : la partie passe par l'enregistrement normal (scores, fichier du replay)
        let test = self.chaos(1).is_some();
        // replay de la partie : garde avec elle s'il entre dans les meilleures, envoye avec elle
        // sauvegarde en cours de partie : le replay continue et n'est pas garde (sinon un fichier toutes les 10 s)
        let rec = if self.checkpointing { None } else { self.rec.take() };
        let replay_text = rec.map(|r| r.to_text()).filter(|t| t.len() <= replay::MAX_BYTES);
        if let (Some((path, _)), Some(t)) = (self.opts.replay_out.take_if(|_| !self.checkpointing), &replay_text) {
            let ok = std::fs::write(&path, t).is_ok();
            log::info!("replay : enregistre a la fin de la partie ({ok}), {} octets, empreinte {:x}, score {}", t.len(), self.world.checksum(), self.world.player.kills);
        }
        if (self.opts.demo && !test) || self.opts.bench.is_some() || self.opts.uicheck {
            return 0;
        }
        let before = self.profile.clone();
        // sauvegarde en ligne : envoyee des le retour aux menus (cloud_frame), meme apres un echec
        if let Some(c) = &mut self.profile.cloud {
            c.dirty = true;
        }
        // regles de la partie : celles du defi du jour, de l'hote (coop) ou du joueur
        let rules = self.daily.as_ref().map_or(&self.profile, |d| &d.rules);
        let mult = self.coop_rules.map_or_else(|| self.meta.bank_mult(rules), |r| r.bank);
        let difficulty = self.coop_rules.map_or(rules.difficulty, |r| r.difficulty);
        let w = &self.world;
        let p = &mut self.profile;
        let rec = p.stages.entry(w.map_id.clone()).or_default();
        rec.runs += 1;
        let first_win = won && rec.wins == 0;
        if won {
            rec.wins += 1;
            if rec.best_time <= 0.0 || w.time < rec.best_time {
                rec.best_time = w.time;
            }
            rec.best_difficulty = rec.best_difficulty.max(difficulty as i32);
        }
        // quitte ou double de la diseuse ; coop : multiplicateurs de l'hote
        let banked = (bank_amount(w.player.rupees, won, mult) as f32 * self.run_bank_mult).round() as u64;
        p.rupees += banked;
        let t = &mut p.totals;
        t.runs += 1;
        t.wins += won as u32;
        t.deaths += (!w.player.alive) as u32;
        t.kills += w.player.kills as u64;
        t.bosses += self.run_bosses;
        t.elites += self.run_elites;
        t.chests += self.run_chests;
        t.time += w.time as f64;
        t.rupees += w.player.rupees as u64;
        t.banked += banked;
        t.best_level = t.best_level.max(w.player.level);
        for (k, &n) in self.run_kills.iter().enumerate() {
            if n > 0 {
                *p.bestiary.entry(self.content.enemy_ids[k].clone()).or_default() += n as u64;
            }
        }
        for s in &w.weapons {
            let id = &self.content.weapon_ids[s.id as usize];
            *p.armory.entry(id.clone()).or_default() += 1;
            if self.content.weapons[s.id as usize].evolved {
                p.evolutions.insert(id.clone());
            }
        }
        for s in &w.passives {
            *p.armory.entry(self.content.passive_ids[s.id as usize].clone()).or_default() += 1;
        }
        *p.char_runs.entry(self.opts.character.clone()).or_default() += 1;
        self.caught = (won && self.daily.is_none() && p.wanted.contains(&self.opts.character)).then(|| self.opts.character.clone());
        p.totals.captured += self.caught.is_some() as u32;
        if won && self.daily.is_none() {
            chars::wanted_won(&self.content, p, &self.opts.character);
        }
        // Sceau du hasard : nouveau tirage apres 3 min jouees avec lui (abandon compris), jamais avant
        if self.daily.is_none() && w.time >= crate::meta::CHANCE_RUN_TIME && self.meta.seals.iter().any(|s| !s.good.is_empty() && p.seals.contains(&s.id)) {
            p.chance_seed = p.chance_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(w.time.to_bits() as u64 ^ p.totals.kills);
            p.chance_spins = 0;
        }
        self.last_banked = banked;
        self.last_unlocked = None;
        self.last_relics.clear();
        // 1.4.2 : le defi du jour ne debloque aucune relique (ni celle du stage, ni celles trouvees en partie)
        if won && self.daily.is_none() {
            let mut ids: Vec<String> = self.meta.relic_of(&w.map_id).map(|r| r.id.clone()).into_iter().collect();
            ids.extend(self.run_relics.iter().cloned());
            for id in ids {
                if p.relics.insert(id.clone()) {
                    // emplacement libre : equipee d'office
                    if self.meta.equip_refusal(p, &id).is_none() {
                        p.equipped.push(id.clone());
                    }
                    self.last_relics.push(id);
                }
            }
        }
        if first_win {
            if let Some(k) = self.stage_ids.iter().position(|s| *s == w.map_id) {
                self.last_unlocked = self.stage_ids.get(k + 1).cloned();
            }
        }
        // meilleurs scores du stage : ni les parties quittees (le joueur est encore en vie), ni
        // celles de moins de 30 s (retour 0.6.1) ; coop : score de l'equipe, a part
        let w = &self.world;
        if (!won && w.player.alive) || w.time < crate::profile::MIN_RUN_TIME {
            self.last_chars = chars::newly_unlocked(&self.content, &before, &self.profile);
            let new = self.reveal_secrets();
            self.last_chars.extend(new);
            self.profile.new_chars.extend(self.last_chars.iter().cloned());
            self.profile.save(root);
            return banked;
        }
        // 1.1.4 : boss final apparu : le score s'arrete a son apparition, un bonus recompense sa chute rapide
        let boss = w.final_at.map(|(t, k)| (k, t, w.final_down.map_or(0, |d| profiles::speed_bonus(d - t))));
        // chutes de toute l'equipe (solo : le joueur)
        let run_falls: u32 = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).map(|p| p.falls).sum();
        let rec = match self.coop_rules {
            None => {
                let rules = self.daily.as_ref().map_or(&self.profile, |d| &d.rules);
                let mult = self.meta.score_mult(rules);
                let kw = Some(self.meta.kill_weight(rules));
                ScoreRecord {
                    score: profiles::score(
                        w.player.kills,
                        w.time,
                        self.run_bosses,
                        won,
                        mult,
                        kw,
                        boss,
                        Some(run_falls),
                        rules.difficulty,
                        Some(self.meta.seal_count(rules)),
                    ),
                    time: w.time,
                    kills: w.player.kills,
                    level: w.player.level,
                    bosses: self.run_bosses,
                    won,
                    character: self.opts.character.clone(),
                    difficulty: rules.difficulty,
                    mult,
                    kw,
                    boss,
                    falls: Some(run_falls),
                    version: title::VERSION.to_string(),
                    published: false,
                    team: Vec::new(),
                    seals: Some(rules.seals.iter().cloned().collect()),
                    build: Some(self.run_build(rules)),
                    replay: None,
                    daily: None,
                }
            }
            // coop : ennemis vaincus par toute l'equipe, regles de l'hote ; la meme partie dans chaque jeu
            Some(r) => {
                let heroes: Vec<&sim::world::Player> = {
                    let mut v: Vec<_> = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).collect();
                    v.sort_by_key(|p| p.slot);
                    v
                };
                let kills = heroes.iter().map(|p| p.kills).sum();
                ScoreRecord {
                    score: profiles::score(
                        kills,
                        w.time,
                        self.run_bosses,
                        won,
                        r.score,
                        Some(r.kw),
                        boss,
                        Some(run_falls),
                        r.difficulty,
                        Some(r.seals as usize),
                    ),
                    time: w.time,
                    kills,
                    level: heroes.iter().map(|p| p.level).max().unwrap_or(1),
                    bosses: self.run_bosses,
                    won,
                    character: self.coop_chars.clone(),
                    difficulty: r.difficulty,
                    mult: r.score,
                    kw: Some(r.kw),
                    boss,
                    falls: Some(run_falls),
                    version: title::VERSION.to_string(),
                    published: false,
                    team: self.coop_names.clone(),
                    seals: Some(self.coop_seals.clone()),
                    build: None,
                    replay: None,
                    daily: None,
                }
            }
        };
        let score = rec.score;
        self.last_parts = profiles::parts_of(&rec);
        let mut rec = rec;
        rec.replay = replay_text.as_deref().map(replay::key_of);
        // 1.4.2 : partie du defi du jour : son jour et son stage (avant la publication automatique, qui la marque)
        rec.daily = self.daily.as_ref().map(|d| (d.day, w.map_id.clone()));
        // defi du jour : chaque partie d'au moins 3 min (mort ou victoire) est envoyee, la meilleure compte
        if let Some(d) = self.daily.as_ref().filter(|_| w.time >= crate::meta::DAILY_RUN_TIME) {
            if !self.checkpointing {
                self.online.submit_daily(&self.submission(w.map_id.clone(), &rec, self.profile.name.clone(), replay_text.clone()), d.day);
            }
            self.profile.daily_days.insert(d.day);
        }
        // essai --demo : jamais sur le vrai classement, seulement sur un serveur d'essai
        if won && !self.profile.auto_publish_off && (!self.opts.demo || std::env::var_os("ASTP_SERVER").is_some()) {
            let name = rec.team.first().cloned().unwrap_or_else(|| self.profile.name.clone());
            self.auto_publish = Some((w.map_id.clone(), rec.clone(), name));
        }
        // 1.4.2 : partie du defi du jour : a part, la meilleure de chaque jour (pas dans les meilleures du stage)
        if rec.daily.is_some() {
            let key = rec.replay.clone();
            let (kept, drop) = self.profile.add_daily(rec);
            if let (true, Some(t), Some(k)) = (kept, &replay_text, &key) {
                if let Err(e) = storage::write(root, &replay::file(k), t) {
                    log::warn!("replay non garde : {e}");
                }
            }
            if let Some(k) = drop {
                storage::remove(root, &replay::file(&k));
            }
            self.last_score = Some((score, false));
        } else {
            let players = rec.team.len().max(1);
            let had = !self.profile.score_list(&w.map_id, players).is_empty();
            let keys = |p: &Profile| p.score_list(&w.map_id, players).iter().filter_map(|r| r.replay.clone()).collect::<Vec<_>>();
            let before_keys = keys(&self.profile);
            let place = self.profile.add_score(&w.map_id, rec);
            // fichiers des replays : celui de la partie si elle est gardee, plus celui de la partie sortie de la liste
            // shortcut: navigateur (localStorage ~5 Mo) : un replay qui ne tient plus n'est pas garde (erreur ignoree)
            let after_keys = keys(&self.profile);
            if let (Some(t), Some(k)) = (&replay_text, after_keys.iter().find(|k| !before_keys.contains(k))) {
                if let Err(e) = storage::write(root, &replay::file(k), t) {
                    log::warn!("replay non garde : {e}");
                }
            }
            for k in before_keys.iter().filter(|k| !after_keys.contains(k)) {
                storage::remove(root, &replay::file(k));
            }
            self.last_score = Some((score, had && place == Some(0)));
        }
        self.last_chars = chars::newly_unlocked(&self.content, &before, &self.profile);
        let new = self.reveal_secrets();
        self.last_chars.extend(new);
        self.profile.new_chars.extend(self.last_chars.iter().cloned());
        self.profile.save(root);
        banked
    }

    /// Personnages secrets que le profil vient de reveler (tous les trophees) : visibles et debloques.
    fn reveal_secrets(&mut self) -> Vec<String> {
        let hidden = |c: &sim::defs::Content| c.characters.iter().filter(|(_, d)| d.hidden).map(|(id, _)| id.clone()).collect::<Vec<_>>();
        let before = hidden(&self.content);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        let after = hidden(&self.content);
        before.into_iter().filter(|id| !after.contains(id)).collect()
    }

    /// Un pas de partie solo. Faux : fin des commandes du replay en lecture.
    fn step(&mut self, ctx: &mut Ctx) -> bool {
        if self.watch.as_ref().is_some_and(|w| w.rep.coop.is_some()) {
            return self.watch_coop_step(ctx);
        }
        // commande compacte, comme en coop : la meme au replay (deplacement et visee arrondis ;
        // pack(unpack(v)) n'est pas toujours v : le replay prend la valeur enregistree telle quelle)
        let packed = if self.watch.is_some() {
            self.watch_tick_acts();
            let Some(w) = self.watch.as_mut() else { return false };
            match w.next_input() {
                Some(v) => v,
                None => {
                    w.paused = true;
                    return false;
                }
            }
        } else {
            // essai des replays : bonus garde change (menu Pause) de temps en temps
            if self.chaos(1).is_some() && self.world.ticks % 1500 == 700 {
                let o = if self.fallback == Some(Offer::Heal) { Offer::Rupees } else { Offer::Heal };
                self.fallback = Some(o);
                self.rec_act(Act::Fallback { o });
            }
            // et les sauvegardes de la partie en cours du navigateur et d'Android (toutes les 10 s)
            if self.chaos(1).is_some() && self.world.ticks % 600 == 300 {
                self.save_run_checkpoint(ctx);
            }
            let input = self.read_input(ctx);
            crate::coop::pack(&input)
        };
        let input = crate::coop::unpack(packed);
        let t = self.world.ticks;
        if let Some(r) = &mut self.rec {
            if self.world.view_half != self.rec_view {
                self.rec_view = self.world.view_half;
                r.push_act(t, replay::view_act(self.rec_view));
            }
            r.push_input(packed);
        }
        // les appuis accumules pendant un menu ne doivent pas declencher de dash au retour
        self.suppress = false;
        self.world.tick(&input);
        let t = self.world.ticks;
        if t.is_multiple_of(replay::SUM_EVERY) && (self.rec.is_some() || self.watch.is_some()) {
            let sum = self.world.checksum();
            if let Some(r) = &mut self.rec {
                r.push_sum(t, sum);
            }
            if let Some(w) = &mut self.watch {
                w.check_sum(t, sum);
            }
        }
        self.on_events(ctx);
        self.bench_refill();
        if matches!(self.state, State::Playing) {
            self.check_pending(ctx);
        }
        // essai : partie enregistree jusqu'au pas demande, puis fermeture
        if let (Some((path, n)), Some(r)) = (&self.opts.replay_out, &self.rec) {
            if self.world.ticks >= *n {
                let path = path.clone();
                let text = r.to_text();
                let ok = std::fs::write(&path, &text).is_ok();
                log::info!("replay : enregistre {} pas, {} choix, {} octets ({ok}), empreinte {:x}, score {}", r.ticks(), r.acts.len(), text.len(), self.world.checksum(), self.world.player.kills);
                self.opts.replay_out = None;
                self.rec = None;
                ctx.quit();
            }
        }
        true
    }

    /// Replay : choix faits a ce pas hors des menus (taille d'ecran, bonus de niveau garde).
    fn watch_tick_acts(&mut self) {
        let t = self.world.ticks;
        loop {
            let Some(w) = self.watch.as_mut() else { return };
            match w.peek_act(t).cloned() {
                Some(Act::View { x, y }) => {
                    w.take_act(t);
                    self.world.view_half = Vec2::new(x, y);
                    self.forged("ecran", Vec2::new(x, y) != SIM_HALF);
                }
                Some(Act::Fallback { o }) => {
                    w.take_act(t);
                    self.fallback = Some(o);
                    self.forged("bonus garde", !matches!(o, Offer::Heal | Offer::Rupees));
                }
                // choix d'un menu qui ne s'est pas ouvert : la partie a diverge
                Some(_) if w.rep.acts.iter().any(|(at, _)| *at < t) && w.desync.is_none() => {
                    w.desync = Some(t);
                    return;
                }
                _ => return,
            }
        }
    }

    /// Choix enregistre : au pas courant de la partie en cours d'enregistrement.
    fn rec_act(&mut self, a: Act) {
        // coop : les choix de tous sont deja enregistres a leur pas (`Replay::team_cmds`)
        if self.coop_run() {
            return;
        }
        let t = self.world.ticks;
        if let Some(r) = &mut self.rec {
            r.push_act(t, a);
        }
    }

    /// Replay : le choix du menu ouvert a ce pas (None : pas encore, ou plus rien : la partie a diverge).
    fn watch_act(&mut self) -> Option<Act> {
        let t = self.world.ticks;
        let w = self.watch.as_mut()?;
        let a = w.take_act(t);
        if a.is_none() && w.desync.is_none() {
            w.desync = Some(t);
        }
        a
    }

    /// Replay : note un choix que le jeu n'aurait pas propose (`Player::forged`).
    fn forged(&mut self, what: &str, yes: bool) {
        if let Some(w) = self.watch.as_mut().filter(|_| yes) {
            log::warn!("replay : choix impossible au pas {} ({what})", w.tick);
            w.forged = true;
        }
    }

    /// Replay : saut en cours (+/- 30 s, clic sur la barre).
    fn seeking(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| w.seek.is_some())
    }

    /// Replay : saut vers le pas demande. En arriere, la partie reprend du debut ; les pas sont joues
    /// sans image ni son (SEEK_STEPS par image), les menus se choisissent aussitot.
    fn seek_steps(&mut self, ctx: &mut Ctx) {
        let Some(w) = self.watch.as_mut() else { return };
        let Some(target) = w.seek else { return };
        if target < w.tick {
            let mut p = replay::Player::new(w.rep.clone());
            (p.speed, p.paused, p.seek) = (w.speed, w.paused, Some(target));
            self.watch = Some(p);
            self.restart(ctx);
        }
        for _ in 0..SEEK_STEPS {
            let at = self.watch.as_ref().map_or(0, |w| w.tick);
            if at >= target || self.state.frozen() || !self.step(ctx) {
                break;
            }
        }
        let Some(w) = self.watch.as_mut() else { return };
        if w.tick >= target || w.ended {
            w.seek = None;
            self.juice.clear();
            self.hud.toasts.clear();
        }
    }

    /// Essai --demo --replay-out : choix au hasard dans les menus (cartes, relance, passe, potions)
    /// pour que le replay rejoue tous les genres de choix. None hors de cet essai.
    fn chaos(&self, n: usize) -> Option<usize> {
        let h = (self.world.ticks ^ ((self.world.mods.rerolls as u64) << 40) ^ self.opts.seed.rotate_left(20)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
        (self.opts.demo && self.opts.replay_out.is_some() && n > 0).then_some(h as usize % n)
    }

    /// Debut d'une partie solo : enregistrement du replay (pas en essai, demo, test ni replay).
    fn start_recording(&mut self) {
        let o = &self.opts;
        let skip = self.coop.is_some() || self.watch.is_some() || (o.demo && o.replay_out.is_none()) || o.scripted || o.uicheck || o.bench.is_some() || (o.god && o.replay_out.is_none()) || o.start_time > 0.0 || (!o.give.is_empty() && o.replay_out.is_none());
        self.rec = None;
        if skip {
            return;
        }
        self.rec_view = self.world.view_half;
        self.rec = Some(Replay {
            format: replay::FORMAT,
            version: title::VERSION.to_string(),
            seed: o.seed,
            map: o.map.clone(),
            character: o.character.clone(),
            skin: self.profile.skins.get(&o.character).copied(),
            // demo : aucun modificateur applique (voir `apply_mods`)
            mods: (!o.demo || o.replay_out.is_some()).then(|| self.world.mods.clone()),
            locked: self.world.locked_weapons.clone(),
            view: [self.rec_view.x, self.rec_view.y],
            reward_wait: if self.coop_run() { 0 } else { REWARD_TICKS },
            merchant_salt: self.merchant_salt,
            relics: self.active_relics().iter().map(|r| r.id.clone()).collect(),
            fallback: self.fallback,
            rules_141: self.world.rules_141,
            difficulty: Some(self.daily.as_ref().map_or(&self.profile, |d| &d.rules).difficulty),
            seals: self.daily.as_ref().map_or(&self.profile, |d| &d.rules).seals.iter().cloned().collect(),
            god: self.opts.god,
            give: self.opts.give.clone(),
            ..Default::default()
        });
    }

    /// Lance un replay ; `scores` : l'ecran des Classements (onglet, stage, joueurs) a retrouver ensuite.
    fn start_replay(&mut self, ctx: &mut Ctx, rep: Replay, name: String, scores: (usize, usize, usize, usize)) {
        if !rep.playable(title::VERSION) || !self.content.characters.contains_key(&rep.character) || !self.stage_ids.contains(&rep.map) {
            self.sfx(ctx, "error");
            self.hub_toast = (self.lang.get("ui.replay_version").replace("{v}", &rep.version), 4.0);
            return;
        }
        // le profil regarde n'est qu'une copie (couleur du personnage de la partie) : rien n'est enregistre
        let mut copy = self.profile.clone();
        if let Some(k) = rep.skin {
            copy.skins.insert(rep.character.clone(), k);
        }
        self.watch_back = Some(WatchBack {
            profile: std::mem::replace(&mut self.profile, copy),
            opts: self.opts.clone(),
            daily: self.daily.take(),
            fallback: self.fallback,
            scores,
            name,
        });
        // decor du stage, personnage et sa couleur : ceux de la partie
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        // coop : la couleur de l'hote (celle qu'il montrait aux autres)
        if let Some(h) = rep.coop.as_ref().and_then(|c| c.heroes.first()) {
            if let Some(d) = self.content.characters.get_mut(&h.character).filter(|d| d.skins.iter().any(|s| s.0 == h.skin)) {
                d.sprite.clone_from(&h.skin);
            }
        }
        self.opts.character = rep.character.clone();
        self.set_map(ctx, &rep.map);
        self.opts.seed = rep.seed;
        self.opts.start_time = 0.0;
        // ceux de la partie (essais --demo --replay-out) ; --replay-in les garde aussi pour les anciens fichiers
        if self.opts.replay_in.is_none() {
            self.opts.give.clear();
            self.opts.god = false;
        }
        self.opts.god |= rep.god;
        if !rep.give.is_empty() {
            self.opts.give.clone_from(&rep.give);
        }
        self.build_view = None;
        self.run_open = false;
        replay::set_watching(true);
        self.watch = Some(replay::Player::new(rep));
        log::info!("replay : lecture");
        self.restart(ctx);
    }

    /// Fin du replay : le spectateur retrouve son profil et les Classements.
    fn exit_replay(&mut self, ctx: &mut Ctx) {
        if let Some(w) = self.watch.as_ref().filter(|_| self.opts.replay_in.is_some()) {
            log::info!("replay : arrete au pas {} sur {}, ecart {:?}, empreinte {:x}, score {}", w.tick, w.rep.ticks(), w.desync, self.world.checksum(), self.world.player.kills);
            // --verify : une victoire sur Ganon passe par la fin du jeu, pas par la fin du replay
            if self.opts.verify {
                println!("{}", self.verify_report());
            }
            ctx.quit();
        }
        let Some(b) = self.watch_back.take() else { return };
        self.watch = None;
        self.rec = None;
        // replay de coop : ses heros et les regles de son hote ne restent pas
        self.coop_rules = None;
        self.others_vis.clear();
        self.coop_names.clear();
        self.coop_seals.clear();
        self.coop_chars.clear();
        self.profile = b.profile;
        self.opts = b.opts;
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        let map = self.opts.map.clone();
        self.set_map(ctx, &map);
        self.fallback = b.fallback;
        self.pending_unlocks.clear();
        self.run_open = false;
        replay::set_watching(false);
        self.quit_to_title(ctx);
        self.daily = b.daily;
        let (tab, sel, stage, players) = b.scores;
        self.state = if tab == BACK_TO_TITLE { State::Title { sel } } else { State::Scores { tab, sel, stage, players } };
    }

    /// Retour a l'ecran titre (partie abandonnee).
    /// Debut de l'ecran de victoire : negatif pendant la scene du tampon « Capture ».
    fn victory_t0(&self) -> f32 {
        if self.caught.is_some() { -chars::CAPTURE_LEN } else { 0.0 }
    }

    fn quit_to_title(&mut self, ctx: &mut Ctx) {
        let root = ctx.root.clone();
        let was_open = self.run_open;
        self.commit_run(&root, false);
        self.daily = None;
        if was_open {
            self.collect_unlocks();
        }
        self.state = if self.pending_unlocks.is_empty() {
            State::Title { sel: 0 }
        } else {
            State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Title }
        };
        self.menu_t = 0.0;
        self.thunder = None;
        self.juice.clear();
        self.director.clear();
        ctx.audio.stop_music(0.3);
        let id = self.menu_music();
        self.play_music(ctx, &id, 0.8);
        ctx.audio.duck_music(1.0, 0.2);
    }

    /// Fin de partie : classement mondial de la map jouee (classement du jour pour un defi du jour).
    fn run_board(&mut self, ctx: &mut Ctx) {
        let players = self.coop_names.len().max(1);
        let tab = if self.daily.is_some() { scores::DAILY } else { scores::WORLD };
        let stage = self.stage_ids.iter().position(|s| *s == self.world.map_id).unwrap_or(0);
        self.coop_close();
        self.quit_to_title(ctx);
        if matches!(self.state, State::Title { .. }) {
            self.slots = profiles::all_slots(&ctx.root);
            self.state = State::Scores { tab, sel: hub::TABS_ROW, stage, players };
        }
    }

    /// Musique de l'ecran titre : celle choisie au juke-box, sinon celle par defaut.
    fn menu_music(&self) -> String {
        shop::title_music(&self.meta, &self.profile).map(str::to_string).unwrap_or_else(|| self.audio_cfg.menu_music.clone())
    }

    fn make_world(content: &Content, opts: &Options) -> World {
        let mut w = World::new(content.clone(), &opts.character, &opts.map, opts.seed);
        w.view_half = SIM_HALF;
        if opts.start_time > 0.0 {
            w.skip_to(opts.start_time);
        }
        for id in &opts.give {
            if let Some(k) = content.weapon_index(id) {
                match w.weapon_level(k) {
                    Some(_) => w.apply_offer(Offer::UpgradeWeapon(k)),
                    None => w.apply_offer(Offer::NewWeapon(k)),
                }
            } else if let Some(k) = content.passive_index(id) {
                match w.passive_level(k) {
                    Some(_) => w.apply_offer(Offer::UpgradePassive(k)),
                    None => w.apply_offer(Offer::NewPassive(k)),
                }
            } else if id == "chest" || id == "big_chest" {
                // coffre ouvert des le debut (essais des evolutions)
                w.pending_chests.push(id == "big_chest");
            } else if id == "thief" {
                // essais : le voleur (Boo) arrive tout de suite
                w.thief_t = 0.0;
            } else if id == "bobomb" {
                // essais : une Bob-omb tout pres (souffle de l'ecran)
                if let Some(k) = w.bomb_kind {
                    let at = w.player.pos + Vec2::new(70.0, 20.0);
                    w.spawn_enemy(k, at);
                }
            } else if id == "encounter" {
                // essais : un champion errant tout de suite
                w.encounter_t = 0.0;
            } else if id == "reward" {
                w.pending_rewards += 1;
            } else if id == "relics" {
                // captures : reliques du HUD (voir Game::new)
            } else if id == "star" {
                // essais : etoile active des le depart
                w.player.star = World::STAR_TIME;
            } else if id == "star_drop" {
                // essais : une etoile a ramasser juste a cote (jingle et volume)
                w.pickups.spawn(PickupKind::Star, 0, w.player.pos + Vec2::new(0.0, -20.0), Vec2::ZERO, 0.0);
            } else if id == "drops" {
                // essais : les objets rares du decor au sol
                for (k, kind) in [PickupKind::Magnet, PickupKind::Fairy, PickupKind::Medallion, PickupKind::Star].into_iter().enumerate() {
                    let at = w.player.pos + Vec2::new(-30.0 + k as f32 * 30.0, -40.0);
                    w.pickups.spawn(kind, 0, at, Vec2::ZERO, 0.0);
                }
            } else {
                log::warn!("--give : inconnu {id}");
            }
        }
        w.player.god = opts.god;
        if let Some(n) = opts.bench {
            w.spawning = false;
            w.player.god = true;
            let kinds: Vec<u16> = ["soldier_green", "soldier_blue", "rat", "rope", "keese"]
                .iter()
                .filter_map(|k| content.enemy_index(k))
                .collect();
            for i in 0..n {
                let k = kinds[i as usize % kinds.len()];
                let p = w.player.pos + w.rng.dir() * w.rng.range(40.0, SIM_HALF.length());
                w.spawn_enemy(k, p);
            }
        }
        w
    }

    fn play_music(&mut self, ctx: &mut Ctx, id: &str, fade: f32) {
        if let Some(def) = self.audio_cfg.music_def(id) {
            let root = ctx.root.clone();
            ctx.audio.play_music(id, &def, &root, fade);
        } else {
            log::warn!("musique inconnue : {id}");
        }
    }

    fn start_music(&mut self, ctx: &mut Ctx) {
        let id = self.world.map.music.clone();
        self.play_music(ctx, &id, 1.0);
        ctx.audio.duck_music(1.0, 0.2);
        self.boss_music = false;
        // navigateur : les musiques des boss sont telechargees et decodees des maintenant
        for id in [self.world.map.boss_music.clone(), self.world.map.final_music.clone()] {
            if let Some(def) = self.audio_cfg.music_def(&id) {
                ctx.audio.prefetch(&def);
            }
        }
    }

    fn restart(&mut self, ctx: &mut Ctx) {
        let root = ctx.root.clone();
        self.commit_run(&root, false);
        // personnage joue : il n'est plus nouveau
        if self.profile.new_chars.remove(&self.opts.character) {
            self.profile.save(&root);
        }
        self.run_open = true;
        self.run_relics.clear();
        self.run_new_weapons.clear();
        self.witch_offer.clear();
        self.reward_fx = None;
        // marchand : d'autres armes a chaque partie ; defi du jour : le meme pour tous ; replay : le sien
        self.merchant_salt = match &self.watch {
            Some(w) => w.rep.merchant_salt,
            None if self.daily.is_some() || self.coop.is_some() => 0,
            None => {
                let t = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64 | 1);
                // partie normale : tout le hasard change aussi (sorciere, coffres, buissons, niveaux) ; seule une
                // graine donnee en ligne de commande reste fixe (essais)
                if !self.opts.seed_fixed {
                    self.opts.seed = t.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
                }
                t
            }
        };
        self.witch_visits = 0;
        log::info!("partie : graine {:x}, marchand {:x}", self.opts.seed, self.merchant_salt);
        self.fortune_played = [false; 2];
        // Avis de recherche : rubis en plus pour toute la partie (la diseuse multiplie ensuite)
        self.run_bank_mult = if self.daily.is_none() && self.profile.wanted.contains(&self.opts.character) { chars::WANTED_BANK } else { 1.0 };
        self.npc_met = None;
        self.drink = None;
        self.pending_unlocks.clear();
        self.run_kills.iter_mut().for_each(|k| *k = 0);
        self.run_bosses = 0;
        self.run_elites = 0;
        self.run_chests = 0;
        self.thunder = None;
        ctx.audio.stop_ambience(0.5);
        self.world = Self::make_world(&self.content, &self.opts);
        self.fallback = None;
        // nouvelle partie : directement au zoom choisi
        self.zoom = ZOOMS[self.settings.zoom as usize % ZOOMS.len()];
        self.world.shot_hit = self.shot_hit.clone();
        self.apply_mods();
        self.test_mods();
        self.juice.clear();
        self.hud = Hud::new();
        self.hud.relics = self.relic_icons(&ctx.atlas);
        self.director.clear();
        self.state = State::Playing;
        self.run_rng = Rng::new(self.opts.seed ^ 0x5eed_7a11);
        self.start_recording();
        if let Some(w) = &self.watch {
            self.world.view_half = Vec2::new(w.rep.view[0], w.rep.view[1]);
            self.fallback = w.rep.fallback;
            self.world.set_rules_141(w.rep.rules_141);
            // 1.4.2 : replay d'une version precedente : ses 25 rubis du niveau maximum
            if replay::LEGACY_FALLBACK.contains(&w.rep.version.as_str()) {
                self.world.content.rules.fallback_rupees = replay::LEGACY_FALLBACK_RUPEES;
            }
            // rien de la partie regardee ne compte pour le spectateur
            self.run_open = false;
        }
        self.watch_coop_world(ctx);
        // 1.3.0 : le marchand d'armes attend pres du depart, une fois le 7e stage gagne (1.4.1) ; replay :
        // seulement si le joueur lui a parle
        let watched_merchant = self.watch.as_ref().map(|w| w.rep.acts.iter().any(|(_, a)| matches!(a, Act::Merchant { .. })));
        if self.coop.is_none() && self.daily.is_none() && !self.opts.demo && self.opts.bench.is_none() && watched_merchant.unwrap_or_else(|| self.merchant_open()) {
            self.world.add_npc(sim::npc::NpcKind::Merchant, self.world.player.pos + npcs::MERCHANT_AT);
        }
        // Sceau du hasard : le joueur voit d'abord ce qu'il a tire (tournages scriptes compris : leur profil n'a pas de sceau)
        if self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.uicheck && self.opts.bench.is_none() && self.chance().is_some() {
            // 1.3.0 : hors defi du jour, roulette : garder le tirage ou le relancer (prix remis a 5 000 a
            // chaque depart ; une relance relance la partie et garde la roulette en cours)
            self.state = match self.chance() {
                Some((_, d)) if self.daily.is_none() => {
                    let paid = self.profile.chance_spins;
                    self.chance_roll.get_or_insert_with(|| crate::chance_roll::Roll { paid, ..crate::chance_roll::Roll::new(d) });
                    State::Chance { t: 0.0, sel: crate::chance_roll::PLAY }
                }
                _ => State::ChanceReveal { t: 0.0 },
            };
        }
        // premiere partie seul : la fee explique les bases (une fois par profil)
        if !self.profile.fairy_intro && self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.scripted && !self.opts.uicheck && self.opts.bench.is_none() {
            self.profile.fairy_intro = true;
            self.profile.save(&ctx.root);
            self.sfx(ctx, "fairy");
            self.state = State::Fairy { talk: fairy_tip::Talk::Intro, page: 0, t: 0.0, ask: None };
        }
        // 1.3.0 : le heros arrive dans le monde (pas a la relance de la roulette, qui garde la scene)
        if self.coop.is_none() && self.watch.is_none() && !self.opts.demo && !self.opts.uicheck && self.opts.bench.is_none() && self.chance_roll.as_ref().is_none_or(|r| r.spins == 0) {
            self.after_arrival = Some(std::mem::replace(&mut self.state, State::Arrival { t: 0.0 }));
        }
        self.cam = None;
        self.rupee_chain = 0;
        self.suppress = true;
        // 1.3.0 : relance de la roulette : la musique du stage continue
        if self.chance_roll.as_ref().is_none_or(|r| r.spins == 0) {
            ctx.audio.stop_music(0.2);
            self.start_music(ctx);
        }
    }

    fn sfx(&mut self, ctx: &mut Ctx, event: &str) {
        self.sfx_p(ctx, event, 1.0, 1.0);
    }

    /// Son propre a un ennemi (« shot.agahnim »...), sinon le son commun de l'evenement.
    fn sfx_enemy(&mut self, ctx: &mut Ctx, event: &str, kind: u16) {
        let prefix = if event == "enemy_shot" { "shot" } else { event };
        let key = format!("{prefix}.{}", self.content.enemy_ids[kind as usize]);
        if self.audio_cfg.events.contains_key(&key) {
            self.sfx(ctx, &key);
        } else {
            self.sfx(ctx, event);
        }
    }

    fn sfx_p(&mut self, ctx: &mut Ctx, event: &str, gain: f32, pitch: f32) {
        if self.seeking() {
            return;
        }
        let Some(list) = self.audio_cfg.events.get(event) else { return };
        if list.is_empty() {
            return;
        }
        let name = &list[self.rng.below(list.len() as u32) as usize];
        ctx.audio.play(name, gain, pitch);
    }

    /// Lit les commandes de jeu (pas de simulation).
    fn read_input(&mut self, ctx: &Ctx) -> PlayerInput {
        if self.opts.bench.is_some() {
            self.bench_angle += DT * 0.5;
            return PlayerInput {
                move_dir: Vec2::from_angle(self.bench_angle) * 0.8,
                aim: None,
                attack: false,
                dash: self.world.ticks.is_multiple_of(150),
                toggle_auto: false,
            };
        }
        if self.opts.demo {
            return self.demo_input();
        }
        let i = &ctx.input;
        let b = &self.bindings;
        let mut mv = Vec2::ZERO;
        if i.action(b, "up") {
            mv.y -= 1.0;
        }
        if i.action(b, "down") {
            mv.y += 1.0;
        }
        if i.action(b, "left") {
            mv.x -= 1.0;
        }
        if i.action(b, "right") {
            mv.x += 1.0;
        }
        let t = self.touch.read(i, ctx.scale as f32);
        let mv = (mv.normalize_or_zero() + i.stick(false) + t.mv).clamp_length_max(1.0);
        // visee tactile (doigt a droite) : l'epee frappe dans sa direction
        let attack = i.action(b, "attack") || t.aim.is_some() || t.attack;
        let dash = !self.suppress && (i.action_pressed(b, "dash") || t.dash);
        let toggle_auto = !self.suppress && (i.action_pressed(b, "toggle_auto") || t.toggle);
        let aim = match i.last_device {
            Device::Mouse => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let off = (Vec2::new(ctx.view.x, ctx.view.y) * ctx.scale as f32 * 0.5).round();
                let m = cam + (i.mouse_px - off) / (ctx.scale as f32 * self.view_zoom);
                Some(m - (self.world.player.pos - Vec2::new(0.0, 8.0)))
            }
            Device::Gamepad => {
                let r = i.stick(true);
                (r.length_squared() > 0.05).then_some(r)
            }
            Device::Touch => t.aim,
            Device::Keyboard => None,
        };
        PlayerInput { move_dir: mv, aim, attack, dash, toggle_auto }
    }

    /// Pilote du mode demo : garde ses distances, ramasse les rubis et les coffres, esquive au dash.
    /// Sert aux captures et a juger l'equilibrage sans joueur.
    fn demo_input(&mut self) -> PlayerInput {
        let w = &self.world;
        let me = w.player.pos;
        let mut flee = Vec2::ZERO;
        let mut close = 0;
        let mut crowd = 0;
        let mut nearest: Option<(f32, Vec2)> = None;
        for &p in &w.horde.pos {
            let d = me - p;
            let l2 = d.length_squared();
            if l2 < 60.0 * 60.0 {
                let l = l2.sqrt().max(1.0);
                flee += d / l * (60.0 - l) / 60.0;
                crowd += 1;
                if l < 22.0 {
                    close += 1;
                }
            }
            if nearest.is_none_or(|n| l2 < n.0) {
                nearest = Some((l2, -d));
            }
        }
        // peu d'ennemis autour : va au contact (portee de l'epee), sinon recule
        if crowd <= 5 {
            if let Some((l2, d)) = nearest {
                let l = l2.sqrt();
                let want = if l > 24.0 { d / l } else { -d / l.max(1.0) * 0.5 + d.perp() / l.max(1.0) };
                flee = flee * 0.5 + want;
            }
        }
        for s in &w.shots {
            let d = me - s.pos;
            if d.length_squared() < 40.0 * 40.0 {
                flee += d.normalize_or_zero() * 1.5;
            }
        }
        // objet le plus proche (les coffres comptent double)
        let pk = &w.pickups;
        let mut target: Option<(f32, Vec2)> = None;
        for i in 0..pk.len() {
            let d = pk.pos[i] - me;
            let mut l = d.length();
            if pk.kind[i].is_chest() {
                l *= 0.5;
            }
            if l < 180.0 && target.is_none_or(|t| l < t.0) {
                target = Some((l, d));
            }
        }
        // essai des replays : va voir la sorciere et la diseuse
        if self.chaos(1).is_some() {
            if let Some(n) = w.npcs.first() {
                target = Some((0.0, n.pos - me));
            }
        }
        // boss final vaincu : sort par le portail (essais jusqu'a l'ecran de victoire)
        if let Some(p) = w.portal {
            target = Some((0.0, p - me));
        }
        self.bench_angle += DT * 0.35;
        let wander = Vec2::from_angle(self.bench_angle) * 0.35;
        let seek = target.map(|t| t.1.normalize_or_zero() * 0.8).unwrap_or(wander);
        let mut mv = (flee * 1.6 + seek).clamp_length_max(1.0);
        if self.opts.cinematic {
            // filme : direction lissee (~0,4 s) et toujours en marche, pour un mouvement naturel a l'image
            let want = (mv + wander * 2.0).normalize_or(self.demo_mv);
            self.demo_mv = self.demo_mv.lerp(want, 1.0 - (-DT / 0.4).exp());
            mv = self.demo_mv.normalize_or_zero() * self.demo_mv.length().clamp(0.75, 1.0);
        }
        PlayerInput { move_dir: mv, aim: None, attack: false, dash: close >= 3 && w.player.dash_cd <= 0.0, toggle_auto: false }
    }

    fn weapon_sfx(&mut self, ctx: &mut Ctx, weapon: u16) {
        if let Some(d) = self.content.weapons.get(weapon as usize) {
            let key = d.sfx.clone();
            if !key.is_empty() {
                self.sfx(ctx, &key);
            }
        }
    }

    fn on_events(&mut self, ctx: &mut Ctx) {
        let mut evs = std::mem::take(&mut self.events);
        evs.clear();
        evs.append(&mut self.world.events);
        self.tick_area_hits = 0;
        // souffle de Bob-omb : les morts en masse restent sobres, le souffle fait le spectacle
        let clearing = evs.iter().any(|e| matches!(e, Event::ScreenClear { .. }));
        for ev in evs.iter().copied() {
            match ev {
                Event::Swing { weapon, .. } => {
                    self.weapon_sfx(ctx, weapon);
                    if self.content.weapons[weapon as usize].beam.is_some() {
                        self.sfx(ctx, "beam");
                    }
                }
                Event::Fire { weapon, .. } => self.weapon_sfx(ctx, weapon),
                Event::Dash { pos, dir } => {
                    self.sfx(ctx, "dash");
                    self.juice.anim(self.vis.dust, pos - dir * 4.0, 0.3);
                    self.juice.debris(pos, -dir, 5, [0.85, 0.8, 0.6, 1.0], 50.0, false);
                    self.juice.add_trauma(0.08, 0.3);
                }
                Event::EnemyHit { pos, kind, damage, crit, dir, weapon } => {
                    let boss = self.content.enemies[kind as usize].boss;
                    // brulure et flammes au sol : discret, sans etincelle ni son
                    if weapon == u16::MAX || dir == Vec2::ZERO {
                        self.juice.number(pos - Vec2::new(0.0, 14.0), damage, NumKind::Dot);
                        continue;
                    }
                    // nuage de poudre : touches continues, discretes (petits chiffres, sans son)
                    if self.content.weapons[weapon as usize].kind == WeaponKind::Aura && !crit {
                        self.juice.number(pos - Vec2::new(0.0, 14.0), damage, NumKind::Dot);
                        continue;
                    }
                    if matches!(
                        self.content.weapons[weapon as usize].kind,
                        WeaponKind::Lob | WeaponKind::Slam | WeaponKind::Storm | WeaponKind::Pillars
                    ) {
                        self.tick_area_hits += 1;
                    }
                    let nk = if boss {
                        NumKind::Boss
                    } else if crit {
                        NumKind::Crit
                    } else {
                        NumKind::Normal
                    };
                    let top = if boss { 58.0 } else { 14.0 };
                    self.juice.number(pos - Vec2::new(0.0, top), damage, nk);
                    let rot = dir.y.atan2(dir.x) + FRAC_PI_4;
                    self.juice.anim_rot(self.vis.spark, pos - Vec2::new(0.0, 9.0) - dir * 3.0, 0.1, rot);
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), dir, 1, [1.0, 1.0, 0.8, 1.0], 90.0, true);
                    if boss {
                        self.sfx(ctx, "boss_hit");
                    } else if crit {
                        self.sfx(ctx, "enemy_crit");
                        self.juice.add_trauma(0.1, 0.3);
                    } else {
                        self.sfx(ctx, "enemy_hit");
                    }
                }
                Event::EnemyKilled { pos, dir, elite, kind } => {
                    if let Some(n) = self.run_kills.get_mut(kind as usize) {
                        *n += 1;
                    }
                    self.run_elites += elite as u32;
                    // le corps est projete en tournoyant (dans le sens du coup)
                    let k = kind as usize;
                    if !self.content.enemies[k].boss {
                        let (anim, flip) = self.vis.enemies[k].pick(FACE_DOWN, 0.0, false);
                        let f = *ctx.atlas.frame(anim, 0.0);
                        let d = if dir == Vec2::ZERO { self.rng.dir() } else { dir };
                        self.juice.corpse(f, pos, d, flip, self.vis.enemy_scale[k], if clearing { 1.6 } else { 1.0 });
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 5.0), dir, 3, DUST, 110.0, false);
                    if !clearing {
                        self.juice.anim(self.vis.poof, pos - Vec2::new(0.0, 7.0), 0.31);
                        self.sfx(ctx, "enemy_die");
                        self.juice.add_trauma(0.02, 0.2);
                    }
                    if elite {
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 40.0, 0.4, GOLD);
                        self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 14, GOLD, 120.0, true);
                        self.juice.add_trauma(0.25, 0.5);
                    }
                    if self.director.kill(self.world.time) {
                        self.mass_kill(ctx);
                    }
                }
                // coop : un allie touche, seulement les eclats
                Event::PlayerHurt { pos, slot, .. } if slot != self.world.local => {
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 6, rgb(230, 40, 40), 80.0, false);
                }
                Event::PlayerHurt { pos, .. } => {
                    self.sfx(ctx, "hurt");
                    self.juice.add_trauma(0.5, 0.75);
                    self.juice.hitstop(0.07);
                    self.juice.flash([0.9, 0.1, 0.1, 0.3], 0.25);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 8, rgb(230, 40, 40), 100.0, false);
                    self.hud.heart_shake = 1.0;
                }
                // coop : a terre tant qu'un allie tient debout (un allie proche le releve)
                Event::PlayerDied { pos, slot } if self.world.coop() && (self.world.any_alive() || !self.run_open) => {
                    if self.run_open {
                        let me = slot == self.world.local;
                        let s = if me { self.lang.get("ui.coop.down").to_string() } else { self.lang.get("ui.coop.ally_down").replace("{s}", &self.hero_name(slot)) };
                        self.hud.banner(&s, rgb(255, 120, 110), 2.5);
                        self.sfx(ctx, if me { "die" } else { "hurt" });
                    }
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 40.0, 0.5, WHITE);
                }
                Event::PlayerDied { pos, .. } => {
                    let root = ctx.root.clone();
                    self.commit_run(&root, false);
                    self.collect_unlocks();
                    self.sfx(ctx, "die");
                    self.state = State::Dying(0.0);
                    ctx.audio.stop_music(2.0);
                    self.juice.flash([1.0, 1.0, 1.0, 0.6], 0.5);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 60.0, 0.6, WHITE);
                }
                Event::Pickup { pos, kind, value } => match kind {
                    PickupKind::Heart => {
                        self.sfx(ctx, "heart");
                        self.juice.ring(pos - Vec2::new(0.0, 6.0), 2.0, 16.0, 0.3, rgb(255, 120, 140));
                    }
                    PickupKind::Chest | PickupKind::BigChest => {}
                    PickupKind::Magnet => {
                        self.sfx(ctx, "net_pickup");
                        let s = self.lang.get("ui.pickup_net").to_string();
                        self.hud.banner(&s, rgb(150, 230, 150), 2.0);
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 120.0, 0.5, rgb(150, 230, 150));
                    }
                    // petite fee du Grand Envol : un coeur, sans bandeau ni eclair
                    PickupKind::Fairy if value > 0 => {
                        self.sfx(ctx, "heart");
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 22.0, 0.35, rgb(255, 170, 230));
                    }
                    PickupKind::Fairy => {
                        self.sfx(ctx, "fairy_pickup");
                        self.sfx(ctx, "fairy");
                        let s = self.lang.get("ui.pickup_fairy").to_string();
                        self.hud.banner(&s, rgb(255, 170, 230), 2.0);
                        self.juice.flash([1.0, 0.8, 0.95, 0.35], 0.4);
                        self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 50.0, 0.5, rgb(255, 170, 230));
                        self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 16, rgb(255, 200, 240), 90.0, true);
                    }
                    PickupKind::Medallion | PickupKind::Star => {}
                    _ => {
                        // les rubis ramasses en chaine montent la gamme
                        self.rupee_chain = (self.rupee_chain + 1).min(16);
                        self.rupee_chain_t = 0.7;
                        let pitch = 1.0 + 0.045 * (self.rupee_chain - 1) as f32;
                        self.sfx_p(ctx, "rupee", 1.0, pitch);
                        self.hud.rupee_pop = 1.0;
                        let c = match kind {
                            PickupKind::RupeeBlue => rgb(120, 160, 255),
                            PickupKind::RupeeRed => rgb(255, 110, 110),
                            _ => rgb(140, 255, 140),
                        };
                        self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, if value >= 5 { 6 } else { 2 }, c, 60.0, true);
                    }
                },
                // coop : le niveau d'un allie, seulement l'onde
                Event::LevelUp { pos, slot, .. } if slot != self.world.local => {
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, self.content.rules.levelup_wave_radius, 0.45, WHITE);
                }
                Event::LevelUp { pos, .. } => {
                    self.sfx(ctx, "level_up");
                    self.sfx(ctx, "level_wave");
                    let r = self.content.rules.levelup_wave_radius;
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, r, 0.45, WHITE);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, r * 0.6, 0.35, GOLD);
                    self.juice.flash([1.0, 1.0, 0.85, 0.2], 0.18);
                    self.juice.add_trauma(0.3, 0.5);
                }
                Event::AutoToggled { .. } => {
                    self.sfx(ctx, "toggle_auto");
                    self.hud.mode_banner = 1.5;
                }
                Event::Explosion { pos, radius, .. } => {
                    let sc = (radius / 20.0).clamp(1.0, 4.0).round();
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 4.0), 0.36, 0.0, sc, WHITE, false);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 4.0, radius, 0.3, FIRE);
                    self.juice.debris(pos - Vec2::new(0.0, 4.0), Vec2::ZERO, 8, FIRE, 130.0, true);
                    self.juice.add_trauma(0.12 + radius * 0.002, 0.5);
                    self.sfx(ctx, "explosion");
                }
                Event::Slam { pos, radius, weapon } => {
                    let def = &self.content.weapons[weapon as usize];
                    let fire = matches!(def.status, Some(sim::defs::StatusDef::Burn { .. }));
                    if def.kind == WeaponKind::Jump {
                        self.sfx(ctx, "land");
                    }
                    let n = (radius / 8.0) as u32;
                    if fire {
                        self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.4, FIRE);
                        for k in 0..n {
                            let a = k as f32 / n as f32 * TAU;
                            let p = pos + Vec2::from_angle(a) * radius * 0.75;
                            self.juice.anim_zone(self.vis.flame, p, pos, 0.4, true);
                        }
                        self.juice.debris(pos, Vec2::ZERO, 12, FIRE, 160.0, true);
                        self.sfx(ctx, "explosion");
                    } else {
                        self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.35, rgb(240, 220, 160));
                        for k in 0..n {
                            let a = k as f32 / n as f32 * TAU;
                            let p = pos + Vec2::from_angle(a) * radius * 0.7;
                            self.juice.anim_zone(self.vis.dust, p, pos, 0.25, false);
                        }
                        self.juice.debris(pos, Vec2::ZERO, 10, DUST, 140.0, false);
                    }
                    self.juice.add_trauma(if radius > 90.0 { 0.55 } else { 0.25 }, 0.7);
                    if radius > 90.0 {
                        self.juice.flash([1.0, 0.95, 0.8, 0.22], 0.2);
                    }
                }
                Event::Storm { pos, radius, .. } => {
                    self.juice.flash([0.7, 0.85, 1.0, 0.35], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 8.0, radius, 0.45, ICE);
                    self.juice.add_trauma(0.35, 0.6);
                }
                Event::Pillar { pos, radius, .. } => {
                    let sc = (radius / 10.0).clamp(1.0, 3.0).round();
                    self.juice.anim_ex(self.vis.flame, pos, 0.4, 0.0, sc, WHITE, true);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 3.0, radius, 0.25, FIRE);
                    self.juice.add_trauma(0.06, 0.4);
                    self.sfx(ctx, "explosion");
                }
                Event::Windup { pos, kind } => {
                    if self.content.enemies[kind as usize].boss {
                        self.juice.anim_ex(self.vis.spark, pos - Vec2::new(0.0, 66.0), 0.2, 0.0, 2.0, WHITE, true);
                    }
                    self.sfx_enemy(ctx, "windup", kind);
                }
                Event::EnemyShot { kind, .. } => self.sfx_enemy(ctx, "enemy_shot", kind),
                Event::ShotBlast { pos, radius } => {
                    let sc = (radius / 18.0).clamp(1.0, 3.0).round();
                    self.juice.anim_ex(self.vis.explosion, pos - Vec2::new(0.0, 4.0), 0.36, 0.0, sc, WHITE, false);
                    self.juice.ring(pos - Vec2::new(0.0, 4.0), 4.0, radius, 0.3, rgb(255, 90, 60));
                    self.juice.add_trauma(0.2, 0.5);
                    self.sfx(ctx, "shot_blast");
                }
                Event::Revived { pos, slot, fairy } => {
                    self.sfx(ctx, "fairy");
                    self.sfx(ctx, "fairy_pickup");
                    let s = match self.world.coop() {
                        true if slot == self.world.local => self.lang.get("ui.coop.revived_me").to_string(),
                        true => self.lang.get("ui.coop.revived").replace("{s}", &self.hero_name(slot)),
                        false => self.lang.get("ui.fairy_revive").to_string(),
                    };
                    // ecran plein : la partie s'arrete 2 s (sauf en coop, ou le temps est commun)
                    self.revive_fx = Some((0.0, fairy, s));
                    self.juice.hitstop(REVIVE_FX);
                    self.juice.flash([1.0, 0.8, 0.95, 0.6], 0.6);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 90.0, 0.6, rgb(255, 170, 230));
                }
                Event::BossSlam { pos, radius } => {
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 6.0, radius, 0.4, rgb(230, 200, 150));
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 2.0, radius * 0.6, 0.3, rgb(255, 255, 220));
                    self.juice.add_trauma(0.45, 0.6);
                    self.sfx(ctx, "boss_slam");
                }
                // 1.4.1 : Lanmola plonge dans le sable ou en jaillit
                Event::Burrow { pos, down, .. } => {
                    let sand = rgb(220, 190, 120);
                    self.juice.ring(pos - Vec2::new(0.0, 2.0), 4.0, if down { 22.0 } else { 34.0 }, 0.4, sand);
                    self.juice.debris(pos - Vec2::new(0.0, 4.0), Vec2::new(0.0, -1.0), if down { 10 } else { 22 }, sand, if down { 70.0 } else { 130.0 }, false);
                    self.juice.add_trauma(if down { 0.2 } else { 0.45 }, 0.4);
                    self.sfx(ctx, if down { "quake_1" } else { "bombable_wall" });
                }
                Event::Teleport { from, to, .. } => {
                    self.juice.ring(from - Vec2::new(0.0, 12.0), 20.0, 2.0, 0.35, rgb(200, 140, 255));
                    self.juice.ring(to - Vec2::new(0.0, 12.0), 2.0, 26.0, 0.4, rgb(200, 140, 255));
                    self.sfx(ctx, "teleport");
                }
                Event::EliteSpawned { pos } => {
                    self.sfx(ctx, "elite");
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, 30.0, 0.5, GOLD);
                }
                Event::BossSpawned { pos, last, .. } => {
                    self.sfx(ctx, "boss_spawn");
                    let s = self.lang.get(if last { "ui.final_boss_banner" } else { "ui.boss" }).to_string();
                    self.hud.banner(&s, rgb(255, 110, 110), 2.8);
                    self.juice.add_trauma(0.6, 0.8);
                    self.juice.flash([0.4, 0.0, 0.0, 0.3], 0.5);
                    self.juice.ring(pos - Vec2::new(0.0, 16.0), 6.0, 80.0, 0.6, rgb(255, 80, 80));
                    let m = &self.world.map;
                    let id = if last && !m.final_music.is_empty() { m.final_music.clone() } else { m.boss_music.clone() };
                    if !id.is_empty() {
                        self.play_music(ctx, &id, 1.0);
                        self.boss_music = true;
                    }
                }
                Event::BossSplit { pos, .. } => {
                    // 1.4.1 : la tete s'envole, la coque vole en eclats
                    self.sfx(ctx, "pot_break");
                    self.sfx(ctx, "boss_hit");
                    self.juice.flash([1.0, 1.0, 1.0, 0.5], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 20.0), 4.0, 90.0, 0.45, WHITE);
                    self.juice.debris(pos - Vec2::new(0.0, 20.0), Vec2::ZERO, 30, rgb(190, 230, 255), 160.0, true);
                    self.juice.add_trauma(0.5, 0.6);
                }
                Event::BossDied { pos, last, kind } => {
                    self.run_bosses += 1;
                    // premiere victoire sur Ganon (seul) : mort epique, puis generique au portail
                    let ganon = self.content.enemy_ids.get(kind as usize).is_some_and(|id| id == "ganon");
                    if last && ganon && !self.profile.ending && self.coop.is_none() {
                        self.ending_run = true;
                        log::info!("fin du jeu : Ganon vaincu une premiere fois ({:.1} s de jeu reel)", ctx.real_time);
                        self.state = State::GanonDeath { t: 0.0, pos };
                    }
                    self.unlock_weapons_from(ctx, kind);
                    if last {
                        ctx.audio.stop_music(1.5);
                        self.boss_music = false;
                    }
                    self.director.request(Moment::Boss);
                    self.sfx(ctx, "boss_die");
                    self.juice.flash([1.0, 1.0, 1.0, 0.7], 0.6);
                    for (k, r) in [60.0, 110.0, 170.0].iter().enumerate() {
                        self.juice.ring(pos - Vec2::new(0.0, 16.0), 4.0 + k as f32 * 10.0, *r, 0.5 + k as f32 * 0.15, if k == 1 { GOLD } else { WHITE });
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 16.0), Vec2::ZERO, 40, GOLD, 180.0, true);
                    self.juice.add_trauma(0.8, 1.0);
                    let s = self.lang.get("ui.boss_down").to_string();
                    self.hud.banner(&s, GOLD, 3.0);
                    if self.boss_music {
                        let id = self.world.map.music.clone();
                        self.play_music(ctx, &id, 2.0);
                        self.boss_music = false;
                    }
                }
                Event::PortalOpened { pos } => {
                    self.sfx(ctx, "portal_open");
                    let s = self.lang.get("ui.portal").to_string();
                    self.hud.banner(&s, rgb(150, 240, 150), 3.5);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 70.0, 0.8, rgb(180, 255, 180));
                    self.world.vacuum();
                }
                Event::Victory { pos } => {
                    self.sfx(ctx, "victory");
                    self.juice.flash([1.0, 1.0, 1.0, 0.8], 0.8);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 6.0, 120.0, 0.8, GOLD);
                    let root = ctx.root.clone();
                    self.commit_run(&root, true);
                    self.collect_unlocks();
                    ctx.audio.stop_music(0.3);
                    if self.ending_run {
                        self.ending_run = false;
                        self.profile.ending = true;
                        self.profile.save(&root);
                        self.credits = None;
                        log::info!("fin du jeu : generique ({:.1} s de jeu reel)", ctx.real_time);
                        self.play_music(ctx, "staff_roll", 0.0);
                        self.state = State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 };
                        continue;
                    }
                    self.play_music(ctx, "great_victory", 0.0);
                    self.state = if self.pending_unlocks.is_empty() {
                        State::Victory { t: self.victory_t0(), sel: 0 }
                    } else {
                        State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Victory }
                    };
                }
                Event::ChestDropped { pos, big } => {
                    self.sfx(ctx, "chest_drop");
                    if self.world.evolution_ready().is_some() {
                        for k in 0..3 {
                            self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0 + k as f32 * 6.0, 40.0 + k as f32 * 18.0, 0.6 + k as f32 * 0.15, rgb(255, 130, 240));
                        }
                    }
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 2.0, if big { 50.0 } else { 30.0 }, 0.5, GOLD);
                }
                Event::Frozen { pos } => {
                    self.juice.anim_ex(self.vis.ice_shatter, pos - Vec2::new(0.0, 8.0), 0.18, 0.0, 1.0, ICE, true);
                    self.sfx(ctx, "frozen");
                }
                Event::ShotParried { pos } => {
                    // tir ennemi detruit en vol : etincelle, petit eclat et "tink"
                    self.juice.anim_ex(self.vis.spark, pos, 0.22, 0.0, 1.0, WHITE, true);
                    self.juice.ring(pos, 2.0, 12.0, 0.22, rgb(255, 240, 180));
                    self.juice.debris(pos, Vec2::ZERO, 5, rgb(255, 230, 160), 80.0, true);
                    self.sfx(ctx, "shot_parry");
                }
                Event::EncounterSpawned { .. } => {
                    self.sfx(ctx, "encounter");
                    let s = self.lang.get("ui.encounter_spawned").to_string();
                    self.hud.banner(&s, CHAMPION, 3.5);
                }
                Event::EncounterFled { pos } => {
                    self.sfx(ctx, "encounter_fled");
                    let s = self.lang.get("ui.encounter_fled").to_string();
                    self.hud.banner(&s, rgb(190, 180, 210), 2.4);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 26.0, 2.0, 0.45, CHAMPION);
                }
                Event::EncounterWon { pos } => {
                    self.sfx(ctx, "encounter_won");
                    // menu au pas ou il s'ouvrait a l'enregistrement (replay) ; coop : aussitot (pas de ralenti)
                    let wait = match &self.watch {
                        Some(w) => w.rep.reward_wait,
                        None if self.coop_run() => 0,
                        None => REWARD_TICKS,
                    };
                    self.reward_fx = Some((pos, 0.0, self.world.ticks + wait));
                    self.sfx_p(ctx, "reward_rise", 0.45, 1.0);
                    self.director.request(Moment::Reward);
                    let s = self.lang.get("ui.encounter_won").to_string();
                    self.hud.banner(&s, CHAMPION, 2.6);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 4.0, 70.0, 0.55, CHAMPION);
                    self.juice.ring(pos - Vec2::new(0.0, 10.0), 2.0, 40.0, 0.4, WHITE);
                    self.juice.flash([0.9, 0.7, 1.0, 0.25], 0.3);
                    self.juice.add_trauma(0.35, 0.5);
                }
                Event::BombSpawned { .. } => {
                    self.sfx(ctx, "bomb_spawn");
                    let s = self.lang.get("ui.bomb_spawned").to_string();
                    self.hud.banner(&s, rgb(255, 150, 80), 2.2);
                }
                Event::ScreenClear { pos, count } => {
                    self.sfx(ctx, "screen_clear");
                    self.sfx(ctx, "screen_rumble");
                    self.sfx(ctx, "explosion");
                    self.juice.flash([1.0, 0.97, 0.85, 0.85], 0.5);
                    self.juice.hitstop(0.12);
                    self.juice.add_trauma(0.95, 1.0);
                    let c = pos - Vec2::new(0.0, 8.0);
                    for (k, r) in [40.0, 130.0, 260.0, 420.0].iter().enumerate() {
                        self.juice.ring(c, 4.0 + k as f32 * 10.0, *r, 0.45 + k as f32 * 0.12, if k % 2 == 0 { FIRE } else { WHITE });
                    }
                    self.juice.anim_ex(self.vis.explosion, c, 0.36, 0.0, 4.0, WHITE, false);
                    // explosions en cascade sur tout l'ecran
                    let half = self.world.view_half * 0.85;
                    let center = self.world.player.pos;
                    for _ in 0..16 {
                        let q = center + Vec2::new(self.rng.range(-half.x, half.x), self.rng.range(-half.y, half.y));
                        let sc = if self.rng.chance(0.4) { 2.0 } else { 1.0 };
                        self.juice.anim_ex(self.vis.explosion, q, 0.36, 0.0, sc, WHITE, false);
                    }
                    self.juice.debris(c, Vec2::ZERO, 40, FIRE, 220.0, true);
                    self.director.request(Moment::Boss);
                    if count > 0 {
                        let s = self.lang.get("ui.screen_clear").replace("{n}", &count.to_string());
                        self.hud.banner(&s, rgb(255, 150, 80), 3.0);
                    }
                }
                Event::PropBroken { pos, kind } => {
                    let pd = &self.world.map.props[kind as usize];
                    let tint = pd.tint.map(|(r, g, b, a)| [1.0 + (r - 1.0) * a, 1.0 + (g - 1.0) * a, 1.0 + (b - 1.0) * a, 1.0]).unwrap_or(WHITE);
                    let pot = pd.break_fx.contains("pot");
                    if let Some(a) = self.vis.prop_break.get(kind as usize).copied().flatten() {
                        self.juice.anim_ex(a, pos - Vec2::new(0.0, 10.0), 0.44, 0.0, 1.0, tint, false);
                    }
                    let leaf = if pot { [0.9, 0.85, 0.75, 1.0] } else { [0.3 * tint[0], 0.65 * tint[1], 0.25 * tint[2], 1.0] };
                    self.juice.debris(pos - Vec2::new(0.0, 6.0), Vec2::ZERO, 5, leaf, 70.0, false);
                    self.sfx(ctx, if pot { "pot_break" } else { "bush_break" });
                    self.juice.add_trauma(0.03, 0.2);
                }
                Event::Burst { pos, .. } => {
                    self.sfx(ctx, "somaria_burst");
                    self.juice.ring(pos, 3.0, 34.0, 0.3, FIRE);
                    self.juice.anim_ex(self.vis.explosion, pos, 0.3, 0.0, 1.0, WHITE, false);
                    self.juice.add_trauma(0.06, 0.4);
                }
                Event::ThiefSpawned { .. } => {
                    self.sfx(ctx, "thief_spawn");
                    let s = self.lang.get("ui.thief_spawned").to_string();
                    self.hud.banner(&s, THIEF, 3.0);
                }
                Event::ThiefFled { pos } => {
                    self.sfx(ctx, "encounter_fled");
                    let s = self.lang.get("ui.thief_fled").to_string();
                    self.hud.banner(&s, rgb(190, 210, 190), 2.2);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 22.0, 2.0, 0.4, THIEF);
                }
                Event::ThiefLooted { pos, count } => {
                    self.sfx(ctx, "thief_loot");
                    let s = self.lang.get("ui.thief_looted").replace("{n}", &count.to_string());
                    self.hud.banner(&s, THIEF, 2.6);
                    self.juice.flash([0.7, 1.0, 0.8, 0.25], 0.3);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 90.0, 0.5, THIEF);
                    self.juice.debris(pos - Vec2::new(0.0, 8.0), Vec2::ZERO, 18, rgb(140, 255, 140), 120.0, true);
                    self.juice.add_trauma(0.3, 0.5);
                }
                Event::NpcArrived { kind, pos } => {
                    self.sfx(ctx, "npc_arrive");
                    let (key, col) = match kind {
                        sim::npc::NpcKind::Fortune => ("ui.fortune.arrived", crate::fortune::PURPLE),
                        // le marchand se presente lui-meme quand on le touche : pas d'annonce
                        sim::npc::NpcKind::Merchant => ("", GOLD),
                        sim::npc::NpcKind::Witch => {
                            // potions tirees a l'arrivee : les memes jusqu'a son depart
                            // 1.4.2 : difficulte de la partie (defi du jour : celle du jour ; replay : la sienne), pas celle du profil
                            let k = self.watch.as_ref().and_then(|w| w.rep.difficulty).unwrap_or(self.rules().difficulty);
                            let d = self.meta.difficulties.get(k).map_or(1.0, |d| d.rupees);
                            self.witch_visits += 1;
                            let mut rng = Rng::new(self.opts.seed ^ 0x7c3e_5a11 ^ self.witch_visits.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                            self.witch_offer = crate::witch::roll(&mut rng, self.world.map.power, d, self.world.time);
                            ("ui.witch.arrived", npcs::WITCH)
                        }
                    };
                    if !key.is_empty() {
                        let s = self.lang.get(key).to_string();
                        self.hud.banner(&s, col, 3.0);
                    }
                    // apparition : eclair violet, anneaux et etincelles
                    self.juice.flash([0.8, 0.5, 1.0, 0.35], 0.4);
                    for (k, r) in [40.0, 80.0].iter().enumerate() {
                        self.juice.ring(pos - Vec2::new(0.0, 12.0), 4.0, *r, 0.5 + k as f32 * 0.2, col);
                    }
                    self.juice.debris(pos - Vec2::new(0.0, 12.0), Vec2::ZERO, 24, col, 110.0, true);
                }
                Event::NpcMet { kind } => self.npc_met = Some(kind),
                Event::NpcLeft { kind, pos } => {
                    self.sfx(ctx, "npc_leave");
                    self.juice.debris(pos - Vec2::new(0.0, 12.0), Vec2::ZERO, 16, rgb(200, 180, 255), 90.0, true);
                    // partie sans achat : la sorciere s'en va
                    if kind == sim::npc::NpcKind::Merchant && !matches!(self.state, State::Swap { .. }) {
                        let s = self.lang.get("ui.merchant.left").to_string();
                        self.hud.banner(&s, GOLD, 2.0);
                    }
                    if kind == sim::npc::NpcKind::Witch && !self.witch_offer.is_empty() {
                        self.witch_offer.clear();
                        let s = self.lang.get("ui.witch.left").to_string();
                        self.hud.banner(&s, npcs::WITCH, 2.0);
                    }
                }
                Event::Star { pos, slot } => {
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 4.0, 70.0, 0.5, GOLD);
                    if slot == self.world.local {
                        ctx.audio.play_jingle("star");
                        let s = self.lang.get("ui.pickup_star").to_string();
                        self.hud.banner(&s, GOLD, 2.2);
                        self.juice.flash([1.0, 0.95, 0.6, 0.4], 0.35);
                    }
                }
                Event::Medallion { pos } => {
                    self.sfx(ctx, "ice_rod");
                    let s = self.lang.get("ui.pickup_medallion").to_string();
                    self.hud.banner(&s, ICE, 2.2);
                    self.juice.flash([0.7, 0.85, 1.0, 0.5], 0.45);
                    self.juice.ring(pos - Vec2::new(0.0, 8.0), 8.0, 380.0, 0.6, ICE);
                    self.juice.add_trauma(0.35, 0.6);
                }
            }
        }
        // un gros impact (explosion, seisme...) qui touche beaucoup d'ennemis : ralenti tres court
        if self.tick_area_hits >= 18 && self.director.request(Moment::Impact) {
            self.juice.flash([1.0, 1.0, 0.9, 0.12], 0.12);
        }
        self.events = evs;
    }

    /// Grosse vague vaincue : effets (toujours) et ralenti (si le directeur l'accorde).
    fn mass_kill(&mut self, ctx: &mut Ctx) {
        if self.mass_fx_cd > 0.0 {
            return;
        }
        self.mass_fx_cd = 2.5;
        let pos = self.world.player.pos - Vec2::new(0.0, 8.0);
        let slowed = self.director.request(Moment::MassKill);
        self.sfx(ctx, "mass_kill");
        self.juice.ring(pos, 10.0, 200.0, 0.5, with_alpha(GOLD, 0.8));
        self.juice.add_trauma(0.2, 0.5);
        if slowed {
            self.juice.flash([1.0, 1.0, 0.85, 0.16], 0.25);
            self.juice.ring(pos, 4.0, 120.0, 0.4, WHITE);
        }
    }

    /// « Le Link bleu, ca te fera 500 rubis rouges. Tu le prends ? » (question d'achat d'une couleur).
    fn skin_question(&self, id: &str, skin: usize) -> String {
        let def = &self.content.characters[id];
        let price = chars::skin_price(&self.meta, &self.profile, &def.skins[skin].0).unwrap_or(0);
        self.lang
            .get("ui.skin_ask")
            .replace("{c}", &crate::hud::hl(self.lang.get(&format!("skin.{}", def.skins[skin].1))))
            .replace("{n}", &crate::hud::hl(&chars::name(&self.lang, id)))
            .replace("{p}", &crate::hud::hl(&price.to_string()))
    }

    /// Choix d'une montee de niveau : une fusion proposee passe en tete (preselectionnee) et le jingle
    /// des secrets d'A Link to the Past l'annonce.
    fn levelup_offers(&mut self, ctx: &mut Ctx) -> Vec<Offer> {
        let mut offers = self.world.roll_offers();
        offers.sort_by_key(|o| !matches!(o, Offer::Evolve(_)));
        if matches!(offers.first(), Some(Offer::Evolve(_))) {
            self.sfx(ctx, "fusion_offer");
        }
        offers
    }

    /// Niveaux et coffres en attente : ouvre l'ecran correspondant.
    fn check_pending(&mut self, ctx: &mut Ctx) -> bool {
        // test de charge et bande-annonce : choix automatiques, sans ecran (aucun menu au milieu d'un plan filme)
        if self.opts.bench.is_some() || self.opts.cinematic {
            while self.world.pending_levels > 0 {
                self.world.pending_levels -= 1;
                let o = self.world.roll_offers();
                self.world.apply_offer(o[0]);
            }
            while let Some(big) = self.world.pending_chests.pop() {
                self.world.open_chest(big);
            }
            if let Some(k) = self.npc_met.take() {
                self.world.remove_npc(k);
            }
            while self.world.pending_rewards > 0 {
                self.world.pending_rewards -= 1;
                let o = reward::roll(&self.world, &self.meta, &self.profile, &self.run_relics, self.daily.is_none(), &mut self.run_rng);
                if let Some(id) = reward::apply(&mut self.world, &self.meta, o[0]) {
                    self.run_relics.push(id);
                    self.hud.relics = self.relic_icons(&ctx.atlas);
                }
            }
            return false;
        }
        // coop : un choix local attend encore son pas (quelques images) avant le suivant
        if self.coop_queued() {
            return false;
        }
        // tout est au maximum et le bonus de niveau est deja choisi : il s'applique sans ecran
        if let Some(f) = self.fallback {
            let mut given = false;
            let mut left = self.world.pending_levels;
            while left > 0 && self.world.roll_offers().iter().all(|o| matches!(o, Offer::Heal | Offer::Rupees)) {
                left -= 1;
                self.take_level(Some(f));
                given = true;
            }
            if given {
                self.sfx(ctx, if f == Offer::Heal { "fairy_pickup" } else { "pick" });
            }
        }
        if self.world.pending_levels > 0 {
            let offers = self.levelup_offers(ctx);
            self.state = State::LevelUp { offers, sel: 0, t: 0.0 };
            ctx.audio.duck_music(0.45, 0.2);
            return true;
        }
        // champion vaincu : le menu attend la fin du ralenti (pas en coop : le temps n'y ralentit pas)
        if self.world.pending_rewards > 0 && self.reward_fx.is_none_or(|f| self.world.ticks >= f.2) {
            // 1.4.2 : defi du jour : aucune relique proposee (les memes chances pour tous)
            let offers = reward::roll(&self.world, &self.meta, &self.profile, &self.run_relics, self.daily.is_none(), &mut self.run_rng);
            self.state = State::Reward { offers, sel: 0, t: 0.0 };
            ctx.audio.duck_music(0.45, 0.2);
            return true;
        }
        if !self.world.pending_chests.is_empty() {
            // coop : le coffre reste en attente jusqu'a son ouverture, au meme pas dans tous les jeux
            let big = if self.coop_run() { self.world.pending_chests[0] } else { self.world.pending_chests.remove(0) };
            let options = self.world.evolution_choices();
            if options.len() > 1 {
                self.state = State::EvoChoice { options, big, sel: 0, t: 0.0 };
                ctx.audio.duck_music(0.35, 0.2);
                return true;
            }
            let reward = self.take_chest(big, None);
            self.state = State::Chest { reward, big, t: 0.0 };
            ctx.audio.duck_music(0.35, 0.2);
            return true;
        }
        if let Some(kind) = self.npc_met.take() {
            self.sfx(ctx, "pause");
            match kind {
                sim::npc::NpcKind::Fortune => {
                    let sel = (0..2).find(|&k| !self.fortune_played[k]).unwrap_or(2);
                    self.state = State::Fortune { phase: crate::fortune::Phase::Menu, sel, t: 0.0 };
                    self.play_music(ctx, "fortune_teller", 0.5);
                }
                sim::npc::NpcKind::Witch => {
                    self.state = State::Witch { sel: 0, t: 0.0 };
                    ctx.audio.duck_music(0.45, 0.2);
                }
                sim::npc::NpcKind::Merchant => {
                    // il se presente, puis ses armes (replay : directement ses armes)
                    self.roll_merchant();
                    self.state = if self.watch.is_some() {
                        State::Merchant { sel: 0, t: 0.0, warn: 0.0 }
                    } else {
                        State::Fairy { talk: fairy_tip::Talk::Merchant, page: 0, t: 0.0, ask: None }
                    };
                    ctx.audio.duck_music(0.45, 0.2);
                }
            }
            return true;
        }
        false
    }

    /// 1.4.1 : touches onglet precedent / suivant de l'appareil utilise (rien au tactile).
    fn tab_keys(&self, ctx: &Ctx) -> Option<(String, String)> {
        let pad = ctx.input.last_device == Device::Gamepad;
        let first = |act: &str| {
            self.bindings
                .actions
                .get(act)?
                .iter()
                .find(|b| matches!(b, engine::input::Binding::Pad(_)) == pad)
                .map(|b| crate::controls::binding_name(&ctx.input, &self.lang, b))
        };
        if ctx.input.last_device == Device::Touch {
            return None;
        }
        Some((first("tab_prev")?, first("tab_next")?))
    }

    /// Touches citees par la fee : la premiere liee a chaque action, pour l'appareil utilise.
    fn fairy_fill(&self, ctx: &Ctx) -> fairy_tip::Fill {
        let dev = ctx.input.last_device;
        let pad = dev == Device::Gamepad;
        let first = |act: &str| {
            self.bindings.actions.get(act).and_then(|v| v.iter().find(|b| matches!(b, engine::input::Binding::Pad(_)) == pad)).map(|b| crate::controls::binding_name(&ctx.input, &self.lang, b)).unwrap_or_else(|| "-".into())
        };
        let moves: Vec<String> = ["up", "left", "down", "right"].iter().map(|a| first(a)).collect();
        let mv = if pad {
            self.lang.get("fairy.move_pad").to_string()
        } else if moves.iter().all(|m| m.chars().count() == 1) {
            moves.concat()
        } else {
            moves.join("/")
        };
        let keys = vec![
            ("move", mv),
            ("attack", first("attack")),
            ("dash", first("dash")),
            ("auto", first("toggle_auto")),
            ("pause", first("pause")),
            ("zoom", first("zoom")),
            ("zoom_out", first("zoom_out")),
            ("stage", self.daily_stage_name()),
            // marchand : l'arme de depart et son prix
            ("w", self.start_weapon_name()),
            ("n", crate::scores::fmt_score(crate::merchant::PRICE)),
        ];
        fairy_tip::Fill { touch: dev == Device::Touch, keys }
    }

    fn resume(&mut self, ctx: &mut Ctx) {
        if !self.check_pending(ctx) {
            self.state = State::Playing;
            ctx.audio.duck_music(1.0, 0.25);
        }
        self.suppress = true;
    }

    fn bench_refill(&mut self) {
        let Some(n) = self.opts.bench else { return };
        let have = self.world.horde.len() as u32;
        if have < n {
            let kinds = ["soldier_green", "soldier_blue", "rat", "rope"];
            let k = self.content.enemy_index(kinds[self.rng.below(4) as usize]).unwrap_or(0);
            self.world.spawn_burst(k, (n - have).min(64), Pattern::Pack);
        }
    }

    /// Menu de l'ecran titre (avec l'entree de mise a jour quand il y en a une).
    fn title_items(&self) -> Vec<(TitleItem, String)> {
        let l = &self.lang;
        let mut v = vec![
            (TitleItem::Play, l.get("ui.play").to_string()),
            (TitleItem::Daily, match self.online.daily.get() {
                NetStatus::Done(d) if self.content.characters.contains_key(&d.character) => {
                    l.get("ui.daily_item").replace("{s}", &crate::chars::name(l, &d.character))
                }
                _ => l.get("ui.daily").to_string(),
            }),
            (TitleItem::Coop, l.get("ui.coop").to_string()),
            (TitleItem::Players, l.get("ui.player_item").replace("{s}", &self.profile.name)),
            (TitleItem::Shop, l.get("ui.shop").to_string()),
            (TitleItem::Collection, l.get("ui.collection").to_string()),
            (TitleItem::Gallery, l.get("ui.gallery").to_string()),
            (TitleItem::Exploits, l.get("ui.exploits").to_string()),
            (TitleItem::Scores, l.get("ui.scores").to_string()),
            (TitleItem::Options, l.get("ui.options").to_string()),
            (TitleItem::About, l.get("ui.about").to_string()),
        ];
        let upd = match self.updater.status() {
            UpdateStatus::Available(r) => Some(l.get("ui.update.install").replace("{v}", &r.version)),
            UpdateStatus::Downloading { done, total, .. } => {
                let p = (done * 100).checked_div(total).map_or(0, |p| p.min(99));
                Some(l.get("ui.update.progress").replace("{p}", &p.to_string()))
            }
            UpdateStatus::Ready(_) => Some(l.get("ui.update.restart").to_string()),
            UpdateStatus::Failed(_) => Some(l.get("ui.update.failed").to_string()),
            _ => None,
        };
        if let Some(s) = upd {
            v.push((TitleItem::Update, s));
        }
        // dans le navigateur, on quitte en fermant l'onglet
        if cfg!(not(target_arch = "wasm32")) {
            v.push((TitleItem::Quit, l.get("ui.quit").to_string()));
        }
        v
    }

    /// Mises a jour automatiques : le telechargement part seul des qu'une version est trouvee.
    /// Ecran titre sous l'orage : pluie, tonnerre apres chaque eclair, image sans filtre.
    /// En partie (et dans les options, pour juger du rendu), le filtre choisi par le joueur.
    /// Etoile du joueur local : musique baissee, jingle en pause hors du jeu, arc-en-ciel sur tout l'ecran
    /// (s'eteint sur la derniere seconde et demie, comme le jingle).
    fn star_frame(&mut self, ctx: &mut Ctx, dt: f32) {
        let w = &self.world;
        let star = std::iter::once(&w.player).chain(w.others.iter().map(|h| &h.player)).find(|p| p.slot == w.local).map_or(0.0, |p| p.star);
        let playing = matches!(self.state, State::Playing);
        let on = star > 0.0 && playing;
        if on != self.star_fx {
            self.star_fx = on;
            ctx.audio.pause_jingle(!on);
            if on {
                ctx.audio.duck_music(0.15, 0.3);
            } else if playing {
                // etoile finie (les menus baissent eux-memes la musique)
                ctx.audio.duck_music(1.0, 0.6);
            }
        }
        if star <= 0.0 && !self.star_fx {
            ctx.audio.stop_jingle(0.2);
        }
        if on {
            self.star_hue = (self.star_hue + dt * std::f32::consts::TAU * 0.6) % std::f32::consts::TAU;
            let fade_in = ((sim::world::World::STAR_TIME - star) / 0.3).min(1.0);
            ctx.rainbow = (self.star_hue, 0.65 * fade_in * (star / 1.5).min(1.0));
        } else {
            ctx.rainbow = (0.0, 0.0);
        }
    }

    fn title_ambience(&mut self, ctx: &mut Ctx) {
        // galerie : la musique seule, sans l'orage du titre
        if matches!(self.state, State::Gallery { .. }) {
            ctx.audio.stop_ambience(1.2);
            return;
        }
        let scene = self.state.in_title();
        if scene {
            if let (Some(id), false) = (self.audio_cfg.menu_ambience.clone(), self.opts.uicheck) {
                if let Some(def) = self.audio_cfg.music_def(&id) {
                    let root = ctx.root.clone();
                    ctx.audio.play_ambience(&id, &def, &root, 1.5);
                }
            }
            if let Some((k, at)) = title::strike_before(self.menu_t) {
                if self.menu_t >= at + title::THUNDER_DELAY && self.thunder.is_none_or(|t| t < k) {
                    self.thunder = Some(k);
                    self.sfx_p(ctx, "storm_thunder", 0.8, 1.0);
                }
            }
        } else {
            let amb = if self.opts.uicheck || self.opts.bench.is_some() { None } else { self.world.map.ambience.clone() };
            match amb.and_then(|id| self.audio_cfg.music_def(&id).map(|d| (id, d))) {
                Some((id, def)) => {
                    let root = ctx.root.clone();
                    ctx.audio.play_ambience(&id, &def, &root, 2.0);
                }
                None => ctx.audio.stop_ambience(1.2),
            }
            // tonnerre des stages sous l'orage
            if self.world.map.weather == sim::defs::Weather::Rain && matches!(self.state, State::Playing) {
                if let Some((k, at)) = weather::strike_before(self.world.time) {
                    if self.world.time >= at + 0.35 && self.thunder.is_none_or(|t| t < k) {
                        self.thunder = Some(k);
                        self.sfx_p(ctx, "storm_thunder", 0.7, 1.0);
                    }
                }
            }
        }
        // le filtre choisi s'applique partout, ecran titre compris
        let want = self.settings.video;
        if ctx.video != want {
            ctx.set_video(want, ctx.aspect);
        }
    }

    fn poll_updates(&mut self) {
        // Android : jamais de navigateur ouvert sans que le joueur le demande (« Mise a jour » sur l'ecran titre)
        if self.update_started || self.settings.updates != UpdateMode::Auto || cfg!(target_os = "android") {
            return;
        }
        if let UpdateStatus::Available(r) = self.updater.status() {
            self.update_started = true;
            self.updater.download(r);
        }
    }

    /// Applique un changement d'option.
    fn change_option(&mut self, ctx: &mut Ctx, o: Opt, step: i32, set: Option<f32>) {
        let s = &mut self.settings;
        match o {
            Opt::Language => {
                let cur = LANGS.iter().position(|&c| c == s.lang).unwrap_or(0) as i32;
                let next = (cur + step).rem_euclid(LANGS.len() as i32) as usize;
                s.lang = LANGS[next].to_string();
                self.lang = Lang::load(&ctx.root, &s.lang);
            }
            Opt::Video => {
                let all = VideoFilter::ALL;
                let cur = all.iter().position(|&f| f == s.video).unwrap_or(0) as i32;
                s.video = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                ctx.set_video(s.video, s.aspect);
            }
            Opt::Aspect => {
                s.aspect = if s.aspect == Aspect::Wide { Aspect::Classic } else { Aspect::Wide };
                ctx.set_video(s.video, s.aspect);
            }
            Opt::Filter => {
                let all = AudioFilter::ALL;
                let cur = all.iter().position(|&f| f == s.filter).unwrap_or(0) as i32;
                s.filter = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                s.apply_audio(&mut ctx.audio);
            }
            Opt::Master | Opt::Music | Opt::Sfx => {
                let v = match o {
                    Opt::Master => &mut s.master,
                    Opt::Music => &mut s.music,
                    _ => &mut s.sfx,
                };
                *v = match set {
                    Some(x) => x,
                    None => ((*v * 10.0).round() + step as f32).clamp(0.0, 10.0) / 10.0,
                };
                s.apply_audio(&mut ctx.audio);
                ctx.audio.duck_music(0.35, 0.05);
            }
            Opt::Fullscreen => {
                s.fullscreen = !ctx.fullscreen;
                ctx.set_fullscreen(s.fullscreen);
            }
            Opt::Perf => {
                let order = crate::settings::PERF_ORDER;
                let k = order.iter().position(|&v| v == s.perf).unwrap_or(0) as i32;
                s.perf = order[(k + step).rem_euclid(order.len() as i32) as usize];
                ctx.perf = s.perf;
            }
            Opt::Updates => {
                let all = UpdateMode::ALL;
                let cur = all.iter().position(|&m| m == s.updates).unwrap_or(0) as i32;
                s.updates = all[(cur + step).rem_euclid(all.len() as i32) as usize];
                if s.updates != UpdateMode::Off {
                    self.updater.check();
                }
            }
            Opt::Controls | Opt::Save | Opt::Back => {}
        }
        self.sfx(ctx, "cursor");
    }

    /// Onglets des Preparatifs ; en coop, un invite n'a que les reliques (l'hote regle stage et defis).
    fn prep_book(&self) -> std::ops::Range<usize> {
        if self.coop.as_ref().is_some_and(|s| !s.is_host()) {
            shop::TAB_RELICS..shop::TAB_RELICS + 1
        } else {
            shop::PREP
        }
    }

    /// Grand bouton des Preparatifs : libelle, valeur (le stage) et texte d'aide. En coop, il met le
    /// joueur pret dans le salon ; l'invite ne connait pas le stage (choisi par l'hote).
    fn prep_go(&self) -> (String, String, String) {
        let lang = &self.lang;
        let stage = stages::stage_name(lang, &self.opts.map);
        let who = chars::name(lang, &self.opts.character);
        let desc = lang.get("ui.prep_go_desc").replace("{c}", &crate::hud::hl(&who)).replace("{s}", &crate::hud::hl(&stage));
        match &self.coop {
            Some(s) if !s.is_host() => (lang.get("ui.coop.ready").to_string(), String::new(), lang.get("ui.coop.wait_host").to_string()),
            Some(_) => (lang.get("ui.coop.ready").to_string(), stage, desc),
            None => (lang.get("ui.prep_go").to_string(), stage, desc),
        }
    }

    /// 1.3.3 : cases par ligne des listes du hub : 3 dans le Recueil (bestiaire, armes, objets, fusions,
    /// galerie), 2 dans la Boutique, 1 ailleurs (classements, options, Preparatifs...).
    /// Petits ecrans (liste de moins de 540 px) : une seule colonne, les noms y tiennent a peine deja.
    fn hub_cols(&self, view: Vec2) -> usize {
        if view.x - 32.0 < 540.0 {
            return 1;
        }
        match self.state {
            State::Records { tab, .. } if tab <= records::TAB_GALLERY => 3,
            // 1.4.1 : Hall of Fame en colonnes ; 1.4.2 : trois (Defi du jour, Legendes d'Hyrule, Chevaliers d'Hyrule)
            State::Scores { tab: scores::MEDALS, .. } => 3,
            State::Shop { tab, .. } if shop::SHOP.contains(&tab) => 2,
            _ => 1,
        }
    }

    /// Logique des menus (temps reel).
    /// Boutique, ou Preparatifs (`prep`) : memes onglets ; les Preparatifs ont en plus le grand bouton
    /// « Partir ! » en haut (`hub::GO_ROW`). None : la partie vient d'etre lancee.
    fn update_shop(&mut self, ctx: &mut Ctx, nav: &NavIn, tab: usize, mut sel: usize, prep: bool) -> Option<State> {
        let book = if prep { self.prep_book() } else { shop::SHOP };
        let mut tab = if book.contains(&tab) { tab } else { book.start };
        let ntabs = book.len();
        let make = |tab, sel| if prep { State::Prep { tab, sel } } else { State::Shop { tab, sel } };
        let q = if prep { String::new() } else { self.shop_query.clone() };
        let (rows, _, map) = self.shop_rows(ctx, tab, &q);
        let n = rows.len();
        // indice dans la liste complete de l'onglet
        let full = |k: usize| map.get(k).copied().unwrap_or(usize::MAX);
        let mut rel = tab - book.start;
        // filtre « pas encore achetes » : sa touche ou un clic sur son bouton (a gauche de Retour)
        if !prep && shop::has_unowned_filter(tab) {
            let main = ctx.atlas.font("main");
            let label = hub::filter_label(ctx, self.lang.get("ui.unowned_only"));
            let (fp, fs) = hub::filter_button(hub::layout(ctx.view, ntabs, n, sel, false, None).back, hub::filter_width(main, &label));
            let m = nav.mouse;
            if nav.unowned || (nav.click && m.x >= fp.x && m.y >= fp.y && m.x < fp.x + fs.x && m.y < fp.y + fs.y) {
                self.shop_unowned = !self.shop_unowned;
                self.sfx(ctx, "confirm");
                return Some(make(tab, 0));
            }
        }
        let search = if prep { None } else { hub::search_nav(nav, hub::layout(ctx.view, ntabs, n, sel, false, None).back, &mut sel, n) };
        match search {
            Some(hub::Search::Open) => {
                self.sfx(ctx, "confirm");
                return Some(State::NameEntry { purpose: NamePurpose::Search(SearchIn::Shop { tab, sel }), text: String::new(), sel: 0 });
            }
            Some(hub::Search::Moved) => {
                self.sfx(ctx, "cursor");
                return Some(make(tab, sel));
            }
            Some(hub::Search::Stay) => return Some(make(tab, sel)),
            None => {}
        }
        let grid = shop::grid(&self.meta, &self.profile, &self.lang, &ctx.atlas, tab);
        let input = hub::input(nav, ctx.view, ntabs, rel, n, &mut sel, prep, grid.as_ref());
        if let hub::Input::Left(_) | hub::Input::Right(_) = input {
            let dir = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
            rel = (rel as i32 + dir).rem_euclid(ntabs as i32) as usize;
            tab = book.start + rel;
            sel = 0;
            self.sfx(ctx, "cursor");
            return Some(make(tab, sel));
        }
        match input {
            // recherche en cours : Retour la quitte
            hub::Input::Back if !self.shop_query.is_empty() && !prep => {
                self.sfx(ctx, "confirm");
                self.shop_query.clear();
                return Some(make(tab, 0));
            }
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                return Some(if prep && self.coop.as_ref().is_some_and(|s| !s.is_host()) {
                    self.char_select()
                } else if prep {
                    State::StageSelect { sel: self.stage_ids.iter().position(|s| *s == self.opts.map).unwrap_or(0) }
                } else {
                    State::Title { sel: TITLE_SHOP }
                });
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != rel {
                    tab = book.start + k;
                    if sel != hub::TABS_ROW && sel != hub::GO_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Go if self.coop.is_some() => {
                self.sfx(ctx, "confirm");
                self.coop_set_ready();
                return Some(State::Lobby { sel: 0 });
            }
            hub::Input::Go => {
                self.sfx(ctx, "confirm");
                ctx.audio.stop_music(0.6);
                self.restart(ctx);
                return None;
            }
            // juke-box : une musique pas encore achetee s'ecoute d'abord en extrait ; un second appui l'achete
            hub::Input::Pick(k)
                if tab == shop::TAB_JUKEBOX
                    && self.meta.jukebox.get(full(k)).is_some_and(|t| !shop::track_owned(t, &self.profile))
                    && self.jukebox_try.map(|t| t.0) != Some(full(k)) =>
            {
                self.preview_track(ctx, full(k));
            }
            hub::Input::Pick(k) if k < n => self.shop_act(ctx, tab, full(k), 0),
            _ => {}
        }
        if let Some((tier, before, price)) = self.offering_next.take() {
            self.play_music(ctx, "great_fairys_fountain", 0.4);
            return Some(State::Offering { tier, t: 0.0, before, price, sel });
        }
        Some(make(tab, sel))
    }

    /// Extrait d'une musique du juke-box (la musique du menu reprend ensuite, voir `tick_preview`).
    fn preview_track(&mut self, ctx: &mut Ctx, k: usize) {
        let id = self.meta.jukebox[k].id.clone();
        if let Some(def) = self.audio_cfg.music_def(&id) {
            let root = ctx.root.clone();
            ctx.audio.preview_music(&id, &def, &root);
        }
        self.jukebox_try = Some((k, ctx.real_time));
        self.jukebox_playing = true;
        self.sfx(ctx, "cursor");
    }

    /// Fin de l'extrait (duree ecoulee ou juke-box quitte) : la musique du menu revient en fondu.
    fn tick_preview(&mut self, ctx: &mut Ctx) {
        let Some((_, t0)) = self.jukebox_try else { return };
        let here = matches!(self.state, State::Shop { tab: shop::TAB_JUKEBOX, .. });
        if self.jukebox_playing && (!here || ctx.real_time - t0 >= JUKEBOX_PREVIEW) {
            self.jukebox_playing = false;
            let id = self.menu_music();
            self.play_music(ctx, &id, if here { 1.2 } else { 0.5 });
        }
        if !here {
            self.jukebox_try = None;
        }
    }

    fn shop_act(&mut self, ctx: &mut Ctx, tab: usize, k: usize, dir: i32) {
        let (before, title) = (self.profile.rupees, self.profile.title);
        let outcome = shop::act(&self.meta, &self.content, &self.lang, &mut self.profile, tab, k, dir);
        // cadre dore achete : la scene de l'offrande (la sauvegarde est faite plus bas, comme tout achat)
        if matches!(outcome, shop::Outcome::Done) && tab == shop::TAB_FAIRY && self.profile.title > title && self.profile.title > 3 {
            self.offering_next = Some((self.profile.title - 3, before, before - self.profile.rupees));
        }
        if matches!(outcome, shop::Outcome::Done) {
            // un achat peut finir les trophees (garde-robe, figurines, personnages)
            let new = self.reveal_secrets();
            self.profile.new_chars.extend(new);
        }
        if matches!(outcome, shop::Outcome::Done | shop::Outcome::Selected) {
            match tab {
                // garde-robe : la tenue achetee (ou choisie) est portee tout de suite
                shop::TAB_WARDROBE => {
                    let w = shop::wardrobe_items(&self.meta, &self.content, &self.profile, &self.lang).get(k).map(|w| (w.character.clone(), w.sprite.clone()));
                    if let Some((ch, sprite)) = w {
                        if let Some(i) = self.content.characters.get(&ch).and_then(|d| d.skins.iter().position(|s| s.0 == sprite)) {
                            self.profile.skins.insert(ch, i);
                            chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                        }
                    }
                }
                // juke-box : la musique choisie passe aussitot (et devient celle de l'ecran titre) ;
                // achetee pendant son extrait, elle continue sans repartir du debut
                shop::TAB_JUKEBOX => {
                    self.jukebox_try = None;
                    self.jukebox_playing = false;
                    let id = self.menu_music();
                    self.play_music(ctx, &id, 0.4);
                }
                _ => {}
            }
        }
        match outcome {
            shop::Outcome::Done => {
                self.sfx(ctx, "buy");
                self.hub_toast.1 = 0.0;
                self.profile.save(&ctx.root);
            }
            shop::Outcome::Selected => {
                self.sfx(ctx, "equip");
                self.hub_toast.1 = 0.0;
                self.profile.save(&ctx.root);
            }
            shop::Outcome::Refused(key) => {
                self.sfx(ctx, "error");
                self.toast(key);
            }
            shop::Outcome::Nothing => {}
        }
    }

    fn update_records(&mut self, ctx: &mut Ctx, nav: &NavIn, mut tab: usize, mut sel: usize, mut armed: bool) -> State {
        // fiche d'un ennemi ouverte : gauche / droite (ou haut / bas) pour passer au suivant,
        // A, Echap ou un clic pour fermer
        if let Some((k, _)) = self.beast {
            let id = self.content.enemy_ids[k].clone();
            let owned = self.profile.figurines.contains(&id);
            let cost = self.meta.figurine_cost(&self.content.enemies[k], &id);
            // achat toujours confirme (prix en rouge) ; « non » est choisi d'avance
            if let Some(mut ans) = self.fig_ask {
                let (pick, moved) = crate::figbuy::layout(ctx.view).input(nav, &mut ans);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                self.fig_ask = pick.is_none().then_some(ans);
                match pick {
                    Some(1) if self.profile.rupees >= cost => {
                        self.profile.rupees -= cost;
                        self.profile.figurines.insert(id);
                        let new = self.reveal_secrets();
                        self.profile.new_chars.extend(new);
                        self.profile.save(&ctx.root);
                        self.sfx(ctx, "buy");
                        self.beast = Some((k, ctx.real_time - 0.5));
                        self.beast_bought = ctx.real_time;
                    }
                    Some(1) => {
                        self.sfx(ctx, "error");
                        self.toast("ui.not_enough");
                    }
                    Some(_) => self.sfx(ctx, "dialog_close"),
                    None => {}
                }
                return State::Records { tab, sel, armed };
            }
            if (nav.confirm || nav.click) && !owned {
                // figurine : A (ou un clic) propose l'achat, Echap ferme la fiche
                if self.profile.rupees >= cost {
                    self.fig_ask = Some(0);
                    self.sfx(ctx, "dialog_open");
                } else {
                    self.sfx(ctx, "error");
                    self.toast("ui.not_enough");
                }
            } else if nav.back || nav.confirm || nav.click {
                self.beast = None;
                self.sfx(ctx, "confirm");
            } else if nav.left || nav.right || nav.up || nav.down {
                let known = records::bestiary_known(&self.content, &self.profile);
                if let Some(i) = known.iter().position(|&e| e == k) {
                    let d = if nav.left || nav.up { -1 } else { 1 };
                    let e = known[(i as i32 + d).rem_euclid(known.len() as i32) as usize];
                    self.beast = Some((e, ctx.real_time));
                    sel = records::bestiary_order(&self.content, &self.profile).iter().position(|&o| o == e).unwrap_or(sel);
                    self.sfx(ctx, "cursor");
                }
            }
            return State::Records { tab, sel, armed };
        }
        // fiche d'une arme, d'une fusion ou d'un objet : gauche / droite pour le suivant, A, Echap ou un clic ferme
        if let Some((ct, k, _)) = self.card {
            if nav.back || nav.confirm || nav.click {
                self.card = None;
                self.sfx(ctx, "confirm");
            } else if nav.left || nav.right || nav.up || nav.down {
                let (all, known) = records::card_items(&self.content, &self.meta, &self.profile, ct);
                if let Some(i) = known.iter().position(|&e| e == k) {
                    let d = if nav.left || nav.up { -1 } else { 1 };
                    let e = known[(i as i32 + d).rem_euclid(known.len() as i32) as usize];
                    self.card = Some((ct, e, ctx.real_time));
                    sel = all.iter().position(|&o| o == e).unwrap_or(sel);
                    self.sfx(ctx, "cursor");
                }
            }
            return State::Records { tab, sel, armed };
        }
        // Recueil, Exploits ou Sauvegarde : seulement les onglets de cet ecran
        let (range, _) = records::book(tab);
        let ntabs = range.len();
        let code = self.cloud_code.as_ref().filter(|c| ctx.real_time < c.1).map(|c| c.0.clone());
        let (rows, _) = records::rows(&self.content, &self.meta, &ctx.atlas, &self.vis, &self.profile, &self.lang, tab, armed.then_some(sel), code.as_deref());
        let n = rows.len();
        let input = hub::input(nav, ctx.view, ntabs, tab - range.start, n, &mut sel, false, None);
        if !matches!(input, hub::Input::None | hub::Input::Pick(_)) {
            armed = false;
        }
        match input {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                return match tab {
                    records::TAB_SAVE => State::Options { sel: menus::OPTIONS.iter().position(|o| *o == Opt::Save).unwrap_or(0), from_title: true },
                    t if t >= records::TAB_TROPHIES => State::Title { sel: TITLE_EXPLOITS },
                    _ => State::Title { sel: TITLE_COLLECTION },
                };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                let k = range.start + k;
                if k != tab {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(_) | hub::Input::Right(_) => {
                let dir = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
                tab = range.start + ((tab - range.start) as i32 + dir).rem_euclid(ntabs as i32) as usize;
                sel = 0;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if tab == 0 => {
                let e = records::bestiary_order(&self.content, &self.profile).get(k).copied();
                if let Some(e) = e.filter(|&e| self.profile.bestiary.get(&self.content.enemy_ids[e]).copied().unwrap_or(0) > 0) {
                    self.beast = Some((e, ctx.real_time));
                    self.sfx(ctx, "confirm");
                } else {
                    self.sfx(ctx, "error");
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_GALLERY => {
                self.gallery = Some(gallery::Room::new(&self.content, &self.meta, &self.profile, k));
                self.sfx(ctx, "confirm");
                self.play_music(ctx, GALLERY_MUSIC, 0.6);
                return State::Gallery { wing: k, from_title: false };
            }
            hub::Input::Pick(k) if matches!(tab, records::TAB_WEAPONS | records::TAB_FUSIONS | records::TAB_ITEMS) => {
                let (all, known) = records::card_items(&self.content, &self.meta, &self.profile, tab);
                match all.get(k).filter(|e| known.contains(e)) {
                    Some(&e) => {
                        self.card = Some((tab, e, ctx.real_time));
                        self.sfx(ctx, "confirm");
                    }
                    None => self.sfx(ctx, "error"),
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_EXPORT => {
                armed = false;
                let code = self.profile.export_code();
                if clipboard::set(&code) {
                    self.sfx(ctx, "save_code");
                    self.toast("ui.exported");
                } else if storage::write(&ctx.root, CODE_FILE, &code).is_ok() {
                    self.sfx(ctx, "save_code");
                    self.toast("ui.exported_file");
                } else {
                    self.sfx(ctx, "error");
                    self.toast("ui.export_failed");
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_IMPORT => {
                if !armed {
                    armed = true;
                    self.sfx(ctx, "cursor");
                    self.toast("ui.import_warn");
                } else {
                    armed = false;
                    let pasted = clipboard::get();
                    // navigateur : boite de saisie ; Annuler n'importe rien (pas de repli sur un ancien code)
                    let web = cfg!(target_arch = "wasm32");
                    let cancelled = web && pasted.is_none();
                    let text = if web { pasted } else { pasted.filter(|t| t.trim().starts_with("ASTP")).or_else(|| storage::read(&ctx.root, CODE_FILE)) };
                    match text.and_then(|t| Profile::import_code(&t)) {
                        _ if cancelled => {}
                        Some(mut p) => {
                            // le code importe remplace le joueur actif (meme emplacement, meme lien en ligne :
                            // envoye au retour aux menus)
                            p.cloud = self.profile.cloud.clone().map(|c| profiles::CloudLink { dirty: true, ..c });
                            if self.adopt_profile(ctx, p) {
                                self.sfx(ctx, "relic");
                                self.toast("ui.imported");
                            }
                        }
                        None => {
                            self.sfx(ctx, "error");
                            self.toast("ui.import_failed");
                        }
                    }
                }
            }
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_CLOUD => match self.profile.cloud.clone() {
                None => {
                    if self.cloud_send(CloudOp::Create, "", "", Some(self.profile.export_code())) {
                        self.sfx(ctx, "confirm");
                        self.toast("ui.cloud.busy");
                    } else {
                        self.sfx(ctx, "error");
                    }
                }
                Some(_) if !armed => {
                    armed = true;
                    self.sfx(ctx, "cursor");
                    self.toast("ui.cloud.off_warn");
                }
                Some(c) => {
                    armed = false;
                    if self.cloud_send(CloudOp::Delete, &c.id, &c.key, None) {
                        self.toast("ui.cloud.busy");
                    } else {
                        self.sfx(ctx, "error");
                    }
                }
            },
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_LINK => match self.profile.cloud.clone() {
                Some(c) if self.cloud_send(CloudOp::Code, &c.id, &c.key, None) => {
                    self.sfx(ctx, "confirm");
                    self.toast("ui.cloud.busy");
                }
                Some(_) => self.sfx(ctx, "error"),
                None => {
                    self.sfx(ctx, "error");
                    self.toast("ui.cloud.need_on");
                }
            },
            hub::Input::Pick(k) if tab == records::TAB_SAVE && k == records::SAVE_JOIN => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Link, text: String::new(), sel: 0 };
            }
            hub::Input::Pick(_) | hub::Input::None | hub::Input::Go => {}
        }
        State::Records { tab, sel, armed }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_controls(
        &mut self,
        ctx: &mut Ctx,
        nav: &NavIn,
        mut tab: usize,
        mut sel: usize,
        wait: Option<(usize, f32)>,
        from_title: bool,
        dt: f32,
    ) -> State {
        if let Some((k, t)) = wait {
            let t = t - dt;
            let wait = match controls::read_new(&ctx.input, tab) {
                Some(Some(b)) => {
                    for (a, list) in controls::rebind(&self.bindings, controls::ACTIONS[k], tab, b) {
                        self.settings.bindings.insert(a, list);
                    }
                    self.bindings = self.settings.bindings(&self.base_bindings);
                    self.settings.save(&ctx.root);
                    self.sfx(ctx, "equip");
                    None
                }
                Some(None) => {
                    self.sfx(ctx, "cursor");
                    None
                }
                None if t <= 0.0 => None,
                None => Some((k, t)),
            };
            return State::Controls { tab, sel, wait, from_title };
        }
        let n = controls::RESET + 1;
        let mut wait = None;
        match hub::input(nav, ctx.view, controls::TABS.len(), tab, n, &mut sel, false, None) {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                let sel = menus::OPTIONS.iter().position(|o| *o == Opt::Controls).unwrap_or(0);
                return State::Options { sel, from_title };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != tab {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(_) | hub::Input::Right(_) => {
                tab = 1 - tab.min(1);
                sel = 0;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if k == controls::RESET => {
                for a in controls::ACTIONS {
                    self.settings.bindings.remove(a);
                }
                self.bindings = self.settings.bindings(&self.base_bindings);
                self.settings.save(&ctx.root);
                self.sfx(ctx, "equip");
                self.toast("ui.keys_reset");
            }
            hub::Input::Pick(k) => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                wait = Some((k, controls::WAIT));
            }
            hub::Input::None | hub::Input::Go => {}
        }
        State::Controls { tab, sel, wait, from_title }
    }

    /// Avatar propose a un nouveau joueur : le premier que personne n'a pris.
    fn free_avatar(&self, slot: usize) -> usize {
        let n = players::AVATAR_COUNT;
        let used: Vec<usize> = self.slots.iter().flatten().filter(|p| p.slot != slot).map(|p| p.avatar).collect();
        (0..n).map(|a| (a + slot * 4) % n).find(|a| !used.contains(a)).unwrap_or(0)
    }

    /// Change de joueur actif (le profil courant est enregistre d'abord).
    fn switch_profile(&mut self, root: &std::path::Path, slot: usize) {
        self.profile.save(root);
        self.profile = Profile::load_slot(root, slot).unwrap_or_else(|| Profile::fresh(slot, profiles::DEFAULT_NAME, 0));
        #[cfg(feature = "test_unlock")]
        unlock_everything(&mut self.profile, &self.content, &self.meta);
        profiles::set_active(root, slot);
        chars::apply_skins(&mut self.content, &self.profile, &self.meta);
        self.slots = profiles::all_slots(root);
    }

    fn update_players(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, mut armed: bool) -> State {
        let root = ctx.root.clone();
        let active = self.profile.slot;
        let act = players::input(nav, ctx.view, active, &mut sel);
        if !matches!(act, players::Action::None | players::Action::Delete) {
            armed = false;
        }
        match act {
            players::Action::Back => {
                self.sfx(ctx, "confirm");
                return State::Title { sel: TITLE_PLAYERS };
            }
            players::Action::Moved => self.sfx(ctx, "cursor"),
            players::Action::Avatar(d) => {
                let n = players::AVATAR_COUNT as i32;
                self.profile.avatar = (self.profile.avatar as i32 + d).rem_euclid(n) as usize;
                self.profile.save(&root);
                self.sfx(ctx, "cursor");
            }
            players::Action::Pick(k) if k == active => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Rename, text: self.profile.name.clone(), sel: players::DONE };
            }
            players::Action::Pick(k) if self.slots.get(k).is_some_and(|s| s.is_some()) => {
                self.switch_profile(&root, k);
                self.sfx(ctx, "equip");
                let s = self.lang.get("ui.player_switched").replace("{s}", &self.profile.name);
                self.hub_toast = (s, 2.5);
            }
            players::Action::Pick(k) => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Create(k), text: String::new(), sel: 0 };
            }
            players::Action::Delete if !armed => {
                armed = true;
                sel = players::DELETE;
                self.sfx(ctx, "cursor");
            }
            players::Action::Delete => {
                // le joueur actif est efface ; on passe au premier autre joueur (ou a un nouveau LINK)
                armed = false;
                profiles::delete_slot(&root, active);
                let next = (0..profiles::SLOTS).find(|&k| k != active && self.slots.get(k).is_some_and(|s| s.is_some()));
                self.profile = match next.and_then(|k| Profile::load_slot(&root, k)) {
                    Some(p) => p,
                    None => {
                        let p = Profile::fresh(active, profiles::DEFAULT_NAME, 0);
                        p.save_synced(&root);
                        p
                    }
                };
                profiles::set_active(&root, self.profile.slot);
                chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                self.slots = profiles::all_slots(&root);
                sel = self.profile.slot;
                self.sfx(ctx, "confirm");
                self.toast("ui.player_deleted");
            }
            players::Action::None => {}
        }
        State::Players { sel, armed }
    }

    fn update_name(&mut self, ctx: &mut Ctx, nav: &NavIn, purpose: NamePurpose, mut text: String, mut sel: usize) -> State {
        let act = players::name_input(ctx, nav, &mut text, &mut sel);
        if let Some(len) = code_len(&purpose) {
            // code de salle (4 lettres) ou de liaison (6) : lettres sans ambiguite, en majuscules
            text = text.to_uppercase().chars().filter(|c| crate::coop::CODE_CHARS.contains(*c)).take(len).collect();
        }
        match act {
            players::NameAction::Moved | players::NameAction::Typed => self.sfx(ctx, "cursor"),
            players::NameAction::Cancel => {
                self.sfx(ctx, "confirm");
                return match purpose {
                    NamePurpose::Create(k) => State::Players { sel: k, armed: false },
                    NamePurpose::Rename => State::Players { sel: self.profile.slot, armed: false },
                    NamePurpose::Room => State::Coop { sel: 1 },
                    NamePurpose::Link => State::Records { tab: records::TAB_SAVE, sel: records::SAVE_JOIN, armed: false },
                    NamePurpose::Search(SearchIn::Chars { page, sel }) => State::CharSelect { page, sel },
                    NamePurpose::Search(SearchIn::Shop { tab, sel }) => State::Shop { tab, sel },
                    // creation du profil : obligatoire
                    NamePurpose::Setup => {
                        self.sfx(ctx, "error");
                        State::NameEntry { purpose, text, sel }
                    }
                };
            }
            players::NameAction::Done => {
                let name = text.trim().to_string();
                if name.is_empty() || code_len(&purpose).is_some_and(|n| name.chars().count() != n) {
                    self.sfx(ctx, "error");
                } else if let NamePurpose::Search(from) = purpose {
                    if let Some(s) = self.search(ctx, from, &name) {
                        self.sfx(ctx, "confirm");
                        return s;
                    }
                    self.sfx(ctx, "error");
                    self.toast("ui.search_none");
                } else {
                    return self.name_done(ctx, purpose, name);
                }
            }
            players::NameAction::None => {}
        }
        State::NameEntry { purpose, text, sel }
    }

    /// Galerie : Link se promene ; A devant un socle ouvre sa fiche (celles de la Collection), Echap sort.
    fn update_gallery(&mut self, ctx: &mut Ctx, nav: &NavIn, wing: usize, from_title: bool, dt: f32) -> State {
        if self.beast.is_some() || self.card.is_some() {
            // fiche ouverte : memes commandes que dans la Collection (achat de figurine compris)
            let _ = self.update_records(ctx, nav, records::TAB_GALLERY, wing, false);
            return State::Gallery { wing, from_title };
        }
        let touch_back = std::mem::take(&mut self.touch.back);
        let tap = std::mem::take(&mut self.touch.tap);
        if nav.back || touch_back || self.gallery.is_none() {
            self.gallery = None;
            self.sfx(ctx, "confirm");
            let id = self.menu_music();
            self.play_music(ctx, &id, 0.6);
            if from_title {
                return State::Title { sel: TITLE_GALLERY };
            }
            return State::Records { tab: records::TAB_GALLERY, sel: wing, armed: false };
        }
        let input = self.read_input(ctx);
        let Some(room) = self.gallery.as_mut() else {
            return State::Gallery { wing, from_title };
        };
        // 1.4.1 : devant un socle, Espace (dash), le clic et l'attaque manuelle ouvrent sa fiche, sans dash
        let facing = room.near().is_some();
        let attack = input.attack && !std::mem::replace(&mut room.attack_held, input.attack);
        if room.step(input.move_dir, dt, input.dash && !facing) {
            self.sfx(ctx, "dash");
        }
        let Some(room) = self.gallery.as_mut() else {
            return State::Gallery { wing, from_title };
        };
        let cry = gallery::cry(&self.content, &self.profile, room);
        let near = room.near();
        // tactile : un appui sur la moitie droite vaut A
        let confirm = nav.confirm || tap || (facing && (input.dash || attack || nav.click));
        let card = if confirm { near.and_then(|e| gallery::card_of(&self.content, &self.profile, room, e)) } else { None };
        if let Some(s) = cry {
            self.sfx_p(ctx, s, 0.5, 1.0);
        }
        if confirm {
            match card {
                Some((records::TAB_BESTIARY, k)) => {
                    self.beast = Some((k, ctx.real_time));
                    self.sfx(ctx, "confirm");
                }
                Some((tab, k)) => {
                    self.card = Some((tab, k, ctx.real_time));
                    self.sfx(ctx, "confirm");
                }
                None if near.is_some_and(|e| !matches!(e, gallery::Exhibit::Fairy)) => self.sfx(ctx, "error"),
                None => {}
            }
        }
        State::Gallery { wing, from_title }
    }

    /// Choix du portrait : A l'enregistre (creation du profil : le profil n'existe qu'a partir de la).
    fn update_avatars(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, setup: bool, from_title: bool) -> State {
        match players::avatar_input(nav, ctx.view, &mut sel) {
            players::AvatarAction::Moved => self.sfx(ctx, "cursor"),
            players::AvatarAction::Back if setup => {
                self.sfx(ctx, "confirm");
                return State::NameEntry { purpose: NamePurpose::Setup, text: self.profile.name.clone(), sel: players::DONE };
            }
            players::AvatarAction::Back if from_title => {
                self.sfx(ctx, "confirm");
                return State::Title { sel: title::AVATAR };
            }
            players::AvatarAction::Back => {
                self.sfx(ctx, "confirm");
                return State::Players { sel: self.profile.slot, armed: false };
            }
            players::AvatarAction::Pick => {
                self.profile.avatar = sel;
                self.profile.save(&ctx.root);
                profiles::set_active(&ctx.root, self.profile.slot);
                self.slots = profiles::all_slots(&ctx.root);
                if setup {
                    self.sfx(ctx, "relic");
                    let s = self.lang.get("ui.player_created").replace("{s}", &self.profile.name);
                    self.hub_toast = (s, 2.5);
                    return State::Title { sel: 0 };
                }
                self.sfx(ctx, "equip");
                if from_title {
                    return State::Title { sel: title::AVATAR };
                }
                return State::Players { sel: self.profile.slot, armed: false };
            }
            players::AvatarAction::None => {}
        }
        State::Avatars { sel, setup, from_title }
    }

    /// Affiche seulement les resultats : personnages de toutes les pages, articles de l'onglet (un onglet sans
    /// resultat cede la place au premier qui en a). None : aucun resultat.
    fn search(&mut self, ctx: &Ctx, from: SearchIn, q: &str) -> Option<State> {
        match from {
            SearchIn::Chars { page, .. } => {
                if chars::visible(&self.content, &self.lang, page, q).is_empty() {
                    return None;
                }
                self.char_query = q.to_string();
                self.char_top = 0;
                self.char_lock = false;
                self.skin_browse = None;
                Some(State::CharSelect { page, sel: 0 })
            }
            SearchIn::Shop { tab, .. } => {
                let mut tabs = std::iter::once(tab).chain(shop::SHOP.filter(|&t| t != tab));
                let t = tabs.find(|&t| !self.shop_rows(ctx, t, q).2.is_empty())?;
                self.shop_query = q.to_string();
                Some(State::Shop { tab: t, sel: 0 })
            }
        }
    }

    /// Lignes d'un onglet de la Boutique, filtrees par la recherche, et leur indice dans la liste complete.
    fn shop_rows(&self, ctx: &Ctx, tab: usize, q: &str) -> (Vec<hub::Row>, Vec<String>, Vec<usize>) {
        let (rows, details) = shop::rows(&self.meta, &self.content, &self.profile, &self.lang, &ctx.atlas, tab);
        let hide_owned = self.shop_unowned && shop::has_unowned_filter(tab);
        let map: Vec<usize> = (0..rows.len())
            .filter(|&k| q.is_empty() || crate::menus::hit(&format!("{} {}", rows[k].label, rows[k].key), q))
            .filter(|&k| !hide_owned || !shop::owned_row(&rows[k]))
            .collect();
        let rows = rows.into_iter().enumerate().filter(|(k, _)| map.contains(k)).map(|(_, r)| r).collect();
        let details = details.into_iter().enumerate().filter(|(k, _)| map.contains(k)).map(|(_, d)| d).collect();
        (rows, details, map)
    }

    fn name_done(&mut self, ctx: &mut Ctx, purpose: NamePurpose, name: String) -> State {
        let root = ctx.root.clone();
        match purpose {
            // traitee par update_name
            NamePurpose::Search(SearchIn::Chars { page, sel }) => State::CharSelect { page, sel },
            NamePurpose::Search(SearchIn::Shop { tab, sel }) => State::Shop { tab, sel },
            NamePurpose::Create(k) => {
                self.profile.save(&root);
                let p = Profile::fresh(k, &name, self.free_avatar(k));
                p.save_synced(&root);
                self.profile = p;
                profiles::set_active(&root, k);
                chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                self.slots = profiles::all_slots(&root);
                self.sfx(ctx, "relic");
                let s = self.lang.get("ui.player_created").replace("{s}", &name);
                self.hub_toast = (s, 2.5);
                State::Players { sel: k, armed: false }
            }
            NamePurpose::Rename => {
                let old = std::mem::replace(&mut self.profile.name, name.clone());
                self.profile.renamed(&old);
                // classements en ligne : le nouveau nom part au prochain ecran titre
                self.rename_wait = 0.0;
                self.profile.save(&root);
                self.slots = profiles::all_slots(&root);
                self.sfx(ctx, "equip");
                State::Avatars { sel: self.profile.avatar, setup: false, from_title: false }
            }
            NamePurpose::Setup => {
                self.profile.name = name;
                self.sfx(ctx, "confirm");
                State::Avatars { sel: self.profile.avatar, setup: true, from_title: false }
            }
            NamePurpose::Room => {
                self.sfx(ctx, "confirm");
                self.coop_open(&name);
                State::Lobby { sel: 0 }
            }
            NamePurpose::Link => {
                if self.cloud_send(CloudOp::Join, &name, "", None) {
                    self.sfx(ctx, "confirm");
                    self.toast("ui.cloud.busy");
                } else {
                    self.sfx(ctx, "error");
                }
                State::Records { tab: records::TAB_SAVE, sel: records::SAVE_JOIN, armed: false }
            }
        }
    }

    /// Publie une partie (`name` : pseudo ; coop : les pseudos de l'equipe sont dans la partie).
    fn publish(&mut self, ctx: &mut Ctx, map: String, rec: ScoreRecord, name: String) {
        let text = rec.replay.as_ref().and_then(|k| storage::read(&ctx.root, &replay::file(k)));
        self.online.submit(self.submission(map.clone(), &rec, name, text));
        self.publishing = Some((map, rec));
        self.sfx(ctx, "confirm");
        self.hub_toast = (self.lang.get("ui.publishing").to_string(), 30.0);
    }

    /// Regles de la partie : celles du defi du jour, sinon le profil du joueur.
    pub(super) fn rules(&self) -> &Profile {
        self.daily.as_ref().map_or(&self.profile, |d| &d.rules)
    }

    /// Lance le defi du jour (personnage, stage et graine du serveur) ; faux si ce jeu ne les connait pas.
    fn start_daily(&mut self, ctx: &mut Ctx, d: &online::Daily) -> bool {
        if !self.content.characters.contains_key(&d.character) || !self.content.maps.contains_key(&d.map) {
            return false;
        }
        // 1.4.2 : difficulte du jour (Difficile ou Heros), inconnue de ce jeu : pas de defi
        if d.difficulty >= self.meta.difficulties.len() {
            return false;
        }
        let mut rules = Profile::new();
        rules.difficulty = d.difficulty;
        // le serveur ne tire jamais le Sceau du hasard ; un Sceau inconnu de ce jeu ferait refuser l'envoi
        rules.seals = d.seals.iter().filter(|id| self.meta.seals.iter().any(|s| s.id == **id && s.good.is_empty())).cloned().collect();
        rules.equipped = self.meta.daily_relics(d.seed);
        rules.relics = rules.equipped.iter().cloned().collect();
        // 1.1.2 : achats de Kakariko et faveurs de la Grande Fee du joueur comptent (sans eux, trop dur) ;
        // 1.4.2 : seuls les achats font une difference : toutes les armes a debloquer le sont, pour tous
        rules.shop = self.profile.shop.clone();
        rules.blessings = self.profile.blessings.clone();
        rules.weapons = self.content.weapon_ids.iter().zip(&self.content.weapons).filter(|(_, w)| w.unlock.is_some()).map(|(id, _)| id.clone()).collect();
        self.opts.character = d.character.clone();
        self.set_map(ctx, &d.map);
        self.opts.seed = d.seed;
        self.daily = Some(DailyRun { day: d.day, rules });
        self.restart(ctx);
        // partie prete et figee derriere le resume des regles ; 1.3.0 : apres l'arrivee du heros
        let intro = State::DailyIntro { t: 0.0, sel: 0, held: 0.0 };
        if matches!(self.state, State::Arrival { .. }) {
            self.after_arrival = Some(intro);
        } else {
            self.state = intro;
        }
        true
    }

    /// 1.1.2 : le defi du jour s'ouvre une fois le 5e stage gagne.
    fn daily_open(&self) -> bool {
        self.stage_ids.get(DAILY_UNLOCK_STAGE).and_then(|id| self.profile.stages.get(id)).is_some_and(|r| r.wins > 0)
    }

    /// Nom du stage qui ouvre le defi du jour.
    fn daily_stage_name(&self) -> String {
        self.stage_ids.get(DAILY_UNLOCK_STAGE).map_or_else(String::new, |id| self.lang.get(&format!("map.{id}.name")).to_string())
    }

    /// Lance le defi du jour lu sur le serveur ; sinon le texte a afficher (aucun : lecture en cours).
    fn play_daily(&mut self, ctx: &mut Ctx) -> Result<(), Option<&'static str>> {
        if !self.daily_open() {
            self.sfx(ctx, "error");
            return Err(Some("ui.daily_locked"));
        }
        let d = match self.online.daily.get() {
            NetStatus::Done(d) => d,
            NetStatus::Failed(_) => {
                // nouvel essai de lecture
                self.online.fetch_daily(true);
                self.sfx(ctx, "error");
                return Err(Some("ui.daily_offline"));
            }
            _ => return Err(None),
        };
        // defi ferme depuis la lecture : relu d'abord
        let err = if d.day != crate::profile::today() {
            self.online.fetch_daily(true);
            "ui.daily_over"
        } else if self.start_daily(ctx, &d) {
            self.sfx(ctx, "confirm");
            return Ok(());
        } else {
            "ui.daily_update"
        };
        self.sfx(ctx, "error");
        Err(Some(err))
    }

    /// Cle du joueur creee par le serveur a son premier envoi (fait sous le nom du profil).
    fn adopt_key(&mut self, root: &std::path::Path, key: String) {
        self.profile.player_key = key;
        self.profile.named_online = self.profile.name.clone();
        self.profile.save(root);
    }

    /// Profil renomme depuis son dernier envoi, ou cles d'autres appareils a rattacher : ses parties en
    /// ligne prennent le nom du profil. Refus (hors ligne, trop d'envois) : nouvel essai une minute apres.
    fn sync_name(&mut self, ctx: &Ctx, dt: f32) {
        self.rename_wait -= dt;
        let p = &self.profile;
        let due = p.named_online != p.name || !p.old_keys.is_empty();
        if self.rename_wait <= 0.0 && matches!(self.state, State::Title { .. }) && !p.player_key.is_empty() && due {
            self.rename_wait = f32::INFINITY;
            self.online.rename(&p.player_key, &p.name, &p.old_keys);
            self.rename_name = p.name.clone();
            self.rename_old = p.old_keys.clone();
        }
        if let Some(r) = self.online.renamed.take() {
            match r {
                // le profil a pu changer entre-temps : seuls le nom et les cles envoyes sont confirmes
                Ok(rep) if rep.ok => {
                    self.profile.named_online = std::mem::take(&mut self.rename_name);
                    let sent = std::mem::take(&mut self.rename_old);
                    self.profile.old_keys.retain(|k| !sent.contains(k));
                    self.profile.save(&ctx.root);
                    self.rename_wait = 0.0;
                }
                other => {
                    log::info!("renommage en ligne refuse : {other:?}");
                    if matches!(&other, Ok(rep) if rep.error.as_deref() == Some("name_taken")) {
                        self.title_note = (self.lang.get("ui.net.name_taken").to_string(), 8.0);
                    } else {
                        self.rename_wait = 60.0;
                    }
                }
            }
        }
    }

    /// Reponses du serveur du defi du jour : place d'une partie envoyee, recompenses reclamees. Au premier
    /// passage, demande les recompenses des defis termines auxquels ce joueur a participe.
    fn poll_daily(&mut self, ctx: &mut Ctx) {
        let today = crate::profile::today();
        // le menu titre affiche le personnage du defi (relu seulement a la demande apres un echec)
        if matches!(self.state, State::Title { .. }) && matches!(self.online.daily.get(), NetStatus::Idle) {
            self.online.fetch_daily(false);
        }
        if !self.daily_claimed && !self.profile.player_key.is_empty() && self.profile.daily_days.iter().any(|&d| d < today) {
            self.daily_claimed = true;
            self.online.claim_daily(&self.profile.player_key);
        }
        if let Some(r) = self.online.daily_sent.take() {
            let msg = match r {
                Ok(rep) => {
                    if let (Some(k), true) = (rep.key, self.profile.player_key.is_empty()) {
                        self.adopt_key(&ctx.root, k);
                    }
                    self.online.fetch_daily(true);
                    self.lang.get("ui.daily_rank").replace("{n}", &rep.rank.unwrap_or(0).to_string())
                }
                Err(e) => {
                    log::info!("defi du jour refuse : {e}");
                    let key = match e.as_str() {
                        "daily_over" => "ui.daily_over",
                        "bad_name" => "ui.net.bad_name",
                        "name_taken" => "ui.net.name_taken",
                        "rate_limited" => "ui.net.rate_limited",
                        "old_version" => "ui.net.old_version",
                        _ => "ui.daily_failed",
                    };
                    self.lang.get(key).to_string()
                }
            };
            self.title_note = (msg.clone(), 8.0);
            self.hub_toast = (msg, 5.0);
        }
        // shortcut: les rubis vont au joueur actif a l'arrivee de la reponse (une fraction de seconde
        // apres l'ecran titre) ; a revoir si la demande part un jour en plein changement de joueur
        if let Some(Ok(c)) = self.online.claim.take().filter(|r| r.as_ref().is_ok_and(|c| c.ok)) {
            let total: u64 = c.rewards.iter().map(|r| r.rupees).sum();
            for r in &c.rewards {
                self.profile.daily_days.remove(&r.day);
            }
            // jours plus anciens sans reponse : jamais comptes par le serveur (envoi perdu), oublies
            self.profile.daily_days.retain(|&d| d + 1 >= today);
            if total > 0 {
                self.profile.rupees += total;
                // podium : jours payes plus que la participation
                let podium = c.rewards.iter().filter(|r| r.rupees > crate::online::PARTICIPATION).map(|r| r.rank).min();
                let who = c.rewards.iter().rev().find_map(|r| r.character.clone()).unwrap_or_else(|| self.opts.character.clone());
                let party = self.party(ctx, total, podium, &who);
                self.daily_party = Some((party, ctx.real_time));
                self.sfx(ctx, "reward");
            }
            self.profile.save(&ctx.root);
        }
    }

    /// Ecran des recompenses du defi : le personnage `who` court, trois ennemis volants (pas des boss) au
    /// hasard le poursuivent.
    fn party(&self, ctx: &Ctx, rupees: u64, podium: Option<u32>, who: &str) -> crate::dailyparty::Party {
        use sim::horde::FACE_RIGHT;
        let runner = self.content.characters.get(who).map(|d| crate::visuals::CharVis::new(&ctx.atlas, d).pick(FACE_RIGHT, true));
        let fliers: Vec<usize> = (0..self.content.enemies.len()).filter(|&k| self.content.enemies[k].flying && !self.content.enemies[k].boss).collect();
        let seed = (ctx.real_time * 1000.0) as u32 ^ rupees as u32;
        let chasers = (0..3usize.min(fliers.len()))
            .map(|i| fliers[(seed.wrapping_mul(2654435761).wrapping_add(i as u32 * 7919) >> 8) as usize % fliers.len()])
            .map(|k| self.vis.enemies[k].pick(FACE_RIGHT, 0.0, false))
            .collect();
        crate::dailyparty::Party { rupees, podium, runner, chasers, seed }
    }

    /// Partie telle qu'envoyee au classement (`name` : pseudo ; coop : les pseudos sont dans la partie).
    fn submission(&self, map: String, rec: &ScoreRecord, name: String, replay: Option<String>) -> Submission {
        Submission {
            map,
            version: rec.version.clone(),
            name,
            score: rec.score,
            time: rec.time,
            kills: rec.kills,
            level: rec.level,
            bosses: rec.bosses,
            won: rec.won,
            character: rec.character.clone(),
            difficulty: rec.difficulty,
            mult: rec.mult,
            kw: rec.kw,
            bk: rec.boss.map(|b| b.0),
            bt: rec.boss.map(|b| b.1),
            fast: rec.boss.map(|b| b.2),
            falls: rec.falls,
            title: if rec.team.is_empty() { self.profile.title } else { 0 },
            players: rec.team.len().max(1),
            team: rec.team.clone(),
            key: if rec.team.is_empty() { self.profile.player_key.clone() } else { String::new() },
            seals: rec.seals.clone(),
            build: rec.build.clone(),
            replay,
        }
    }

    /// Reponse du serveur a une publication.
    fn poll_publish(&mut self, ctx: &mut Ctx) {
        if self.publishing.is_none() {
            if let Some((map, rec, name)) = self.auto_publish.take() {
                self.publish(ctx, map, rec, name);
            }
            return;
        }
        let (ok, msg) = match self.online.submit_status() {
            NetStatus::Done(rep) => {
                if let (Some(k), true) = (rep.key.clone(), self.profile.player_key.is_empty()) {
                    self.adopt_key(&ctx.root, k);
                }
                let msg = match rep.rank {
                    Some(n) => self.lang.get("ui.published_rank").replace("{n}", &n.to_string()),
                    None => self.lang.get("ui.published_ok").to_string(),
                };
                (true, msg)
            }
            NetStatus::Failed(e) => {
                let key = match e.as_str() {
                    "bad_name" => "ui.net.bad_name",
                    "name_taken" => "ui.net.name_taken",
                    "implausible" => "ui.net.implausible",
                    "rate_limited" => "ui.net.rate_limited",
                    "duplicate" => "ui.already_published",
                    "old_version" => "ui.net.old_version",
                    _ => "ui.net.offline",
                };
                log::info!("publication refusee : {e}");
                (e == "duplicate", self.lang.get(key).to_string())
            }
            _ => return,
        };
        if let Some((map, rec)) = self.publishing.take() {
            if ok {
                let same = |r: &&mut ScoreRecord| r.score == rec.score && r.time == rec.time && r.kills == rec.kills;
                let found = match rec.daily {
                    Some(_) => self.profile.daily_runs.iter_mut().find(same),
                    None => self.profile.score_list_mut(&map, rec.team.len().max(1)).and_then(|l| l.iter_mut().find(same)),
                };
                if let Some(r) = found {
                    r.published = true;
                }
                self.profile.save(&ctx.root);
                self.online.refresh();
            }
        }
        self.online.clear_submit();
        self.sfx(ctx, if ok { "reward" } else { "error" });
        self.hub_toast = (msg, 4.0);
    }

    /// Valeurs affichees dans les Options.
    fn opt_values(&self, ctx: &Ctx) -> OptValues<'_> {
        let code_idx = LANGS.iter().position(|&c| c == self.settings.lang).unwrap_or(0);
        OptValues {
            lang_name: &self.lang_names[code_idx],
            video: ctx.video,
            aspect: ctx.aspect,
            filter: self.settings.filter,
            master: self.settings.master,
            music: self.settings.music,
            sfx: self.settings.sfx,
            fullscreen: ctx.fullscreen,
            perf: self.settings.perf,
            updates: self.settings.updates,
        }
    }

    /// Lignes de l'ecran Classements.
    fn score_rows(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize) -> (Vec<hub::Row>, Vec<String>) {
        self.with_scores_view(ctx, tab, stage, players, |v| scores::rows(v, tab))
    }

    /// Vue des Classements (stage, joueurs, listes locales et en ligne) passee a `f`.
    fn with_scores_view<R>(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize, f: impl FnOnce(&scores::View) -> R) -> R {
        let lang = &self.lang;
        let stage_id = match self.stage_ids.get(stage) {
            Some(s) => s.as_str(),
            None if tab == scores::MINE => scores::DAILY_STAGE,
            None => "",
        };
        let board = self.online.board();
        let diffs: Vec<String> = self.meta.difficulties.iter().map(|d| lang.get(&format!("difficulty.{}.name", d.id)).to_string()).collect();
        let titles: Vec<String> = self.meta.titles.iter().map(|t| lang.get(&format!("title.{}", t.id)).to_string()).collect();
        let v = scores::View {
            lang,
            content: &self.content,
            atlas: &ctx.atlas,
            stage: stage_id,
            profile: &self.profile,
            difficulties: &diffs,
            titles: &titles,
            board: &board,
            players: if scores::has_mode(tab) { players } else { 1 },
            daily: &self.online.daily.get(),
            medals: &self.online.medals.get(),
            legends: &self.online.legends.get(),
            cols: self.hub_cols(ctx.view),
            history: &self.online.history.get(),
            today: crate::profile::today(),
        };
        f(&v)
    }


    /// Clic sur les fleches « ◀ x ▶ » d'une ligne des classements : -1 (gauche) ou 1 (droite).
    #[allow(clippy::too_many_arguments)]
    fn score_click_side(&self, ctx: &Ctx, nav: &NavIn, tab: usize, sel: usize, stage: usize, players: usize, k: usize) -> i32 {
        let rows = self.score_rows(ctx, tab, stage, players).0;
        let l = hub::layout(ctx.view, scores::TABS.len(), rows.len(), sel, false, None);
        rows.get(k).map_or(1, |r| hub::value_side(&l, k, &r.value, ctx.atlas.font("main"), nav.mouse))
    }

    /// 1.3.0 : roulette du Sceau du hasard (partie prete, figee) : jouer avec ce tirage ou le relancer (prix
    /// double a chaque fois).
    fn update_chance(&mut self, ctx: &mut Ctx, nav: &NavIn, t: f32, mut sel: usize, dt: f32) -> State {
        use crate::chance_roll as cr;
        let Some(roll) = self.chance_roll.as_mut() else { return State::Playing };
        roll.poor = (roll.poor - dt).max(0.0);
        let (spin, price) = (roll.spins, roll.price());
        let t2 = t + dt;
        // le prix de la relance en cours (deja payee) pour le drame
        for (s, pitch) in cr::sounds(spin, if spin == 0 { 0 } else { price / 2 }, t, t2) {
            self.sfx_p(ctx, s, 1.0, pitch);
        }
        if !cr::ready(spin, t2) {
            return State::Chance { t: t2, sel };
        }
        let (pick, moved) = cr::input(nav, ctx.view, &mut sel);
        if moved {
            self.sfx(ctx, "cursor");
        }
        match pick {
            Some(cr::PLAY) => {
                self.chance_roll = None;
                self.sfx(ctx, "confirm");
                return State::Playing;
            }
            Some(cr::SPIN) if self.profile.rupees >= price => {
                let Some((seal, _)) = self.chance() else { return State::Chance { t: t2, sel } };
                let seal = seal.clone();
                let roll = self.chance_roll.as_mut().expect("roulette");
                self.profile.rupees -= price;
                self.profile.chance_seed = cr::reroll(&seal, self.profile.chance_seed, &roll.seen);
                roll.seen.extend(crate::meta::chance_draw(&seal, self.profile.chance_seed));
                roll.spins += 1;
                self.profile.chance_spins = roll.paid + roll.spins;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "buy");
                // partie pas encore commencee : refaite avec le nouveau tirage, sans compter comme jouee
                self.run_open = false;
                self.restart(ctx);
                // de retour sur la roulette (restart ne la montre pas dans les tournages scriptes)
                self.state = State::Playing;
                return State::Chance { t: 0.0, sel };
            }
            Some(cr::SPIN) => {
                self.sfx(ctx, "error");
                if let Some(r) = self.chance_roll.as_mut() {
                    r.poor = 2.5;
                }
            }
            _ => {}
        }
        State::Chance { t: t2, sel }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_scores(&mut self, ctx: &mut Ctx, nav: &NavIn, (mut tab, mut sel, mut stage): (usize, usize, usize), mut players: usize) -> State {
        let ns = self.stage_ids.len().max(1);
        // 1.4.2 : « Mes parties » a une entree de plus apres les stages : les defis du jour
        let ns = if tab == scores::MINE { ns + 1 } else { ns };
        stage = stage.min(ns - 1);
        let stage_id = self.stage_ids.get(stage).cloned().unwrap_or_default();
        match tab {
            scores::WORLD if !self.world_open => self.online.fetch_tops(players),
            scores::WORLD => self.online.fetch(&stage_id, players),
            scores::DAILY => self.online.fetch_daily(false),
            scores::MEDALS => {
                self.online.fetch_medals();
                self.online.fetch_legends();
            }
            scores::HISTORY => self.online.fetch_history(),
            _ => {}
        }
        // fenetre d'une partie ouverte : elle prend toutes les commandes
        if let Some((mut v, k)) = self.build_view.take() {
            match crate::buildview::input(nav, ctx.view, &mut v) {
                crate::buildview::Action::Close => {
                    // replay demande au serveur : abandonne avec la fenetre
                    self.replay_wait = None;
                    self.hub_toast.1 = 0.0;
                    self.sfx(ctx, "confirm");
                }
                crate::buildview::Action::Publish if stage_id == scores::DAILY_STAGE => {
                    // 1.4.2 : partie d'un defi du jour, publiee dans le classement de son stage
                    let rec = self.profile.daily_runs.get(k.wrapping_sub(scores::head(tab))).cloned();
                    let map = rec.as_ref().and_then(|r| r.daily.as_ref()).map(|d| d.1.clone()).unwrap_or_default();
                    self.publish_record(ctx, &map, rec);
                }
                crate::buildview::Action::Publish => {
                    let rec = self.profile.score_list(&stage_id, players).get(k.wrapping_sub(scores::head(tab))).cloned();
                    self.publish_record(ctx, &stage_id, rec);
                }
                crate::buildview::Action::Moved => {
                    self.sfx(ctx, "cursor");
                    self.build_view = Some((v, k));
                }
                crate::buildview::Action::Replay => {
                    let back = (tab, sel, stage, players);
                    match v.replay.clone() {
                        Some(replay::Source::Local(key)) => {
                            match storage::read(&ctx.root, &replay::file(&key)).and_then(|t| Replay::from_text(&t)) {
                                Some(rep) => self.start_replay(ctx, rep, v.name.clone(), back),
                                None => {
                                    self.sfx(ctx, "error");
                                    self.toast("ui.replay_missing");
                                    self.build_view = Some((v, k));
                                }
                            }
                        }
                        Some(replay::Source::Online(id)) => {
                            self.sfx(ctx, "confirm");
                            self.online.fetch_replay(&id);
                            self.replay_wait = Some((v.name.clone(), back));
                            self.toast("ui.replay_loading");
                            self.build_view = Some((v, k));
                        }
                        None => self.build_view = Some((v, k)),
                    }
                    if self.watch.is_some() {
                        return State::Playing;
                    }
                }
                crate::buildview::Action::None => self.build_view = Some((v, k)),
            }
            self.poll_replay(ctx);
            if self.watch.is_some() {
                return State::Playing;
            }
            return State::Scores { tab, sel, stage, players };
        }
        if tab == scores::WORLD {
            return self.update_world(ctx, nav, sel, stage, players);
        }
        let n = self.score_rows(ctx, tab, stage, players).0.len();
        // solo, puis coop a 2, 3 ou 4
        let step_players = |p: usize, d: i32| (p as i32 - 1 + d).rem_euclid(scores::MAX_PLAYERS as i32) as usize + 1;
        let input = hub::input(nav, ctx.view, scores::TABS.len(), scores::shown_tab(tab), n, &mut sel, false, None);
        let head = scores::head(tab);
        match input {
            hub::Input::Back => {
                self.sfx(ctx, "confirm");
                return State::Title { sel: if tab >= scores::DAILY { TITLE_DAILY } else { TITLE_SCORES } };
            }
            hub::Input::Moved => self.sfx(ctx, "cursor"),
            hub::Input::Tab(k) => {
                if k != scores::shown_tab(tab) {
                    tab = k;
                    if sel != hub::TABS_ROW {
                        sel = 0;
                    }
                    self.sfx(ctx, "cursor");
                }
            }
            hub::Input::Left(k) | hub::Input::Right(k) | hub::Input::Pick(k) if tab == scores::MINE && k == scores::AUTO_ROW => {
                self.profile.auto_publish_off = !self.profile.auto_publish_off;
                self.profile.save(&ctx.root);
                self.sfx(ctx, "cursor");
            }
            // 1.4.1 : Defi du jour <-> son Historique (premiere ligne)
            hub::Input::Pick(scores::HISTORY_ROW) | hub::Input::Right(scores::HISTORY_ROW) if tab == scores::DAILY => {
                tab = scores::HISTORY;
                sel = scores::HISTORY_ROW;
                self.sfx(ctx, "confirm");
            }
            hub::Input::Pick(scores::HISTORY_ROW) | hub::Input::Left(scores::HISTORY_ROW) if tab == scores::HISTORY => {
                tab = scores::DAILY;
                sel = scores::HISTORY_ROW;
                self.sfx(ctx, "confirm");
            }
            hub::Input::Left(k) | hub::Input::Right(k) => {
                let d = if matches!(input, hub::Input::Left(_)) { -1 } else { 1 };
                if scores::has_stage(tab) && k == scores::STAGE_ROW {
                    stage = (stage as i32 + d).rem_euclid(ns as i32) as usize;
                } else if scores::has_mode(tab) && k == scores::MODE_ROW {
                    players = step_players(players, d);
                } else {
                    tab = (scores::shown_tab(tab) as i32 + d).rem_euclid(scores::TABS.len() as i32) as usize;
                    sel = 0;
                }
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if scores::has_stage(tab) && k == scores::STAGE_ROW => {
                let d = self.score_click_side(ctx, nav, tab, sel, stage, players, k);
                stage = (stage as i32 + d).rem_euclid(ns as i32) as usize;
                self.sfx(ctx, "cursor");
            }
            hub::Input::Pick(k) if scores::has_mode(tab) && k == scores::MODE_ROW => {
                let d = self.score_click_side(ctx, nav, tab, sel, stage, players, k);
                players = step_players(players, d);
                self.sfx(ctx, "cursor");
            }
            // 1.2.1 : une partie (toutes les listes) : sa fenetre ; « Mes parties » : Publier y est propose
            hub::Input::Pick(k) if k >= head && tab != scores::MEDALS => {
                if let Some(v) = self.score_view(ctx, tab, stage, players, k) {
                    self.sfx(ctx, "dialog_open");
                    self.build_view = Some((v, k));
                }
            }
            hub::Input::Pick(_) | hub::Input::None | hub::Input::Go => {}
        }
        State::Scores { tab, sel, stage, players }
    }

    /// 1.4.1 : boss final de chaque stage (image de face, en morceaux), pour les cartes de l'onglet Monde.
    fn world_bosses(&self, atlas: &engine::assets::Atlas) -> Vec<Vec<(engine::assets::AnimId, Vec2)>> {
        self.stage_ids
            .iter()
            .map(|id| {
                let Some(boss) = self.content.maps.get(id).and_then(|m| m.final_boss.as_ref()) else { return Vec::new() };
                // Lanmola n'a qu'une tete : son corps sort du sable en arc jusqu'a elle
                if boss.enemy == "lanmola" {
                    if let (Some(body), Some(head)) = (atlas.find("lanmola_body", "0"), atlas.find("lanmola", "head")) {
                        let arc = [(-22.0, 0.0), (-18.0, -9.0), (-12.0, -17.0), (-4.0, -22.0), (5.0, -24.0), (13.0, -21.0)];
                        let mut parts: Vec<_> = arc.iter().map(|&(x, y)| (body, Vec2::new(x, y))).collect();
                        parts.push((head, Vec2::new(19.0, -14.0)));
                        return parts;
                    }
                }
                let k = self.content.enemy_ids.iter().position(|e| *e == boss.enemy);
                k.and_then(|k| self.vis.enemies.get(k)).map(|v| vec![(v.pick(sim::horde::FACE_DOWN, 0.0, false).0, Vec2::ZERO)]).unwrap_or_default()
            })
            .collect()
    }

    /// 1.4.1 : onglet Monde : grille des stages, ou classement du stage ouvert (podium, places).
    fn update_world(&mut self, ctx: &mut Ctx, nav: &NavIn, mut sel: usize, mut stage: usize, mut players: usize) -> State {
        use crate::worldboard::{self as wb, Act};
        let ns = self.stage_ids.len().max(1);
        let open = self.world_open.then(|| self.with_scores_view(ctx, scores::WORLD, stage, players, |v| scores::world_places(v).0.len()));
        let mut top = self.world_top;
        let act = wb::input(nav, ctx.view, (self.stage_ids.len(), open), scores::WORLD, &mut sel, &mut top);
        self.world_top = top;
        let step = |v: usize, d: i32, n: usize| (v as i32 + d).rem_euclid(n as i32) as usize;
        match act {
            Act::None => {}
            Act::Moved => self.sfx(ctx, "cursor"),
            Act::Tab(k) => {
                self.sfx(ctx, "cursor");
                // en revenant sur Monde : la grille
                self.world_open = false;
                self.world_top = 0;
                let sel = if sel == hub::TABS_ROW || nav.click { hub::TABS_ROW } else { 0 };
                return State::Scores { tab: k, sel, stage, players };
            }
            Act::Players(d) => {
                players = step(players - 1, d, scores::MAX_PLAYERS) + 1;
                self.world_top = 0;
                self.sfx(ctx, "cursor");
            }
            Act::Open(k) => {
                stage = k.min(ns - 1);
                self.world_open = true;
                self.world_top = 0;
                sel = wb::FIRST;
                self.sfx(ctx, "confirm");
            }
            Act::Close => {
                self.world_open = false;
                // borne par worldboard::input a la derniere page
                self.world_top = stage / 3;
                sel = wb::FIRST + stage;
                self.sfx(ctx, "confirm");
            }
            Act::Pick(i) => {
                let key = self.with_scores_view(ctx, scores::WORLD, stage, players, |v| scores::world_places(v).0.get(i).map(|p| p.key));
                if let Some(v) = key.and_then(|k| self.score_view(ctx, scores::WORLD, stage, players, scores::head(scores::WORLD) + k)) {
                    self.sfx(ctx, "dialog_open");
                    self.build_view = Some((v, sel));
                }
            }
            Act::Exit => {
                self.world_open = false;
                self.sfx(ctx, "confirm");
                return State::Title { sel: TITLE_SCORES };
            }
        }
        State::Scores { tab: scores::WORLD, sel, stage, players }
    }

    /// Replay demande au serveur : arrive, il se lance (`self.watch`).
    fn poll_replay(&mut self, ctx: &mut Ctx) {
        let Some(r) = self.online.replay.take() else { return };
        let Some((name, back)) = self.replay_wait.take() else { return };
        // serveur injoignable, ou replay absent (efface, illisible)
        let offline = r.as_ref().is_err_and(|e| !e.starts_with("HTTP 4"));
        match r.ok().and_then(|t| Replay::from_text(&t.data)) {
            Some(rep) => {
                self.hub_toast.1 = 0.0;
                self.start_replay(ctx, rep, name, back);
            }
            None => {
                self.sfx(ctx, "error");
                self.toast(if offline { "ui.net.offline" } else { "ui.replay_missing" });
            }
        }
    }

    /// 1.2.2 : fenetre d'une partie du panneau du titre (`i` : sa ligne dans l'onglet affiche).
    fn title_row_view(&self, ctx: &Ctx, i: usize) -> Option<crate::buildview::BuildView> {
        if self.title_panel == 0 {
            let NetStatus::Done(d) = self.online.daily.get() else { return None };
            let e = d.scores.get(i)?;
            Some(self.with_scores_view(ctx, scores::DAILY, 0, 1, |v| scores::entry_view(v, e, Some(&d.seals))))
        } else {
            let NetStatus::Done(r) = self.online.records.get() else { return None };
            let rec = r.records.get(i)?;
            let mut v = self.with_scores_view(ctx, scores::WORLD, 0, rec.players, |v| scores::entry_view(v, &rec.entry(), None));
            v.detail = format!("{} - {}", crate::stages::stage_name(&self.lang, &rec.map), v.detail);
            Some(v)
        }
    }

    /// 1.2.2 : fenetre ouverte sur l'ecran titre : Revoir (replay du serveur) et Fermer.
    fn title_window(&mut self, ctx: &mut Ctx, nav: &NavIn, sel: usize) -> State {
        let Some((mut v, k)) = self.build_view.take() else { return State::Title { sel } };
        match crate::buildview::input(nav, ctx.view, &mut v) {
            crate::buildview::Action::Close => {
                self.replay_wait = None;
                self.hub_toast.1 = 0.0;
                self.sfx(ctx, "confirm");
                return State::Title { sel };
            }
            crate::buildview::Action::Moved => self.sfx(ctx, "cursor"),
            crate::buildview::Action::Replay => {
                if let Some(replay::Source::Online(id)) = v.replay.clone() {
                    self.sfx(ctx, "confirm");
                    self.online.fetch_replay(&id);
                    self.replay_wait = Some((v.name.clone(), (BACK_TO_TITLE, sel, 0, 1)));
                    self.toast("ui.replay_loading");
                }
            }
            crate::buildview::Action::Publish | crate::buildview::Action::None => {}
        }
        self.build_view = Some((v, k));
        self.poll_replay(ctx);
        if self.watch.is_some() {
            return State::Playing;
        }
        State::Title { sel }
    }

    /// Publication d'une de « Mes parties » (deja publiee, envoi en cours : refus).
    fn publish_record(&mut self, ctx: &mut Ctx, stage_id: &str, rec: Option<ScoreRecord>) {
        let stage_id = stage_id.to_string();
        {
            {
                match rec {
                    Some(r) if r.published => {
                        self.sfx(ctx, "error");
                        self.toast("ui.already_published");
                    }
                    Some(_) if self.publishing.is_some() => {
                        self.sfx(ctx, "error");
                        self.toast("ui.publishing");
                    }
                    // coop : publiee sous les pseudos de l'equipe (ceux de la partie)
                    Some(r) if !r.team.is_empty() => {
                        let name = r.team[0].clone();
                        self.publish(ctx, stage_id.clone(), r, name);
                    }
                    // solo : sous le nom du profil
                    Some(r) => {
                        let name = self.profile.name.clone();
                        self.publish(ctx, stage_id.clone(), r, name);
                    }
                    None => {}
                }
            }
        }
    }

    /// Fenetre de la partie de la ligne `k` des Classements.
    fn score_view(&self, ctx: &Ctx, tab: usize, stage: usize, players: usize, k: usize) -> Option<crate::buildview::BuildView> {
        self.with_scores_view(ctx, tab, stage, players, |v| scores::build_view(v, tab, k))
    }

    fn draw_hub(&self, ctx: &Ctx, list: &mut DrawList) {
        let lang = &self.lang;
        let (title, tabs, tab, sel, rows, details, corner) = match self.state {
            State::Shop { tab, sel } => {
                let (r, mut d, map) = self.shop_rows(ctx, tab, &self.shop_query);
                // juke-box : musique ecoutee en extrait, le second appui l'achete
                if let (shop::TAB_JUKEBOX, Some((k, _))) = (tab, self.jukebox_try) {
                    let at = map.iter().position(|&i| i == k);
                    if let (Some(line), Some(t)) = (at.and_then(|j| d.get_mut(j)), self.meta.jukebox.get(k)) {
                        *line = lang.get("ui.jukebox_confirm").replace("{n}", &t.cost.to_string());
                    }
                }
                let corner = Some((self.vis.icon_rupees, self.profile.rupees.to_string()));
                (lang.get("ui.shop"), &shop::TABS[shop::SHOP], tab - shop::SHOP.start, sel, r, d, corner)
            }
            State::Prep { tab, sel } => {
                let book = self.prep_book();
                let tab = if book.contains(&tab) { tab } else { book.start };
                let (r, d) = shop::rows(&self.meta, &self.content, &self.profile, lang, &ctx.atlas, tab);
                let corner = Some((self.vis.icon_rupees, self.profile.rupees.to_string()));
                (lang.get("ui.prep"), &shop::TABS[book.clone()], tab - book.start, sel, r, d, corner)
            }
            State::Records { tab, sel, armed } => {
                let code = self.cloud_code.as_ref().filter(|c| ctx.real_time < c.1).map(|c| c.0.as_str());
                let (r, d) = records::rows(&self.content, &self.meta, &ctx.atlas, &self.vis, &self.profile, lang, tab, armed.then_some(sel), code);
                let (range, title) = records::book(tab);
                (lang.get(title), &records::TABS[range.clone()], tab - range.start, sel, r, d, None)
            }
            // 1.4.1 : onglet Monde : le cadre (titre, onglets, Retour) puis sa grille ou son classement
            State::Scores { tab: scores::WORLD, sel, stage, players } => {
                hub::set_detail(false);
                let hub_sel = match sel {
                    hub::TABS_ROW => hub::TABS_ROW,
                    crate::worldboard::BACK => 0,
                    _ => hub::GO_ROW,
                };
                let tabs: Vec<String> = scores::TABS.iter().map(|k| lang.get(k).to_string()).collect();
                hub::draw(list, ctx, lang.get("ui.scores"), None, &tabs, scores::WORLD, &[], hub_sel, "", lang.get("ui.back"), None, None);
                hub::set_detail(true);
                let mode = if players > 1 { lang.get("ui.score_coop").replace("{n}", &players.to_string()) } else { lang.get("ui.score_solo").to_string() };
                let t = self.menu_t;
                if self.world_open {
                    let (places, note) = self.with_scores_view(ctx, scores::WORLD, stage, players, scores::world_places);
                    let name = self.stage_ids.get(stage).map_or(String::new(), |id| crate::stages::stage_name(lang, id));
                    crate::worldboard::draw_stage(list, ctx, &name, &places, note.as_deref(), sel, self.world_top, &mode, t);
                } else {
                    let bosses = self.world_bosses(&ctx.atlas);
                    let tops = self.online.tops(players);
                    let cards = self.with_scores_view(ctx, scores::WORLD, stage, players, |v| scores::world_cards(v, &self.stage_ids, &bosses, &tops));
                    crate::worldboard::draw_grid(list, ctx, &cards, sel, self.world_top, &mode, t);
                }
                return;
            }
            State::Scores { tab, sel, stage, players } => {
                let (r, d) = self.score_rows(ctx, tab, stage, players);
                (lang.get("ui.scores"), &scores::TABS[..], scores::shown_tab(tab), sel, r, d, None)
            }
            State::Controls { tab, sel, wait, .. } => {
                let (r, d) = controls::rows(&ctx.input, lang, &self.bindings, tab, wait.map(|w| w.0));
                (lang.get("ui.controls"), &controls::TABS[..], tab, sel, r, d, None)
            }
            _ => return,
        };
        let tabs: Vec<String> = tabs.iter().map(|k| lang.get(k).to_string()).collect();
        let go = matches!(self.state, State::Prep { .. }).then(|| self.prep_go());
        let detail = if self.hub_toast.1 > 0.0 {
            self.hub_toast.0.as_str()
        } else if let (hub::GO_ROW, Some(g)) = (sel, &go) {
            g.2.as_str()
        } else if let (hub::TABS_ROW, State::Scores { tab, .. }) = (sel, &self.state) {
            scores::TAB_ABOUT.get(*tab).map_or("", |k| lang.get(k))
        } else {
            details.get(sel).map(|s| s.as_str()).unwrap_or("")
        };
        let max = self.meta.is_max(&self.profile);
        let go_btn = go.as_ref().map(|g| (g.0.as_str(), g.1.as_str(), max));
        let title = if matches!(self.state, State::Shop { .. }) && !self.shop_query.is_empty() {
            format!("{title} : {}", self.shop_query)
        } else {
            title.to_string()
        };
        let grid = match self.state {
            State::Prep { tab, .. } => shop::grid(&self.meta, &self.profile, lang, &ctx.atlas, tab),
            _ => None,
        };
        hub::draw(list, ctx, &title, corner, &tabs, tab, &rows, sel, detail, lang.get("ui.back"), go_btn, grid.as_ref());
        if matches!(self.state, State::Shop { .. }) {
            let back = hub::layout(ctx.view, tabs.len(), rows.len(), sel, false, None).back;
            hub::draw_search(list, ctx, lang.get("ui.search"), back, sel == hub::SEARCH_ROW);
            if let State::Shop { tab, .. } = self.state {
                if shop::has_unowned_filter(tab) {
                    hub::draw_filter(list, ctx, lang.get("ui.unowned_only"), back, self.shop_unowned);
                }
            }
        }
        if let (State::Records { tab: 0, .. }, Some((k, t0))) = (&self.state, self.beast) {
            self.draw_beast(ctx, list, k, (ctx.real_time - t0) as f32);
        }
        if let (State::Records { .. }, Some((ct, k, t0))) = (&self.state, self.card) {
            self.draw_card(ctx, list, ct, k, (ctx.real_time - t0) as f32);
        }
    }

    /// Fiche d'une arme, d'une fusion, d'un objet ou d'un trophee : icone, description, caracteristiques
    /// au niveau 1 et au maximum (ou bonus par niveau, ou paliers), effets et fusions.
    fn draw_card(&self, ctx: &Ctx, list: &mut DrawList, tab: usize, k: usize, t: f32) {
        use crate::card::Line;
        use engine::draw::Align;
        let atlas = &ctx.atlas;
        let (c, icon) = match tab {
            records::TAB_ITEMS => (crate::card::passive(&self.content, &self.lang, &self.profile, k), Some(self.vis.passives[k])),
            records::TAB_TROPHIES => {
                let icon = crate::trophies::families(&self.content, &self.meta, &self.profile).get(k).and_then(|f| atlas.find(f.icon, "0"));
                (crate::card::trophy(&self.content, &self.meta, &self.lang, &self.profile, k), icon.or_else(|| atlas.find("icon_crystal", "0")))
            }
            records::CARD_CHARS => {
                let id = chars::roster(&self.content).get(k).cloned().unwrap_or_default();
                let icon = self.content.characters.get(&id).and_then(|d| atlas.find(&d.sprite, "idle_down"));
                (crate::card::character(&self.content, &self.lang, &id), icon)
            }
            _ => (crate::card::weapon(&self.content, &self.lang, &self.profile, k), Some(self.vis.weapons[k].icon)),
        };
        let view = ctx.view;
        let main = atlas.font("main");
        let white = &self.vis.white;
        let lh = crate::hud::LINE;
        let stats = c.lines.iter().any(|l| matches!(l, Line::Stat(_, _, b) if !b.is_empty()));
        let rows = c.lines.len() + stats as usize;
        let hint = self.lang.get("card.hint");
        // fiche haute : elle s'elargit (moins de lignes de texte) tant qu'elle depasse de l'ecran ; puis le tableau se resserre
        let fit = |width: f32| {
            let inner = width - 24.0;
            let desc = crate::hud::wrap(main, &c.desc, inner, 1.0);
            let notes: Vec<String> = c.notes.iter().flat_map(|n| crate::hud::wrap(main, n, inner, 1.0)).collect();
            let h = 12.0 + 34.0 + lh + 4.0 + desc.len() as f32 * lh + 6.0 + rows as f32 * lh + 6.0 + notes.len() as f32 * lh + 4.0 + lh + 8.0;
            (width, inner, desc, notes, h)
        };
        let mut card = fit((view.x - 16.0).min(420.0).round());
        while card.4 > view.y - 8.0 && card.0 + 40.0 <= (view.x - 16.0).min(640.0) {
            card = fit(card.0 + 40.0);
        }
        let (width, inner, desc, notes, mut full) = card;
        // toujours trop haute : l'icone passe a gauche du titre (34 px de gagnes)
        let compact = full > view.y - 8.0;
        let head = if compact { 12.0 } else { 12.0 + 34.0 };
        if compact {
            full -= 34.0;
        }
        let row_h = (lh - ((full - (view.y - 8.0)) / rows.max(1) as f32).max(0.0).ceil()).max(13.0);
        let height = (full - rows as f32 * (lh - row_h)).min(view.y - 8.0).round();
        let size = Vec2::new(width, height);
        let pos = ((view - size) * 0.5).round();
        let u = (t / 0.15).min(1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.probe_layer();
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.85 * u]);
        list.probe_panel(pos, size, "fiche");
        list.rect(white, pos, size, [0.05, 0.035, 0.09, 0.97]);
        let edge = if c.fusion { [0.75, 0.55, 1.0, 0.9] } else { with_alpha(GOLD, 0.9) };
        crate::hud::frame_rect(list, white, pos, size, edge);
        crate::hud::frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), [1.0, 1.0, 1.0, 0.15]);
        let cx = (view.x * 0.5).round();
        // icone agrandie, qui flotte doucement
        if let Some(icon) = icon {
            let f = atlas.frame(icon, 0.0);
            let sc = if compact { 1.0 } else { (32.0 / f.w.max(f.h).max(1) as f32).floor().clamp(1.0, 3.0) };
            let bob = (t * 2.0).sin() * 1.5;
            let c = if compact { Vec2::new(pos.x + 22.0, pos.y + 18.0) } else { Vec2::new(cx, pos.y + 8.0 + 16.0 + bob) };
            let at = c + Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * sc;
            list.frame(f, at.round(), &Params::default().scale(Vec2::splat(sc)));
        }
        let mut y = pos.y + head;
        let title = if c.fusion { crate::hud::hl_fusion(&c.title) } else { c.title.clone() };
        crate::hud::text(list, main, &title, Vec2::new(cx, y), 1.0, GOLD, Align::Center);
        y += lh + 4.0;
        let left = pos.x + 12.0;
        let right = pos.x + width - 12.0;
        let col = (pos.x + width * 0.7).round();
        for l in &desc {
            crate::hud::text(list, main, l, Vec2::new(left, y), 1.0, [0.86, 0.86, 0.94, 1.0], Align::Left);
            y += lh;
        }
        y += 6.0;
        if stats {
            let dim = [0.6, 0.6, 0.72, 1.0];
            crate::hud::text(list, main, self.lang.get("card.lv_first"), Vec2::new(col, y), 1.0, dim, Align::Right);
            crate::hud::text(list, main, self.lang.get("card.lv_max"), Vec2::new(right, y), 1.0, dim, Align::Right);
            y += row_h;
        }
        for (i, l) in c.lines.iter().enumerate() {
            // une ligne sur deux legerement eclairee (lecture du tableau)
            if i % 2 == 0 {
                list.rect(white, Vec2::new(left - 4.0, y - 1.0), Vec2::new(inner + 8.0, row_h), [1.0, 1.0, 1.0, 0.04]);
            }
            match l {
                Line::Stat(name, a, b) if b.is_empty() => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, a, Vec2::new(right, y), 1.0, [0.95, 0.95, 1.0, 1.0], Align::Right);
                }
                Line::Stat(name, a, b) => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, a, Vec2::new(col, y), 1.0, [0.95, 0.95, 1.0, 1.0], Align::Right);
                    crate::hud::text(list, main, b, Vec2::new(right, y), 1.0, if a == b { [0.95, 0.95, 1.0, 1.0] } else { crate::hub::GREEN }, Align::Right);
                }
                Line::Text(name, v) => {
                    crate::hud::text(list, main, name, Vec2::new(left, y), 1.0, [0.82, 0.82, 0.92, 1.0], Align::Left);
                    crate::hud::text(list, main, v, Vec2::new(right, y), 1.0, [0.95, 0.85, 0.55, 1.0], Align::Right);
                }
            }
            y += row_h;
        }
        y += 6.0;
        for l in &notes {
            crate::hud::text(list, main, l, Vec2::new(left, y), 1.0, [0.8, 0.9, 1.0, 1.0], Align::Left);
            y += lh;
        }
        crate::hud::text(list, main, hint, Vec2::new(cx, pos.y + size.y - lh - 6.0), 1.0, [0.6, 0.6, 0.72, 1.0], Align::Center);
    }

    /// Fiche d'un ennemi du bestiaire : le sprite a sa taille reelle en partie (echelle comprise),
    /// anime, qui se tourne dans les quatre directions, dans un cadre.
    fn draw_beast(&self, ctx: &Ctx, list: &mut DrawList, k: usize, t: f32) {
        use sim::horde::{FACE_LEFT, FACE_RIGHT, FACE_UP};
        let atlas = &ctx.atlas;
        let view = ctx.view;
        let main = atlas.font("main");
        let white = &self.vis.white;
        let e = &self.content.enemies[k];
        let sc = e.scale.max(1.0);
        let face = [FACE_DOWN, FACE_RIGHT, FACE_UP, FACE_LEFT][((t / 1.6) as usize) % 4];
        let (anim, flip) = self.vis.enemies[k].pick(face, 0.0, false);
        let f = atlas.frame(anim, t);
        // cadre fixe : la plus grande image de l'ennemi (toutes directions, toute l'animation)
        let (mut fw, mut fh) = (0u32, 0u32);
        for d in [FACE_DOWN, FACE_RIGHT, FACE_UP, FACE_LEFT] {
            let a = self.vis.enemies[k].pick(d, 0.0, false).0;
            for i in 0..12 {
                let g = atlas.frame(a, i as f32 * 0.09);
                fw = fw.max(g.w as u32);
                fh = fh.max(g.h as u32);
            }
        }
        // tres grand ennemi : reduit pour que ses lignes (traits, stats, achat, aide) ne passent pas dessus
        let n_traits = crate::card::enemy_traits(&self.content, &self.lang, k).len() as f32;
        let sc = sc.min(((view.y - 12.0 - 104.0 - n_traits * crate::hud::LINE) / fh.max(1) as f32).max(0.25));
        let (w, h) = (fw as f32 * sc, fh as f32 * sc);
        let name = self.lang.get(&format!("enemy.{}", self.content.enemy_ids[k])).to_string();
        // une couleur par sorte de nombre (la meme sur toutes les fiches) : PV, degats, vitesse
        use crate::hud::{tag, C_DAMAGE, C_HP, C_SPEED};
        let stats = format!(
            "{}  {}  {}",
            tag(C_HP, &format!("{} {}", self.lang.get("ui.beast_hp"), e.hp.round())),
            tag(C_DAMAGE, &format!("{} {}", self.lang.get("ui.beast_damage"), (e.damage / 10.0 * 2.0).round() / 2.0)),
            tag(C_SPEED, &format!("{} {}", self.lang.get("ui.beast_speed"), e.speed.round()))
        );
        let id = &self.content.enemy_ids[k];
        let owned = self.profile.figurines.contains(id);
        // achat en cours : la fenetre d'achat seule (figurine sur son socle, prix, boutons), sans la fiche
        if let Some(ans) = self.fig_ask {
            let l = &self.lang;
            let texts = [l.get("ui.figurine_title"), name.as_str(), l.get("ui.figurine_price"), l.get("ui.figurine_left"), l.get("ui.skin_no"), l.get("ui.figurine_yes")];
            let b = crate::figbuy::layout(view);
            // de face, sa marche animee : il avance vers nous. Taille d'apres cette seule marche (pas les autres
            // directions) : au-dessus des pieds, en dessous (arme), largeur ; agrandie d'un nombre entier de fois
            // (jusqu'a x3) si elle tient, sinon reduite ; le tout centre dans la scene, le socle sous les pieds.
            let (sp, side) = b.stage();
            let (walk, wflip) = self.vis.enemies[k].pick(FACE_DOWN, 0.0, false);
            let wf = atlas.frame(walk, ctx.real_time as f32);
            let frames: Vec<_> = (0..12).map(|i| atlas.frame(walk, i as f32 * 0.09)).collect();
            let up = frames.iter().map(|g| g.py as f32).fold(1.0, f32::max) + if e.flying { 12.0 } else { 0.0 };
            let down = frames.iter().map(|g| g.h as f32 - g.py as f32).fold(0.0, f32::max);
            let wide = frames.iter().map(|g| g.w as f32).fold(1.0, f32::max);
            // 8 px de plus sous les pieds : le socle
            let fit = ((side - 20.0) / (up + down)).min((side - 10.0) / wide);
            let z = if fit >= 1.0 { fit.floor().min(3.0) } else { fit };
            let foot = Vec2::new(sp.x + side * 0.5, sp.y + ((side - (up + down) * z - 8.0) * 0.5 + up * z).round());
            // Trinexx (en morceaux, plus bas) : socle au bas de la scene, large
            let trinexx = self.vis.trinexx.as_ref().is_some_and(|t| t.0 == k);
            let (foot, pw) = if trinexx { (b.foot(), side * 0.6) } else { (foot, wide * z * 0.8 + 12.0) };
            b.draw(list, ctx, self.vis.icon_rupees, texts, self.meta.figurine_cost(e, id), self.profile.rupees, ans, pw, foot);
            let sh = atlas.frame(self.vis.shadow, 0.0);
            list.frame(sh, foot, &Params::default().scale(Vec2::splat(z)).color([1.0, 1.0, 1.0, 0.55]));
            // volant : au-dessus de son ombre, qui flotte doucement
            let lift = if e.flying { ((10.0 + 2.0 * (ctx.real_time as f32 * 3.0).sin()) * z).round() } else { 0.0 };
            // Trinexx : ses morceaux (carapace, pattes, cous, tetes) comme en jeu, cous au repos
            if let Some((_, tx)) = self.vis.trinexx.as_ref().filter(|t| t.0 == k) {
                let z = (side - 14.0) / TRINEXX_SIZE;
                let prm = Params::default().scale(Vec2::splat(z));
                let mut pose = crate::trinexx::Pose::default();
                let rt = ctx.real_time as f32;
                crate::trinexx::draw(tx, &mut pose, list, atlas, e, 0, sim::horde::ST_MOVE, foot - Vec2::new(0.0, (TRINEXX_FEET * z).round()), foot + Vec2::new(0.0, 40.0), rt, &prm);
                return;
            }
            // point d'ancrage = pieds (l'arme qui depasse dessous passe devant le socle)
            let at = Vec2::new(foot.x, foot.y - 1.0 - lift);
            list.frame(wf, at, &Params::default().scale(Vec2::splat(z)).flip(wflip));
            return;
        }
        // figurine a acheter : A achete, la ligne d'aide ne dit plus « A : fermer »
        let hint = self.lang.get(if owned { "ui.beast_hint" } else { "ui.beast_hint_nav" });
        let fig = if owned {
            self.lang.get("ui.figurine_owned").to_string()
        } else {
            let cost = self.meta.figurine_cost(e, id);
            self.lang.get("ui.figurine_buy").replace("{n}", &crate::hud::hl_bad(&cost.to_string()))
        };
        // comportement et particularites (enemies.ron), une ligne chacun
        let traits = crate::card::enemy_traits(&self.content, &self.lang, k);
        let extra = traits.len() as f32 * crate::hud::LINE;
        // tres grand ennemi : reduit pour que ses lignes ne passent pas dessus
        let tw = [name.as_str(), stats.as_str(), hint, fig.as_str()].into_iter().chain(traits.iter().map(String::as_str)).map(|s| main.measure(s) as f32).fold(0.0, f32::max);
        let size = Vec2::new((w + 48.0).max(200.0).max(tw + 24.0), (h + 104.0 + extra).max(150.0 + extra)).min(view - Vec2::splat(12.0)).round();
        let pos = ((view - size) * 0.5).round();
        let u = (t / 0.15).min(1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.probe_layer();
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 0.85 * u]);
        list.probe_panel(pos, size, "fiche");
        list.rect(white, pos, size, [0.05, 0.035, 0.09, 0.97]);
        crate::hud::frame_rect(list, white, pos, size, with_alpha(GOLD, 0.9));
        crate::hud::frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), [1.0, 1.0, 1.0, 0.15]);
        let cx = (view.x * 0.5).round();
        crate::hud::text(list, main, &name, Vec2::new(cx, pos.y + 8.0), 1.0, if e.boss { rgb(255, 170, 170) } else { GOLD }, engine::draw::Align::Center);
        // sol : ombre, puis le sprite pose dessus ; figurine achetee : socle dore qui scintille
        let floor = (pos.y + 26.0 + h + ((size.y - 104.0 - extra - h) * 0.5).max(0.0)).round();
        if owned {
            let pw = (w * 0.8 + 16.0).round();
            list.rect(white, Vec2::new(cx - pw * 0.5, floor - 2.0).round(), Vec2::new(pw, 5.0), rgb(240, 200, 80));
            list.rect(white, Vec2::new(cx - pw * 0.5 + 2.0, floor + 3.0).round(), Vec2::new(pw - 4.0, 4.0), rgb(170, 110, 30));
            list.rect(white, Vec2::new(cx - pw * 0.5, floor - 2.0).round(), Vec2::new(pw, 1.0), rgb(255, 240, 170));
            list.set(Space::Ui, Blend::Add);
            let rt = ctx.real_time as f32;
            for s in 0..6 {
                let ph = (rt * 0.5 + s as f32 / 6.0).fract();
                let x = cx + ((s as f32 * 2.1).sin() * pw * 0.45).round();
                list.rect(white, Vec2::new(x, floor - 4.0 - ph * (h + 10.0)).round(), Vec2::splat(1.0 + (s % 2) as f32), with_alpha(GOLD, 1.0 - ph));
            }
            // achat : eclat dore qui retombe
            let since = (ctx.real_time - self.beast_bought) as f32;
            if since < 0.6 {
                list.rect(white, pos, size, with_alpha(GOLD, 0.35 * (1.0 - since / 0.6)));
            }
            list.set(Space::Ui, Blend::Alpha);
        } else {
            let sh = atlas.frame(self.vis.shadow, 0.0);
            list.frame(sh, Vec2::new(cx, floor), &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, 0.55]));
        }
        list.frame(f, Vec2::new(cx, floor), &Params::default().scale(Vec2::splat(sc)).flip(flip));
        // question d'achat ouverte : elle donne le nom et le prix, et cache le bas de la fiche
        // achat : « Nouvelle figurine ! » qui monte au-dessus du socle
        let since = (ctx.real_time - self.beast_bought) as f32;
        if owned && since < 1.6 {
            let a = (1.0 - (since - 1.1).max(0.0) / 0.5).clamp(0.0, 1.0);
            let y = (floor - h - 18.0 - since * 10.0).round();
            crate::hud::text(list, main, self.lang.get("ui.figurine_new"), Vec2::new(cx, y), 1.0, with_alpha(GOLD, a), engine::draw::Align::Center);
        }
        for (i, s) in traits.iter().enumerate() {
            let y = pos.y + size.y - 52.0 - extra + i as f32 * crate::hud::LINE;
            crate::hud::text(list, main, s, Vec2::new(cx, y), 1.0, [0.8, 0.9, 1.0, 1.0], engine::draw::Align::Center);
        }
        crate::hud::text(list, main, &stats, Vec2::new(cx, pos.y + size.y - 52.0), 1.0, [0.82, 0.82, 0.92, 1.0], engine::draw::Align::Center);
        if !owned {
            let tw = ((main.measure(&fig) as f32 + 16.0) * 0.5).round() * 2.0;
            let (tp, ts) = (Vec2::new((cx - tw * 0.5).round(), pos.y + size.y - 38.0), Vec2::new(tw.round(), 18.0));
            let beat = 0.55 + 0.35 * (ctx.real_time as f32 * 3.0).sin();
            list.rect(white, tp, ts, [0.09, 0.07, 0.015, 0.95]);
            crate::hud::frame_rect(list, white, tp, ts, with_alpha(GOLD, beat));
        }
        let fig_y = if owned { pos.y + size.y - 35.0 } else { crate::hud::mid_y(main, pos.y + size.y - 38.0, 18.0, 1.0) };
        crate::hud::text(list, main, &fig, Vec2::new(cx, fig_y), 1.0, if owned { GOLD } else { [0.95, 0.85, 0.55, 1.0] }, engine::draw::Align::Center);
        crate::hud::text(list, main, hint, Vec2::new(cx, pos.y + size.y - 18.0), 1.0, [0.6, 0.6, 0.72, 1.0], engine::draw::Align::Center);
    }

    /// Equipement du joueur en fin de partie (classements, 1.2.1).
    fn run_build(&self, rules: &Profile) -> crate::profile::Build {
        let w = &self.world;
        let c = &self.content;
        crate::profile::Build {
            weapons: w.weapons.iter().filter_map(|s| c.weapon_ids.get(s.id as usize).map(|id| (id.clone(), s.level.max(1)))).collect(),
            items: w.passives.iter().filter_map(|s| c.passive_ids.get(s.id as usize).map(|id| (id.clone(), s.level.max(1)))).collect(),
            relics: self.meta.active_relics(rules).into_iter().map(|k| self.meta.relics[k].id.clone()).collect(),
            skin: c.characters.get(&self.opts.character).map(|d| d.sprite.clone()).unwrap_or_default(),
        }
    }

    /// Lignes du panneau du titre (onglet choisi), ou le message a afficher a la place.
    fn title_panel_rows(&self) -> (Vec<title::PanelRow>, String) {
        let l = &self.lang;
        let status = |busy: bool, failed: bool| {
            l.get(if busy { "ui.loading" } else if failed { "ui.net.offline" } else { "ui.title_empty" }).to_string()
        };
        if self.title_panel == 0 {
            match self.online.daily.get() {
                NetStatus::Done(d) => {
                    let rows: Vec<title::PanelRow> = d
                        .scores
                        .iter()
                        .take(title::PANEL_ROWS)
                        .map(|e| title::PanelRow {
                            name: format!("{}. {}", e.rank, shop::titled_name(e.title, &e.name)),
                            score: scores::fmt_score(e.score),
                            sub: crate::stages::fmt_time(e.time),
                        })
                        .collect();
                    (rows, status(false, false))
                }
                s => (Vec::new(), status(matches!(s, NetStatus::Busy | NetStatus::Idle), true)),
            }
        } else {
            match self.online.records.get() {
                NetStatus::Done(r) => {
                    let rows = r
                        .records
                        .iter()
                        .take(title::PANEL_ROWS)
                        .map(|e| {
                            let mut sub = crate::stages::stage_name(l, &e.map);
                            if e.players > 1 {
                                sub = format!("{sub} - {}", l.get("ui.score_coop").replace("{n}", &e.players.to_string()));
                            }
                            title::PanelRow { name: shop::titled_name(e.title, &e.name), score: scores::fmt_score(e.score), sub }
                        })
                        .collect();
                    (rows, status(false, false))
                }
                s => (Vec::new(), status(matches!(s, NetStatus::Busy | NetStatus::Idle), true)),
            }
        }
    }

    /// Entree du menu titre choisie.
    fn title_pick(&mut self, ctx: &mut Ctx, item: TitleItem, sel: usize) -> State {
        match item {
            TitleItem::Play => {
                self.sfx(ctx, "confirm");
                self.char_select()
            }
            // salle deja rejointe : retour au salon
            TitleItem::Coop => {
                self.sfx(ctx, "confirm");
                if self.coop.is_some() {
                    State::Lobby { sel: 0 }
                } else {
                    State::Coop { sel: 0 }
                }
            }
            TitleItem::Players => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                self.slots = profiles::all_slots(&ctx.root);
                State::Players { sel: self.profile.slot, armed: false }
            }
            TitleItem::Shop => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Shop { tab: 0, sel: hub::TABS_ROW }
            }
            TitleItem::Daily => match self.play_daily(ctx) {
                Ok(()) => std::mem::replace(&mut self.state, State::Playing),
                Err(key) => {
                    self.title_note = (self.lang.get(key.unwrap_or("ui.daily_loading")).to_string(), 4.0);
                    State::Title { sel }
                }
            },
            TitleItem::Scores => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                self.slots = profiles::all_slots(&ctx.root);
                let stage = self.stage_ids.iter().position(|s| *s == self.world.map_id).unwrap_or(0);
                self.build_view = None;
                State::Scores { tab: scores::MINE, sel: hub::TABS_ROW, stage, players: 1 }
            }
            TitleItem::Collection => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Records { tab: 0, sel: hub::TABS_ROW, armed: false }
            }
            TitleItem::Gallery => {
                self.sfx(ctx, "confirm");
                self.gallery = Some(gallery::Room::new(&self.content, &self.meta, &self.profile, 0));
                self.play_music(ctx, GALLERY_MUSIC, 0.6);
                State::Gallery { wing: 0, from_title: true }
            }
            TitleItem::Exploits => {
                self.sfx(ctx, "confirm");
                self.hub_toast.1 = 0.0;
                State::Records { tab: records::TAB_TROPHIES, sel: hub::TABS_ROW, armed: false }
            }
            TitleItem::Options => {
                self.sfx(ctx, "confirm");
                self.settings.fullscreen = ctx.fullscreen;
                State::Options { sel: 0, from_title: true }
            }
            TitleItem::About => {
                self.sfx(ctx, "confirm");
                State::About { sel: 0, toast: 0.0 }
            }
            TitleItem::Update => {
                match self.updater.status() {
                    UpdateStatus::Available(r) => {
                        self.sfx(ctx, "confirm");
                        self.updater.download(r);
                    }
                    UpdateStatus::Ready(_) => {
                        // l'installateur remplace le jeu puis le relance
                        self.settings.save(&ctx.root);
                        if update::launch_pending(&ctx.root) {
                            ctx.quit();
                        } else {
                            self.sfx(ctx, "error");
                        }
                    }
                    UpdateStatus::Failed(_) => {
                        let ok = Links::open(&self.links.releases);
                        self.sfx(ctx, if ok { "confirm" } else { "error" });
                    }
                    _ => self.sfx(ctx, "error"),
                }
                State::Title { sel }
            }
            TitleItem::Quit => {
                ctx.quit();
                State::Title { sel }
            }
        }
    }

    fn update_menus(&mut self, ctx: &mut Ctx, nav: &NavIn, dt: f32) {
        // 1.4.1 : saut dans un replay : coffres, fusions, menus et recompenses finissent dans l'image (leurs
        // minuteries passent d'un coup) ; seul l'affichage attendait, la partie rejouee est la meme
        let dt = if self.seeking() { SEEK_DT } else { dt };
        hub::set_cols(self.hub_cols(ctx.view));
        let view = ctx.view;
        self.hub_toast.1 = (self.hub_toast.1 - dt).max(0.0);
        self.title_note.1 = (self.title_note.1 - dt).max(0.0);
        self.online.set_me(&self.profile.name);
        let in_gallery = matches!(self.state, State::Gallery { .. }) && self.beast.is_none() && self.card.is_none();
        let touch_pause = self.touch.update(&ctx.input, view, ctx.scale as f32, matches!(self.state, State::Playing), in_gallery, !self.world.player.auto_attack);
        let pause = ctx.input.action_pressed(&self.bindings, "pause") || touch_pause;
        self.poll_publish(ctx);
        self.poll_daily(ctx);
        self.sync_name(ctx, dt);
        self.tick_preview(ctx);
        // replay : la partie regardee est finie (mort, victoire) : derniere image figee, avec le lecteur
        // (fin du replay ; Quitter ramene aux Classements)
        if let Some(w) = self.watch.as_mut().filter(|_| matches!(self.state, State::Dead { .. } | State::Victory { .. } | State::Unlocks { .. })) {
            w.ended = true;
            self.state = State::Playing;
        }
        if self.watch.is_some() && matches!(self.state, State::Credits { .. } | State::Title { .. }) {
            self.exit_replay(ctx);
            return;
        }
        let state = std::mem::replace(&mut self.state, State::Playing);
        self.state = match state {
            State::Playing if self.watch.is_some() => {
                let Some(w) = self.watch.as_mut() else { return };
                if self.opts.replay_in.is_some() {
                    w.speed = replay::SPEEDS.len() - 1;
                    // les sauts doivent retomber sur la meme partie : en avant au 1/5, en arriere aux 3/4
                    let n = w.rep.ticks();
                    if self.opts.verify {
                        // --verify : la partie d'un trait, sans saut
                    } else if self.seek_test == 0 && w.tick >= n / 5 {
                        w.seek_to(n / 2);
                        self.seek_test = 1;
                    } else if self.seek_test == 1 && w.seek.is_none() && w.tick >= n * 3 / 4 {
                        w.seek_to(n / 4);
                        self.seek_test = 2;
                        log::info!("replay : saut en arriere du pas {} au pas {}", w.tick, n / 4);
                    }
                    if w.ended && self.opts.verify {
                        ctx.quit();
                        println!("{}", self.verify_report());
                        return;
                    } else if w.ended {
                        log::info!(
                            "replay : rejoue {} pas, ecart {:?}, empreinte {:x}, score {}",
                            w.tick,
                            w.desync,
                            self.world.checksum(),
                            self.world.player.kills
                        );
                        ctx.quit();
                    }
                }
                match crate::replayui::input(nav, view, pause, w) {
                    crate::replayui::Action::Quit => {
                        self.sfx(ctx, "confirm");
                        self.exit_replay(ctx);
                        return;
                    }
                    crate::replayui::Action::Changed => self.sfx(ctx, "cursor"),
                    crate::replayui::Action::None => {}
                }
                State::Playing
            }
            State::Title { sel } if self.opts.replay_in.is_some() && self.watch.is_none() => {
                let rep = self.opts.replay_in.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| Replay::from_text(&t));
                match rep {
                    Some(rep) => {
                        // nom affiche : celui du fichier (captures)
                        let name = self.opts.replay_in.as_ref().and_then(|p| p.file_stem()).map_or("essai".into(), |s| s.to_string_lossy().into_owned());
                        self.start_replay(ctx, rep, name, (scores::WORLD, 0, 0, 1))
                    }
                    None => {
                        log::error!("replay : fichier illisible");
                        ctx.quit();
                    }
                }
                if self.watch.is_none() {
                    // replay refuse (autre version) : --verify ne rend rien, la partie reste a verifier
                    log::error!("replay : illisible par cette version");
                    ctx.quit();
                    State::Title { sel }
                } else {
                    return;
                }
            }
            // 1.2.2 : fenetre d'une partie ouverte depuis le panneau
            State::Title { sel } if self.build_view.is_some() => self.title_window(ctx, nav, sel),
            // 1.3.3 : recompenses du defi affichees : A, Retour ou un clic les ferment (seules au bout de SHOW s)
            State::Title { sel } if self.daily_party.is_some() => {
                let t = self.daily_party.as_ref().map_or(0.0, |p| (ctx.real_time - p.1) as f32);
                if (t > 0.4 && (nav.confirm || nav.back || nav.click)) || t > crate::dailyparty::SHOW {
                    self.daily_party = None;
                    self.sfx(ctx, "confirm");
                }
                State::Title { sel }
            }
            State::Title { mut sel } => {
                let items = self.title_items();
                // panneau du haut a droite : defi du jour et records du monde, relus toutes les 2 minutes
                if ctx.real_time - self.title_fetch > 120.0 {
                    self.title_fetch = ctx.real_time;
                    self.online.refresh_title();
                }
                let button = title::changelog_button(view, ctx.atlas.font("main"), self.lang.get("ui.changelog"));
                let shown = if self.settings.title_panel_closed {
                    0
                } else {
                    // lignes nouvelles (arrivee, autre onglet, record battu) : elles entrent en glissant
                    let rows = self.title_panel_rows().0;
                    let h = {
                        use std::hash::{Hash, Hasher};
                        let mut s = std::hash::DefaultHasher::new();
                        self.title_panel.hash(&mut s);
                        rows.iter().for_each(|r| (&r.name, &r.score, &r.sub).hash(&mut s));
                        s.finish()
                    };
                    if h != self.panel_anim.0 {
                        self.panel_anim = (h, ctx.real_time);
                    }
                    rows.len()
                };
                let avatar = title::avatar_rect(view, ctx.atlas.font("main"), items.len());
                let (mut pick, moved) = title::input_title(nav, view, items.len(), &mut sel, button, avatar, self.title_panel, shown);
                // fleches sur un onglet : il s'ouvre ; un survol (souris, doigt pose) ne change rien : sinon l'appui
                // qui suit voyait son onglet deja ouvert et repliait le panneau (deux appuis au tactile, 1.3.0)
                let arrows = nav.up || nav.down || nav.left || nav.right;
                if arrows && (sel == items.len() + 1 || sel == items.len() + 2) {
                    self.title_panel = sel - items.len() - 1;
                }
                if self.menu_t < 0.5 {
                    // pendant le fondu d'ouverture : pas de choix par un appui reste enfonce
                    pick = None;
                }
                if pick.is_some() {
                    log::info!("ecran titre : choix {:?} (confirmer {}, clic {})", pick, nav.confirm, nav.click);
                }
                if moved {
                    self.sfx(ctx, "cursor");
                }
                let n_items = items.len();
                match pick.map(|k| items.get(k).map(|i| i.0)) {
                    // 1.4.2 : portrait du joueur : son choix, retour ici ensuite
                    Some(None) if pick == Some(title::AVATAR) => {
                        self.sfx(ctx, "confirm");
                        State::Avatars { sel: self.profile.avatar, setup: false, from_title: true }
                    }
                    Some(None) if pick == Some(n_items) => {
                        self.sfx(ctx, "confirm");
                        State::Changelog { scroll: 0 }
                    }
                    // 1.2.2 : ligne du panneau : la fenetre de la partie (Revoir)
                    Some(None) if pick.unwrap_or(0) >= n_items + 3 => {
                        let i = pick.unwrap_or(0) - n_items - 3;
                        if let Some(v) = self.title_row_view(ctx, i) {
                            self.sfx(ctx, "dialog_open");
                            self.build_view = Some((v, i));
                        }
                        State::Title { sel }
                    }
                    // onglet du panneau : l'onglet deja ouvert replie le panneau, l'autre l'ouvre sur lui
                    Some(None) => {
                        self.sfx(ctx, "cursor");
                        let k = pick.unwrap_or(0).saturating_sub(n_items + 1);
                        let close = !self.settings.title_panel_closed && k == self.title_panel;
                        self.title_panel = k;
                        self.settings.title_panel_closed = close;
                        self.panel_anim.0 = 0;
                        self.settings.save(&ctx.root);
                        State::Title { sel }
                    }
                    Some(Some(item)) => self.title_pick(ctx, item, sel),
                    None => State::Title { sel },
                }
            }
            State::Changelog { mut scroll } => {
                let before = scroll;
                let done = crate::changelog::input(nav, view, &self.lang, ctx.atlas.font("main"), &mut scroll);
                if done {
                    self.sfx(ctx, "confirm");
                    State::Title { sel: self.title_items().len() }
                } else {
                    if scroll != before {
                        self.sfx(ctx, "cursor");
                    }
                    State::Changelog { scroll }
                }
            }
            State::CharSelect { mut page, mut sel } => 'cs: {
                if !self.char_lock {
                    let n = chars::visible(&self.content, &self.lang, page, &self.char_query).len();
                    match hub::search_nav(nav, chars::grid_layout(view, n, self.char_top).back, &mut sel, n) {
                        Some(hub::Search::Open) => {
                            self.sfx(ctx, "confirm");
                            break 'cs State::NameEntry { purpose: NamePurpose::Search(SearchIn::Chars { page, sel }), text: String::new(), sel: 0 };
                        }
                        Some(hub::Search::Moved) => {
                            self.sfx(ctx, "cursor");
                            break 'cs State::CharSelect { page, sel };
                        }
                        Some(hub::Search::Stay) => break 'cs State::CharSelect { page, sel },
                        None => {}
                    }
                }
                if chars::refresh_wanted(&self.content, &mut self.profile, crate::profile::today()) {
                    chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                    self.profile.save(&ctx.root);
                }
                let n0 = chars::visible(&self.content, &self.lang, page, &self.char_query).len();
                let was_tabs = sel == n0 + 1;
                let (pick, moved, turn) = if self.char_lock {
                    // choix de la couleur : la grille ne suit plus la souris ; clic sur le personnage ou le
                    // portrait = valider, sur un autre personnage = le choisir
                    let mut pick = nav.confirm.then_some(sel);
                    if nav.click {
                        if let Some(k) = chars::lock_click(view, n0, self.char_top, sel, nav.mouse) {
                            if k != sel {
                                self.char_lock = false;
                                self.skin_browse = None;
                                sel = k;
                            }
                            pick = Some(k);
                        }
                    }
                    (pick, false, 0)
                } else {
                    let tabs = chars::tab_rects(ctx.atlas.font("main"), &self.lang, view);
                    chars::input_select(nav, view, n0, &mut sel, &mut self.char_top, (page, &tabs))
                };
                if moved {
                    self.sfx(ctx, "cursor");
                }
                // gachettes, Q / E : univers precedent / suivant, comme les onglets des autres menus
                let trigger = if nav.tab_next { 1 } else if nav.tab_prev { -1 } else { 0 };
                let turn = if trigger != 0 { trigger } else { turn };
                if turn != 0 {
                    // autre univers : le curseur reste sur le choix de l'univers, ou revient au premier personnage
                    // une recherche en cours est quittee
                    if self.char_query.is_empty() {
                        page = (page as i32 + turn).rem_euclid(chars::WANTED_PAGE as i32 + 1) as usize;
                    }
                    self.char_query.clear();
                    let n = chars::page_roster(&self.content, page).len();
                    sel = if trigger != 0 && !was_tabs && n > 0 { 0 } else { n + 1 };
                    self.char_top = 0;
                    self.char_lock = false;
                    self.sfx(ctx, "cursor");
                }
                let ids = chars::visible(&self.content, &self.lang, page, &self.char_query);
                let n = ids.len();
                // autre personnage : la couleur regardee (pas achetee) est oubliee
                if moved || turn != 0 {
                    self.skin_browse = None;
                }
                // R, Y (ou clic sur une fleche du bouton des couleurs) : couleur du personnage ; pendant le
                // choix de la couleur, aussi gauche / droite
                let mut side = if nav.skin { 1 } else { 0 };
                if self.char_lock {
                    side = if nav.left { -1 } else if nav.right { 1 } else { side };
                }
                if nav.click {
                    if let Some((bp, bs)) = chars::skin_button(ctx, &self.content, &self.profile, &ids, sel) {
                        let m = nav.mouse;
                        if m.x >= bp.x && m.y >= bp.y && m.x < bp.x + bs.x && m.y < bp.y + bs.y {
                            side = if m.x < bp.x + bs.x * 0.5 { -1 } else { 1 };
                        }
                    }
                }
                if side != 0 && sel < n {
                    let id = ids[sel].clone();
                    let def = &self.content.characters[&id];
                    // toutes les couleurs defilent ; une couleur achetee est portee aussitot, une autre
                    // est seulement montree (grisee, avec son prix : A l'achete)
                    let m = def.skins.len();
                    if m > 1 && chars::unlocked(&self.content, def, &self.profile) {
                        let browse = self.skin_browse.as_ref().filter(|b| b.0 == id).map(|b| b.1);
                        let cur = chars::shown_skin(def, &self.profile, &id, &self.meta, browse);
                        let k = if side > 0 { (cur + 1) % m } else { (cur + m - 1) % m };
                        if chars::skin_price(&self.meta, &self.profile, &def.skins[k].0).is_some() {
                            self.skin_browse = Some((id, k));
                        } else {
                            self.skin_browse = None;
                            self.profile.skins.insert(id, k);
                            self.profile.save(&ctx.root);
                            chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                        }
                        self.sfx(ctx, "cursor");
                    }
                }
                if nav.back && self.char_lock {
                    // retour a la grille
                    self.sfx(ctx, "confirm");
                    self.char_lock = false;
                    self.skin_browse = None;
                    State::CharSelect { page, sel }
                } else if !self.char_query.is_empty() && (nav.back || matches!(pick, Some(k) if k == n)) {
                    // Retour pendant une recherche : la page du personnage choisi
                    self.sfx(ctx, "confirm");
                    let (page, sel) = ids.get(sel).and_then(|id| chars::locate(&self.content, id)).unwrap_or((page, 0));
                    self.char_query.clear();
                    self.char_top = 0;
                    State::CharSelect { page, sel }
                } else if nav.back || matches!(pick, Some(k) if k >= n) {
                    self.sfx(ctx, "confirm");
                    self.char_lock = false;
                    if self.coop.is_some() {
                        State::Lobby { sel: 0 }
                    } else {
                        State::Title { sel: 0 }
                    }
                } else {
                    match pick {
                        // couleur regardee pas encore achetee : A propose de l'acheter (ou le dit trop chere)
                        Some(k) if self.skin_browse.as_ref().is_some_and(|b| b.0 == ids[k]) && (!nav.click || self.char_lock) => {
                            let skin = self.skin_browse.as_ref().map_or(0, |b| b.1);
                            let def = &self.content.characters[&ids[k]];
                            match chars::skin_price(&self.meta, &self.profile, &def.skins[skin].0) {
                                Some(p) if p > self.profile.rupees => {
                                    self.sfx(ctx, "error");
                                    State::CharSelect { page, sel }
                                }
                                Some(_) => {
                                    self.sfx(ctx, "dialog_open");
                                    State::SkinBuy { page, sel, skin, ans: 0 }
                                }
                                None => {
                                    self.skin_browse = None;
                                    State::CharSelect { page, sel }
                                }
                            }
                        }
                        // personnage a plusieurs couleurs, valide une premiere fois : choix de la couleur
                        Some(k) if !self.char_lock && self.content.characters[&ids[k]].skins.len() > 1 && chars::unlocked(&self.content, &self.content.characters[&ids[k]], &self.profile) => {
                            self.sfx(ctx, "confirm");
                            self.char_lock = true;
                            State::CharSelect { page, sel: k }
                        }
                        Some(k) if chars::unlocked(&self.content, &self.content.characters[&ids[k]], &self.profile) => {
                            self.sfx(ctx, "confirm");
                            self.char_lock = false;
                            self.skin_browse = None;
                            self.char_query.clear();
                            self.opts.character = ids[k].clone();
                            if self.profile.character != ids[k] {
                                self.profile.character = ids[k].clone();
                                self.profile.save(&ctx.root);
                            }
                            let map = self.opts.map.clone();
                            self.set_map(ctx, &map);
                            if self.coop.as_ref().is_some_and(|s| !s.is_host()) {
                                // coop : le stage est choisi par l'hote
                                State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW }
                            } else {
                                State::StageSelect { sel: stages::suggested(&self.stage_ids, &self.profile) }
                            }
                        }
                        Some(_) => {
                            self.sfx(ctx, "error");
                            State::CharSelect { page, sel }
                        }
                        None => State::CharSelect { page, sel },
                    }
                }
            }
            State::SkinBuy { page, sel, skin, mut ans } => {
                let ids = chars::visible(&self.content, &self.lang, page, &self.char_query);
                let q = fairy_tip::question(ctx, &self.skin_question(&ids[sel], skin));
                let (pick, moved) = q.input(nav, &mut ans);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    Some(1) => {
                        let id = ids[sel].clone();
                        let sprite = self.content.characters[&id].skins[skin].0.clone();
                        match chars::skin_price(&self.meta, &self.profile, &sprite) {
                            Some(p) if p <= self.profile.rupees => {
                                self.profile.rupees -= p;
                                self.profile.wardrobe.insert(sprite);
                                self.profile.skins.insert(id, skin);
                                self.profile.save(&ctx.root);
                                chars::apply_skins(&mut self.content, &self.profile, &self.meta);
                                self.skin_browse = None;
                                self.sfx(ctx, "buy");
                            }
                            _ => self.sfx(ctx, "error"),
                        }
                        State::CharSelect { page, sel }
                    }
                    Some(_) => {
                        self.sfx(ctx, "dialog_close");
                        State::CharSelect { page, sel }
                    }
                    None => State::SkinBuy { page, sel, skin, ans },
                }
            }
            State::StageSelect { mut sel } => {
                let n = self.stage_ids.len();
                let (pick, moved) = stages::input_select(nav, view, n, &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if nav.back {
                    self.sfx(ctx, "confirm");
                    self.char_select()
                } else {
                    match pick {
                        Some(k) if k >= n => {
                            self.sfx(ctx, "confirm");
                            self.char_select()
                        }
                        Some(k) if stages::unlocked(&self.stage_ids, &self.profile, k) => {
                            // Preparatifs : reliques et defis, « Partir ! » deja selectionne
                            self.sfx(ctx, "confirm");
                            let id = self.stage_ids[k].clone();
                            self.set_map(ctx, &id);
                            State::Prep { tab: shop::TAB_RELICS, sel: hub::GO_ROW }
                        }
                        Some(_) => {
                            self.sfx(ctx, "error");
                            State::StageSelect { sel }
                        }
                        None => State::StageSelect { sel },
                    }
                }
            }
            State::DailyIntro { t, mut sel, mut held } => {
                if t == 0.0 {
                    self.sfx(ctx, "daily_open");
                }
                let t = t + dt;
                // detail des reliques : l'une apres l'autre, ou au choix (gauche / droite)
                let n = self.daily.as_ref().map_or(0, |d| d.rules.equipped.len()).max(1);
                if t >= daily_intro::SHOWN {
                    held += dt;
                }
                if nav.left || nav.right || held >= daily_intro::RELIC_HOLD {
                    sel = if nav.left { sel + n - 1 } else { sel + 1 } % n;
                    held = 0.0;
                }
                // essai des replays (--demo) : le resume se ferme seul
                if !(nav.confirm || nav.click || (self.opts.demo && t > 1.0)) {
                    State::DailyIntro { t, sel, held }
                } else if t < daily_intro::SHOWN {
                    // premier appui : tout s'affiche d'un coup
                    State::DailyIntro { t: daily_intro::SHOWN, sel, held }
                } else {
                    self.sfx(ctx, "confirm");
                    State::Playing
                }
            }
            State::Arrival { t } => {
                let t2 = t + dt;
                for s in crate::arrival::sounds(t, t2) {
                    self.sfx(ctx, s);
                }
                if t2 >= crate::arrival::END || (t2 > crate::arrival::SKIP_AFTER && (nav.confirm || nav.click)) {
                    self.after_arrival.take().unwrap_or(State::Playing)
                } else {
                    State::Arrival { t: t2 }
                }
            }
            State::ChanceReveal { t } => {
                let t2 = t + dt;
                // tic du rouleau qui ralentit, puis chaque arret
                let (lands, tick) = self.chance().map_or(([false; 2], false), |(s, got)| {
                    let reels = daily_intro::chance_reels(s, got);
                    let at = [daily_intro::GOOD_LAND, daily_intro::BAD_LAND];
                    let lands = at.map(|l| t < l && t2 >= l);
                    let tick = reels.iter().zip(at).any(|((v, k), l)| t2 < l && t2 > l * 0.5 && daily_intro::reel(t, l, v.len(), *k) != daily_intro::reel(t2, l, v.len(), *k));
                    (lands, tick)
                });
                if lands[0] {
                    self.sfx(ctx, "relic");
                } else if lands[1] {
                    self.sfx(ctx, "equip");
                } else if tick {
                    self.sfx(ctx, "cursor");
                }
                if !(nav.confirm || nav.click) {
                    State::ChanceReveal { t: t2 }
                } else if t2 < daily_intro::CHANCE_SHOWN {
                    State::ChanceReveal { t: daily_intro::CHANCE_SHOWN }
                } else {
                    self.sfx(ctx, "confirm");
                    State::Playing
                }
            }
            State::Victory { t, mut sel } => {
                let mut t = t + dt;
                if t - dt < 0.0 {
                    // 1.4.0 : avis de recherche tamponne avant l'ecran de victoire (une touche le passe)
                    let hit = chars::CAPTURE_STAMP - chars::CAPTURE_LEN;
                    if t - dt < hit && t >= hit {
                        self.sfx(ctx, "hammer");
                        self.sfx(ctx, "rupee");
                    }
                    if t < 0.0 && t - dt > 0.4 - chars::CAPTURE_LEN && (nav.confirm || nav.click) {
                        t = 0.0;
                    }
                    if t >= 0.0 {
                        t = 0.0;
                        self.caught = None;
                    }
                }
                let next = self.next_stage();
                let items = stages::victory_items(next.is_some());
                if t <= stages::VICTORY_LOCK {
                    State::Victory { t, sel }
                } else {
                    let (pick, moved) = stages::input_victory(nav, view, items.len(), &mut sel);
                    if moved {
                        self.sfx(ctx, "cursor");
                    }
                    match pick.map(|k| items[k]) {
                        Some("ui.next_stage") => {
                            self.sfx(ctx, "confirm");
                            self.daily = None;
                            if let Some(id) = next {
                                self.set_map(ctx, &id);
                            }
                            self.restart(ctx);
                            return;
                        }
                        Some("ui.stage_select") if self.coop.is_some() => {
                            self.sfx(ctx, "confirm");
                            self.coop_back_to_lobby(ctx);
                            return;
                        }
                        Some("ui.stage_select") => {
                            self.sfx(ctx, "confirm");
                            self.quit_to_title(ctx);
                            let k = stages::suggested(&self.stage_ids, &self.profile);
                            State::StageSelect { sel: k }
                        }
                        Some("ui.world_board") => {
                            self.sfx(ctx, "confirm");
                            self.run_board(ctx);
                            return;
                        }
                        Some(_) => {
                            self.sfx(ctx, "confirm");
                            self.coop_close();
                            self.quit_to_title(ctx);
                            return;
                        }
                        None => State::Victory { t, sel },
                    }
                }
            }
            State::Shop { tab, sel } => self.update_shop(ctx, nav, tab, sel, false).unwrap_or(State::Title { sel: TITLE_SHOP }),
            State::Prep { tab, sel } => match self.update_shop(ctx, nav, tab, sel, true) {
                Some(s) => s,
                // partie lancee : l'etat est deja celui de la partie
                None => return,
            },
            State::Records { tab, sel, armed } => self.update_records(ctx, nav, tab, sel, armed),
            State::Players { sel, armed } => self.update_players(ctx, nav, sel, armed),
            State::NameEntry { purpose, text, sel } => self.update_name(ctx, nav, purpose, text, sel),
            State::Avatars { sel, setup, from_title } => self.update_avatars(ctx, nav, sel, setup, from_title),
            State::Gallery { wing, from_title } => self.update_gallery(ctx, nav, wing, from_title, dt),
            State::Coop { sel } => self.update_coop_menu(ctx, nav, sel),
            State::Lobby { sel } => self.update_lobby(ctx, nav, sel),
            State::Scores { tab, sel, stage, players } => self.update_scores(ctx, nav, (tab, sel, stage), players),
            State::Controls { tab, sel, wait, from_title } => self.update_controls(ctx, nav, tab, sel, wait, from_title, dt),
            State::About { mut sel, toast } => {
                let toast = (toast - dt).max(0.0);
                let font = ctx.atlas.font("main");
                let (pick, moved) = title::input_about(nav, view, &self.lang, font, &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if nav.back {
                    self.sfx(ctx, "confirm");
                    State::Title { sel: TITLE_ABOUT }
                } else {
                    match pick.map(|k| (k, title::about_url(&self.links, k))) {
                        Some((title::ABOUT_CREDITS, _)) => {
                            self.sfx(ctx, "confirm");
                            self.credits = None;
                            self.credits_replay = true;
                            ctx.audio.stop_music(0.3);
                            self.play_music(ctx, "staff_roll", 0.0);
                            State::Credits { t: 0.0, scroll: 0.0, wait: 0.0 }
                        }
                        Some((_, None)) => {
                            self.sfx(ctx, "confirm");
                            State::Title { sel: TITLE_ABOUT }
                        }
                        Some((_, Some(url))) => {
                            let ok = Links::open(url);
                            self.sfx(ctx, if ok { "confirm" } else { "error" });
                            State::About { sel, toast: if ok { 2.0 } else { 0.0 } }
                        }
                        None => State::About { sel, toast },
                    }
                }
            }
            State::Playing => {
                let lost_focus = !ctx.input.focused && self.opts.bench.is_none() && !self.opts.demo;
                if pause || lost_focus {
                    self.sfx(ctx, "pause");
                    ctx.audio.duck_music(0.35, 0.25);
                    State::Paused { sel: 0 }
                } else {
                    State::Playing
                }
            }
            State::Paused { mut sel } => {
                let (pick, moved) = menus::input_pause(nav, view, &mut sel, self.fallback.is_some());
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    _ if nav.back => {
                        self.sfx(ctx, "unpause");
                        self.resume(ctx);
                        return;
                    }
                    Some(0) => {
                        self.sfx(ctx, "unpause");
                        self.resume(ctx);
                        return;
                    }
                    Some(1) => {
                        self.sfx(ctx, "confirm");
                        self.settings.fullscreen = ctx.fullscreen;
                        State::Options { sel: 0, from_title: false }
                    }
                    // coop : pas de nouvelle partie seul
                    Some(2) if self.coop_run() => {
                        self.sfx(ctx, "error");
                        State::Paused { sel }
                    }
                    Some(k @ (2 | 3)) => {
                        self.sfx(ctx, "dialog_open");
                        State::QuitAsk { item: k, sel: 0 }
                    }
                    // bonus de niveau garde : Fee <-> Rubis
                    Some(_) => {
                        let o = if self.fallback == Some(Offer::Heal) { Offer::Rupees } else { Offer::Heal };
                        self.fallback = Some(o);
                        self.rec_act(Act::Fallback { o });
                        self.sfx(ctx, "confirm");
                        State::Paused { sel }
                    }
                    None => State::Paused { sel },
                }
            }
            State::QuitAsk { item, mut sel } => {
                let (pick, moved) = menus::input_quit_ask(nav, view, &mut sel);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match pick {
                    _ if nav.back => {
                        self.sfx(ctx, "confirm");
                        State::Paused { sel: item }
                    }
                    Some(1) if item == 2 => {
                        // personnages debloques pendant la partie : montres avant la nouvelle partie
                        let root = ctx.root.clone();
                        self.commit_run(&root, false);
                        self.collect_unlocks();
                        if self.pending_unlocks.is_empty() {
                            self.restart(ctx);
                        } else {
                            let items = std::mem::take(&mut self.pending_unlocks);
                            self.state = State::Unlocks { items, t: 0.0, next: menus::AfterUnlock::Restart };
                        }
                        return;
                    }
                    Some(1) => {
                        self.sfx(ctx, "confirm");
                        // coop : quitter la partie, c'est quitter la salle
                        self.coop_close();
                        self.quit_to_title(ctx);
                        return;
                    }
                    Some(_) => {
                        self.sfx(ctx, "confirm");
                        State::Paused { sel: item }
                    }
                    None => State::QuitAsk { item, sel },
                }
            }
            State::Options { mut sel, from_title } => {
                let main = ctx.atlas.font("main");
                let v = self.opt_values(ctx);
                let widths: Vec<Option<f32>> = menus::OPTIONS.iter().map(|&o| menus::opt_value(&self.lang, o, &v).map(|t| main.measure(&format!("◀ {t} ▶")) as f32)).collect();
                let (act, moved) = menus::input_options(nav, view, &mut sel, |o| menus::OPTIONS.iter().position(|&x| x == o).and_then(|k| widths[k]));
                if moved {
                    self.sfx(ctx, "cursor");
                }
                match act {
                    OptAction::Back => {
                        self.settings.save(&ctx.root);
                        self.sfx(ctx, "confirm");
                        if from_title {
                            State::Title { sel: TITLE_OPTIONS }
                        } else {
                            State::Paused { sel: 1 }
                        }
                    }
                    OptAction::Step(Opt::Controls, _) => {
                        self.sfx(ctx, "confirm");
                        let tab = (ctx.input.last_device == Device::Gamepad) as usize;
                        State::Controls { tab, sel: hub::TABS_ROW, wait: None, from_title }
                    }
                    // sauvegarde (export / import) : depuis l'ecran titre seulement (pas en pleine partie)
                    OptAction::Step(Opt::Save, _) if from_title => {
                        self.sfx(ctx, "confirm");
                        self.hub_toast.1 = 0.0;
                        State::Records { tab: records::TAB_SAVE, sel: hub::TABS_ROW, armed: false }
                    }
                    OptAction::Step(Opt::Save, _) => {
                        self.sfx(ctx, "error");
                        State::Options { sel, from_title }
                    }
                    OptAction::Step(o, d) => {
                        self.change_option(ctx, o, d, None);
                        State::Options { sel, from_title }
                    }
                    OptAction::Set(o, v) => {
                        self.change_option(ctx, o, 0, Some(v));
                        State::Options { sel, from_title }
                    }
                    OptAction::None => State::Options { sel, from_title },
                }
            }
            State::LevelUp { mut offers, mut sel, t } => {
                let t = t + dt;
                let avail = [self.world.mods.rerolls > 0, self.world.mods.skips > 0];
                let (mut pick, moved) = menus::input_levelup_ex(nav, view, offers.len(), &mut sel, t, avail);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if self.opts.demo && t > 1.2 {
                    pick = Some(match self.chaos(offers.len() + 2) {
                        Some(0) if avail[0] => menus::LevelPick::Reroll,
                        Some(1) if avail[1] => menus::LevelPick::Skip,
                        Some(k) => menus::LevelPick::Card(k % offers.len()),
                        None => menus::LevelPick::Card(0),
                    });
                }
                // replay : le choix enregistre, une fois l'ecran montre
                if self.watch.is_some() {
                    pick = None;
                    if t > WATCH_MENU || self.seeking() {
                        pick = match self.watch_act() {
                            Some(Act::Level { a: LevelAct::Reroll }) => {
                                self.forged("relance", !avail[0]);
                                Some(menus::LevelPick::Reroll)
                            }
                            Some(Act::Level { a: LevelAct::Skip }) => {
                                self.forged("passe", !avail[1]);
                                Some(menus::LevelPick::Skip)
                            }
                            Some(Act::Level { a: LevelAct::Card(o) }) => {
                                self.forged("carte", !offers.contains(&o));
                                let k = offers.iter().position(|&x| x == o).unwrap_or_else(|| {
                                    offers[0] = o;
                                    0
                                });
                                sel = k;
                                Some(menus::LevelPick::Card(k))
                            }
                            _ => Some(menus::LevelPick::Card(0)),
                        };
                    }
                }
                match pick {
                    // Relancer : de nouveaux choix (les cartes rentrent a nouveau)
                    Some(menus::LevelPick::Reroll) => {
                        self.rec_act(Act::Level { a: LevelAct::Reroll });
                        self.world.mods.rerolls = self.world.mods.rerolls.saturating_sub(1);
                        self.coop_rerolls += 1;
                        self.sfx(ctx, "reroll");
                        let offers = self.levelup_offers(ctx);
                        let sel = if self.world.mods.rerolls > 0 { sel } else { 0 };
                        State::LevelUp { offers, sel, t: 0.15 }
                    }
                    // Passer : le niveau est consomme, sans rien en echange
                    Some(menus::LevelPick::Skip) => {
                        self.rec_act(Act::Level { a: LevelAct::Skip });
                        self.world.mods.skips = self.world.mods.skips.saturating_sub(1);
                        self.take_level(None);
                        self.sfx(ctx, "skip");
                        self.resume(ctx);
                        return;
                    }
                    Some(menus::LevelPick::Card(k)) => {
                        // choix important (fusion possible, ou niveau maximal atteint) : petite fanfare
                        // joyeuse ; choix ordinaire : aucun son (seulement l'eclair)
                        let info = menus::offer_info(&self.world, &self.vis, &self.lang, offers[k]);
                        let big = info.evo.iter().any(|e| e.2) || (info.max > 1 && info.level >= info.max);
                        // fusion choisie : meme mise en scene que dans un coffre
                        let from = match offers[k] {
                            Offer::Evolve(into) => self.world.evolution_choices_all().into_iter().find(|e| e.1 == into).map(|e| (self.world.weapons[e.0].id, into)),
                            _ => None,
                        };
                        self.rec_act(Act::Level { a: LevelAct::Card(offers[k]) });
                        self.take_level(Some(offers[k]));
                        if matches!(offers[k], Offer::Heal | Offer::Rupees) {
                            self.fallback = Some(offers[k]);
                        }
                        if let Some(evo) = from {
                            self.state = State::Chest { reward: ChestReward { evolution: Some(evo), upgrades: Vec::new() }, big: false, t: 0.0 };
                            return;
                        }
                        if big {
                            self.sfx(ctx, "pick_big");
                        }
                        self.juice.flash([1.0, 1.0, 1.0, 0.25], 0.12);
                        self.resume(ctx);
                        // niveaux a la suite : l'ecran suivant arrive sans nouveau fondu, attente raccourcie
                        if let State::LevelUp { t, .. } = &mut self.state {
                            *t = 0.15;
                        }
                        return;
                    }
                    None => State::LevelUp { offers, sel, t },
                }
            }
            State::Reward { mut offers, mut sel, t } => {
                let t = t + dt;
                let (mut pick, moved) = menus::input_levelup(nav, view, offers.len(), &mut sel, t);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                // demo : la carte choisie (la premiere ; --menu reward : la relique)
                if self.opts.demo && t > 1.2 {
                    pick = Some(self.chaos(offers.len()).unwrap_or(sel));
                }
                // replay : la recompense prise (tiree avec le profil du joueur : mise a sa place si absente)
                if self.watch.is_some() {
                    pick = None;
                    if t > WATCH_MENU || self.seeking() {
                        let r = match self.watch_act() {
                            Some(Act::Reward { r }) => r,
                            _ => offers[0],
                        };
                        self.forged("recompense", !reward::possible(&self.world, &self.meta, &self.run_relics, r));
                        let k = offers.iter().position(|&x| x == r).unwrap_or_else(|| {
                            offers[0] = r;
                            0
                        });
                        sel = k;
                        pick = Some(k);
                    }
                }
                match pick {
                    Some(k) => {
                        self.rec_act(Act::Reward { r: offers[k] });
                        if let Some(id) = reward::apply(&mut self.world, &self.meta, offers[k]) {
                            self.run_relics.push(id);
                            self.hud.relics = self.relic_icons(&ctx.atlas);
                        }
                        self.world.pending_rewards = self.world.pending_rewards.saturating_sub(1);
                        self.sfx(ctx, "pick_big");
                        self.juice.flash([1.0, 0.85, 1.0, 0.3], 0.15);
                        self.resume(ctx);
                        return;
                    }
                    None => State::Reward { offers, sel, t },
                }
            }
            State::Fortune { phase, sel, t } => match self.update_fortune(ctx, nav, phase, sel, t + dt, dt) {
                Some(s) => s,
                None => return,
            },
            State::Witch { sel, t } => match self.update_witch(ctx, nav, sel, t + dt) {
                Some(s) => s,
                None => return,
            },
            State::Merchant { sel, t, warn } => match self.update_merchant(ctx, nav, sel, t + dt, (warn - dt).max(0.0)) {
                Some(s) => s,
                None => return,
            },
            State::Swap { t, slot, old, new } => match self.update_swap(ctx, t, t + dt, slot, old, new) {
                Some(s) => s,
                None => return,
            },
            State::EvoChoice { options, big, mut sel, t } => {
                let t = t + dt;
                let (mut pick, moved) = menus::input_levelup(nav, view, options.len(), &mut sel, t);
                if moved {
                    self.sfx(ctx, "cursor");
                }
                if self.opts.demo && t > 1.2 {
                    pick = Some(self.chaos(options.len()).unwrap_or(0));
                }
                if self.watch.is_some() {
                    pick = None;
                    if t > WATCH_MENU || self.seeking() {
                        let w = match self.watch_act() {
                            Some(Act::Evo { w }) => w,
                            _ => options[0].0,
                        };
                        let k = options.iter().position(|o| o.0 == w).unwrap_or(0);
                        sel = k;
                        pick = Some(k);
                    }
                }
                match pick {
                    Some(k) => {
                        self.rec_act(Act::Evo { w: options[k].0 });
                        self.sfx(ctx, "pick_big");
                        let reward = self.take_chest(big, Some(options[k].0));
                        State::Chest { reward, big, t: 0.0 }
                    }
                    None => State::EvoChoice { options, big, sel, t },
                }
            }
            State::Unlocks { mut items, t, next } => {
                let t2 = t + dt;
                // page affichee : les premiers ; les autres attendent la page suivante
                let n = items.len().min(menus::unlocks_per_page(view));
                // pages pleines : un son sur deux ou trois, pas une rafale
                let every = (0.3 / menus::unlock_gap(n)).ceil() as usize;
                for (i, it) in items[..n].iter().enumerate() {
                    let ti = menus::unlock_at(i, n);
                    if t < ti && t2 >= ti && i % every == 0 {
                        self.sfx(ctx, if matches!(it, menus::Unlock::Char(_)) { "char_unlock" } else { "weapon_unlock" });
                    }
                }
                let done = menus::unlocks_done(n);
                let pressed = (nav.confirm || nav.click) && t2 > menus::UNLOCK_LOCK;
                if pressed && t2 < done {
                    // appui pendant l'animation : tout apparait d'un coup (puis courte attente)
                    State::Unlocks { items, t: done, next }
                } else if (pressed && t2 >= done + menus::UNLOCK_SETTLE) || (self.opts.demo && t2 > done + 1.0) {
                    if items.len() > n {
                        self.sfx(ctx, "cursor");
                        items.drain(..n);
                        State::Unlocks { items, t: 0.0, next }
                    } else {
                        self.sfx(ctx, "confirm");
                        match next {
                            menus::AfterUnlock::Victory => State::Victory { t: self.victory_t0(), sel: 0 },
                            menus::AfterUnlock::Dead => State::Dead { t: 0.0, sel: 0 },
                            menus::AfterUnlock::Title => State::Title { sel: 0 },
                            menus::AfterUnlock::Restart => {
                                self.restart(ctx);
                                return;
                            }
                        }
                    }
                } else {
                    State::Unlocks { items, t: t2, next }
                }
            }
            State::Chest { reward, big, t } => {
                let t2 = t + dt;
                let evo = reward.evolution;
                if t < menus::CHEST_OPEN && t2 >= menus::CHEST_OPEN {
                    self.sfx(ctx, "chest_open");
                    if evo.is_some() {
                        self.sfx(ctx, "evolution");
                    } else {
                        self.sfx(ctx, "chest_fanfare");
                    }
                }
                if evo.is_some() && t < menus::EVO_MERGE && t2 >= menus::EVO_MERGE {
                    self.sfx(ctx, "evo_merge");
                    self.sfx(ctx, "chest_fanfare");
                }
                let done = if evo.is_some() { menus::EVO_DONE } else { menus::CHEST_DONE };
                let go = t2 >= done && (nav.confirm || nav.click || ((self.opts.demo || self.watch.is_some()) && t2 > done + 0.5) || self.seeking());
                if go {
                    self.sfx(ctx, "confirm");
                    if let Some((_, into)) = evo {
                        // retour en jeu : l'arme evoluee eclate autour de Link, sa case brille
                        let pp = self.world.player.pos - Vec2::new(0.0, 8.0);
                        for k in 0..3 {
                            self.juice.ring(pp, 4.0 + k as f32 * 8.0, 60.0 + k as f32 * 30.0, 0.5 + k as f32 * 0.15, if k == 1 { GOLD } else { rgb(255, 130, 240) });
                        }
                        self.juice.debris(pp, Vec2::ZERO, 30, rgb(255, 130, 240), 170.0, true);
                        self.hud.evo_flash = Some((into, 3.0));
                    }
                    self.resume(ctx);
                    return;
                }
                State::Chest { reward, big, t: t2 }
            }
            State::Dying(t) => {
                let t = t + dt;
                if t > 1.8 && !self.pending_unlocks.is_empty() {
                    State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Dead }
                } else if t > 1.8 {
                    State::Dead { t: 0.0, sel: 0 }
                } else {
                    State::Dying(t)
                }
            }
            State::Dead { t, mut sel } => {
                let t = t + dt;
                if t <= menus::DEAD_LOCK {
                    State::Dead { t, sel }
                } else {
                    let (pick, moved) = menus::input_dead(nav, view, &mut sel);
                    if moved {
                        self.sfx(ctx, "cursor");
                    }
                    match pick {
                        Some(0) => {
                            self.sfx(ctx, "confirm");
                            self.coop_close();
                            self.quit_to_title(ctx);
                            return;
                        }
                        // coop : retour au salon, pour la partie suivante
                        Some(1) if self.coop.is_some() => {
                            self.sfx(ctx, "confirm");
                            self.coop_back_to_lobby(ctx);
                            return;
                        }
                        Some(1) => {
                            self.sfx(ctx, "confirm");
                            self.restart(ctx);
                            return;
                        }
                        Some(_) => {
                            self.sfx(ctx, "confirm");
                            self.run_board(ctx);
                            return;
                        }
                        None => State::Dead { t, sel },
                    }
                }
            }
            State::GanonDeath { t, pos } => {
                let t2 = t + dt;
                for &(at, s, g, r) in &ending::DEATH_SFX {
                    if t < at && t2 >= at {
                        self.sfx_p(ctx, s, g, r);
                    }
                }
                let (k0, k1) = ((t * ending::BLASTS) as u32, (t2 * ending::BLASTS) as u32);
                if k1 != k0 && t2 < 3.7 {
                    let at = pos + ending::blast_offset(k1);
                    self.juice.anim(self.vis.explosion, at, 0.5);
                    self.juice.debris(at, Vec2::ZERO, 10, if k1 % 2 == 0 { GOLD } else { WHITE }, 140.0, true);
                    self.juice.add_trauma(0.35, 1.0);
                }
                if t < 3.7 && t2 >= 3.7 {
                    self.juice.add_trauma(1.0, 1.0);
                    for k in 0..4 {
                        self.juice.ring(pos - Vec2::new(0.0, 16.0), 6.0 + k as f32 * 12.0, 120.0 + k as f32 * 70.0, 0.7 + k as f32 * 0.2, if k % 2 == 0 { GOLD } else { WHITE });
                    }
                }
                if t2 >= ending::DEATH {
                    self.resume(ctx);
                    return;
                }
                State::GanonDeath { t: t2, pos }
            }
            State::Chance { t, sel } => self.update_chance(ctx, nav, t, sel, dt),
            State::Offering { tier, t, before, price, sel } => {
                let t2 = t + dt;
                for (s, pitch) in offering::sounds(t, t2) {
                    self.sfx_p(ctx, s, 1.0, pitch);
                }
                // pas de passage : un appui seulement une fois la scene finie
                if t2 > offering::READY && (nav.confirm || nav.click || nav.back) {
                    self.sfx(ctx, "confirm");
                    let m = self.menu_music();
                    self.play_music(ctx, &m, 0.8);
                    State::Shop { tab: shop::TAB_FAIRY, sel }
                } else {
                    State::Offering { tier, t: t2, before, price, sel }
                }
            }
            State::Credits { t, scroll, wait } => {
                if self.credits.as_ref().is_none_or(|c| c.0.stale(ctx)) {
                    self.credits = Some((ending::Credits::new(ctx, &self.lang), chars::roster(&self.content)));
                }
                let stop = self.credits.as_ref().map_or(0.0, |c| c.0.stop);
                let t2 = t + dt;
                let fast = if ctx.input.action(&self.bindings, "confirm") { 5.0 } else { 1.0 };
                let mut scroll = (scroll + dt * ending::SPEED * fast).min(stop);
                if nav.back && t > 1.0 {
                    scroll = stop;
                }
                let wait = if scroll >= stop { wait + dt } else { 0.0 };
                if wait > 1.5 && (nav.confirm || nav.click || nav.back) && self.credits_replay {
                    self.sfx(ctx, "confirm");
                    self.credits_replay = false;
                    self.credits = None;
                    ctx.audio.stop_music(0.5);
                    let m = self.menu_music();
                    self.play_music(ctx, &m, 0.0);
                    State::About { sel: title::ABOUT_CREDITS, toast: 0.0 }
                } else if wait > 1.5 && (nav.confirm || nav.click || nav.back) {
                    self.sfx(ctx, "confirm");
                    self.congrats = true;
                    self.credits = None;
                    ctx.audio.stop_music(0.5);
                    self.play_music(ctx, "great_victory", 0.0);
                    if self.pending_unlocks.is_empty() {
                        State::Victory { t: self.victory_t0(), sel: 0 }
                    } else {
                        State::Unlocks { items: std::mem::take(&mut self.pending_unlocks), t: 0.0, next: menus::AfterUnlock::Victory }
                    }
                } else {
                    State::Credits { t: t2, scroll, wait }
                }
            }
            State::Fairy { talk, page, t, ask } => match fairy_tip::update(ctx, &self.lang, talk, &self.fairy_fill(ctx), nav, dt, page, t, ask) {
                fairy_tip::Step::Stay { page, t, ask } => State::Fairy { talk, page, t, ask },
                fairy_tip::Step::Sfx(s, page, t, ask) => {
                    self.sfx(ctx, s);
                    State::Fairy { talk, page, t, ask }
                }
                fairy_tip::Step::Done if talk == fairy_tip::Talk::Merchant => {
                    self.sfx(ctx, "confirm");
                    State::Merchant { sel: 0, t: 0.0, warn: 0.0 }
                }
                fairy_tip::Step::Done => {
                    self.sfx(ctx, "fairy");
                    match talk {
                        fairy_tip::Talk::Shop => State::Title { sel: TITLE_SHOP },
                        fairy_tip::Talk::Victory => State::Title { sel: 0 },
                        fairy_tip::Talk::Daily => State::Title { sel: TITLE_DAILY },
                        fairy_tip::Talk::Keg | fairy_tip::Talk::Roamer => State::Title { sel: 0 },
                        fairy_tip::Talk::Intro | fairy_tip::Talk::Merchant => {
                            self.resume(ctx);
                            return;
                        }
                    }
                }
            },
        };
        // generique vu : la fee felicite le joueur sur l'ecran titre
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && self.congrats {
            self.congrats = false;
            self.sfx(ctx, "fairy");
            self.state = State::Fairy { talk: fairy_tip::Talk::Victory, page: 0, t: 0.0, ask: None };
        }
        // 5e stage gagne : la fee annonce le defi du jour (une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.daily_told && self.daily_open() && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.daily_told = true;
            self.profile.save(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Daily, page: 0, t: 0.0, ask: None };
        }
        // Arrghus vaincu : la fee explique la nouvelle fusion des bombes (une fois par profil)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && !self.profile.keg_told && self.profile.weapons.contains("powder_keg") && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            self.profile.keg_told = true;
            self.profile.save(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Keg, page: 0, t: 0.0, ask: None };
        }
        // 7e stage gagne : la fee annonce le marchand ambulant (une fois par profil)
        if matches!(self.state, State::Title { .. })
            && self.menu_t > 0.8
            && !self.profile.merchant_told
            && self.merchant_open()
            && !self.opts.uicheck
            && !self.opts.demo
            && !self.opts.scripted
        {
            self.sfx(ctx, "fairy");
            self.profile.merchant_told = true;
            self.profile.save(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Roamer, page: 0, t: 0.0, ask: None };
        }
        // apres deux defaites, une fee vient parler de la Boutique (une fois, l'ecran titre installe)
        if matches!(self.state, State::Title { .. }) && self.menu_t > 0.8 && fairy_tip::due(&self.profile) && !self.opts.uicheck && !self.opts.demo && !self.opts.scripted {
            self.sfx(ctx, "fairy");
            // une seule fois par profil, meme si le jeu est quitte pendant qu'elle parle
            self.profile.fairy_tip = true;
            self.profile.save(&ctx.root);
            self.state = State::Fairy { talk: fairy_tip::Talk::Shop, page: 0, t: 0.0, ask: None };
        }
    }

    /// Meteo, teinte de la carte et porte de sortie (apres le monde, avant l'interface).
    fn draw_stage_fx(&self, ctx: &Ctx, alpha: f32, list: &mut DrawList, cam: Vec2) {
        let w = &self.world;
        let white = self.vis.white;
        if let Some(at) = w.portal {
            weather::draw_portal(list, ctx, &self.weather_vis, &white, at, w.portal_t, ctx.real_time as f32);
        }
        let pp = w.player.prev.lerp(w.player.pos, alpha) - Vec2::new(0.0, 8.0);
        let ui = self.to_ui(pp, cam, ctx.view);
        weather::draw(list, ctx, &self.weather_vis, &white, w.map.weather, w.map.tint, cam, ui, w.time, crate::settings::reduced(ctx.perf));
        self.draw_drink(ctx, list, ui);
    }

    /// Stage suivant (deja ouvert), s'il existe.
    /// Personnage propose a l'ouverture du choix : le dernier joue, s'il est encore disponible.
    /// Ecran des personnages, sur le personnage du profil (sa page) s'il est disponible.
    fn char_select(&self) -> State {
        let want = if self.profile.character.is_empty() { &self.opts.character } else { &self.profile.character };
        let open = self.content.characters.get(want).is_some_and(|d| chars::unlocked(&self.content, d, &self.profile));
        let (page, sel) = chars::locate(&self.content, want).filter(|_| open).unwrap_or((0, 0));
        State::CharSelect { page, sel }
    }

    fn next_stage(&self) -> Option<String> {
        // coop : le stage suivant se choisit dans le salon
        if self.coop.is_some() {
            return None;
        }
        let k = self.stage_ids.iter().position(|s| *s == self.world.map_id)?;
        let id = self.stage_ids.get(k + 1)?;
        stages::unlocked(&self.stage_ids, &self.profile, k + 1).then(|| id.clone())
    }

    /// Coup d'epee : lame et trainee ; `cv` : visuels du heros, `hand` : sa main.
    fn draw_swing(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, cv: &crate::visuals::CharVis, sw: &sim::world::Swing, hand: Vec2, alpha: f32) {
        let white = self.vis.white;
        let master = self.content.weapons[sw.weapon as usize].evolved;
        let t_r = (sw.t - DT * (1.0 - alpha)).max(0.0);
        let blade = atlas.frame(if master { cv.weapon_master } else { cv.weapon }, 0.0);
        let glow = if master { [0.6, 0.85, 1.0] } else { [1.0, 1.0, 0.9] };
        list.set(Space::World, Blend::Add);
        // croissant de lumiere le long de l'arc deja parcouru
        let a0 = sw.angle_at(0.0);
        let a1 = sw.angle_at(t_r);
        let steps = 18;
        for s in 0..=steps {
            let u = s as f32 / steps as f32;
            let a = a0 + (a1 - a0) * u;
            let fade = u * u;
            for (rr, sz, al) in [(sw.radius * 0.95, 2.0, 0.55), (sw.radius * 0.75, 1.0, 0.35)] {
                let q = hand + Vec2::from_angle(a) * rr;
                list.rect(&white, q.round(), Vec2::splat(sz), [glow[0], glow[1], glow[2], al * fade]);
            }
        }
        for k in 1..=4 {
            let a = sw.angle_at((t_r - k as f32 * 0.014).max(0.0));
            let prm = Params::default().rot(a).color([0.8, 0.9, 1.0, 0.5 - k as f32 * 0.1]);
            list.frame(blade, hand + Vec2::from_angle(a) * 4.0, &prm);
        }
        list.set(Space::World, Blend::Alpha);
        let a = sw.angle_at(t_r);
        let len_scale = sw.radius / 30.0;
        let prm = Params::default().rot(a).scale(Vec2::new(len_scale.max(1.0), 1.0));
        list.frame(blade, hand + Vec2::from_angle(a) * 4.0, &prm);
    }

    /// Objets en orbite autour d'un joueur (Canne de Byrna, fees) : ceux du haut de l'orbite sont au
    /// second plan (`under` : dessines sous les personnages), les autres par-dessus.
    #[allow(clippy::too_many_arguments)]
    fn draw_orbit(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, wt: f32, alpha: f32, ws: &sim::upgrades::WeaponSlot, pp: Vec2, under: bool) {
        let def = &self.content.weapons[ws.id as usize];
        if def.kind != WeaponKind::Orbit || ws.active <= 0.0 {
            return;
        }
        let Some(anim) = self.vis.weapons[ws.id as usize].sprite else { return };
        let phase = ws.phase - ws.stats.speed * DT * (1.0 - alpha);
        let a = (ws.active / 0.3).min(1.0);
        let center = pp - Vec2::new(0.0, 6.0);
        list.set(Space::World, Blend::Alpha);
        for (k, q) in ws.orbit_points(center, phase).into_iter().enumerate() {
            if (q.y < center.y) != under {
                continue;
            }
            let f = atlas.frame(anim, wt + k as f32 * 0.13);
            list.frame(f, q, &Params::default().color([1.0, 1.0, 1.0, a]));
        }
    }

    /// Boomerang lance devant : arc de points autour du corps, vers la direction du prochain lancer (largeur
    /// de l'eventail), qui s'allume en jaune pendant la recharge ; tout jaune quand il est pret. Discret.
    fn draw_throw_hint(&self, list: &mut DrawList, white: &assetkit::meta::Frame, w: &World, pp: Vec2) {
        let p = &w.player;
        let Some(ws) = w.weapons.iter().find(|ws| self.content.weapons[ws.id as usize].forward) else { return };
        if !p.alive {
            return;
        }
        let def = &self.content.weapons[ws.id as usize];
        // meme direction que la simulation (`fire_boomerangs`)
        let ahead = if p.vel.length_squared() > 1.0 { p.vel.normalize() } else { p.facing };
        let own = ws.stats.amount.saturating_sub(p.stats.amount).max(1);
        let span = (def.arc * (own - 1) as f32).max(36.0).to_radians();
        let ready = 1.0 - (ws.cd / ws.stats.cooldown.max(0.01)).clamp(0.0, 1.0);
        let (a0, n) = (ahead.y.atan2(ahead.x), 7);
        let lit = (ready * n as f32).floor() as usize;
        let full = ready >= 1.0;
        // centre au milieu du corps : vers le bas, les points tombent entre les pieds et la barre de vie
        let center = pp - Vec2::new(0.0, 11.0);
        let at = |a: f32, r: f32| center + Vec2::new(a.cos() * r, a.sin() * r * 13.0 / 14.0);
        // recharge en jaune (or du jeu), reste en bleu pale
        let (gold, pale) = ([0.98, 0.84, 0.25], [0.8, 0.92, 1.0]);
        let dot = |list: &mut DrawList, q: Vec2, [r, g, b]: [f32; 3], al: f32| list.rect(white, q.round(), Vec2::ONE, [r, g, b, al]);
        for k in 0..n {
            let a = a0 + (k as f32 / (n - 1) as f32 - 0.5) * span;
            let (c, al) = if full { (gold, 1.0) } else if k < lit { (gold, 0.85) } else { (pale, 0.28) };
            dot(list, at(a, 14.0), c, al);
        }
        // petite pointe au centre, tournee vers l'exterieur : la direction se lit d'un coup d'oeil
        let (c, al) = if full { (gold, 1.0) } else { (pale, 0.5) };
        dot(list, at(a0, 18.0), c, al);
        dot(list, at(a0 - 0.2, 16.5), c, al);
        dot(list, at(a0 + 0.2, 16.5), c, al);
    }

    /// Essais (`--hits`) : zones de touche telles que la simulation les teste (memes centres et rayons que
    /// arsenal.rs), pour verifier que chaque effet est dessine la ou il blesse.
    fn draw_hit_zones(&self, list: &mut DrawList, white: &assetkit::meta::Frame, w: &World, alpha: f32) {
        let red = [1.0, 0.15, 0.15, 0.9];
        let circle = |list: &mut DrawList, c: Vec2, r: f32, col: [f32; 4]| {
            let n = ((r * 0.6) as usize).clamp(12, 96);
            for k in 0..n {
                let q = c + Vec2::from_angle(k as f32 / n as f32 * TAU) * r;
                list.rect(white, q.round(), Vec2::ONE, col);
            }
        };
        let pp = w.player.prev.lerp(w.player.pos, alpha);
        for p in &w.projectiles {
            let pos = p.prev.lerp(p.pos, alpha);
            if p.kind == ProjKind::Lob {
                circle(list, p.target, p.blast, [1.0, 0.5, 0.1, 0.7]);
            } else if p.radius > 0.0 {
                circle(list, pos + Vec2::new(0.0, 6.0), p.radius, red);
            }
        }
        for z in &w.zones {
            circle(list, z.pos, if z.fired { z.radius * 0.8 } else { z.radius }, red);
        }
        for ws in &w.weapons {
            let def = &self.content.weapons[ws.id as usize];
            match def.kind {
                WeaponKind::Aura => circle(list, pp - Vec2::new(0.0, 4.0), ws.stats.area, red),
                WeaponKind::Orbit if ws.active > 0.0 => {
                    for q in ws.orbit_points(pp - Vec2::new(0.0, 6.0), ws.phase) {
                        circle(list, q, 7.0 * w.player.stats.area.sqrt(), red);
                    }
                }
                _ => {}
            }
        }
        if let Some(sw) = w.player.swing {
            circle(list, pp, sw.radius, [1.0, 0.15, 0.15, 0.5]);
        }
        let h = &w.horde;
        for i in 0..h.len() {
            let p = h.prev[i].lerp(h.pos[i], alpha);
            list.rect(white, p.round(), Vec2::ONE, [1.0, 1.0, 0.2, 1.0]);
        }
    }

    /// Nuage autour d'un joueur (arme Aura) : poudre magique, fanal, jarre.
    #[allow(clippy::too_many_arguments)]
    fn draw_aura(&self, list: &mut DrawList, atlas: &engine::assets::Atlas, white: &assetkit::meta::Frame, rt: f32, ws: &sim::upgrades::WeaponSlot, pp: Vec2, under: bool) {
        let def = &self.content.weapons[ws.id as usize];
        // moitie arriere du nuage (haut de l'ellipse) sous les personnages, moitie avant par-dessus
        if def.kind != WeaponKind::Aura {
            return;
        }
        let shown = |a: f32| (a.sin() < 0.0) == under;
        let Some(anim) = self.vis.weapons[ws.id as usize].sprite else { return };
        let r = ws.stats.area;
        let n = ((r * 0.7) as usize).clamp(12, 48);
        // fanal, jarre : moitie moins de grains (gros sprites de flamme) ; mode performances : encore moitie moins
        let n = if def.tint.is_some() { n / 2 } else { n };
        let n = if crate::settings::reduced(self.settings.perf) { n / 2 } else { n };
        let tint = match def.tint {
            Some(t) => [t.0, t.1, t.2],
            None if def.evolved => [1.0, 0.7, 1.0],
            None => [1.0, 1.0, 1.0],
        };
        list.set(Space::World, Blend::Add);
        // bord du nuage : anneau pointille qui tourne lentement (portee lisible)
        let ring = ((r * 0.45) as usize).clamp(20, 72);
        let edge = match def.tint {
            Some(t) => [t.0, t.1, t.2],
            None if def.evolved => [1.0, 0.45, 0.25],
            None => [0.75, 0.6, 1.0],
        };
        for s in 0..ring {
            let a = s as f32 / ring as f32 * TAU + rt * 0.4;
            if !shown(a) {
                continue;
            }
            // meme disque que les degats (sim : fire_aura, centre 4 px au-dessus des pieds)
            let q = pp - Vec2::new(0.0, 4.0) + Vec2::new(a.cos(), a.sin()) * r;
            let al = 0.45 + 0.25 * (rt * 2.0 + s as f32 * 0.7).sin();
            list.rect(white, q.round(), Vec2::splat(2.0), [edge[0], edge[1], edge[2], al]);
        }
        for k in 0..n {
            let kf = k as f32;
            // fanal, jarre (teinte propre) : grains sur le pourtour, pour ne pas cacher le joueur
            let ring_only = def.tint.is_some();
            let rr = if ring_only { r * (0.4 + 0.6 * (kf * 0.618).fract()) } else { r * (0.3 + 0.7 * (kf * 0.618).fract()) };
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let a = kf * 2.399 + rt * (0.7 + 0.5 * (kf * 0.37).fract()) * dir;
            if !shown(a) {
                continue;
            }
            let q = pp - Vec2::new(0.0, 4.0) + Vec2::new(a.cos(), a.sin()) * rr;
            let f = atlas.frame(anim, rt + kf * 0.17);
            let al = 0.7 + 0.3 * (rt * 3.0 + kf).sin().abs();
            // un grain sur trois en x2 : le nuage se lit mieux dans la foule
            let sc = if k % 3 == 0 && !ring_only { 2.0 } else { 1.0 };
            list.frame(f, q.round(), &Params { scale: Vec2::splat(sc), ..Params::default() }.color([tint[0], tint[1], tint[2], al]));
        }
        list.set(Space::World, Blend::Alpha);
    }

    /// Cocotte : suit chaque joueur qui la possede, a quelques pas derriere lui (decor seulement, aucun effet
    /// sur la partie ; ses bonus sont ceux de l'objet).
    fn update_cucco(&mut self, dt: f32) {
        let w = &self.world;
        let id = w.content.passive_ids.iter().position(|p| p == "cucco");
        let heroes = std::iter::once((&w.player, &w.passives[..])).chain(w.others.iter().map(|h| (&h.player, &h.passives[..])));
        let want: Vec<Option<Vec2>> =
            heroes.map(|(p, ps)| (p.alive && id.is_some_and(|id| ps.iter().any(|s| s.id as usize == id))).then_some(p.pos)).collect();
        self.cucco.resize(want.len(), None);
        for (c, target) in self.cucco.iter_mut().zip(want) {
            let Some(pp) = target else {
                *c = None;
                continue;
            };
            let k = c.get_or_insert(Cucco { pos: pp + Vec2::new(-14.0, 2.0), flip: false, moving: false, flying: false, t: 0.0 });
            let d = pp + Vec2::new(0.0, 2.0) - k.pos;
            let len = d.length();
            if len > 220.0 {
                // teleportation, nouvelle carte : elle reapparait a cote
                k.pos = pp + Vec2::new(-14.0, 2.0);
                continue;
            }
            k.moving = len > 18.0;
            k.flying = len > 56.0 || (k.flying && len > 24.0);
            if k.moving {
                let sp = 50.0 + (len - 18.0) * 3.0;
                k.pos += d / len * (sp * dt).min(len - 18.0);
                k.flip = d.x < 0.0;
                k.t += dt;
            }
        }
    }

    fn draw_world(&mut self, ctx: &Ctx, alpha: f32, list: &mut DrawList, cam: Vec2) {
        let atlas = &ctx.atlas;
        let w = &self.world;
        let half = ctx.view * 0.5;
        let lo = cam - half - Vec2::splat(48.0);
        let hi = cam + half + Vec2::splat(64.0);
        let in_view = |p: Vec2| p.x >= lo.x && p.y >= lo.y && p.x <= hi.x && p.y <= hi.y;
        let wt = w.time - DT * (1.0 - alpha);
        let rt = ctx.real_time as f32;

        // sol
        list.set(Space::World, Blend::Alpha);
        let tiles = &self.vis.ground;
        if !tiles.is_empty() {
            let t0 = ((cam - half) / 16.0).floor();
            let t1 = ((cam + half) / 16.0).ceil();
            for ty in t0.y as i32..t1.y as i32 {
                for tx in t0.x as i32..t1.x as i32 {
                    let f = &tiles[stages::ground_index(tx, ty, tiles.len())];
                    list.frame(f, Vec2::new(tx as f32 * 16.0, ty as f32 * 16.0), &Params::default());
                }
            }
        }

        // zones au sol : flammes, annonces des colonnes de feu
        let white = self.vis.white;
        for z in &w.zones {
            if !in_view(z.pos) {
                continue;
            }
            if !z.fired {
                // cercle d'annonce qui se resserre
                let u = (z.age / z.delay.max(0.01)).clamp(0.0, 1.0);
                let r = z.radius * (1.4 - 0.4 * u);
                let segs = 16;
                for k in 0..segs {
                    let a = k as f32 / segs as f32 * TAU + rt * 2.0;
                    let p = z.pos + Vec2::from_angle(a) * r;
                    list.rect(&white, p.round(), Vec2::splat(2.0), [1.0, 0.5, 0.2, 0.4 + 0.5 * u]);
                }
                continue;
            }
            let left = z.delay + z.life - z.age;
            // facon retro : la flamme clignote avant de s'eteindre
            if left >= 0.35 && expiring(left, 1.0) {
                continue;
            }
            let fade = (left / 0.35).clamp(0.0, 1.0);
            let sc = (z.radius / 12.0).clamp(1.0, 2.0).round();
            let anim = if left < 0.35 { self.vis.flame_fade } else { self.vis.flame };
            let t = if left < 0.35 { 0.35 - left } else { wt + z.pos.x * 0.01 };
            let f = atlas.frame(anim, t);
            let prm = Params::default().color([1.0, 1.0, 1.0, 0.6 + 0.4 * fade]);
            list.frame(f, z.pos + Vec2::new(0.0, 2.0), &prm.scale(Vec2::splat(sc)));
            // la brulure couvre 0,8 x le rayon (sim : update_zones) : petites flammes autour pour en montrer le bord
            let burn = z.radius * 0.8;
            if burn > 10.0 && !crate::settings::reduced(self.settings.perf) {
                let a0 = z.pos.x * 0.37;
                for k in 0..4 {
                    let q = z.pos + Vec2::from_angle(a0 + k as f32 * TAU / 4.0) * burn * 0.65 + Vec2::new(0.0, 2.0);
                    list.frame(atlas.frame(anim, t + k as f32 * 0.13), q.round(), &prm);
                }
            }
        }

        // ombres
        let shadow = atlas.frame(self.vis.shadow, 0.0);
        let sh = Params::default().color([1.0, 1.0, 1.0, 0.55]);
        let h = &w.horde;
        for i in 0..h.len() {
            let p = h.prev[i].lerp(h.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            if h.z[i] < 0.0 {
                continue;
            }
            let big = self.vis.shadow_size[h.kind[i] as usize];
            let es = self.vis.enemy_scale[h.kind[i] as usize];
            let prm = if big >= 2 { sh.scale(Vec2::new(2.0, 1.0) * es) } else { sh.scale(Vec2::splat(es)) };
            list.frame(shadow, p, &prm);
        }
        let pp = w.player.prev.lerp(w.player.pos, alpha);
        list.frame(shadow, pp, &sh);
        for p in &w.projectiles {
            if p.kind == ProjKind::Lob && p.z > 0.5 {
                let gp = p.prev.lerp(p.pos, alpha) + Vec2::new(0.0, 4.0);
                list.frame(shadow, gp, &sh.scale(Vec2::new(0.75, 1.0)));
            }
            if p.kind == ProjKind::Bird {
                list.frame(shadow, p.prev.lerp(p.pos, alpha) + Vec2::new(0.0, 6.0), &sh.scale(Vec2::new(0.75, 1.0)));
            }
        }
        for s in &w.shots {
            if s.lob {
                list.frame(shadow, s.prev.lerp(s.pos, alpha), &sh.scale(Vec2::new(0.75, 1.0)));
            }
        }

        // objets au sol
        let pk = &w.pickups;
        for i in 0..pk.len() {
            let p = pk.prev[i].lerp(pk.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            let k = pk.kind[i];
            let (anim, t) = match k {
                PickupKind::Heart => (self.vis.heart_small, 0.0),
                PickupKind::Chest => (self.vis.chest[0], 0.0),
                PickupKind::BigChest => (self.vis.chest[1], 0.0),
                PickupKind::Magnet => (self.vis.specials[0], 0.0),
                PickupKind::Fairy => (self.vis.specials[1], wt),
                PickupKind::Medallion => (self.vis.specials[2], 0.0),
                PickupKind::Star => (self.vis.specials[3], wt),
                k => (self.vis.rupees[k as usize], wt + i as f32 * 0.37),
            };
            if pk.z[i] > 0.5 {
                list.frame(shadow, p, &sh.scale(Vec2::new(0.5, 1.0)));
            }
            let f = atlas.frame(anim, t);
            let mut pos = p - Vec2::new(0.0, pk.z[i].round());
            if k.is_special() {
                // objet rare (1.1.0 : plus gros, a sa couleur) : halo au sol, onde, colonne de lumiere,
                // etincelles qui montent ; il flotte et brille. Filet : vert, fee : rose, medaillon : glace, etoile : or.
                let col = match k {
                    PickupKind::Magnet => [0.55, 1.0, 0.45],
                    PickupKind::Fairy => [1.0, 0.55, 0.9],
                    PickupKind::Star => [1.0, 0.85, 0.3],
                    _ => [0.5, 0.85, 1.0],
                };
                let ground = pos;
                pos.y -= (4.0 + 2.0 * (rt * 4.0 + i as f32).sin()).round();
                let pulse = 0.5 + 0.5 * (rt * 5.0 + i as f32).sin();
                // petite fee du Grand Envol (un coeur) : plus petite que la fee du decor
                let sc = if pk.value[i] > 0 { 1.0 } else { 1.5 };
                // la fee (sprite de l'Anneau de fees) est centree, les autres objets sont poses par le bas
                if k == PickupKind::Fairy {
                    pos.y -= (f.h as f32 * 0.5 * sc).round();
                }
                list.set(Space::World, Blend::Add);
                // halo ovale au sol, trois couches
                for (r, a) in [(16.0, 0.22), (11.0, 0.3), (6.0, 0.4)] {
                    let r = r * sc / 1.5 * (0.9 + 0.1 * pulse);
                    let n = (r * 0.5).ceil() as i32;
                    for dy in -n..=n {
                        let hw = (r * (1.0 - (dy as f32 / (r * 0.5)).powi(2)).max(0.0).sqrt()).round();
                        if hw > 0.0 {
                            list.rect(&white, Vec2::new((ground.x - hw).round(), ground.y.round() + dy as f32), Vec2::new(hw * 2.0, 1.0), [col[0], col[1], col[2], a]);
                        }
                    }
                }
                // onde qui s'elargit toutes les 1,2 s
                let wave = ((rt + i as f32 * 0.3) / 1.2).fract();
                let wr = 6.0 + 16.0 * wave;
                for j in 0..28 {
                    let ang = j as f32 * TAU / 28.0;
                    let q = ground + Vec2::new(ang.cos() * wr, ang.sin() * wr * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [col[0], col[1], col[2], 0.9 * (1.0 - wave)]);
                }
                // colonne de lumiere au-dessus de l'objet
                // la colonne part du haut du dessin au milieu de l'objet (fee centree ; fleche de glace : 4 px vides)
                let top = match k {
                    PickupKind::Fairy => pos.y - f.h as f32 * sc * 0.5,
                    PickupKind::Medallion => pos.y - (f.h as f32 - 4.0) * sc,
                    _ => pos.y - f.h as f32 * sc,
                };
                for s in 0..10 {
                    let y = top - s as f32 * 4.0;
                    list.rect(&white, Vec2::new((pos.x - 3.0).round(), y.round()), Vec2::new(6.0, 4.0), [col[0], col[1], col[2], (0.4 - s as f32 * 0.035) * (0.6 + 0.4 * pulse)]);
                }
                list.set(Space::World, Blend::Alpha);
                let base = Params::default().scale(Vec2::splat(sc));
                list.frame(f, pos, &base);
                list.set(Space::World, Blend::Add);
                list.frame(f, pos, &base.color([col[0], col[1], col[2], 0.25 + 0.35 * pulse]));
                // etincelles : montent en tournant et s'eteignent
                for s in 0..5 {
                    let life = (rt * 0.8 + s as f32 / 5.0 + i as f32 * 0.13).fract();
                    let a = s as f32 * TAU / 5.0 + rt * 2.0;
                    let q = ground + Vec2::new(a.cos() * 12.0 * sc / 1.5, -life * 30.0 + a.sin() * 3.0);
                    list.rect(&white, q.round(), Vec2::splat(if life < 0.5 { 2.0 } else { 1.0 }), [1.0, 1.0, 0.85, 0.9 * (1.0 - life)]);
                }
                list.set(Space::World, Blend::Alpha);
                continue;
            }
            list.frame(f, pos, &Params::default());
            if k.is_chest() {
                // le coffre scintille pour attirer l'oeil
                let glow = 0.25 + 0.25 * (rt * 5.0).sin();
                list.set(Space::World, Blend::Add);
                list.frame(f, pos, &Params::default().color([1.0, 0.85, 0.3, glow]));
                list.set(Space::World, Blend::Alpha);
            }
        }

        self.draw_npcs(ctx, list, lo, hi);

        // personnages tries par profondeur (y)
        self.sort.clear();
        for i in 0..h.len() {
            let p = h.prev[i].lerp(h.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            self.sort.push((((p.y + 65536.0) * 16.0) as u32, i as u32));
        }
        self.sort.push((((pp.y + 65536.0) * 16.0) as u32, u32::MAX));
        // coop : allies (indices juste sous u32::MAX)
        for (k, h) in w.others.iter().enumerate() {
            let y = h.player.prev.lerp(h.player.pos, alpha).y;
            self.sort.push((((y + 65536.0) * 16.0) as u32, u32::MAX - 1 - k as u32));
        }
        // decor (les grands elements depassent : marge plus large en haut)
        self.prop_buf.clear();
        {
            let buf = &mut self.prop_buf;
            let broken = &w.broken;
            sim::props::for_each(&w.map.props, w.prop_seed, lo - Vec2::new(32.0, 0.0), hi + Vec2::new(32.0, 96.0), |p| {
                let cell = ((p.pos.x / sim::props::CELL).floor() as i32, (p.pos.y / sim::props::CELL).floor() as i32);
                if broken.is_empty() || !broken.contains(&cell) {
                    buf.push(p);
                }
            });
        }
        for (k, p) in self.prop_buf.iter().enumerate() {
            self.sort.push((((p.pos.y + 65536.0) * 16.0) as u32, PROP_BIT | k as u32));
        }
        self.sort.sort_unstable_by_key(|e| e.0);

        // images remanentes du dash (sous les personnages)
        self.juice.draw_under(list, atlas, &white);
        // cocotte : trottine derriere le joueur, vole quand elle est distancee
        for c in self.cucco.iter().flatten() {
            list.frame(shadow, c.pos, &sh.scale(Vec2::new(0.6, 1.0)));
            let anim = self.vis.cucco[c.flying as usize];
            let lift = if c.flying { 6.0 } else { 0.0 };
            let f = atlas.frame(anim, if c.moving { c.t } else { 0.0 });
            list.frame(f, c.pos - Vec2::new(0.0, lift), &Params::default().flip(c.flip));
        }
        // sorts de zone : moitie arriere sous les personnages, autour de chaque joueur (allies compris)
        for (weapons, pp) in std::iter::once((&w.weapons[..], w.player.prev.lerp(w.player.pos, alpha))).chain(w.others.iter().map(|h| (&h.weapons[..], h.player.prev.lerp(h.player.pos, alpha)))) {
            for ws in weapons {
                self.draw_aura(list, atlas, &white, rt, ws, pp, true);
                self.draw_orbit(list, atlas, wt, alpha, ws, pp, true);
            }
        }
        list.set(Space::World, Blend::Alpha);
        self.draw_throw_hint(list, &white, w, pp);
        let player = &w.player;
        let (panim, pflip) = self.vis.player.pick(player.face, player.moving);
        let pframe = *atlas.frame(panim, if player.moving { player.walk_t } else { 0.0 });
        for &(_, id) in &self.sort {
            if id < u32::MAX && id >= u32::MAX - crate::coop::MAX as u32 {
                self.draw_ally(list, atlas, (u32::MAX - 1 - id) as usize, alpha);
                continue;
            }
            if id != u32::MAX && id & PROP_BIT != 0 {
                let p = &self.prop_buf[(id & !PROP_BIT) as usize];
                let f = atlas.frame(self.vis.props[p.kind as usize], 0.0);
                let mut prm = Params::default();
                if let Some((r, g, b, a)) = w.map.props[p.kind as usize].tint {
                    prm = prm.flash([r, g, b], a);
                }
                // Link cache derriere un grand element : on le voit a travers
                let top = p.pos.y - f.h as f32;
                if f.h > 28 && pp.y < p.pos.y - 4.0 && pp.y > top + 8.0 && (pp.x - p.pos.x).abs() < f.w as f32 * 0.45 {
                    prm = prm.color([1.0, 1.0, 1.0, 0.55]);
                }
                list.frame(f, p.pos, &prm);
                continue;
            }
            if id == u32::MAX {
                // Link : clignote pendant l'invulnerabilite apres un coup
                let blink = player.hurt_t < self.content.rules.hurt_iframes && ((player.hurt_t * 24.0) as i32) % 2 == 1;
                // 1.3.0 : arrivee : invisible, puis descend dans un eclat blanc
                let (fa, lift, glow) = if let State::Arrival { t } = self.state { crate::arrival::player_fx(t) } else { (1.0, 0.0, 0.0) };
                if (!blink || !player.alive) && fa > 0.0 {
                    let mut prm = Params::default().flip(pflip);
                    if glow > 0.0 {
                        prm = prm.flash([1.0, 1.0, 1.0], glow).color([1.0, 1.0, 1.0, fa]);
                    }
                    if player.hurt_t < 0.12 {
                        prm = prm.flash([1.0, 1.0, 1.0], 1.0);
                    } else if player.star > 0.0 {
                        // etoile : clignote aux couleurs de l'arc-en-ciel, plus lentement a la fin
                        const RAINBOW: [[f32; 3]; 6] =
                            [[1.0, 0.2, 0.2], [1.0, 0.6, 0.1], [1.0, 1.0, 0.2], [0.2, 1.0, 0.3], [0.2, 0.6, 1.0], [0.8, 0.3, 1.0]];
                        let hz = if player.star < 1.5 { 7.0 } else { 15.0 };
                        prm = prm.flash(RAINBOW[(rt * hz) as usize % RAINBOW.len()], 0.6);
                    }
                    if !player.alive {
                        prm = prm.color([1.0, 0.75, 0.75, 1.0]);
                    }
                    // Plume de Roc : le sprite monte et redescend, l'ombre reste au sol
                    let jump_h = if player.jump > 0.0 && player.jump_dur > 0.0 {
                        ((1.0 - player.jump / player.jump_dur) * std::f32::consts::PI).sin() * 20.0
                    } else {
                        0.0
                    };
                    list.frame(&pframe, pp - Vec2::new(0.0, jump_h.round() + lift), &prm);
                }
                continue;
            }
            let i = id as usize;
            let mut p = h.prev[i].lerp(h.pos[i], alpha);
            let k = h.kind[i] as usize;
            // 1.4.1 : boss enfoui : seul le sable qu'il souleve en filant sous terre se voit
            if h.z[i] < 0.0 {
                let dust = &self.vis.dust;
                for j in 0..4 {
                    let u = (rt * 3.0 + j as f32 * 0.25).fract();
                    let q = p + Vec2::new(((j as f32 * 2.4 + rt * 7.0).sin() * 9.0).round(), (j as f32 - 1.5) * 3.0);
                    list.frame(atlas.frame(*dust, u * 0.5), q, &Params::default().scale(Vec2::splat(1.5)).color([0.95, 0.85, 0.6, 1.0 - u * 0.6]));
                }
                continue;
            }
            let windup = h.state[i] == ST_WINDUP;
            let (anim, flip) = self.vis.enemies[k].pick(h.face[i], h.z[i], windup);
            // 1.4.1 : boss separe (Blind sans sa tete)
            let anim = if w.has_split(i) { self.vis.split[k].unwrap_or(anim) } else { anim };
            let phase = (h.seed[i] & 1023) as f32 * 0.001;
            // fige pendant le gel et l'etourdissement
            let t = if h.held(i) { phase } else { wt + phase };
            let f = atlas.frame(anim, t);
            let es = self.vis.enemy_scale[k];
            let mut prm = Params::default().flip(flip);
            let fade = ((w.ticks.saturating_sub(h.born[i])) as f32 / ENEMY_FADE).min(1.0);
            if fade < 1.0 {
                prm = prm.color([1.0, 1.0, 1.0, fade]);
            }
            let hurt = h.hurt[i];
            if windup {
                // annonce d'attaque : tremble et clignote
                p.x += ((rt * 50.0 + phase * 10.0).sin()).round();
                if (rt * 12.0).fract() < 0.5 {
                    prm = prm.flash([1.0, 1.0, 1.0], 0.55);
                }
            }
            if w.rules_141 && h.cc_lock[i] > 0.0 && !h.held(i) {
                // 1.4.1 : boss immunise au controle : un reflet argente passe sur lui chaque seconde
                let u = (rt * 1.1 + phase).fract();
                if u < 0.3 {
                    prm = prm.flash([0.85, 0.93, 1.0], 0.6 * (u / 0.3 * std::f32::consts::PI).sin());
                }
            }
            if h.freeze[i] > 0.0 {
                prm = prm.flash([0.55, 0.8, 1.0], 0.55);
            } else if h.burn[i] > 0.0 && (rt * 10.0 + phase * 7.0).fract() < 0.4 {
                prm = prm.flash([1.0, 0.5, 0.15], 0.35);
            }
            if hurt < 0.1 {
                prm = prm.flash([1.0, 1.0, 1.0], 1.0 - hurt / 0.1 * 0.5);
            }
            if hurt < 0.15 {
                let u = 1.0 - hurt / 0.15;
                prm.scale = Vec2::new(prm.scale.x * (1.0 + 0.25 * u), 1.0 - 0.2 * u);
            }
            prm.scale *= es;
            let pos = p - Vec2::new(0.0, h.z[i].round());
            // rencontres (Bob-omb, Pikit voleur) : grand anneau au sol, colonne de lumiere, halo et contour
            let special = if Some(k as u16) == w.bomb_kind {
                Some([1.0, 0.45, 0.15])
            } else if Some(k as u16) == w.thief_kind {
                Some([THIEF[0], THIEF[1], THIEF[2]])
            } else {
                None
            };
            if let Some(c) = special {
                let beat = 0.5 + 0.5 * (rt * 5.0 + phase).sin();
                let r = (9.0 + 2.0 * beat) * es;
                list.set(Space::World, Blend::Add);
                for s in 0..28 {
                    let a = s as f32 / 28.0 * TAU + rt;
                    let q = p + Vec2::new(a.cos() * r, a.sin() * r * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [c[0], c[1], c[2], 0.55 + 0.4 * beat]);
                }
                let col_h = 26.0 * es;
                for s in 0..6 {
                    let wd = (6.0 - s as f32) * es;
                    list.rect(&white, (p - Vec2::new(wd * 0.5, col_h)).round(), Vec2::new(wd, col_h), [c[0], c[1], c[2], 0.035 + 0.03 * beat]);
                }
                let halo = Params { scale: prm.scale * 1.3, ..prm }.flash(c, 1.0).color([1.0, 1.0, 1.0, 0.2 + 0.25 * beat]);
                list.frame(f, pos + Vec2::new(0.0, 2.0), &halo);
                list.set(Space::World, Blend::Alpha);
                let edge = Params { flash: [c[0], c[1], c[2], 1.0], ..prm };
                for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    list.frame(f, pos + d * es, &edge);
                }
            }
            if Some(k as u16) == w.bomb_kind {
                list.set(Space::World, Blend::Add);
                // etincelles qui tournent
                for s in 0..4 {
                    let a = rt * 5.0 + s as f32 * TAU / 4.0;
                    let q = pos - Vec2::new(0.0, 12.0) + Vec2::new(a.cos() * 12.0, a.sin() * 6.0);
                    list.rect(&white, q.round(), Vec2::splat(2.0), [1.0, 0.9, 0.4, 0.9]);
                }
                list.set(Space::World, Blend::Alpha);
                // clignote en rouge comme une bombe sur le point d'exploser
                if (rt * 1.7 + phase).fract() < 0.12 {
                    if let Some(red) = self.vis.bomb_red {
                        list.frame(atlas.frame(red, 0.0), pos, &prm);
                        continue;
                    }
                }
            }
            let champion = w.is_champion(i);
            if champion {
                // champion errant : anneau violet au sol et halo
                let beat = 0.5 + 0.5 * (rt * 4.0).sin();
                let r = 15.0 + 2.0 * beat;
                for s in 0..20 {
                    let a = s as f32 / 20.0 * TAU - rt * 1.5;
                    let q = p + Vec2::new(a.cos() * r, a.sin() * r * 0.45);
                    list.rect(&white, q.round(), Vec2::splat(2.0), with_alpha(CHAMPION, 0.45 + 0.4 * beat));
                }
                list.set(Space::World, Blend::Add);
                let halo = Params { scale: prm.scale * 1.25, ..prm }.flash([0.75, 0.35, 1.0], 1.0).color([1.0, 1.0, 1.0, 0.18 + 0.2 * beat]);
                list.frame(f, pos + Vec2::new(0.0, 2.0), &halo);
                list.set(Space::World, Blend::Alpha);
            }
            if h.elite[i] {
                // contour dore (violet pour un champion) : silhouette decalee d'un pixel dans les 4 directions
                let gold = Params { flash: if champion { [0.85, 0.5, 1.0, 1.0] } else { [1.0, 0.82, 0.25, 1.0] }, ..prm };
                for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    list.frame(f, pos + d * es, &gold);
                }
            }
            if let Some((tk, tx)) = &self.vis.trinexx {
                if *tk == k {
                    let prm = Params { scale: Vec2::splat(es), ..prm.flip(false) };
                    crate::trinexx::draw(tx, &mut self.trinexx, list, atlas, &self.content.enemies[k], h.step[i], h.state[i], pos, pp, rt, &prm);
                    continue;
                }
            }
            if let Some(bv) = self.vis.bosses.iter().find(|b| b.kind == k) {
                crate::bossvis::draw(bv, &mut self.boss_parts, list, atlas, f, i, p, h.z[i].round(), h.state[i], pp, rt, &prm, w.has_split(i));
                continue;
            }
            list.frame(f, pos, &prm);
            if champion {
                // marque au-dessus de la tete : petit losange qui flotte
                let top = pos - Vec2::new(0.0, f.h as f32 * es + 6.0 + 2.0 * (rt * 3.0).sin());
                for (dy, wd) in [(-3.0, 1.0), (-2.0, 3.0), (-1.0, 5.0), (0.0, 3.0), (1.0, 1.0)] {
                    list.rect(&white, (top + Vec2::new(-wd * 0.5, dy)).round(), Vec2::new(wd, 1.0), CHAMPION);
                }
            }
            if h.stun[i] > 0.0 {
                // petites etoiles qui tournent au-dessus de la tete
                let top = pos - Vec2::new(0.0, f.h as f32 * es + 2.0);
                for s in 0..2 {
                    let a = rt * 8.0 + s as f32 * std::f32::consts::PI;
                    let q = top + Vec2::new(a.cos() * 5.0, a.sin() * 1.5);
                    list.rect(&white, q.round(), Vec2::ONE, [1.0, 1.0, 0.5, 1.0]);
                }
            }
        }

        // epee : lame + trainee
        if let Some(sw) = player.swing {
            self.draw_swing(list, atlas, &self.vis.player, &sw, pp - Vec2::new(0.0, 9.0), alpha);
        }

        // chaines du grappin (sous la tete), depuis la main de chaque joueur (allies compris)
        let hands: Vec<Vec2> = std::iter::once(pp).chain(w.others.iter().map(|h| h.player.prev.lerp(h.player.pos, alpha))).map(|q| q - Vec2::new(0.0, 8.0)).collect();
        let mut first = 0;
        let owned = self.proj_ends.iter().enumerate().flat_map(|(who, &end)| {
            let r = first.min(w.projectiles.len())..end.min(w.projectiles.len());
            first = end;
            w.projectiles[r].iter().map(move |p| (who, p))
        });
        for (who, p) in owned {
            if p.beam || !self.vis.weapons[p.weapon as usize].chain {
                continue;
            }
            let hand = hands[who.min(hands.len() - 1)];
            let pos = p.prev.lerp(p.pos, alpha);
            let d = pos - hand;
            let n = (d.length() / 5.0) as usize;
            for s in 1..n {
                let q = hand + d * (s as f32 / n as f32);
                list.rect(&white, (q - Vec2::ONE).round(), Vec2::splat(2.0), [0.35, 0.35, 0.42, 1.0]);
                list.rect(&white, (q - Vec2::ONE).round(), Vec2::ONE, [0.85, 0.85, 0.95, 1.0]);
            }
        }
        // projectiles du joueur
        for p in &w.projectiles {
            let pos = p.prev.lerp(p.pos, alpha);
            if !in_view(pos) {
                continue;
            }
            // facon retro : un projectile qui va disparaitre clignote (pas le boomerang qui revient,
            // ni les bombes et blocs qui ont leur propre clignotement)
            if matches!(p.kind, ProjKind::Straight | ProjKind::Homing | ProjKind::Tornado) && expiring(p.life - p.age, (p.life * 0.3).min(0.5)) {
                continue;
            }
            let wv = &self.vis.weapons[p.weapon as usize];
            let (anim, orient) = match (p.beam, wv.beam, wv.sprite) {
                (true, Some(b), _) => b,
                (false, _, Some(s)) => (s, wv.orient),
                _ => continue,
            };
            let mut prm = Params::default();
            if let Orient::Angle(up) = orient {
                prm = prm.rot(p.rot + if up { FRAC_PI_2 } else { 0.0 });
            }
            if let Some(tint) = wv.tint {
                prm = prm.flash(tint, 0.45);
            }
            if wv.scale != 1.0 && !p.beam {
                prm = prm.scale(Vec2::splat(wv.scale));
            }
            let f = atlas.frame(anim, wt + p.age);
            match p.kind {
                ProjKind::Lob => {
                    // bombe posee : la meche clignote de plus en plus vite
                    if p.age >= p.flight {
                        let u = ((p.age - p.flight) / p.life.max(0.01)).min(1.0);
                        if (p.age * (6.0 + u * 22.0)).fract() < 0.5 {
                            prm = prm.flash([1.0, 0.3, 0.2], 0.6);
                        }
                    }
                    list.frame(f, pos + Vec2::new(0.0, 4.0) - Vec2::new(0.0, p.z.round()), &prm);
                }
                ProjKind::Block => {
                    // le bloc apparait d'un coup puis clignote avant d'eclater
                    let pop = 1.0 + 0.6 * (1.0 - (p.age / 0.12).min(1.0));
                    prm = prm.scale(Vec2::splat(pop));
                    let u = p.age / p.life.max(0.01);
                    if u > 0.55 && (p.age * (10.0 + u * 20.0)).fract() < 0.5 {
                        prm = prm.flash([1.0, 0.9, 0.6], 0.7);
                    }
                    list.frame(f, pos, &prm);
                }
                ProjKind::Homing => {
                    list.frame(f, pos, &prm.flip(p.vel.x < 0.0));
                }
                ProjKind::Bird => {
                    // l'oiseau vole au-dessus de la ligne qu'il frappe (son ombre la suit au sol), sans pivoter
                    let mut prm = Params::default().flip(p.vel.x < 0.0);
                    if let Some(tint) = wv.tint {
                        prm = prm.flash(tint, 0.45);
                    }
                    list.frame(f, pos - Vec2::new(0.0, 10.0), &prm);
                }
                ProjKind::Tornado => {
                    // tornade : grains en spirale, plus larges en haut (cone), qui tournent
                    let def = &self.content.weapons[p.weapon as usize];
                    let t = def.tint.unwrap_or((0.85, 0.95, 1.0));
                    let r = p.radius.max(6.0);
                    let layers = 12;
                    list.set(Space::World, Blend::Add);
                    for k in 0..layers {
                        let kf = k as f32 / (layers - 1) as f32;
                        let h = kf * r * 2.2;
                        let w = r * (0.25 + 0.75 * kf);
                        for s in 0..3 {
                            let a = p.rot * (1.0 + kf) + k as f32 * 0.9 + s as f32 * TAU / 3.0;
                            let q = pos + Vec2::new(0.0, 6.0) + Vec2::new(a.cos() * w, -h + a.sin() * w * 0.3);
                            let al = 0.55 + 0.4 * a.sin().abs();
                            list.rect(&white, q.round(), Vec2::splat(3.0), [t.0, t.1, t.2, al]);
                        }
                        if k % 3 == 1 {
                            let a = p.rot * 1.3 + k as f32;
                            let q = pos + Vec2::new(0.0, 6.0) + Vec2::new(a.cos() * w * 0.6, -h);
                            list.frame(f, q.round(), &Params::default().color([t.0, t.1, t.2, 0.8]));
                        }
                    }
                    list.set(Space::World, Blend::Alpha);
                }
                _ => {
                    list.frame(f, pos, &prm);
                    if p.beam {
                        let g = wv.beam_glow;
                        list.set(Space::World, Blend::Add);
                        list.frame(f, pos, &prm.color([g[0], g[1], g[2], 0.6]));
                        list.set(Space::World, Blend::Alpha);
                    }
                }
            }
        }

        // objets en orbite (Canne de Byrna, fees) et poudre magique, autour de chaque joueur (allies compris)
        let carriers: Vec<(&[sim::upgrades::WeaponSlot], Vec2)> =
            std::iter::once((&w.weapons[..], pp)).chain(w.others.iter().map(|h| (&h.weapons[..], h.player.prev.lerp(h.player.pos, alpha)))).collect();
        for &(weapons, pp) in &carriers {
            for ws in weapons {
                self.draw_orbit(list, atlas, wt, alpha, ws, pp, false);
            }

            // poudre magique : nuage scintillant autour de Link (fanal et jarre : moitie avant)
            for ws in weapons {
                self.draw_aura(list, atlas, &white, rt, ws, pp, false);
            }
        }
        if self.opts.hits {
            self.draw_hit_zones(list, &white, w, alpha);
        }

        // tirs ennemis
        for s in &w.shots {
            let pos = s.prev.lerp(s.pos, alpha);
            if !in_view(pos) {
                continue;
            }
            // 1.4.1 : eclair : cercle qui se resserre sur l'impact, puis la foudre tombe
            if s.bolt {
                let u = (s.age / s.flight.max(0.01)).min(1.0);
                let r = s.radius * (1.6 - 0.6 * u);
                let c = [1.0, 0.95, 0.4, 0.35 + 0.5 * u];
                for j in 0..20 {
                    let a = j as f32 / 20.0 * std::f32::consts::TAU + rt;
                    list.rect(&white, (pos + Vec2::new(a.cos() * r, a.sin() * r * 0.55)).round(), Vec2::ONE, c);
                }
                if s.flight - s.age < 0.12 {
                    bolt(list, &white, pos, s.start.x as i32 ^ s.start.y as i32);
                }
                continue;
            }
            let Some(&(anim, orient)) = self.vis.shots.get(s.sprite as usize) else { continue };
            let mut prm = Params::default();
            if let Orient::Angle(up) = orient {
                prm = prm.rot(s.vel.y.atan2(s.vel.x) + if up { FRAC_PI_2 } else { 0.0 });
            }
            let f = atlas.frame(anim, wt + s.age);
            if !s.lob && expiring(s.life - s.age, (s.life * 0.3).min(0.5)) {
                continue;
            }
            if s.lob {
                // bombe du boss : clignote au sol avant d'exploser
                if s.age >= s.flight && (s.age * 14.0).fract() < 0.5 {
                    prm = prm.flash([1.0, 0.3, 0.2], 0.7);
                }
                list.frame(f, pos - Vec2::new(0.0, s.z.round()), &prm);
            } else {
                // lisibilite dans la foule : contour sombre et legere teinte qui fait le tour des couleurs en pulsant
                let t = rt * 2.5 + s.age * 4.0;
                let hue = [0.0, 2.1, 4.2].map(|o| 0.5 + 0.5 * (t + o).sin());
                let beat = 0.5 + 0.5 * (t * 2.0).sin();
                let edge = Params { flash: [0.25, 0.0, 0.05, 1.0], ..prm };
                for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    list.frame(f, pos + d, &edge);
                }
                list.frame(f, pos, &prm.flash(hue, 0.12 + 0.18 * beat));
            }
        }

        // 1.4.1 : fleau du Chevalier : chaine de la main a la boule
        if let Some(ball_anim) = w.shot_sprites.iter().position(|s| s == "shot_iron_ball").and_then(|k| self.vis.shots.get(k)).map(|v| v.0) {
            for i in 0..h.len() {
                let Some(ball) = w.flail_ball(i) else { continue };
                let hand = h.prev[i].lerp(h.pos[i], alpha) - Vec2::new(0.0, 14.0);
                let ball = ball + (h.pos[i] - h.prev[i]) * (alpha - 1.0);
                for j in 1..8 {
                    let q = hand.lerp(ball, j as f32 / 8.0);
                    list.rect(&white, q.round() - Vec2::ONE, Vec2::splat(2.0), [0.55, 0.55, 0.6, 1.0]);
                }
                list.frame(atlas.frame(ball_anim, 0.0), ball.round(), &Params::default().scale(Vec2::splat(1.5)));
            }
        }

        // barres de vie sous les mini-boss : elites, champions errants, rencontres (voleur, Bob-omb) et
        // boss de mi-parcours
        list.set(Space::World, Blend::Alpha);
        for i in 0..h.len() {
            let k = h.kind[i] as usize;
            let boss = self.content.enemies[k].boss;
            let mid_boss = boss && w.final_uid != Some(h.uid[i]);
            let thief = Some(h.kind[i]) == w.thief_kind;
            let bomb = Some(h.kind[i]) == w.bomb_kind;
            if !(h.elite[i] || mid_boss || thief || bomb) || h.hp[i] <= 0.0 {
                continue;
            }
            let p = h.prev[i].lerp(h.pos[i], alpha);
            if !in_view(p) {
                continue;
            }
            let frac = (h.hp[i] / h.max_hp[i].max(1.0)).clamp(0.0, 1.0);
            let es = self.vis.enemy_scale[k];
            let bw = if boss { 44.0 } else { (18.0 * es).max(20.0) };
            let at = Vec2::new((p.x - bw * 0.5).round(), (p.y + 4.0 + 2.0 * es).round());
            let edge = if w.is_champion(i) {
                CHAMPION
            } else if thief {
                THIEF
            } else if bomb {
                rgb(255, 150, 80)
            } else if boss {
                rgb(255, 110, 110)
            } else {
                GOLD
            };
            list.rect(&white, at - Vec2::ONE, Vec2::new(bw + 2.0, 5.0), with_alpha(edge, 0.85));
            list.rect(&white, at, Vec2::new(bw, 3.0), [0.12, 0.02, 0.04, 1.0]);
            list.rect(&white, at, Vec2::new((bw * frac).round().max(1.0), 3.0), rgb(230, 40, 50));
            list.rect(&white, at, Vec2::new((bw * frac).round().max(1.0), 1.0), rgb(255, 140, 140));
        }

        // jauges sous Link
        // arrivee : la barre de vie vient avec le heros
        if !matches!(self.state, State::Arrival { t } if crate::arrival::player_fx(t).0 <= 0.0) {
            self.hud.draw_under_player(list, w, &self.vis, pp);
        }

        // petits nuages de poussiere en marchant
        if player.moving && !player.dashing() && player.alive {
            self.dust_t -= self.frame_dt;
            if self.dust_t <= 0.0 {
                self.dust_t = 0.3;
                self.juice.anim_ex(self.vis.dust, pp + Vec2::new(0.0, 1.0), 0.22, 0.0, 1.0, [1.0, 1.0, 1.0, 0.45], false);
            }
        }
        // nouvelles images remanentes pendant le dash
        if player.dashing() {
            self.ghost_t -= self.frame_dt;
            if self.ghost_t <= 0.0 {
                self.ghost_t = 0.025;
                self.juice.ghost(pframe, pp, pflip, 0.22, [0.45, 0.75, 1.0, 1.0]);
            }
        }
    }

    /// Fleche d'indication (sprite de la police d'A Link to the Past) au bord de l'ecran, tournee d'un
    /// quart de tour vers la direction dominante (pixels nets), teintee, qui avance et recule un peu.
    #[allow(clippy::too_many_arguments)]
    fn edge_arrow(&self, ctx: &Ctx, list: &mut DrawList, over: &[(Vec2, Vec2)], c: Vec2, d: Vec2, color: Color, blink: bool) {
        let card = if d.x.abs() >= d.y.abs() { Vec2::new(d.x.signum(), 0.0) } else { Vec2::new(0.0, d.y.signum()) };
        let rot = card.y.atan2(card.x);
        let push = (3.0 * (ctx.real_time as f32 * 5.0).sin().abs()).round();
        let at = (c + card * push).round();
        let a = if blink && (ctx.real_time * 3.0).fract() >= 0.65 { 0.65 } else { 1.0 };
        let a = a * Self::ui_veil(over, at);
        let pr = Params { rot, ..Default::default() };
        // contour sombre puis fleche agrandie et teintee : visible sur tous les decors
        for o in [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0)] {
            list.frame(ctx.atlas.frame(self.vis.ui_arrow, 0.0), at + o * 2.0, &pr.scale(Vec2::splat(2.0)).color([0.0, 0.0, 0.0, 0.7 * a]));
        }
        list.frame(ctx.atlas.frame(self.vis.ui_arrow, 0.0), at, &pr.scale(Vec2::splat(2.0)).color(with_alpha(color, a)));
    }

    /// Point du monde -> pixels d'interface (camera au centre, zoom compris).
    pub(crate) fn to_ui(&self, p: Vec2, cam: Vec2, view: Vec2) -> Vec2 {
        (p - cam) * self.view_zoom + view * 0.5
    }

    /// Zoom en partie : la touche Zoom (E / R, Options > Commandes) rapproche, Q / L eloigne, la loupe
    /// tactile passe au niveau suivant (en boucle), la molette rapproche ou eloigne ; la vue glisse vers
    /// le niveau choisi (garde dans les reglages).
    fn update_zoom(&mut self, ctx: &mut Ctx, dt: f32) {
        let n = ZOOMS.len() as u8;
        let tap = std::mem::take(&mut self.touch.zoom);
        let mut level = self.settings.zoom.min(n - 1);
        if matches!(self.state, State::Playing) {
            if tap {
                level = (level + 1) % n;
            }
            if ctx.input.action_pressed(&self.bindings, "zoom") {
                level = (level + 1).min(n - 1);
            }
            if ctx.input.action_pressed(&self.bindings, "zoom_out") {
                level = level.saturating_sub(1);
            }
            // le glisser tactile emule aussi la molette (menus) : seule la vraie molette zoome
            if ctx.input.last_device == Device::Mouse {
                self.zoom_wheel += ctx.input.wheel();
                if self.zoom_wheel.abs() >= 1.0 {
                    level = if self.zoom_wheel > 0.0 { (level + 1).min(n - 1) } else { level.saturating_sub(1) };
                    self.zoom_wheel = 0.0;
                }
            }
        } else {
            self.zoom_wheel = 0.0;
        }
        if level != self.settings.zoom {
            self.settings.zoom = level;
            self.settings.save(&ctx.root);
        }
        let target = ZOOMS[level as usize];
        self.zoom += (target - self.zoom) * (1.0 - (-dt * 10.0).exp());
        let tile = 16.0 * ctx.scale as f32;
        self.view_zoom = (self.zoom * tile).round() / tile;
    }

    /// Point du bord de l'ecran vers une cible hors champ (None si elle est visible). Les fleches passent
    /// par-dessus l'interface, en transparence (`ui_veil`).
    fn edge_point(view: Vec2, ui: Vec2) -> Option<(Vec2, Vec2)> {
        if ui.x >= 0.0 && ui.y >= 0.0 && ui.x <= view.x && ui.y <= view.y {
            return None;
        }
        let m = 22.0;
        let c = Vec2::new(ui.x.clamp(m, view.x - m), ui.y.clamp(m, view.y - m));
        Some((c, (ui - c).normalize_or_zero()))
    }

    /// Rectangles (min, max) des elements d'interface dessines depuis l'instance `from` (HUD).
    fn ui_rects(list: &DrawList, from: usize) -> Vec<(Vec2, Vec2)> {
        list.instances[from..]
            .iter()
            .filter(|i| i.color[3] >= 0.25)
            .map(|i| {
                let size = Vec2::new(i.uv[2] * i.scale[0], i.uv[3] * i.scale[1]).abs();
                let min = Vec2::from(i.pos) - Vec2::from(i.pivot) * Vec2::from(i.scale).abs();
                (min, min + size)
            })
            .filter(|(a, b)| b.x > a.x && b.y > a.y)
            .collect()
    }

    /// Opacite d'une fleche centree en `c` : transparente quand elle passe sur un element d'interface.
    fn ui_veil(over: &[(Vec2, Vec2)], c: Vec2) -> f32 {
        let (lo, hi) = (c - Vec2::splat(9.0), c + Vec2::splat(9.0));
        if over.iter().any(|(a, b)| lo.x < b.x && hi.x > a.x && lo.y < b.y && hi.y > a.y) {
            0.35
        } else {
            1.0
        }
    }

    /// Fleche vers la porte de sortie quand elle est hors champ.
    fn draw_portal_arrow(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let Some(at) = self.world.portal else { return };
        let Some((c, d)) = Self::edge_point(ctx.view, self.to_ui(at, cam, ctx.view)) else { return };
        let white = self.vis.white;
        let v = Self::ui_veil(over, c);
        list.set(Space::Ui, Blend::Alpha);
        let pulse = 0.7 + 0.3 * (ctx.real_time as f32 * 5.0).sin();
        list.rect(&white, (c - Vec2::splat(4.0)).round(), Vec2::splat(8.0), [0.55, 1.0, 0.6, 0.8 * pulse * v]);
        for s in 0..5 {
            let q = c + d * (8.0 + s as f32);
            let ww = (5 - s) as f32;
            list.rect(&white, (q - Vec2::splat(ww * 0.5)).round(), Vec2::splat(ww), [0.75, 1.0, 0.75, 0.95 * v]);
        }
    }

    /// Fleches au bord de l'ecran vers ce qui est hors champ : champion, Pikit voleur, Bob-omb, coffres.
    fn draw_chest_markers(&self, ctx: &Ctx, list: &mut DrawList, cam: Vec2, over: &[(Vec2, Vec2)]) {
        let view = ctx.view;
        let pk = &self.world.pickups;
        list.set(Space::Ui, Blend::Alpha);
        let h = &self.world.horde;
        let font = ctx.atlas.font("main");
        let blink = (ctx.real_time * 3.0).fract() < 0.65;
        if let (Some(e), Some(cp)) = (self.world.encounter.as_ref(), self.world.champion_pos()) {
            let ui = self.to_ui(cp, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, CHAMPION, true),
                None if !e.engaged => {
                    let s = format!("{}s", e.t.ceil() as i32);
                    crate::hud::text(list, font, &s, ui + Vec2::new(0.0, 6.0), 1.0, with_alpha(CHAMPION, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
                None => {}
            }
        }
        if let (Some(th), Some(tp)) = (self.world.thief.as_ref(), self.world.thief_pos()) {
            let ui = self.to_ui(tp, cam, view);
            match Self::edge_point(view, ui) {
                Some((c, d)) => self.edge_arrow(ctx, list, over, c, d, THIEF, true),
                None => {
                    let s = match th.stolen {
                        0 => format!("{}s", th.t.ceil() as i32),
                        n => format!("{}s  -{n}", th.t.ceil() as i32),
                    };
                    crate::hud::text(list, font, &s, ui + Vec2::new(0.0, 8.0), 1.0, with_alpha(THIEF, if blink { 1.0 } else { 0.7 }), engine::draw::Align::Center);
                }
            }
        }
        if let Some(bk) = self.world.bomb_kind {
            for i in 0..h.len() {
                if h.kind[i] == bk {
                    if let Some((c, d)) = Self::edge_point(view, self.to_ui(h.pos[i], cam, view)) {
                        self.edge_arrow(ctx, list, over, c, d, rgb(255, 140, 90), true);
                    }
                }
            }
        }
        for i in 0..pk.len() {
            if pk.kind[i].is_chest() {
                if let Some((c, d)) = Self::edge_point(view, self.to_ui(pk.pos[i], cam, view)) {
                    self.edge_arrow(ctx, list, over, c, d, GOLD, false);
                }
            }
        }
    }

    /// Resurrection (fee, ou allie en coop) : voile sombre, la fee (ou un coeur) tourne au centre
    /// dans un halo et des rayons, etincelles qui montent, texte en grand. `t` : 0 -> `REVIVE_FX`.
    fn draw_revive(&self, ctx: &Ctx, list: &mut DrawList, t: f32, fairy: bool, msg: &str) {
        use crate::fortune::{disc, h, rays, ring};
        let view = ctx.view;
        let white = &self.vis.white;
        let c = (view * 0.5 - Vec2::new(0.0, 16.0)).round();
        let col = if fairy { rgb(255, 170, 230) } else { rgb(150, 240, 150) };
        // entree et sortie en fondu
        let a = (t / 0.2).min(1.0) * ((REVIVE_FX - t) / 0.35).clamp(0.0, 1.0);
        list.set(Space::Ui, Blend::Alpha);
        list.rect(white, Vec2::ZERO, view, [0.06, 0.02, 0.1, 0.6 * a]);
        list.set(Space::Ui, Blend::Add);
        let pulse = 0.5 + 0.5 * (t * 9.0).sin();
        for (r, al) in [(70.0, 0.1), (48.0, 0.16), (30.0, 0.26)] {
            disc(list, &self.vis, c, r * (0.9 + 0.1 * pulse), with_alpha(col, al * a));
        }
        rays(list, &self.vis, c, 36.0, 60.0 + 90.0 * (t / 0.6).min(1.0), t * 0.9, 16, with_alpha(col, 0.55 * a));
        // ondes qui partent du centre, une toutes les 0,5 s
        for k in 0..4 {
            let q = (t - k as f32 * 0.5) / 0.9;
            if (0.0..1.0).contains(&q) {
                ring(list, &self.vis, c, 10.0 + 170.0 * q, with_alpha(col, 0.7 * (1.0 - q) * a));
            }
        }
        // etincelles qui montent sur tout l'ecran
        for i in 0..60u32 {
            let x = h(i) * view.x;
            let sp = 40.0 + 80.0 * h(i + 99);
            let y = view.y - ((t * sp + h(i + 7) * view.y) % (view.y + 20.0));
            let tw = 0.5 + 0.5 * (t * 8.0 + i as f32).sin();
            list.rect(white, Vec2::new(x, y).round(), Vec2::splat(2.0), with_alpha(col, 0.8 * tw * a));
        }
        list.set(Space::Ui, Blend::Alpha);
        // la fee tourne autour du centre en laissant une trainee ; un coeur qui bat pour un allie
        let rt = ctx.real_time as f32;
        if fairy {
            let f = ctx.atlas.frame(self.vis.specials[1], rt);
            let at = |dt: f32| {
                let ang = (t - dt) * 4.0;
                c + Vec2::new(ang.cos() * 44.0, ang.sin() * 16.0)
            };
            list.set(Space::Ui, Blend::Add);
            for j in 1..16 {
                list.rect(white, at(j as f32 * 0.03).round(), Vec2::splat(3.0), with_alpha(col, a * (1.0 - j as f32 / 16.0)));
            }
            list.set(Space::Ui, Blend::Alpha);
            list.frame(f, at(0.0).round(), &Params::default().scale(Vec2::splat(3.0)).color([1.0, 1.0, 1.0, a]));
        } else {
            let f = ctx.atlas.frame(self.vis.heart_small, 0.0);
            let s = if pulse > 0.7 { 6.0 } else { 5.0 };
            list.frame(f, c, &Params::default().scale(Vec2::splat(s)).color([1.0, 1.0, 1.0, a]));
        }
        let main = ctx.atlas.font("main");
        let size = crate::hud::title_scale(main, msg, view.x, 3.0);
        crate::hud::text(list, main, msg, Vec2::new(view.x * 0.5, c.y + 56.0), size, with_alpha(col, a), engine::draw::Align::Center);
    }

    fn draw_overlays(&self, ctx: &Ctx, list: &mut DrawList) {
        let view = ctx.view;
        let white = &self.vis.white;
        list.set(Space::Ui, Blend::Alpha);
        if let Some((t, fairy, msg)) = &self.revive_fx {
            self.draw_revive(ctx, list, *t, *fairy, msg);
            list.set(Space::Ui, Blend::Alpha);
        }
        let (c, t, d) = self.juice.flash;
        if t > 0.0 {
            list.rect(white, Vec2::ZERO, view, with_alpha(c, t / d));
        }
        let lang = &self.lang;
        match &self.state {
            State::Title { .. } | State::About { .. } | State::Changelog { .. } => {}
            State::GanonDeath { t, pos } => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let at = self.to_ui(*pos - Vec2::new(0.0, 16.0), cam, ctx.view);
                ending::draw_death(list, ctx, lang, &self.vis.white, at, *t);
            }
            State::Credits { .. } | State::Offering { .. } => {}
            State::Arrival { t } => {
                let cam = self.cam.unwrap_or(self.world.player.pos);
                let at = self.to_ui(self.world.player.pos, cam, ctx.view);
                let ch = self.content.characters.get(&self.opts.character);
                let weapon = ch.map(|d| lang.get(&format!("weapon.{}.name", d.weapon)).to_string()).unwrap_or_default();
                let weapon_icon = ch.and_then(|d| self.content.weapon_index(&d.weapon)).and_then(|i| ctx.atlas.find(&self.content.weapons[i as usize].icon, "0"));
                let v = crate::arrival::View {
                    t: *t,
                    at,
                    zoom: self.view_zoom,
                    stage: &stages::stage_name(lang, &self.world.map_id),
                    hero: &chars::name(lang, &self.opts.character),
                    weapon: &weapon,
                    weapon_icon,
                };
                crate::arrival::draw(list, ctx, &self.vis.white, &v);
            }
            State::Chance { t, sel } => {
                if let (Some(roll), Some((seal, draw))) = (&self.chance_roll, self.chance()) {
                    let v = crate::chance_roll::View {
                        lang,
                        icon: ctx.atlas.find(&seal.icon, "0"),
                        rupee: Some(self.vis.icon_rupees),
                        good: &seal.good,
                        bad: &seal.bad,
                        draw,
                        roll,
                        rupees: self.profile.rupees,
                        t: *t,
                        sel: *sel,
                    };
                    crate::chance_roll::draw(list, ctx, &self.vis.white, &v);
                }
            }
            State::Fairy { talk, page, t, ask } => {
                let white = self.vis.white;
                fairy_tip::draw(list, ctx, lang, *talk, &self.fairy_fill(ctx), &white, *page, *t, *ask);
            }
            State::Paused { sel } => menus::draw_pause(list, ctx, &self.vis, lang, *sel, &self.world, &self.profile.evolutions, self.fallback, &self.active_relics()),
            State::QuitAsk { item, sel } => menus::draw_quit_ask(list, ctx, &self.vis, lang, *item, *sel),
            State::Options { sel, .. } => menus::draw_options(list, ctx, &self.vis, lang, *sel, &self.opt_values(ctx)),
            State::LevelUp { offers, sel, t } => menus::draw_levelup(list, ctx, &self.world, &self.vis, lang, offers, *sel, *t),
            State::Chest { reward, big, t } => menus::draw_chest(list, ctx, &self.world, &self.vis, lang, reward, *big, *t),
            State::EvoChoice { options, sel, t, .. } => menus::draw_evo_choice(list, ctx, &self.world, &self.vis, lang, options, *sel, *t),
            State::Unlocks { items, t, .. } => menus::draw_unlocks(list, ctx, &self.content, &self.vis, lang, items, *t),
            State::Reward { offers, sel, t } => {
                let infos: Vec<_> = offers.iter().map(|&o| reward::info(&self.world, &self.vis, &ctx.atlas, lang, &self.meta, o)).collect();
                // chaque genre de butin a sa couleur : benediction (bleu ciel), special (orange) ; la
                // relique a deja son or (gardee apres la partie)
                let themes: Vec<_> = offers
                    .iter()
                    .map(|o| match o {
                        reward::Reward::Blessing(..) => rgb(120, 200, 255),
                        reward::Reward::Boost { .. } => rgb(255, 150, 60),
                        reward::Reward::Relic(_) => CHAMPION,
                    })
                    .collect();
                menus::draw_cards_themed(list, ctx, &self.vis, lang, (lang.get("ui.reward.title"), lang.get("ui.reward.sub"), CHAMPION), &infos, *sel, *t, CHAMPION, &themes);
            }
            State::Fortune { phase, sel, t } => self.draw_fortune(ctx, list, phase, *sel, *t),
            State::Witch { sel, t } => self.draw_witch(ctx, list, *sel, *t),
            State::Merchant { sel, t, warn } => self.draw_merchant(ctx, list, *sel, *t, *warn),
            State::Swap { t, old, new, .. } => self.draw_swap(ctx, list, *t, *old, *new),
            State::Dying(t) => {
                let a = (t / 1.8).min(1.0) * 0.55;
                list.rect(white, Vec2::ZERO, view, [0.25, 0.0, 0.0, a]);
            }
            State::ChanceReveal { t } => {
                if let Some((s, got)) = self.chance() {
                    daily_intro::draw_chance(list, ctx, lang, s, got, *t);
                }
            }
            State::DailyIntro { t, sel, .. } => {
                if let Some(d) = &self.daily {
                    daily_intro::draw(list, ctx, lang, &self.content, &self.meta, &d.rules, &self.opts.character, &self.world.map_id, *t, *sel);
                }
            }
            State::Dead { t, sel } => menus::draw_dead(list, ctx, &self.world, &self.vis, lang, *t, *sel, self.last_score, self.last_parts.as_ref(), self.last_banked),
            State::Victory { t, .. } if *t < 0.0 => {
                if let Some(id) = &self.caught {
                    chars::draw_capture(list, ctx, lang, &self.content, id, *t + chars::CAPTURE_LEN);
                }
            }
            State::Victory { t, sel } => {
                let items = stages::victory_items(self.next_stage().is_some());
                let mut notes = Vec::new();
                if let Some(id) = &self.last_unlocked {
                    notes.push(lang.get("ui.new_stage").replace("{s}", &crate::hud::hl_new(&stages::stage_name(lang, id))));
                }
                // une ligne par sorte de deblocage : la liste reste courte meme apres une grosse partie
                let relics: Vec<String> = self.last_relics.iter().map(|id| crate::hud::hl(lang.get(&format!("relic.{id}.name")))).collect();
                if !relics.is_empty() {
                    let key = if relics.len() > 1 { "ui.relics_found" } else { "ui.relic_found" };
                    notes.push(lang.get(key).replace("{s}", &relics.join(", ")));
                }
                let mut new_chars: Vec<String> = self.last_chars.iter().take(5).map(|id| crate::hud::hl_new(&chars::name(lang, id))).collect();
                if self.last_chars.len() > 5 {
                    new_chars.push(format!("+{}", self.last_chars.len() - 5));
                }
                if !new_chars.is_empty() {
                    let key = if new_chars.len() > 1 { "ui.new_characters" } else { "ui.new_character" };
                    notes.push(lang.get(key).replace("{s}", &new_chars.join(", ")));
                }
                stages::draw_victory(list, ctx, &self.world, lang, *t, *sel, &items, self.last_banked, self.last_score, self.last_parts.as_ref(), &notes);
            }
            State::CharSelect { .. }
            | State::SkinBuy { .. }
            | State::StageSelect { .. }
            | State::Shop { .. }
            | State::Prep { .. }
            | State::Records { .. }
            | State::Players { .. }
            | State::NameEntry { .. }
            | State::Avatars { .. }
            | State::Gallery { .. }
            | State::Coop { .. }
            | State::Lobby { .. }
            | State::Scores { .. } => {}
            State::Controls { .. } => self.draw_hub(ctx, list),
            State::Playing => {
                match (&self.watch, &self.watch_back) {
                    (Some(w), Some(b)) => crate::replayui::draw(list, ctx, lang, white, w, &b.name),
                    _ => self.touch.draw(list, ctx, lang, self.world.player.auto_attack, false),
                }
                let p = &self.world.player;
                if p.alive && p.hp < p.max_hp * 0.3 {
                    let beat = 0.5 + 0.5 * (ctx.real_time as f32 * 6.0).sin();
                    let a = 0.16 + 0.14 * beat;
                    for k in 0..6 {
                        let th = 3.0;
                        let o = k as f32 * th;
                        let c = [0.85, 0.05, 0.05, a * (1.0 - k as f32 / 6.0)];
                        list.rect(white, Vec2::new(o, o), Vec2::new(view.x - 2.0 * o, th), c);
                        list.rect(white, Vec2::new(o, view.y - o - th), Vec2::new(view.x - 2.0 * o, th), c);
                        list.rect(white, Vec2::new(o, o + th), Vec2::new(th, view.y - 2.0 * o - 2.0 * th), c);
                        list.rect(white, Vec2::new(view.x - o - th, o + th), Vec2::new(th, view.y - 2.0 * o - 2.0 * th), c);
                    }
                }
            }
        }
        if self.debug {
            let fr = ctx.atlas.font("main");
            let s = &ctx.stats;
            let w = &self.world;
            let lines = [
                format!("{:.0} ips  image {:.2} ms", s.fps, s.frame_ms),
                format!("sim {:.2} ms  dessin {:.2} ms  rendu {:.2} ms", s.tick_ms, s.draw_ms, s.render_ms),
                format!("ennemis {}  objets {}  sprites {}", w.horde.len(), w.pickups.len(), s.instances),
                format!("projectiles {}  zones {}  tirs {}", w.projectiles.len(), w.zones.len(), w.shots.len()),
                format!("ralentis {} accordes, {} refuses", self.director.stats.0, self.director.stats.1),
                format!("x{}  vue {}x{}  {}", ctx.scale, view.x as u32, view.y as u32, if ctx.vsync { "synchro" } else { "libre" }),
                ctx.gpu.clone(),
            ];
            let y0 = view.y - 14.0 * lines.len() as f32 - 30.0;
            list.rect(white, Vec2::new(view.x - 260.0, y0 - 3.0), Vec2::new(256.0, 14.0 * lines.len() as f32 + 4.0), [0.0, 0.0, 0.0, 0.55]);
            for (k, l) in lines.iter().enumerate() {
                list.text(fr, l, Vec2::new(view.x - 256.0, y0 + k as f32 * 14.0), rgb(200, 255, 200), engine::draw::Align::Left);
            }
        }
    }
}

impl Game {
    /// Curseur de la souris : l'Epee de legende, pointe en haut a gauche (point actif). Cache quand on
    /// joue au clavier ou a la manette.
    fn draw_cursor(&self, ctx: &Ctx, list: &mut DrawList) {
        let i = &ctx.input;
        if i.last_device != Device::Mouse || !i.mouse_inside || !i.focused || self.hide_cursor {
            return;
        }
        let m = ctx.mouse_ui().round();
        list.set(Space::Ui, Blend::Alpha);
        let t = ctx.real_time as f32;
        let f = ctx.atlas.frame(self.vis.cursor, t);
        // ombre puis epee
        list.frame(f, m + Vec2::new(1.0, 1.0), &Params::default().color([0.0, 0.0, 0.0, 0.45]));
        list.frame(f, m, &Params::default());
    }

    /// Champion vaincu : colonne de lumiere sur le cadavre, etincelles qui tournent en montant, anneau qui
    /// se resserre (meme hors champ : rien a l'ecran ne la montre alors).
    fn draw_reward_fx(&self, list: &mut DrawList) {
        let Some((pos, t, _)) = self.reward_fx else { return };
        let white = &self.vis.white;
        let u = (t / REWARD_FX).clamp(0.0, 1.0);
        // monte vite, tient, puis s'efface juste avant le menu
        let a = (u / 0.15).min(1.0) * (1.0 - ((u - 0.75) / 0.25).clamp(0.0, 1.0));
        list.set(Space::World, Blend::Add);
        let h = 120.0 * (u / 0.25).min(1.0);
        for (w, k) in [(18.0f32, 0.18), (10.0, 0.3), (4.0, 0.6)] {
            list.rect(white, (pos - Vec2::new(w * 0.5, h)).round(), Vec2::new(w, h), with_alpha(CHAMPION, k * a));
        }
        // anneau qui se resserre sur le cadavre
        let r = 48.0 * (1.0 - u) + 6.0;
        for s in 0..16 {
            let ang = s as f32 / 16.0 * std::f32::consts::TAU + t * 2.0;
            let q = pos + Vec2::new(ang.cos() * r, ang.sin() * r * 0.5);
            list.rect(white, (q - Vec2::splat(1.5)).round(), Vec2::splat(3.0), with_alpha(CHAMPION, 0.8 * a));
        }
        // etincelles en spirale qui montent le long de la colonne
        for s in 0..8 {
            let k = s as f32 / 8.0;
            let v = (u * 1.6 + k).fract();
            let ang = k * std::f32::consts::TAU + t * 6.0;
            let q = pos + Vec2::new(ang.cos() * (14.0 - 8.0 * v), -v * 90.0 + ang.sin() * 4.0);
            list.rect(white, (q - Vec2::splat(1.5)).round(), Vec2::splat(3.0), with_alpha(WHITE, 0.95 * a * (1.0 - v)));
            list.rect(white, (q - Vec2::splat(3.0)).round(), Vec2::splat(6.0), with_alpha(CHAMPION, 0.35 * a * (1.0 - v)));
        }
        list.set(Space::World, Blend::Alpha);
    }

    fn draw_scene(&mut self, ctx: &Ctx, alpha: f32, list: &mut DrawList) -> Frame {
        if let State::Offering { tier, t, before, price, .. } = self.state {
            let title = self.meta.titles.get(tier as usize + 2).map(|x| self.lang.get(&format!("title.{}", x.id)).to_string()).unwrap_or_default();
            let name = shop::titled_name(tier + 3, &self.profile.name);
            offering::draw(list, ctx, &self.lang, &self.vis.white, &name, &title, tier, t, before, price);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if let (State::Credits { t, scroll, wait }, Some((c, roster))) = (&self.state, &self.credits) {
            let done = *wait > 1.5;
            ending::draw_credits(list, ctx, &self.lang, &self.content, roster, &self.vis.white, c, *t, *scroll, done);
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        if self.state.in_title() {
            // dernier stage (Ganon) gagne par ce joueur : logo illumine
            let last = self.stage_ids.last().and_then(|id| self.profile.stages.get(id));
            self.title_vis.champion = last.is_some_and(|r| r.wins > 0) || self.opts.menu.as_deref() == Some("champion");
            let white = self.vis.white;
            match &self.state {
                State::Changelog { scroll } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    crate::changelog::draw(list, ctx, &self.lang, &white, *scroll, self.menu_t);
                }
                State::About { sel, toast } => {
                    title::draw_about(list, ctx, &self.title_vis, &self.lang, &white, &self.links, *sel, self.menu_t, *toast)
                }
                State::Title { sel } => {
                    let items = self.title_items();
                    let locked: &[TitleItem] = if self.daily_open() { &[] } else { &[TitleItem::Daily] };
                    let (rows, msg) = self.title_panel_rows();
                    let labels = [self.lang.get("ui.title_tab_daily"), self.lang.get("ui.title_tab_records")];
                    let age = (ctx.real_time - self.panel_anim.1) as f32;
                    let pv = title::PanelView { tab: self.title_panel, open: !self.settings.title_panel_closed, labels, rows: &rows, msg: &msg, age };
                    title::draw_title(list, ctx, &self.title_vis, &self.lang, &white, &items, *sel, self.profile.avatar, self.menu_t, locked, Some(&pv));
                    if self.title_note.1 > 0.0 {
                        title::draw_note(list, ctx, &white, &self.title_note.0, self.title_note.1);
                    }
                    if let Some((p, t0)) = &self.daily_party {
                        let l = &self.lang;
                        let line = match p.podium {
                            Some(r @ 1..=3) => l.get(&format!("ui.daily_party_{r}")),
                            _ => l.get("ui.daily_party_thanks"),
                        };
                        let hint = l.get("ui.daily_party_hint");
                        crate::dailyparty::draw(list, ctx, self.vis.icon_rupees, self.vis.shadow, p, [l.get("ui.daily_party_title"), line, hint], (ctx.real_time - t0) as f32);
                    }
                    if let Some((v, _)) = &self.build_view {
                        crate::buildview::draw(list, ctx, &self.lang, &self.content, &self.meta, &white, v, self.menu_t);
                        if self.hub_toast.1 > 0.0 {
                            crate::buildview::draw_note(list, ctx, &white, v, &self.hub_toast.0);
                        }
                    }
                }
                State::Fairy { talk, page, t, ask } => {
                    // decor seul : le menu revient a la fin
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    fairy_tip::draw(list, ctx, &self.lang, *talk, &self.fairy_fill(ctx), &white, *page, *t, *ask);
                }
                State::Shop { .. } | State::Prep { .. } | State::Records { .. } | State::Controls { .. } | State::Scores { .. } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_hub(ctx, list);
                    if let (State::Scores { .. }, Some((v, _))) = (&self.state, &self.build_view) {
                        crate::buildview::draw(list, ctx, &self.lang, &self.content, &self.meta, &white, v, self.menu_t);
                        if self.hub_toast.1 > 0.0 {
                            crate::buildview::draw_note(list, ctx, &white, v, &self.hub_toast.0);
                        }
                    }
                }
                State::Players { sel, armed } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let views: Vec<Option<players::SlotView>> = (0..profiles::SLOTS)
                        .map(|k| {
                            if k == self.profile.slot {
                                Some(players::SlotView::of(&self.profile))
                            } else {
                                self.slots.get(k).and_then(|s| s.as_ref()).map(players::SlotView::of)
                            }
                        })
                        .collect();
                    let toast = if self.hub_toast.1 > 0.0 { self.hub_toast.0.as_str() } else { "" };
                    players::draw(list, ctx, &self.lang, &views, self.profile.slot, *sel, *armed, self.stage_ids.len(), toast, self.menu_t);
                }
                State::Gallery { .. } => {
                    if let Some(room) = &self.gallery {
                        let left = self.content.characters.get("link").is_some_and(|d| d.side_faces_left);
                        gallery::draw(list, ctx, room, &self.content, &self.meta, &self.vis, &self.profile, &self.lang, left, self.menu_t);
                    }
                    // tactile : joystick, Esquive et Retour (1.3.1 : on restait bloque dans la galerie)
                    if self.beast.is_none() && self.card.is_none() {
                        self.touch.draw(list, ctx, &self.lang, false, true);
                    }
                    if let Some((k, t0)) = self.beast {
                        self.draw_beast(ctx, list, k, (ctx.real_time - t0) as f32);
                    }
                    if let Some((ct, k, t0)) = self.card {
                        self.draw_card(ctx, list, ct, k, (ctx.real_time - t0) as f32);
                    }
                }
                State::Coop { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_coop_menu(ctx, list, *sel);
                }
                State::Lobby { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_lobby(ctx, list, *sel);
                }
                State::Avatars { sel, .. } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    players::draw_avatars(list, ctx, &self.lang, &self.profile.name, *sel, self.menu_t);
                }
                State::NameEntry { purpose, text, sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let (key, avatar) = match purpose {
                        NamePurpose::Create(k) => ("ui.name_new", self.free_avatar(*k)),
                        NamePurpose::Rename => ("ui.name_rename", self.profile.avatar),
                        NamePurpose::Setup => ("ui.name_setup", self.profile.avatar),
                        NamePurpose::Room => ("ui.coop.code", self.profile.avatar),
                        NamePurpose::Link => ("ui.cloud.code", self.profile.avatar),
                        NamePurpose::Search(_) => ("ui.search", self.profile.avatar),
                    };
                    let pad = ctx.input.last_device == Device::Gamepad;
                    let hint = match (purpose, pad) {
                        (NamePurpose::Setup, false) => "ui.name_hint_setup",
                        (NamePurpose::Setup, true) => "ui.name_hint_setup_pad",
                        (NamePurpose::Room, false) => "ui.coop.code_hint",
                        (NamePurpose::Room, true) => "ui.coop.code_hint_pad",
                        (NamePurpose::Link, false) => "ui.cloud.code_hint",
                        (NamePurpose::Link, true) => "ui.coop.code_hint_pad",
                        (NamePurpose::Search(_), _) if self.hub_toast.1 > 0.0 => "ui.search_none",
                        (NamePurpose::Search(_), false) => "ui.search_hint",
                        (_, false) => "ui.name_hint",
                        (_, true) => "ui.name_hint_pad",
                    };
                    players::draw_name(
                        list,
                        ctx,
                        &self.lang,
                        (self.lang.get(key), hint),
                        text,
                        (*sel, code_len(purpose).unwrap_or(players::MAX_LEN)),
                        Some(avatar),
                        self.menu_t,
                    );
                }
                State::CharSelect { page, sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let ids = chars::visible(&self.content, &self.lang, *page, &self.char_query);
                    let browse = self.skin_browse.as_ref().filter(|b| ids.get(*sel) == Some(&b.0)).map(|b| b.1);
                    chars::draw_select(
                        list,
                        ctx,
                        &self.lang,
                        &self.content,
                        &self.meta,
                        &self.profile,
                        (*page, *sel, self.char_top, self.char_lock),
                        (self.menu_t, self.menu_t - self.char_turn.2),
                        browse,
                        &self.char_query,
                        self.tab_keys(ctx),
                    );
                }
                State::SkinBuy { page, sel, skin, ans } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    chars::draw_select(
                        list,
                        ctx,
                        &self.lang,
                        &self.content,
                        &self.meta,
                        &self.profile,
                        (*page, *sel, self.char_top, true),
                        (self.menu_t, self.menu_t - self.char_turn.2),
                        Some(*skin),
                        &self.char_query,
                        self.tab_keys(ctx),
                    );
                    let ids = chars::visible(&self.content, &self.lang, *page, &self.char_query);
                    let q = fairy_tip::question(ctx, &self.skin_question(&ids[*sel], *skin));
                    q.draw(list, ctx, &white, [self.lang.get("ui.skin_no"), self.lang.get("ui.skin_yes")], *ans);
                }
                State::StageSelect { sel } => {
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    let bosses = self.world_bosses(&ctx.atlas);
                    stages::draw_select(list, ctx, &self.lang, &self.content, &self.profile, &self.stage_ids, &bosses, *sel, self.menu_t);
                }
                _ => {
                    // options ouvertes depuis le titre : le decor reste visible dessous
                    title::draw_backdrop(list, ctx, &self.title_vis, self.menu_t);
                    self.draw_overlays(ctx, list);
                }
            }
            return Frame { camera: Vec2::ZERO, zoom: 1.0, clear: [0.0, 0.0, 0.0] };
        }
        let w = &self.world;
        let pp = w.player.prev.lerp(w.player.pos, alpha) - Vec2::new(0.0, 8.0);
        // mort de Ganon : la camera glisse sur lui, puis revient au joueur
        let (target, k) = match self.state {
            State::GanonDeath { t, pos } if t < ending::DEATH - 1.4 => (pos - Vec2::new(0.0, 16.0), 5.0),
            State::GanonDeath { .. } => (pp, 4.0),
            _ => (pp, 12.0),
        };
        let cam = match self.cam {
            None => target,
            Some(c) => c + (target - c) * (1.0 - (-self.frame_dt * k).exp()),
        };
        self.cam = Some(cam);
        let cam_shaken = cam + self.juice.shake;
        // coop : projectiles et zones des allies dessines avec ceux du joueur, le temps du dessin
        let own = (self.world.projectiles.len(), self.world.zones.len());
        self.proj_ends.clear();
        self.proj_ends.push(own.0);
        for k in 0..self.world.others.len() {
            let (p, z) = (self.world.others[k].projectiles.clone(), self.world.others[k].zones.clone());
            self.world.projectiles.extend(p);
            self.world.zones.extend(z);
            self.proj_ends.push(self.world.projectiles.len());
        }
        self.draw_world(ctx, alpha, list, cam_shaken);
        self.world.projectiles.truncate(own.0);
        self.world.zones.truncate(own.1);
        self.juice.draw_over(list, &ctx.atlas, &self.vis.white);
        self.draw_reward_fx(list);
        self.draw_stage_fx(ctx, alpha, list, cam_shaken);
        self.juice.draw_numbers(list, &ctx.atlas);
        self.draw_ally_tags(ctx, list, cam_shaken, alpha);
        let mult = self.coop_rules.map_or_else(|| self.meta.bank_mult(self.rules()), |r| r.bank);
        // quitte ou double : le compteur garde l'ancienne banque jusqu'au resultat (surprise)
        let shown = match self.state {
            State::Fortune { phase: crate::fortune::Phase::Double { win }, t, .. } if t < crate::fortune::DOUBLE_GAZE => self.run_bank_mult / if win { 2.0 } else { 0.5 },
            _ => self.run_bank_mult,
        };
        self.hud.banked = (bank_amount(self.world.player.rupees, false, mult) as f32 * shown).round() as u64;
        self.hud.busy = !matches!(self.state, State::Playing | State::Dying(_));
        self.hud.replay = self.watch.is_some();
        self.hud.paused = matches!(self.state, State::Paused { .. } | State::QuitAsk { .. });
        let hud_from = list.instances.len();
        // resume du defi du jour : pas encore de partie a suivre, son titre prend le haut de l'ecran
        if !matches!(self.state, State::DailyIntro { .. } | State::ChanceReveal { .. } | State::Chance { .. } | State::Arrival { .. }) {
            self.hud.draw(list, ctx, &self.world, &self.vis, &self.lang, &self.bindings);
        }
        // fleches vers ce qui est hors champ : par-dessus l'interface, transparentes sur ses elements
        let over = Self::ui_rects(list, hud_from);
        self.draw_chest_markers(ctx, list, cam_shaken, &over);
        self.draw_portal_arrow(ctx, list, cam_shaken, &over);
        self.draw_npc_markers(ctx, list, cam_shaken, &over);
        self.draw_coop_overlay(ctx, list);
        self.draw_overlays(ctx, list);
        self.draw_choice_timer(ctx, list);
        Frame { camera: cam_shaken, zoom: self.view_zoom, clear: [0.0, 0.0, 0.0] }
    }
}

impl GameTrait for Game {
    fn frame(&mut self, ctx: &mut Ctx, dt: f32) {
        self.frame_dt = dt;
        // web : la page ne passe pas en plein ecran au triple tape pendant qu'on joue (window.astpPlaying)
        #[cfg(target_arch = "wasm32")]
        {
            thread_local!(static SENT: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) });
            let playing = !self.state.frozen();
            if SENT.with(|c| c.replace(Some(playing))) != Some(playing) {
                if let Some(w) = web_sys::window() {
                    let _ = js_sys::Reflect::set(&w, &"astpPlaying".into(), &playing.into());
                }
            }
        }
        if RUN_CHECKPOINTS {
            let lost_focus = self.was_focused && !ctx.input.focused;
            self.was_focused = ctx.input.focused;
            if lost_focus || ctx.real_time >= self.checkpoint_at {
                self.checkpoint_at = ctx.real_time + 10.0;
                self.save_run_checkpoint(ctx);
            }
        }
        let i = &ctx.input;
        let (f3, f4, f12) = (i.key_pressed(KeyCode::F3), i.key_pressed(KeyCode::F4), i.key_pressed(KeyCode::F12));
        if f3 {
            self.debug = !self.debug;
        }
        if f4 {
            let v = !ctx.vsync;
            ctx.set_vsync(v);
        }
        if f12 && cfg!(not(target_arch = "wasm32")) {
            let dir = ctx.root.join("screenshots");
            let _ = std::fs::create_dir_all(&dir);
            let p = dir.join(format!("capture_{}.png", (ctx.real_time * 1000.0) as u64));
            ctx.capture(p);
        }
        // bouton Select de la manette : plein ecran (comme F11)
        if ctx.input.action_pressed(&self.bindings, "fullscreen") {
            let on = !ctx.fullscreen;
            ctx.set_fullscreen(on);
            self.settings.fullscreen = on;
            self.settings.save(&ctx.root);
        }
        if self.opts.uicheck {
            self.opts.uicheck = false;
            // la vraie souris passant sur la fenetre ne doit pas compter comme une image sur les textes
            self.hide_cursor = true;
            self.ui_check(ctx);
            ctx.quit();
            return;
        }
        let nav = self.nav.read(ctx, &self.bindings, dt);
        self.menu_t += dt;
        if let State::CharSelect { page, sel } | State::SkinBuy { page, sel, .. } = self.state {
            if (page, sel) != (self.char_turn.0, self.char_turn.1) {
                self.char_turn = (page, sel, self.menu_t);
            }
        }
        self.poll_updates();
        self.juice.lite = crate::settings::reduced(ctx.perf);
        self.juice.no_numbers = ctx.perf > 0;
        self.cloud_frame(ctx);
        self.coop_frame(ctx, dt);
        self.update_menus(ctx, &nav, dt);
        self.star_frame(ctx, dt);
        self.title_ambience(ctx);
        self.update_zoom(ctx, dt);
        // scintillement quand la colonne de lumiere est montee
        if self.reward_fx.is_some_and(|f| f.1 < 0.3 && f.1 + dt >= 0.3) {
            self.sfx_p(ctx, "reward_twinkle", 0.4, 1.0);
        }
        if let Some(fx) = &mut self.reward_fx {
            fx.1 += dt;
            if fx.1 >= REWARD_FX && self.world.ticks >= fx.2 {
                self.reward_fx = None;
            }
        }
        if let Some(fx) = &mut self.revive_fx {
            fx.0 += dt;
            if fx.0 >= REVIVE_FX || !matches!(self.state, State::Playing | State::Paused { .. } | State::QuitAsk { .. }) {
                self.revive_fx = None;
            }
        }

        self.juice.hitstop = (self.juice.hitstop - dt).max(0.0);
        if matches!(self.state, State::Playing) {
            self.director.update(dt);
            self.mass_fx_cd = (self.mass_fx_cd - dt).max(0.0);
        }
        ctx.time_scale = match self.state {
            // mort de Ganon : partie figee (pas de pas de simulation), effets animes
            State::GanonDeath { .. } => 1.0,
            _ if self.state.frozen() => 0.0,
            _ if self.juice.hitstop > 0.0 => 0.0,
            State::Dying(_) => 0.3,
            _ => self.director.scale(),
        };
        // coop : le temps ne ralentit pas pour un seul joueur (menus et effets compris)
        if self.coop_run() {
            ctx.time_scale = 1.0;
        }
        if self.opts.replay_out.is_some() {
            ctx.time_scale *= 4.0;
        }
        // replay : vitesse choisie (x8 : deux pas par pas, voir `tick`), arret en pause et a la fin
        if let Some(w) = &self.watch {
            ctx.time_scale *= if w.seek.is_some() {
                1.0
            } else if w.paused || w.ended {
                0.0
            } else {
                replay::SPEEDS[w.speed].min(4.0)
            };
        }
        self.juice.update(dt * ctx.time_scale, dt);
        self.hud.update(dt, &self.world);
        self.update_cucco(dt * ctx.time_scale);
        self.rupee_chain_t -= dt * ctx.time_scale;
        if self.rupee_chain_t <= 0.0 {
            self.rupee_chain = 0;
        }

        // bip de vie basse facon ALttP
        let p = &self.world.player;
        if matches!(self.state, State::Playing) && p.alive && p.hp <= p.max_hp * 0.25 {
            self.low_hp_t -= dt;
            if self.low_hp_t <= 0.0 {
                self.low_hp_t = 0.9;
                self.sfx(ctx, "low_hp");
            }
        } else {
            self.low_hp_t = 0.0;
        }

        // bilan periodique en test de charge
        if self.opts.bench.is_some() {
            self.report_t += dt;
            if self.report_t >= 2.0 {
                self.report_t = 0.0;
                let s = &ctx.stats;
                log::info!(
                    "[charge] {} ennemis | {:.0} ips ({:.2} ms) | sim {:.2} ms | dessin {:.2} ms | rendu {:.2} ms | {} sprites",
                    self.world.horde.len(),
                    s.fps,
                    s.frame_ms,
                    s.tick_ms,
                    s.draw_ms,
                    s.render_ms,
                    s.instances
                );
            }
        }
    }

    fn tick(&mut self, ctx: &mut Ctx) {
        if self.coop_run() {
            self.coop_tick(ctx);
            return;
        }
        if self.seeking() {
            self.seek_steps(ctx);
            return;
        }
        let steps = if self.watch.as_ref().is_some_and(|w| replay::SPEEDS[w.speed] > 4.0) { 2 } else { 1 };
        for _ in 0..steps {
            if self.state.frozen() || !self.step(ctx) {
                break;
            }
        }
    }

    fn draw(&mut self, ctx: &Ctx, alpha: f32, list: &mut DrawList) -> Frame {
        crate::hud::set_text_time(ctx.real_time as f32);
        crate::hud::set_text_white(self.vis.white);
        hub::set_cols(self.hub_cols(ctx.view));
        let f = self.draw_scene(ctx, alpha, list);
        self.draw_cursor(ctx, list);
        f
    }

    /// Android en arriere-plan : le systeme peut fermer l'appli sans prevenir.
    fn suspend(&mut self, ctx: &mut Ctx) {
        if RUN_CHECKPOINTS {
            self.save_run_checkpoint(ctx);
        }
    }

    fn exit(&mut self, ctx: &mut Ctx) {
        // fenetre fermee en pleine partie : comptee comme un abandon (rubis en banque, bestiaire,
        // statistiques), comme avec « Ecran titre ». Avant, toute la partie etait perdue.
        if !self.opts.scripted {
            let root = ctx.root.clone();
            self.commit_run(&root, false);
        }
        if self.opts.bench.is_some() {
            let s = &ctx.stats;
            println!(
                "BILAN charge : {} ennemis, {:.0} ips (image {:.2} ms), sim {:.2} ms/pas, dessin {:.2} ms, rendu {:.2} ms, {} sprites, x{} ({}x{})",
                self.world.horde.len(),
                s.fps,
                s.frame_ms,
                s.tick_ms,
                s.draw_ms,
                s.render_ms,
                s.instances,
                ctx.scale,
                ctx.view.x,
                ctx.view.y
            );
        }
        if self.opts.demo || self.opts.bench.is_some() {
            let w = &self.world;
            let names: Vec<String> = w
                .weapons
                .iter()
                .map(|s| format!("{} {}", self.content.weapon_ids[s.id as usize], s.level))
                .chain(w.passives.iter().map(|s| format!("{} {}", self.content.passive_ids[s.id as usize], s.level)))
                .collect();
            println!(
                "BILAN partie : {:.0} s, niveau {}, {} ennemis vaincus, vie {:.0}/{:.0}, ralentis {}/{} (accordes/refuses) | {}",
                w.time,
                w.player.level,
                w.player.kills,
                w.player.hp,
                w.player.max_hp,
                self.director.stats.0,
                self.director.stats.1,
                names.join(", ")
            );
        }
    }
}

/// Rubis rouges (monnaie de la boutique) mis en banque pour `rupees` ramasses : un quart, x1.5 en cas
/// de victoire, puis les bonus (difficulte, sceaux, boutique).
pub fn bank_amount(rupees: u32, won: bool, mult: f32) -> u64 {
    let base = (rupees as u64 / 4) * if won { 3 } else { 2 } / 2;
    (base as f32 * mult).round() as u64
}

/// Clignotement retro d'un objet qui va disparaitre : vrai une image sur deux (environ 8 fois
/// par seconde) pendant les `window` dernieres secondes de sa vie (`left` : temps restant).
fn expiring(left: f32, window: f32) -> bool {
    left < window && left > 0.0 && ((left * 16.0) as i32) % 2 == 1
}

/// Copie de test seulement (`make_web.py --test`, servie sur le reseau local ; jamais publiee) : a chaque
/// chargement, tout est debloque (stages gagnes en Heros, armes, fusions, personnages, tenues, juke-box,
/// reliques, figurines) et la banque est pleine. La Boutique et la Grande Fee restent a acheter.
#[cfg(feature = "test_unlock")]
pub(crate) fn unlock_everything(p: &mut Profile, c: &sim::defs::Content, m: &crate::meta::Meta) {
    for s in stages::stage_ids(c) {
        let r = p.stages.entry(s).or_default();
        r.wins = r.wins.max(1);
        r.runs = r.runs.max(1);
        r.best_difficulty = r.best_difficulty.max(3);
        if r.best_time <= 0.0 {
            r.best_time = 600.0;
        }
    }
    for e in &c.enemy_ids {
        let n = p.bestiary.entry(e.clone()).or_default();
        *n = (*n).max(1);
        p.figurines.insert(e.clone());
    }
    for (k, w) in c.weapons.iter().enumerate() {
        if w.unlock.is_some() {
            p.weapons.insert(c.weapon_ids[k].clone());
        }
        if w.evolved {
            p.evolutions.insert(c.weapon_ids[k].clone());
        }
    }
    for (id, d) in &c.characters {
        if matches!(d.unlock, Some(sim::defs::UnlockDef::Shop(_))) {
            p.chars_bought.insert(id.clone());
        }
    }
    p.wardrobe.extend(m.wardrobe.iter().map(|w| w.sprite.clone()));
    p.jukebox.extend(m.jukebox.iter().map(|t| t.id.clone()));
    p.relics.extend(m.relics.iter().map(|r| r.id.clone()));
    let t = &mut p.totals;
    t.kills = t.kills.max(1_000_000);
    t.bosses = t.bosses.max(1000);
    t.elites = t.elites.max(1000);
    t.best_level = t.best_level.max(200);
    t.chests = t.chests.max(1000);
    t.captured = t.captured.max(100);
    // de quoi offrir les 5 cadres dores (131 millions au total depuis la 1.4.2)
    p.rupees = p.rupees.max(12_000_000_000);
    p.ending = true;
    p.fairy_intro = true;
    p.fairy_tip = true;
    p.daily_told = true;
}

/// 1.4.1 : eclair qui tombe du ciel sur `at` : ligne brisee blanche et bleue (`seed` : sa forme).
fn bolt(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, seed: i32) {
    let mut x = 0.0f32;
    let mut prev = at - Vec2::new(0.0, 170.0);
    for k in 1..=10 {
        let h = (seed.wrapping_mul(31).wrapping_add(k * 97) as u32).wrapping_mul(2_654_435_761) >> 24;
        x = if k == 10 { 0.0 } else { (x + (h as f32 / 255.0 - 0.5) * 22.0).clamp(-18.0, 18.0) };
        let q = at + Vec2::new(x, -170.0 + 17.0 * k as f32);
        for j in 0..9 {
            let p = prev.lerp(q, j as f32 / 9.0).round();
            list.rect(white, p - Vec2::new(2.0, 0.0), Vec2::new(4.0, 2.0), [0.55, 0.75, 1.0, 0.8]);
            list.rect(white, p - Vec2::new(1.0, 0.0), Vec2::new(2.0, 2.0), [1.0, 1.0, 1.0, 1.0]);
        }
        prev = q;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_arrow_fades_over_hud_only() {
        let white = assetkit::meta::Frame { x: 0, y: 0, w: 1, h: 1, px: 0, py: 0 };
        let mut list = DrawList::default();
        list.set(Space::Ui, Blend::Alpha);
        list.rect(&white, Vec2::new(-50.0, -50.0), Vec2::splat(10.0), [1.0; 4]);
        let from = list.instances.len();
        // case d'arme du HUD en haut a gauche, et un voile presque invisible (ignore)
        list.rect(&white, Vec2::new(8.0, 40.0), Vec2::splat(16.0), [0.0, 0.0, 0.0, 0.45]);
        list.rect(&white, Vec2::new(200.0, 200.0), Vec2::splat(40.0), [0.0, 0.0, 0.0, 0.1]);
        let over = Game::ui_rects(&list, from);
        assert_eq!(over.len(), 1);
        assert!(Game::ui_veil(&over, Vec2::new(22.0, 48.0)) < 1.0);
        assert_eq!(Game::ui_veil(&over, Vec2::new(22.0, 120.0)), 1.0);
        assert_eq!(Game::ui_veil(&over, Vec2::new(220.0, 220.0)), 1.0);
        // la fleche va au vrai bord de l'ecran, meme sous le HUD
        let (c, _) = Game::edge_point(Vec2::new(640.0, 360.0), Vec2::new(-30.0, 10.0)).unwrap();
        assert_eq!(c, Vec2::new(22.0, 22.0));
    }
}
