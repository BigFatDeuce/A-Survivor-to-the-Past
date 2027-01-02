//! Le jeu : relie la simulation, le rendu, l'audio, les menus et le juice.
use crate::chars;
use crate::chest;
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
use crate::present;
use crate::prestige;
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
use crate::vaatiend;
use crate::weather::{self, WeatherVis};
use engine::app::{Ctx, Frame, Game as GameTrait};
use engine::audio::AudioFilter;
use engine::draw::{rgb, with_alpha, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space, VideoFilter};
use engine::input::{Bindings, Device, KeyCode};
use engine::Vec2;
use sim::arsenal::ProjKind;
use sim::defs::{Behavior, Content, Pattern, WeaponKind};
use sim::horde::{FACE_DOWN, FACE_LEFT, FACE_UP, ST_ACT, ST_WINDUP};
use sim::pickups::PickupKind;
use sim::rng::Rng;
use sim::upgrades::{ChestReward, Offer};
use sim::{Event, PlayerInput, World, DT};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

// Outil de developpement (--uicheck) : a part, il a acces aux champs prives du jeu.
mod ahead;
#[cfg(feature = "banc")]
mod bench_view;
mod cloud;
mod coop_play;
mod customize;
mod events;
mod hub_draw;
mod hub_screens;
mod jukebox;
mod menus_update;
mod npcs;
mod overlay;
mod quest_run;
mod ranking;
mod replays;
mod run;
pub use run::Gear;
mod run_end;
mod run_menus;
mod start;
mod title_menus;
mod title_screen;
mod uicheck_screens;
mod world_draw;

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
    /// Essais (--gear, avec --demo) : modificateurs, armes et objets d'un record, fixes pour toute la partie (`Gear`).
    pub gear: Option<Gear>,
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
    /// Le labo a l'ecran : panoplie et affichage de depart (`lab::live::first`).
    #[cfg(feature = "banc")]
    pub banc: Option<String>,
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
/// 1.6.0 : heros cache par un boss : opacite de son image redessinee par-dessus.
const VEILED: f32 = 0.8;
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
/// Replay : un ecran de choix reste visible ce temps avant le choix enregistre.
const WATCH_MENU: f32 = 0.45;
/// 1.4.1 : pas de temps des ecrans et animations pendant un saut dans un replay (s) : tout finit dans l'image.
const SEEK_DT: f32 = 60.0;

const RUN_CHECKPOINTS: bool = cfg!(any(target_arch = "wasm32", target_os = "android"));

enum State {
    /// Ecran titre (hors partie).
    Title { sel: usize },
    /// 1.6.0 : ecran titre de The Minish Cap (menu Jouer) ; `t` : temps depuis ce choix (`mctitle`).
    DlcTitle { t: f32, sel: usize },
    /// « Jouer » : les trois modes (`modes`).
    Modes { sel: usize },
    /// Master Quest : la clairiere de l'arbre Mojo (`Game::glade`).
    Glade,
    /// Master Quest, stage gagne : la lumiere emporte le heros.
    QuestTaken { t: f32 },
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
    /// 1.7.0 : Morshu (Master Quest) : un de ses trois objets (`World::morshu_offer`), au choix.
    Morshu { sel: usize, t: f32 },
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
    /// 1.5.0 : Magikarp achete (`carp`) ; `shop` : ligne de la boutique au retour.
    Carp { t: f32, shop: usize },
    /// 1.5.0 : la Triforce du menu demande au joueur s'il veut tout recommencer (prestige).
    /// `sure` : dernier avertissement, apres un premier « oui ».
    PrestigeAsk { sel: usize, t: f32, sure: bool },
    /// 1.5.4 : prestige accepte : trois heros a sauver (`Game::shelter`), puis ils entrent dans le coffre de la fee.
    Shelter { sel: usize },
    ShelterScene { t: f32 },
    /// 1.5.0 : elle eblouit, le temps repart en arriere, un triangle devient d'or (`Game::prestige_fx`).
    Prestige { t: f32 },
    /// 1.5.0 : record du monde battu (`Game::world_rec`) ; l'ecran d'avant attend dans `after_talk`.
    WorldRec { t: f32 },
    /// 1.5.1 : Personnalisation (`custom`) : statistiques, armes de depart et auras a donner aux personnages.
    Custom { tab: usize, sel: usize },
    /// 1.5.0 : tous les stages gagnes : la surprise de Gay Link, a la premiere visite des auras.
    AuraParty { t: f32 },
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
    /// 1.5.1 : fenetre de recherche de personnages, ouverte depuis `page` et `sel` ; `cur` : case choisie.
    CharFind { page: usize, sel: usize, cur: usize },
    /// 1.5.5 : recherche d'un lot de statistiques (Personnalisation), ouverte depuis la ligne `sel` ; `cur` : case choisie.
    SetFind { sel: usize, cur: usize },
    /// Achat d'une couleur depuis le choix du personnage : question « Tu la prends ? » (0 = Non).
    SkinBuy { page: usize, sel: usize, skin: usize, ans: usize },
    StageSelect { sel: usize },
    /// Porte franchie : stage gagne.
    Victory { t: f32, sel: usize },
    /// Defi du jour : resume des regles (partie prete, figee) avant le depart.
    /// `sel` : relique dont le detail s'affiche, `held` : depuis quand (elles defilent seules).
    DailyIntro { t: f32, sel: usize, held: f32 },
    /// Avant le defi du jour : la garde-robe du personnage du jour (`who`). `pick` : tenue montree, depuis `since` ; `got` : temps
    /// depuis un achat ; `ask` : question d'achat (0 = Non).
    DailyDress { t: f32, who: String, pick: usize, since: f32, got: Option<f32>, ask: Option<usize> },
    /// Debut d'un replay : presentation du heros `who` (coop : l'un apres l'autre) ; la partie attend.
    Present { t: f32, who: usize },
    /// Sceau du hasard porte : son tirage tourne et s'affiche avant le depart (partie prete, figee).
    ChanceReveal { t: f32 },
    /// Boutique (Kakariko, Grande Fee, reliques, defis).
    Shop { tab: usize, sel: usize },
    /// Preparatifs (0.8), entre le choix du stage et la partie : ligne 0 = « Partir ! », puis les
    /// onglets Reliques et Defis (`shop::PREP`).
    /// `stats` : page Stats ouverte par-dessus l'onglet `tab`, et son propre curseur.
    Prep { tab: usize, sel: usize, stats: Option<usize> },
    /// Profil (bestiaire, armurerie, statistiques, sauvegarde) ; `armed` : import a confirmer.
    Records { tab: usize, sel: usize, armed: bool },
    /// Commandes (depuis les options) ; `wait` : action en attente d'une touche et temps restant.
    Controls { tab: usize, sel: usize, wait: Option<(usize, f32)>, from_title: bool },
    /// Joueurs (5 emplacements).
    Players { sel: usize },
    /// 1.5.1 : suppression du joueur actif : trois questions de suite (`step` 0 a 2).
    DeleteAsk { step: usize, sel: usize, t: f32 },
    /// 1.5.1 : code permanent de la sauvegarde en ligne, en grand (`words.rs`). `gift` : donne par la fee, sur l'ecran titre ;
    /// `shown` : faux tant que le joueur n'a pas demande a le voir (on le regarde peut-etre jouer).
    Words { sel: usize, gift: bool, shown: bool },
    /// Saisie d'un nom (nouveau joueur, renommage, code de salle ou de liaison).
    NameEntry { purpose: NamePurpose, text: String, sel: usize },
    /// Choix du portrait ; `setup` : creation du profil au premier lancement (rien d'enregistre avant).
    Avatars { sel: usize, setup: bool },
    /// Galerie (salle dans `Game::gallery`) ; `wing` : ligne de l'onglet au retour (`hub::GO_ROW` : son grand bouton).
    Gallery { wing: usize },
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
    Shelter,
}

/// Lettres qui se saisissent : un nom, le code d'une salle de coop, ou celui d'une sauvegarde en ligne (cinq mots ou six lettres).
fn typed_len(p: &NamePurpose) -> usize {
    match p {
        NamePurpose::Room => crate::coop::CODE_LEN,
        NamePurpose::Link => crate::words::TYPED,
        _ => players::MAX_LEN,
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
                | State::DlcTitle { .. }
                | State::Modes { .. }
                | State::Glade
                | State::PrestigeAsk { .. }
                | State::Shelter { .. }
                | State::ShelterScene { .. }
                | State::About { .. }
                | State::Changelog { .. }
                | State::CharSelect { .. }
                | State::CharFind { .. }
                | State::SetFind { .. }
                | State::Custom { .. }
                | State::AuraParty { .. }
                | State::SkinBuy { .. }
                | State::DailyDress { .. }
                | State::StageSelect { .. }
                | State::Shop { .. }
                | State::Prep { .. }
                | State::Records { .. }
                | State::Players { .. }
                | State::DeleteAsk { .. }
                | State::Words { .. }
                | State::NameEntry { .. }
                | State::Avatars { .. }
                | State::Gallery { .. }
                | State::Coop { .. }
                | State::Lobby { .. }
                | State::Scores { .. }
                | State::Controls { from_title: true, .. }
                | State::Options { from_title: true, .. }
                | State::Fairy { talk: fairy_tip::Talk::Shop | fairy_tip::Talk::Victory | fairy_tip::Talk::Minish | fairy_tip::Talk::Daily | fairy_tip::Talk::Keg | fairy_tip::Talk::Roamer | fairy_tip::Talk::Prestige | fairy_tip::Talk::PrestigeAgain | fairy_tip::Talk::Shelter | fairy_tip::Talk::ShelterDark | fairy_tip::Talk::Words | fairy_tip::Talk::Proud, .. }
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
    /// 1.5.1 : positions a l'ecran que le decor peut cacher.
    behind: Vec<Vec2>,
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
    /// 1.5.2 : voile du mini-boss (0 a 1), en fondu.
    guest_veil: f32,
    /// Sens dans lequel Kammy est dessinee.
    kammy_gaze: crate::kammy::Gaze,
    /// Ganon vaincu pour la premiere fois dans cette partie : generique au portail.
    ending_run: bool,
    /// Generique vu : la fee felicite le joueur au retour sur l'ecran titre.
    congrats: Option<fairy_tip::Talk>,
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
    /// 1.5.0 : la fee des debutants vient de ranimer : elle parle apres l'effet. Cadeau a annoncer sur l'ecran de fin,
    /// et cet ecran, repris apres le discours.
    helper_talk: bool,
    gift_talk: bool,
    after_talk: Option<State>,
    title_vis: TitleVis,
    mc_title: crate::mctitle::McTitle,
    vaati_end: crate::vaatiend::VaatiEnd,
    /// 1.5.0 : debut de l'introduction du logo, et depuis quand Ganon est vaincu (temps reel)
    title_since: Option<f64>,
    /// Appuis de suite sur la Triforce de l'ecran titre, et l'heure du dernier (`tap_triforce`).
    tri_taps: (u32, f64),
    /// 1.5.0 : ce que la remise a zero du temps emporte (scene du prestige).
    prestige_fx: Option<prestige::Lost>,
    champion_since: Option<f64>,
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
    /// Stages des Classements : ceux du jeu, puis ceux du DLC (`State::Scores::stage` est un rang dans cette liste).
    score_ids: Vec<String>,
    /// 1.4.1 : onglet Monde : classement d'un stage ouvert (sinon la grille des stages), premiere ligne visible.
    world_open: bool,
    /// 1.5.3 : historique des parties (`runs`) du joueur de cet emplacement, lu a l'ouverture de « Mes parties ».
    runs: Option<(usize, Vec<crate::runs::Run>)>,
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
    /// Modes ouverts par la derniere victoire (cles de leur nom).
    last_modes: Vec<&'static str>,
    /// Trophees gagnes par la derniere partie : famille, rang.
    last_trophies: Vec<(&'static str, usize)>,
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
    /// Parties jouees chez la diseuse : coffres, quitte ou double (`Meta::fortune_plays`).
    fortune_played: [u32; 2],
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
    /// Chaine du Chain Chomp sorti de la caverne.
    leash: crate::cave::Leash,
    /// shortcut: un seul etat pour tous les boss montes (un boss a la fois en jeu), a dedoubler si deux coexistent.
    boss_parts: crate::bossvis::State,
    beast_bought: f64,
    /// Achat de la figurine de la fiche ouverte : question posee (reponse choisie, 0 = non).
    fig_ask: Option<usize>,
    /// 1.5.3 : Grande Fee : choix de l'effet du pseudo ouvert, et la ligne montree (`namefx`).
    name_ask: Option<usize>,
    /// Ecran de resurrection : (temps ecoule, fee ou allie, texte) ; voir `draw_revive`.
    revive_fx: Option<(f32, bool, String)>,
    /// 1.3.1 : champion vaincu (position du cadavre, temps reel ecoule) : ralenti, lumiere, puis le menu
    reward_fx: Option<(Vec2, f32, u64)>,
    /// Atterrissage apres la caverne du Mad Batter : secondes d'ecrasement restantes.
    land_squash: f32,
    /// Maillet geant : ou il frappe, de quel cote, depuis quand.
    hammer_fx: Option<(Vec2, f32, f32)>,
    /// 1.3.1 : tirage du marchand propre a chaque partie (la graine de la partie solo ne change pas)
    merchant_salt: u64,
    /// 1.4.0 : potions de la sorciere tirees de la graine et du numero de sa visite (defi du jour : les memes
    /// pour tous, quels que soient les coffres ouverts avant).
    witch_visits: u64,
    /// Demi-taille visible des sprites de tirs ennemis (zone de contact, voir `World::shot_hit`).
    shot_hit: Vec<f32>,
    /// Classement en ligne (requetes en arriere-plan).
    online: Online,
    /// Sauvegarde en ligne : code de liaison affiche (sa fin de validite, sa sauvegarde), emplacement deja relu
    /// depuis le serveur, sauvegarde visee par la derniere requete, prochain essai apres un echec ; code permanent
    /// demande : sa fenetre s'ouvre des qu'il arrive.
    cloud_code: Option<(String, f64, String)>,
    words_wanted: bool,
    /// 1.5.1 : emplacement du profil dont la sauvegarde se cree ; code deja redemande depuis le lancement ; premier achat pas
    /// encore envoye ; echecs de suite (attente de plus en plus longue).
    cloud_slot: usize,
    words_tried: bool,
    cloud_dirty: Option<f64>,
    cloud_fails: u32,
    cloud_checked: Option<usize>,
    cloud_id: String,
    cloud_retry: f64,
    /// Profil envoye a la sauvegarde en ligne (code, rubis) : `dirty` reste si le profil a change depuis
    cloud_sent: Option<(String, u64)>,
    /// Score de la derniere partie et record du stage battu.
    last_score: Option<(u64, bool)>,
    /// Boss Rush : instant de la mort de chaque boss, et fin de la partie gagnee (`rush::draw`).
    run_marks: Vec<f32>,
    rush_end: Option<crate::rush::End>,
    /// Partie du defi du jour qui vient d'etre envoyee (stage, points), et le record du monde a feter.
    daily_run: Option<(String, u64)>,
    /// Joueur (emplacement) de cette partie, et de celle en cours de publication : la reponse est a lui, meme s'il n'est plus actif.
    daily_slot: usize,
    publish_slot: usize,
    world_rec: std::collections::VecDeque<crate::worldrec::Rec>,
    /// La Pyramide vient d'etre gagnee une premiere fois : les deux rideaux se levent.
    curtains_up: bool,
    /// 1.5.0 : aura gagnee avec cette victoire.
    last_aura: Option<usize>,
    /// Choix du stage : les rideaux s'ouvrent depuis cet instant.
    curtains_at: Option<f64>,
    /// 1.6.0 : le choix des stages montre ceux du DLC.
    dlc: bool,
    /// 1.7.0 : le bestiaire montre The Minish Cap (A Link to the Past a chaque ouverture de la Collection).
    beast_book: usize,
    /// Detail du dernier score (bilan de fin de partie).
    last_parts: Option<profiles::ScoreParts>,
    /// Les 5 emplacements de joueurs (relus a l'ouverture des ecrans Joueurs et Classements).
    slots: Vec<Option<Profile>>,
    /// Partie en cours de publication (stage, partie).
    publishing: Option<(String, ScoreRecord)>,
    /// Victoire a publier d'office (stage, partie, pseudo, replay), envoyee des que le reseau est libre.
    auto_publish: Option<(String, ScoreRecord, String, Option<String>)>,
    /// Juke-box : derniere musique ecoutee en extrait (musique, debut en temps reel) ; un second appui
    /// sur la meme ligne l'achete. `jukebox_playing` : l'extrait passe encore.
    jukebox_try: Option<(usize, f64)>,
    jukebox_playing: bool,
    /// 1.5.1 : mode aleatoire du juke-box, et debut de la musique en cours (temps reel).
    shuffle: jukebox::Shuffle,
    music_since: f64,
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
    /// Master Quest en cours : regles de ses parties (la quete elle-meme est dans le profil).
    quest: Option<Profile>,
    glade: Option<crate::glade::Glade>,
    /// Ce que l'arbre dit a l'arrivee du heros.
    after_arrive: Option<fairy_tip::Mojo>,
    /// Le choix du personnage est celui de la Master Quest.
    quest_pick: bool,
    /// Message de l'ecran titre (recompenses du defi du jour, place du jour) et son temps restant.
    title_note: (String, f32),
    /// 1.3.3 : recompenses du defi du jour au centre de l'ecran titre, et l'instant de leur arrivee.
    daily_party: Option<(crate::dailyparty::Party, f64)>,
    /// 1.5.4 : heros a sauver avant le prestige accepte.
    shelter: crate::shelter::Shelter,
    /// Renommage en ligne : secondes avant le prochain essai (infini : reponse attendue, ou nom deja
    /// pris), nom et anciennes cles envoyes.
    rename_wait: f32,
    rename_name: String,
    rename_old: Vec<String>,
    rename_title: u32,
    /// Recompenses du defi du jour : cle demandee depuis le lancement, et quand redemander (echec, parties encore a verifier).
    claim_asked: String,
    claim_at: f64,
    /// 1.6.1 : cadeau des champions du monde : cle demandee depuis le lancement.
    champ_asked: String,
    /// Master Quest envoyee au classement (emplacement du joueur, graine), et l'heure du prochain essai.
    quest_sending: Option<(usize, u64)>,
    quest_retry: f64,
    /// Relances utilisees sur l'ecran de niveau en cours (envoyees avec le choix).
    coop_rerolls: u32,
    /// Allies : visuels (par heros) et noms.
    others_vis: Vec<crate::visuals::CharVis>,
    coop_names: Vec<String>,
    /// 1.5.0 : prestiges des memes joueurs (affichage).
    coop_prestige: Vec<u32>,
    /// 1.5.0 : aura de chaque heros (`aura::find`).
    coop_auras: Vec<Option<usize>>,
    /// Coop : personnages des heros, separes par des virgules (score de l'equipe).
    coop_chars: String,
    /// Pendant le dessin, `world.projectiles` contient ceux du joueur local puis ceux de chaque allie : fin
    /// de chaque groupe (joueur local, puis allies dans l'ordre de `world.others`).
    proj_ends: Vec<usize>,
    /// Choix du personnage : premiere ligne visible de la grille ; personnage valide, choix de sa couleur.
    char_top: usize,
    /// Recherche en cours dans le choix du personnage / la Boutique (vide : aucune).
    char_query: crate::charfind::Filter,
    /// 1.5.1 : recherche en train d'etre choisie dans la fenetre (`State::CharFind`).
    char_draft: crate::charfind::Filter,
    /// 1.5.1 : Personnalisation : ce que le joueur donne a ses personnages (la grille des personnages sert a choisir), et
    /// fenetre d'achat ouverte (0 : non, 1 : acheter).
    fit: Option<crate::custom::Fit>,
    custom_ask: Option<usize>,
    /// 1.5.5 : onglet Stats : bonus de la recherche en cours, et ceux qu'on est en train de choisir (`State::SetFind`).
    set_query: Vec<sim::defs::Stat>,
    set_draft: Vec<sim::defs::Stat>,
    /// Personnalisation ouverte depuis le choix du personnage : la page ou Retour ramene.
    custom_from: Option<usize>,
    shop_query: String,
    /// 1.3.3 : Boutique, Personnages et Garde-robe : seulement ce qui n'est pas encore achete.
    shop_unowned: bool,
    char_lock: bool,
    /// 1.2.1 : onglet du panneau du titre (0 defi du jour, 1 records du monde) et dernier rafraichissement.
    title_panel: usize,
    /// 1.2.2 : empreinte des lignes du panneau du titre et instant ou elles ont change (leur animation d'arrivee).
    panel_anim: (u64, f64),
    /// 1.4.5 : l'ecran titre relit le defi et les records (faux : donnees d'essai des captures).
    title_net: bool,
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
    /// 1.5.3 : replay calcule en avance (`ahead`) ; vrai pendant ce calcul.
    ahead: Option<Box<ahead::Ahead>>,
    racing: bool,
    /// Essai --replay-in : sauts faits (en avant au 1/5, en arriere aux 3/4).
    seek_test: u8,
    /// Banc du labo montre a l'ecran, et prochain bilan pour la page (temps reel).
    #[cfg(feature = "banc")]
    live: Option<crate::lab::live::Live>,
    #[cfg(feature = "banc")]
    live_out: f64,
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

/// Musique de la galerie.
const GALLERY_MUSIC: &str = "great_fairys_fountain";

/// Position des entrees fixes du menu titre (retour depuis un sous-ecran).
const TITLE_DAILY: usize = 1;
/// 1.2.2 : onglet de retour d'un replay lance depuis le panneau du titre (retour au titre, pas aux Classements).
const BACK_TO_TITLE: usize = usize::MAX;
const TITLE_COOP: usize = 2;
const TITLE_PLAYERS: usize = 3;
const TITLE_SHOP: usize = 4;
const TITLE_CUSTOM: usize = 5;
const TITLE_COLLECTION: usize = 6;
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
/// Fichier de repli de l'export du profil (presse-papiers indisponible).
const CODE_FILE: &str = "profile_code.txt";

/// Marque des elements de decor dans le tri par profondeur.
const PROP_BIT: u32 = 0x8000_0000;
const DUST: [f32; 4] = [0.86, 0.8, 0.58, 1.0];
const FIRE: [f32; 4] = [1.0, 0.6, 0.2, 1.0];
const ICE: [f32; 4] = [0.7, 0.88, 1.0, 1.0];
/// Couleur des champions errants (rencontres).
/// Duree de l'ecrasement du heros quand il retombe (caverne du Mad Batter).
const LAND_SQUASH: f32 = 0.3;
const CHAMPION: [f32; 4] = [0.85, 0.5, 1.0, 1.0];
/// Couleur du voleur de rubis (Boo).
const THIEF: [f32; 4] = [0.47, 1.0, 0.63, 1.0];
/// Or de la lanterne de Hyu.
const HYU: [f32; 4] = [1.0, 0.8, 0.35, 1.0];

impl Game {
    fn toast(&mut self, key: &str) {
        self.hub_toast = (self.lang.get(key).to_string(), 2.5);
    }
}

impl GameTrait for Game {
    fn frame(&mut self, ctx: &mut Ctx, dt: f32) {
        self.frame_dt = dt;
        #[cfg(feature = "banc")]
        if self.live.is_some() {
            return self.bench_frame(ctx, dt);
        }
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
        // tous les Sceaux choisis : la pluie des Preparatifs double, et revient, en 2,5 s
        let storm = matches!(self.state, State::Prep { .. }) && self.meta.all_seals(&self.rules());
        self.title_vis.rain = (self.title_vis.rain + (if storm { dt } else { -dt }) / 2.5).clamp(0.0, 1.0);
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
        self.replay_ahead(ctx);
        self.star_frame(ctx, dt);
        self.title_ambience(ctx);
        self.update_zoom(ctx, dt);
        // scintillement quand la colonne de lumiere est montee
        if self.reward_fx.is_some_and(|f| f.1 < 0.3 && f.1 + dt >= 0.3) {
            self.sfx_p(ctx, "reward_twinkle", 0.4, 1.0);
        }
        self.land_squash = (self.land_squash - dt).max(0.0);
        self.hammer_fx = self.hammer_fx.map(|(p, s, t)| (p, s, t + dt)).filter(|h| h.2 < crate::powers::HAMMER_TIME);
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
        if self.helper_talk && self.revive_fx.is_none() && matches!(self.state, State::Playing) {
            self.helper_talk = false;
            self.state = State::Fairy { talk: fairy_tip::Talk::Helper, page: 0, t: 0.0, ask: None };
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
            ctx.time_scale *= if w.seek.is_some() || w.paused || w.ended {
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
        #[cfg(feature = "banc")]
        if self.live.is_some() {
            return self.bench_step(ctx);
        }
        if self.coop_run() {
            self.coop_tick(ctx);
            return;
        }
        // saut demande : la partie attend, l'image reste (`replay_ahead`)
        if self.watch.as_ref().is_some_and(|w| w.seek.is_some()) {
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
        hub::set_wide(self.hub_wide());
        hub::set_split(self.hub_split(ctx.view));
        hub::set_side(self.hub_side());
        #[cfg(feature = "banc")]
        let alpha = self.bench_alpha(alpha);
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
/// de victoire, puis les bonus (difficulte, sceaux, boutique). `red` : rouges gagnes tels quels (bourse de rubis), sans ces bonus.
/// 1.6.1 : les rubis des fusions n'y sont pas.
pub fn bank_amount(p: &sim::world::Player, won: bool, mult: f32) -> u64 {
    let base = (p.rupees.saturating_sub(p.fused) as u64 / 4) * if won { 3 } else { 2 } / 2;
    (base as f32 * mult).round() as u64 + p.red as u64
}

/// Clignotement retro d'un objet qui va disparaitre : vrai une image sur deux (environ 8 fois
/// par seconde) pendant les `window` dernieres secondes de sa vie (`left` : temps restant).
fn expiring(left: f32, window: f32) -> bool {
    left < window && left > 0.0 && ((left * 16.0) as i32) % 2 == 1
}

/// Copie de test seulement (`make_web.py --test`, servie sur le reseau local ; jamais publiee) : a chaque
/// chargement, tout est debloque (stages gagnes en Heros, armes, fusions, personnages, tenues, juke-box,
/// reliques, figurines) et la banque est pleine. La Boutique et la Grande Fee restent a acheter.
#[cfg(any(feature = "test_unlock", test))]
pub(crate) fn unlock_everything(p: &mut Profile, c: &sim::defs::Content, m: &crate::meta::Meta) {
    for s in stages::stage_ids(c).into_iter().chain(stages::dlc_ids(c)) {
        let r = p.stages.entry(s).or_default();
        r.wins = r.wins.max(1);
        r.runs = r.runs.max(1);
        r.best_difficulty = r.best_difficulty.max(3);
        r.sealed = true;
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
        // sauf Magikarp : sa scene se joue au cadeau ou a l'achat
        if matches!(d.unlock, Some(sim::defs::UnlockDef::Shop(_))) && id != crate::carp::ID {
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
    // joueur pour revoir le prestige : la fee en reparle a chaque chargement, et apres le dernier il revient au premier
    if p.name == PRESTIGE_PLAYER.1 {
        if p.prestige >= profiles::PRESTIGE_DARK {
            p.prestige = 0;
        }
        p.prestige_told = false;
        p.keg_told = true;
        p.merchant_told = true;
    }
    // joueurs pour revoir Magikarp : remis a neuf a chaque choix du joueur et a chaque chargement
    if CARP_PLAYERS.iter().any(|c| c.1 == p.name) {
        p.chars_bought.remove(crate::carp::ID);
        p.new_chars.remove(crate::carp::ID);
        p.avatar = p.avatar.min(crate::players::CARP_AVATAR - 1);
        p.totals.runs = p.totals.runs.max(1);
        p.keg_told = true;
        p.merchant_told = true;
        let gift = p.name == CARP_PLAYERS[0].1;
        p.born = if gift { 0 } else { Profile::new().born };
        p.carp_given = !gift;
    }
}

/// Copie de test : emplacement et nom des joueurs qui revoient Magikarp : offert par la fee, achete a la boutique.
#[cfg(any(feature = "test_unlock", test))]
pub(crate) const CARP_PLAYERS: [(usize, &str); 2] = [(3, "CADEAU"), (4, "BOUTIQUE")];

#[cfg(any(feature = "test_unlock", test))]
const PRESTIGE_PLAYER: (usize, &str) = (2, "PRESTIGE");

/// Copie de test : cree ces joueurs dans leurs emplacements, s'ils sont libres.
#[cfg(feature = "test_unlock")]
fn seed_carp_players(root: &std::path::Path) {
    for (slot, name) in CARP_PLAYERS.into_iter().chain([PRESTIGE_PLAYER]) {
        if Profile::load_slot(root, slot).is_none() {
            Profile::fresh(slot, name, slot).save(root);
        }
    }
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

    /// Sauvegardes d'essai (`notes/outils/jeu/essai.py`) : tout debloque et achete ; toutes les cartes ouvertes, rien d'achete.
    /// ESSAI_OUT=dossier cargo test -p game write_trial_saves -- --ignored
    #[test]
    #[ignore]
    fn write_trial_saves() {
        let out = std::path::PathBuf::from(std::env::var("ESSAI_OUT").expect("ESSAI_OUT"));
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = crate::content::load_content(&root);
        let mut m = crate::meta::Meta::load(&root);
        m.complete_wardrobe(&c);
        // la fee a deja tout explique : ces joueurs ne commencent pas
        let told = |p: &mut Profile| {
            (p.fairy_intro, p.fairy_tip, p.daily_told, p.keg_told, p.merchant_told) = (true, true, true, true, true);
            (p.gift, p.curtains, p.ending, p.words_told, p.prestige_told) = (true, true, true, true, true);
        };
        let mut all = Profile::fresh(0, "TOUT", 0);
        unlock_everything(&mut all, &c, &m);
        told(&mut all);
        all.shop.extend(m.shop.iter().map(|s| (s.id.clone(), s.max)));
        all.blessings.extend(m.blessings.iter().map(|b| b.id.clone()));
        all.stat_sets.extend(m.custom.stats.iter().map(|s| s.id.clone()));
        all.start_weapons.extend(crate::custom::weapons(&c).into_iter().map(|k| c.weapon_ids[k].clone()));
        all.armory.extend(c.weapon_ids.iter().chain(&c.passive_ids).map(|id| (id.clone(), 1)));
        all.chars_bought.insert(crate::carp::ID.into());
        (all.carp_given, all.aura_party, all.title, all.prestige) = (true, true, m.titles.len() as u32, profiles::PRESTIGE_MAX);
        let t = &mut all.totals;
        (t.runs, t.wins, t.time, t.banked, t.best_score) = (500, 200, 200_000.0, 1_000_000, 1_000_000);
        all.quests = vec![crate::quest::Done { seed: 1, wins: 12, ..Default::default() }];
        all.new_chars.clear();
        let closed: Vec<_> = c.characters.values().filter(|d| !chars::unlocked(&c, d, &all)).map(|d| d.id.clone()).collect();
        let missing: Vec<_> = crate::trophies::families(&c, &m, &all).iter().filter(|f| f.goals.iter().any(|&g| f.value < g)).map(|f| f.id).collect();
        assert!(closed.is_empty() && missing.is_empty(), "personnages fermes {closed:?}, trophees manquants {missing:?}");

        let mut maps = Profile::fresh(0, "CARTES", 0);
        told(&mut maps);
        let ids = stages::stage_ids(&c);
        let dlc = stages::dlc_ids(&c);
        for s in ids[..=stages::LAST].iter().chain(&dlc) {
            maps.stages.insert(s.clone(), crate::profile::StageRecord { wins: 1, runs: 1, best_time: 600.0, best_difficulty: 0, sealed: false });
        }
        (maps.totals.runs, maps.totals.wins) = (10, 10);
        for p in [&all, &maps] {
            assert!((0..ids.len()).all(|k| stages::unlocked(&ids, p, k)) && (0..dlc.len()).all(|k| stages::unlocked(&dlc, p, k)));
        }
        assert!(maps.rupees == 0 && maps.shop.is_empty() && maps.blessings.is_empty() && maps.chars_bought.is_empty() && maps.relics.is_empty());
        // Master Quest : premier stage gagne, l'arbre doit une fusion
        let mut quest = all.clone();
        quest.name = "QUETE".into();
        let mut q = crate::quest::Run::new("link", 7);
        let arms: Vec<usize> = (0..c.weapons.len()).filter(|&k| !c.weapons[k].evolved && c.weapons[k].evolution.is_some()).take(5).collect();
        let best = |id: &String| c.passives[c.passive_index(id).unwrap() as usize].max_level();
        (q.ready, q.owed, q.wins) = (true, true, 1);
        q.seen = vec!["desert".into()];
        q.carry = Some(sim::quest::Carry {
            level: 60,
            weapons: arms.iter().map(|&k| (c.weapon_ids[k].clone(), c.weapons[k].max_level(), Default::default())).collect(),
            passives: arms.iter().filter_map(|&k| c.weapons[k].evolution.as_ref()).map(|e| (e.passive.clone(), best(&e.passive))).collect(),
            ..Default::default()
        });
        q.total = crate::quest::Totals { kills: 24_000, time: 960.0, bosses: 6, level: 60, red: 50_000, stages: vec![crate::quest::FIRST.into()], ..Default::default() };
        quest.quest = Some(q);
        for (name, p) in [("tout", &all), ("cartes", &maps), ("quete", &quest)] {
            std::fs::write(out.join(format!("{name}.ron")), p.to_text()).unwrap();
        }
    }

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
