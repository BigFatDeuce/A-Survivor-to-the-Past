//! Profils des joueurs : 5 emplacements (`profile_1.ron` a `profile_5.ron`), le joueur actif dans
//! `profiles.ron`. Chaque profil garde son nom, son avatar, sa progression entre les parties (stages
//! gagnes, rubis en banque, boutique, reliques, difficulte, bestiaire, armurerie, statistiques) et ses
//! meilleurs scores par stage. Les reglages restent dans `settings.ron`.
use crate::storage;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

/// Ancien fichier unique (avant la 0.6), repris dans le premier emplacement.
const LEGACY: &str = "profile.ron";
const INDEX: &str = "profiles.ron";
const VERSION: u32 = 5;
/// Nombre d'emplacements de joueurs.
pub const SLOTS: usize = 5;
/// Meilleures parties gardees par stage (1.2.1 : 10, 5 avant).
pub const KEEP_SCORES: usize = 10;
/// 1.4.2 : defis du jour gardes dans « Mes parties » (les plus recents).
pub const KEEP_DAILY: usize = 30;
/// « Mes parties » : une partie plus courte n'est pas gardee.
pub const MIN_RUN_TIME: f32 = 30.0;
/// Temps de jeu (s) du trophee d'or ; au moins autant pour un joueur dont un prestige l'avait efface.
pub const LONG_TIME: u64 = 90_000;
/// Nom par defaut (celui du heros d'A Link to the Past).
pub const DEFAULT_NAME: &str = "LINK";

pub(crate) fn slot_file(slot: usize) -> String {
    format!("profile_{}.ron", slot + 1)
}

/// Copie du profil d'avant le prestige `k`.
fn prestige_file(slot: usize, k: u32) -> String {
    format!("profile_{}.prestige{k}.ron", slot + 1)
}

/// Une partie notee (meilleurs scores par stage).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ScoreRecord {
    pub score: u64,
    /// Temps de partie (s).
    #[serde(default)]
    pub time: f32,
    #[serde(default)]
    pub kills: u32,
    #[serde(default)]
    pub level: u32,
    #[serde(default)]
    pub bosses: u32,
    #[serde(default)]
    pub won: bool,
    #[serde(default)]
    pub character: String,
    #[serde(default)]
    pub difficulty: usize,
    /// Multiplicateur de score (difficulte et Sceaux).
    #[serde(default)]
    pub mult: f32,
    /// Poids de vie des ennemis (`Meta::kill_weight`) ; absent avant la 0.9 (poids 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kw: Option<f32>,
    /// 1.1.4 : boss final apparu (ennemis vaincus et temps a son apparition, bonus de vitesse en %) : le
    /// score compte ces valeurs-la (absent : boss final pas apparu, ou version precedente).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<(u32, f32, u32)>,
    /// 1.2.3 : chutes de la partie (vie a 0, fee comprise ; coop : toute l'equipe). Absent : avant 1.2.3,
    /// pas de bonus sans chute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub falls: Option<u32>,
    /// Version du jeu de la partie.
    #[serde(default)]
    pub version: String,
    /// Deja publie dans le classement en ligne.
    #[serde(default)]
    pub published: bool,
    /// Coop : pseudos de l'equipe dans l'ordre de la partie (vide : partie solo) ; `character` liste alors
    /// les personnages, separes par des virgules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team: Vec<String>,
    /// 1.2.1, solo : Sceaux de la partie (None : inconnus, parties precedentes) et equipement de fin de partie.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seals: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
    /// 1.2.1, solo : replay de la partie (cle de son fichier, `replay::file`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay: Option<String>,
    /// 1.4.2 : partie du defi du jour : son jour (jours depuis le 1er janvier 1970) et son stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily: Option<(u32, String)>,
    /// 1.5.1 : rubis a la fin de la partie (coop : la bourse la mieux remplie) ; absent : score calcule comme avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rupees: Option<u32>,
    /// 1.6.1 : part de `rupees` donnee par les fusions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fusions: Option<u32>,
    /// 1.6.1 : quarts d'ennemi donnes par la jauge de combo (coop : toute l'equipe), et secondes pour vaincre le boss du milieu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combo: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mid: Option<f32>,
    /// 1.5.2 : points du mini-boss du stage, vaincu a temps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest: Option<u64>,
    /// 1.5.1 : instant de la mort du boss final ; Boss Rush : de chacun des douze boss (secondes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<f32>,
    /// 1.5.3 : fin de la partie (secondes depuis le 1er janvier 1970 ; 0 : inconnue, parties d'avant).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub at: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl ScoreRecord {
    /// Detail du score de la partie, avec `seals` Sceaux.
    pub fn parts(&self, seals: Option<usize>) -> ScoreParts {
        let mut p = score_parts(self.kills, self.time, self.bosses, self.won, self.mult, self.kw, self.boss, self.falls, self.difficulty, seals);
        p.add_rupees(self.rupees);
        p.fusions = self.fusions.unwrap_or(0) as u64 * RUPEE_POINTS;
        p.guest = self.guest.unwrap_or(0);
        p.add_run(self.combo, self.kw, self.mid, self.difficulty, seals);
        if let (Some((_, at, _)), Some(down)) = (self.boss, self.down) {
            (p.down, p.fight) = (down, down - at);
        }
        p
    }

    /// Jour du defi du jour de la partie (0 : partie d'un stage).
    pub fn day(&self) -> u32 {
        self.daily.as_ref().map_or(0, |d| d.0)
    }
}

/// 1.2.1 : equipement en fin de partie, montre dans les classements : armes (fusions comprises) et objets
/// avec leur niveau, reliques equipees, sprite du personnage (sa couleur).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Build {
    #[serde(default)]
    pub weapons: Vec<(String, u32)>,
    #[serde(default)]
    pub items: Vec<(String, u32)>,
    #[serde(default)]
    pub relics: Vec<String>,
    #[serde(default)]
    pub skin: String,
}

/// Index des profils : emplacement du joueur actif.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Index {
    #[serde(default)]
    active: usize,
}

/// Records d'un stage.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StageRecord {
    /// Victoires (porte franchie).
    #[serde(default)]
    pub wins: u32,
    /// Parties jouees.
    #[serde(default)]
    pub runs: u32,
    /// Meilleur temps de victoire (s), 0 = jamais gagne.
    #[serde(default)]
    pub best_time: f32,
    /// Plus haute difficulte gagnee (indice, -1 = aucune).
    #[serde(default = "minus_one")]
    pub best_difficulty: i32,
    /// 1.5.3 : gagne en Heros avec les six Sceaux (Triforce rouge, `Profile::sealed`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sealed: bool,
}

impl StageRecord {
    /// Compte une partie finie ; vrai a la premiere victoire. 1.5.4 : gagner le defi du jour sur un stage jamais gagne n'y compte pas
    /// comme une victoire (il ouvrait le stage, le suivant, et tout ce qui s'obtient en le gagnant).
    pub fn played(&mut self, won: bool, daily: bool, time: f32, difficulty: i32, sealed: bool) -> bool {
        self.runs += 1;
        if !won || (daily && self.wins == 0) {
            return false;
        }
        self.wins += 1;
        if self.best_time <= 0.0 || time < self.best_time {
            self.best_time = time;
        }
        self.best_difficulty = self.best_difficulty.max(difficulty);
        self.sealed |= sealed;
        self.wins == 1
    }
}

fn minus_one() -> i32 {
    -1
}

/// Statistiques cumulees.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Totals {
    #[serde(default)]
    pub runs: u32,
    #[serde(default)]
    pub wins: u32,
    #[serde(default)]
    pub deaths: u32,
    #[serde(default)]
    pub kills: u64,
    #[serde(default)]
    pub bosses: u32,
    #[serde(default)]
    pub elites: u32,
    /// Temps de jeu (s).
    #[serde(default)]
    pub time: f64,
    /// Rubis ramasses en partie.
    #[serde(default)]
    pub rupees: u64,
    /// Rubis gagnes pour la banque.
    #[serde(default)]
    pub banked: u64,
    #[serde(default)]
    pub best_level: u32,
    #[serde(default)]
    pub chests: u32,
    /// 1.4.0 : personnages recherches captures (victoire avec eux, co-op comprise)
    #[serde(default)]
    pub captured: u32,
    /// 1.5.0 : meilleur score depuis le dernier prestige (trophee), hors Boss Rush ; les meilleures parties, elles, restent.
    #[serde(default)]
    pub best_score: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub stages: BTreeMap<String, StageRecord>,
    /// Rubis en banque (Boutique de Kakariko, Grande Fee).
    #[serde(default)]
    pub rupees: u64,
    /// Ameliorations permanentes achetees : identifiant -> niveau.
    #[serde(default)]
    pub shop: BTreeMap<String, u32>,
    /// Reliques trouvees, et celles equipees pour la prochaine partie.
    #[serde(default)]
    pub relics: BTreeSet<String>,
    #[serde(default)]
    pub equipped: Vec<String>,
    /// Benedictions de la Grande Fee debloquees.
    #[serde(default)]
    pub blessings: BTreeSet<String>,
    /// Difficulte choisie (indice dans `difficulty.ron`).
    #[serde(default = "d_difficulty")]
    pub difficulty: usize,
    /// Sceaux de Ganon actifs.
    #[serde(default)]
    pub seals: BTreeSet<String>,
    /// Bestiaire : ennemis vaincus par type.
    #[serde(default)]
    pub bestiary: BTreeMap<String, u64>,
    /// 1.7.1 : ceux vaincus avant le dernier prestige : le Bestiaire les garde, mais ils ne debloquent plus de personnage.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bestiary_past: BTreeMap<String, u64>,
    /// Armurerie : armes et objets choisis (nombre de parties), evolutions decouvertes.
    #[serde(default)]
    pub armory: BTreeMap<String, u32>,
    #[serde(default)]
    pub evolutions: BTreeSet<String>,
    /// Personnages debloques mais pas encore joues : nom en vert dans le choix des personnages.
    #[serde(default)]
    pub new_chars: BTreeSet<String>,
    /// 1.5.1 : personnages favoris, et recherches gardees du choix du personnage (case vide : libre).
    #[serde(default)]
    pub fav_chars: BTreeSet<String>,
    #[serde(default)]
    pub char_presets: Vec<crate::charfind::Filter>,
    /// Armes debloquees (celles qui demandent de vaincre un mini-boss).
    #[serde(default)]
    pub weapons: BTreeSet<String>,
    #[serde(default)]
    pub totals: Totals,
    /// Dernier personnage choisi.
    #[serde(default)]
    pub character: String,
    /// Couleur choisie pour les personnages qui en proposent plusieurs (indice dans `skins`).
    #[serde(default)]
    pub skins: BTreeMap<String, usize>,
    /// Nom du joueur et avatar (indice des portraits, `players::AVATAR_COUNT`).
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: usize,
    /// Parties gagnees publiees d'office dans le classement mondial, sauf si le joueur l'a coupe (1.1.0).
    #[serde(default)]
    pub auto_publish_off: bool,
    /// 1.5.0 : rideaux des deux stages caches deja leves sous ses yeux.
    #[serde(default)]
    pub curtains: bool,
    /// 1.5.0 : aura de tous les personnages (`aura::find`), vide : aucune ; 1.5.1 : celles donnees a certains seulement.
    #[serde(default)]
    pub aura: String,
    #[serde(default)]
    pub auras: BTreeMap<String, String>,
    /// 1.5.1 : Personnalisation (`custom`) : lots de statistiques et armes de depart achetes, et a qui ils sont donnes.
    #[serde(default)]
    pub stat_sets: BTreeSet<String>,
    #[serde(default)]
    pub start_weapons: BTreeSet<String>,
    #[serde(default)]
    pub char_stats: BTreeMap<String, String>,
    #[serde(default)]
    pub char_weapons: BTreeMap<String, String>,
    /// Surprise de Gay Link vue : les 38 couleurs de plus sont ouvertes.
    #[serde(default)]
    pub aura_party: bool,
    /// Auras gagnees a la derniere visite du menu (le bouton brille quand il y en a de nouvelles).
    #[serde(default)]
    pub auras_seen: u32,
    /// 1.1.1 : graine du Sceau du hasard, changee a la fin d'une partie d'au moins 3 min jouee avec lui.
    #[serde(default)]
    pub chance_seed: u64,
    /// 1.4.5 : relances payees pour le tirage en cours (le prix double encore apres avoir quitte) ; remis a 0
    /// quand le tirage change de lui-meme (partie de 3 min).
    #[serde(default)]
    pub chance_spins: u32,
    /// 1.1.1 : Avis de recherche (personnages du jour, jour UTC du tirage) et parties par personnage.
    #[serde(default)]
    pub wanted: Vec<String>,
    #[serde(default)]
    pub wanted_day: u32,
    #[serde(default)]
    pub char_runs: BTreeMap<String, u32>,
    /// Parties, victoires et meilleur score de chaque personnage (gardes au prestige), et parties d'avant deja comptees (`charstats::import`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub char_log: BTreeMap<String, crate::charstats::CharStats>,
    #[serde(default)]
    pub char_log_past: bool,
    /// 1.1.1 : cle secrete du joueur aupres du serveur (donnee au premier envoi solo ou du defi du jour) :
    /// ses parties portent le nom du profil, renommees avec lui. `named_online` : dernier nom confirme
    /// par le serveur (un autre nom y est envoye au prochain ecran titre). `daily_days` : jours du defi
    /// joues dont la recompense n'est pas encore reclamee.
    #[serde(default)]
    pub player_key: String,
    #[serde(default)]
    pub named_online: String,
    /// 1.6.1 : debut de la `player_key` pour laquelle le serveur a deja repondu au cadeau des champions du monde (recu ou rien a
    /// recevoir) : une seule demande par cle.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub champ_key: String,
    /// 1.2.2 : cles d'autres appareils remplacees par `player_key` (sauvegarde en ligne adoptee ou
    /// reunie) : leurs parties sont rattachees a `player_key` au prochain renommage, puis oubliees.
    #[serde(default)]
    pub old_keys: Vec<String>,
    /// 1.2.2 : date (secondes) du dernier renommage : deux appareils reunis gardent le nom le plus recent.
    #[serde(default)]
    pub named_at: u64,
    #[serde(default)]
    pub daily_days: BTreeSet<u32>,
    /// 1.7.0 : numero de la demande de recompenses en cours (worker/daily.js, `token`), garde jusqu'a sa reponse : refaite apres une
    /// coupure, elle redonne les memes rubis, jamais deux fois (0 : aucune ; propre a cet appareil, hors du code d'export).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub claim: u64,
    /// Meilleures parties par stage (du meilleur score au moins bon).
    #[serde(default)]
    pub scores: BTreeMap<String, Vec<ScoreRecord>>,
    /// 0.9 : meilleures parties de coop, par stage et par nombre de joueurs (`coop_key`).
    #[serde(default)]
    pub coop_scores: BTreeMap<String, Vec<ScoreRecord>>,
    /// 1.4.2 : meilleure partie de chaque defi du jour joue (du plus recent au plus ancien), a part des
    /// meilleures parties des stages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub daily_runs: Vec<ScoreRecord>,
    /// 0.6.3 : tenues achetees (sprites), musiques du juke-box et celle de l'ecran titre (vide : par
    /// defaut), offrandes a la Grande Fee (nombre de titres), figurines du bestiaire (ennemis).
    #[serde(default)]
    pub wardrobe: BTreeSet<String>,
    /// 0.6.5 : personnages achetes a la boutique.
    #[serde(default)]
    pub chars_bought: BTreeSet<String>,
    #[serde(default)]
    pub jukebox: BTreeSet<String>,
    #[serde(default)]
    pub title_music: String,
    /// 1.5.1 : juke-box au hasard (« Aleatoire »), et les musiques qu'il en a retirees.
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub shuffle_off: BTreeSet<String>,
    #[serde(default)]
    pub title: u32,
    /// 1.5.3 : effet porte par le pseudo en ligne, parmi ceux achetes (0 : nom simple ; None : le dernier achete), date du
    /// choix, et choix pas encore connu du serveur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_worn: Option<u32>,
    #[serde(default)]
    pub title_at: u64,
    #[serde(default)]
    pub title_due: bool,
    #[serde(default)]
    pub figurines: BTreeSet<String>,
    /// Conseils de la fee (apres deux defaites) deja donnes.
    #[serde(default)]
    pub fairy_tip: bool,
    /// Bases du jeu expliquees par la fee (premiere partie seul).
    #[serde(default)]
    pub fairy_intro: bool,
    /// Fin du jeu vue (Ganon vaincu une premiere fois : mort epique, generique, felicitations).
    #[serde(default)]
    pub ending: bool,
    /// 1.6.0 : fin des stages du DLC vue (Vaati vaincu une premiere fois).
    #[serde(default)]
    pub ending_minish: bool,
    /// Master Quest : mode ouvert pour toujours, quete en cours, derniere quete finie (`Run::seed`, qui grandit avec le temps), et
    /// les meilleures finies.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub quest_open: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<crate::quest::Run>,
    #[serde(default)]
    pub quest_over: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quests: Vec<crate::quest::Done>,
    /// Stages deja tires dans le tour en cours (`quest::Run::seen`), d'une quete a l'autre.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quest_bag: Vec<String>,
    /// 1.1.2 : defi du jour annonce par la fee (5e stage gagne).
    #[serde(default)]
    pub daily_told: bool,
    /// 1.1.3 : Baril de poudre (fusion des bombes) explique par la fee.
    #[serde(default)]
    pub keg_told: bool,
    /// 1.4.1 : marchand ambulant annonce par la fee (7e stage gagne).
    #[serde(default)]
    pub merchant_told: bool,
    /// 1.5.0 : cadeau de la Grande Fee au nouveau joueur deja recu (`fairy_tip::GIFT`).
    #[serde(default)]
    pub gift: bool,
    /// 1.5.0 : format du profil a sa creation ; 0 : cree avant la 1.5.0.
    #[serde(default)]
    pub born: u32,
    /// 1.5.0 : Magikarp offert (joueurs d'avant la 1.5.0, `carp_due`).
    #[serde(default)]
    pub carp_given: bool,
    /// 1.5.0 : prestiges (0 a `PRESTIGE_MAX` ; 1.5.3 : puis `PRESTIGE_DARK`) : le jeu entier termine puis recommence de zero (`ascend`).
    #[serde(default)]
    pub prestige: u32,
    /// Les compteurs (`Totals`) comptent ce qui s'est passe avant les prestiges (la 1.5.3 et les versions d'avant l'effacaient :
    /// `recover_past`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub past_kept: bool,
    /// 1.5.4 : meilleure valeur de chaque famille de trophees : les succes restent au prestige. `trophies_due` : ceux des copies d'avant
    /// la 1.5.4 sont encore a reprendre (`trophies::recover`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trophy_best: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trophies_due: bool,
    /// 1.5.4 : parties jouees au dernier prestige : les personnages dus aux statistiques reviennent apres la suivante (`settled`).
    #[serde(default)]
    pub prestige_runs: u32,
    /// 1.5.4 : heros mis a l'abri par la fee au dernier prestige (`SAVED`) : debloques quoi qu'il arrive.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub saved_chars: BTreeSet<String>,
    /// 1.5.4 : tous les trophees obtenus une fois : leur personnage reste, prestiges compris.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trophies_done: bool,
    /// 1.5.3 : apres le prestige cache, ecran titre remis comme avant, sans la menace (trois appuis rapides sur sa Triforce : `flip_title`).
    #[serde(default)]
    pub title_calm: bool,
    /// La fee a annonce que la Triforce s'eveille, depuis le dernier prestige.
    #[serde(default)]
    pub prestige_told: bool,
    /// 1.5.1 : menus ajoutes par une mise a jour deja ouverts une fois (`NEW_MENUS`) : ils ne brillent plus.
    #[serde(default)]
    pub seen: BTreeSet<String>,
    /// 1.5.1 : code permanent de la sauvegarde en ligne (des mots, worker/save.js), le meme tant qu'elle existe ; absent du code
    /// d'export.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub words: String,
    /// 1.5.2 : joueur cree depuis cette version : la fee lui donne son code des que son nom est choisi (`words_told` ensuite). Les joueurs
    /// d'avant l'ont deja vue.
    #[serde(default)]
    pub words_new: bool,
    /// 1.5.2 : la fee a parle des difficultes au cinquieme stage ouvert.
    #[serde(default)]
    pub proud_told: bool,
    /// 1.5.1 : la fee a donne ce code au joueur ; sauvegarde en ligne coupee par lui (sinon chaque profil a la sienne).
    #[serde(default)]
    pub words_told: bool,
    #[serde(default)]
    pub cloud_off: bool,
    /// 1.0 : sauvegarde en ligne liee (worker/save.js) ; absente du code d'export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud: Option<CloudLink>,
    /// Emplacement du profil (non enregistre : c'est le nom du fichier).
    #[serde(skip)]
    pub slot: usize,
}

/// Menus, onglets et lignes ajoutes par la version en cours (a remplacer a chaque version : 1.5.5, plus rien d'ancien ne brille ; un menu
/// deja annonce par une version passee prend un nouveau nom, sinon ceux qui l'ont ouvert ne le verraient pas briller) : leur nom brille en vert (`Game::news_label`) jusqu'a la premiere visite
/// (`Profile::seen`). Tout nouveau menu ou sous-menu s'ajoute ici.
pub const NEW_MENUS: [&str; 13] =
    ["play.modes", "play.quest", "scores.quest", "shop.155", "shop.fairy.155", "shop.jukebox.171", "shop.offerings", "shop.wardrobe", "custom.search", "blessing.wind", "blessing.eternity", "blessing.swift", "blessing.love"];

/// Sauvegarde en ligne d'un joueur : identifiant et cle secrete (donnes par le serveur), version
/// connue, et `dirty` tant qu'un changement (partie, achat...) n'a pas encore ete envoye.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CloudLink {
    pub id: String,
    pub key: String,
    pub rev: u64,
    #[serde(default)]
    pub dirty: bool,
    /// 1.3.1 : rubis au dernier accord avec le serveur ; base commune de `merge` (depenses et gains des
    /// deux appareils s'additionnent). None : sauvegarde d'avant, `merge` garde le plus haut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rupees: Option<u64>,
    /// 1.3.1 : envoi parti sans reponse lue (jeu ferme juste apres un achat) : empreinte du code envoye et
    /// ses rubis. Si le serveur renvoie cette version en conflit, c'est la base commune (sinon la depense
    /// serait comptee deux fois).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<(u64, u64)>,
}

/// Empreinte FNV-1a d'un code d'export (stable d'une version et d'une plateforme a l'autre).
pub fn code_hash(code: &str) -> u64 {
    code.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// Jour UTC (jours depuis 1970), aussi dans le navigateur.
pub fn today() -> u32 {
    (now() / 86_400) as u32
}

/// Secondes depuis le 1er janvier 1970.
pub fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Version dont les meilleures parties repartent de zero (`Profile::drop_old_runs`).
const FRESH_START: &str = "1.5.0";
/// 1.5.0 : trois triangles, trois prestiges.
pub const PRESTIGE_MAX: u32 = 3;
/// 1.5.3 : prestige cache, une fois la Triforce entiere : elle devient rouge (`Game::prestige_ready`).
pub const PRESTIGE_DARK: u32 = 4;
/// Musique cachee du juke-box, offerte au troisieme prestige.
pub const PRESTIGE_MUSIC: &str = "gerudo_valley";
/// Celle du prestige cache (1.5.3).
pub const DARK_MUSIC: &str = "calamity_ganon";

fn d_difficulty() -> usize {
    1
}

impl Profile {
    /// Profil du joueur actif (reprend l'ancien `profile.ron` au premier lancement de la 0.6).
    pub fn load(root: &Path) -> Profile {
        let active = active_slot(root);
        if active == 0 && storage::read(root, &slot_file(0)).is_none() {
            if let Some(t) = storage::read(root, LEGACY) {
                if let Ok(mut p) = ron::from_str::<Profile>(&t) {
                    p.slot = 0;
                    p.migrate();
                    p.seed_chance();
                    if p.name.is_empty() {
                        p.name = DEFAULT_NAME.to_string();
                    }
                    // l'ancien fichier n'est retire qu'une fois le nouveau et sa copie de securite ecrits
                    let saved = p.try_save(root).and_then(|_| storage::write(root, "profile.old.ron", &t));
                    match saved {
                        Ok(()) => storage::remove(root, LEGACY),
                        Err(e) => log::warn!("ancien profil garde tel quel : {e}"),
                    }
                    return p;
                }
            }
        }
        Self::load_slot(root, active).unwrap_or_else(|| Profile::fresh(active, DEFAULT_NAME, 0))
    }

    /// Nouveau profil vide dans un emplacement.
    pub fn fresh(slot: usize, name: &str, avatar: usize) -> Profile {
        let mut p = Profile::new();
        p.slot = slot;
        p.name = name.to_string();
        p.avatar = avatar;
        p.seed_chance();
        p
    }

    /// 1.4.0 : graine du Sceau du hasard propre au profil (a 0, tous les joueurs avaient le meme premier tirage).
    pub fn seed_chance(&mut self) {
        if self.chance_seed == 0 {
            let t = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            self.chance_seed = t.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(31) | 1;
        }
    }

    /// Profil d'un emplacement, s'il existe.
    pub fn load_slot(root: &Path, slot: usize) -> Option<Profile> {
        let name = slot_file(slot);
        let t = storage::read(root, &name)?;
        let mut p = match ron::from_str::<Profile>(&t) {
            Ok(p) => p,
            Err(e) => {
                log::error!("{name} illisible ({e}) : copie de secours");
                let _ = storage::write(root, &format!("profile_{}.broken.ron", slot + 1), &t);
                return None;
            }
        };
        // 1.5.0 : copie du profil avec ses anciennes parties (hors navigateur, a la place limitee), puis leurs replays partent
        let runs = |p: &Profile| p.scores.values().chain(p.coop_scores.values()).chain([&p.daily_runs]).map(Vec::len).sum::<usize>();
        let before = runs(&p);
        let gone = p.drop_old_runs();
        let copy = format!("profile_{}.before_1.5.0.ron", slot + 1);
        if runs(&p) < before && !cfg!(target_arch = "wasm32") && storage::read(root, &copy).is_none() {
            if let Err(e) = storage::write(root, &copy, &t) {
                log::warn!("{copy} : {e}");
            }
        }
        for k in gone {
            storage::remove(root, &crate::replay::file(&k));
        }
        p.slot = slot;
        p.recover_past(root);
        p.migrate();
        p.seed_chance();
        p.slot = slot;
        if p.name.is_empty() {
            p.name = DEFAULT_NAME.to_string();
        }
        // anciennes parties trop courtes (0.6.0) : retirees de « Mes parties »
        for list in p.scores.values_mut() {
            list.retain(|r| r.time >= MIN_RUN_TIME);
        }
        Some(p)
    }

    /// 1.5.0 : page blanche. Les parties des versions precedentes (autre equilibrage) sortent de « Mes parties » ; leur
    /// meilleur score reste acquis pour le trophee. Renvoie les cles de leurs replays, devenus illisibles.
    fn drop_old_runs(&mut self) -> Vec<String> {
        let old = |r: &ScoreRecord| r.version.is_empty() || crate::update::is_newer(FRESH_START, &r.version);
        let best = self.scores.values().flatten().filter(|r| old(r)).map(|r| r.score).max();
        if self.prestige == 0 {
            self.totals.best_score = self.totals.best_score.max(best.unwrap_or(0));
        }
        let mut gone = Vec::new();
        for list in self.scores.values_mut().chain(self.coop_scores.values_mut()).chain([&mut self.daily_runs]) {
            gone.extend(list.iter().filter(|r| old(r)).filter_map(|r| r.replay.clone()));
            list.retain(|r| !old(r));
        }
        self.scores.retain(|_, l| !l.is_empty());
        self.coop_scores.retain(|_, l| !l.is_empty());
        gone
    }

    /// Ce que les prestiges d'avant la 1.5.4 ont efface et qui reste desormais (`keep_past`) : repris des copies faites juste avant
    /// (`backup_prestige`), si elles sont sur cet appareil et bien a ce joueur.
    fn recover_past(&mut self, root: &Path) {
        if self.past_kept {
            return;
        }
        let fresh = self.totals.runs == 0;
        for o in self.past(root) {
            self.keep_past(&o);
            self.trophies_due = true;
        }
        // pas encore rejoue depuis : ses personnages l'attendent aussi au bout d'une partie
        if fresh {
            self.prestige_runs = self.totals.runs;
        }
    }

    /// Copies faites avant chaque prestige, si elles sont sur cet appareil et bien a ce joueur.
    pub fn past(&self, root: &Path) -> Vec<Profile> {
        let read = |k: u32| ron::from_str::<Profile>(&storage::read(root, &prestige_file(self.slot, k))?).ok();
        let mine = |o: &Profile| if self.player_key.is_empty() || o.player_key.is_empty() { o.name == self.name } else { o.player_key == self.player_key };
        (1..=self.prestige).filter_map(read).filter(mine).collect()
    }

    /// Ce qu'un prestige n'efface pas : statistiques, musiques et figurines achetees (`o` : le profil d'avant).
    fn keep_past(&mut self, o: &Profile) {
        let (t, u) = (&mut self.totals, &o.totals);
        t.time += u.time;
        t.runs += u.runs;
        t.wins += u.wins;
        t.deaths += u.deaths;
        t.kills += u.kills;
        t.bosses += u.bosses;
        t.elites += u.elites;
        t.rupees += u.rupees;
        t.banked += u.banked;
        t.chests += u.chests;
        t.captured += u.captured;
        t.best_level = t.best_level.max(u.best_level);
        t.best_score = t.best_score.max(u.best_score);
        self.jukebox.extend(o.jukebox.iter().cloned());
        self.figurines.extend(o.figurines.iter().cloned());
        (self.char_log, self.char_log_past) = (o.char_log.clone(), o.char_log_past);
    }

    /// Ennemis de ce type vaincus en tout, prestiges compris.
    pub fn slain(&self, id: &str) -> u64 {
        [&self.bestiary, &self.bestiary_past].iter().filter_map(|b| b.get(id)).sum()
    }

    /// Armes debloquees, fusions decouvertes, armes et objets deja pris : un prestige ne les reprend pas (`o` : le profil d'avant).
    fn keep_arms(&mut self, o: &Profile) {
        self.weapons.extend(o.weapons.iter().cloned());
        self.evolutions.extend(o.evolutions.iter().cloned());
        for (id, &n) in &o.armory {
            let e = self.armory.entry(id.clone()).or_default();
            *e = n.max(*e);
        }
    }

    /// Les prestiges d'avant la 1.7.1 les effacaient. Ils demandent tous les stages : chaque boss qui debloque une arme a donc ete
    /// vaincu. Les fusions reviennent des copies faites avant chaque prestige, et des meilleures parties. Peut se refaire sans risque.
    pub fn recover_arms(&mut self, content: &sim::defs::Content, root: &Path) {
        if self.prestige == 0 {
            return;
        }
        let arms = || content.weapons.iter().zip(&content.weapon_ids);
        self.weapons.extend(arms().filter(|(w, _)| w.unlock.is_some()).map(|(_, id)| id.clone()));
        // le Bestiaire aussi : chaque copie a les ennemis vaincus depuis le prestige d'avant
        let mut beasts = BTreeMap::<String, u64>::new();
        for o in self.past(root) {
            self.keep_arms(&o);
            for (id, n) in o.bestiary {
                *beasts.entry(id).or_default() += n;
            }
        }
        for (id, n) in beasts {
            let e = self.bestiary_past.entry(id).or_default();
            *e = n.max(*e);
        }
        for b in self.scores.values().chain(self.coop_scores.values()).chain([&self.daily_runs]).flatten().filter_map(|r| r.build.as_ref()) {
            self.evolutions.extend(arms().filter(|(w, id)| w.evolved && b.weapons.iter().any(|x| x.0 == **id)).map(|(_, id)| id.clone()));
            for (id, _) in b.weapons.iter().chain(&b.items) {
                self.armory.entry(id.clone()).or_insert(1);
            }
        }
    }

    /// Ramene un objet de Cocorico a `max` niveaux : ceux au-dela rendent leur prix (`prices`), une seule fois (`<id>_refund`).
    fn refund_levels(&mut self, id: &str, max: u32, prices: &[u64]) {
        let extra = self.shop_level(id).saturating_sub(max);
        if extra == 0 {
            return;
        }
        let mark = format!("{id}_refund");
        let done = self.shop_level(&mark);
        let back = prices.iter().take(extra as usize).skip(done as usize).sum::<u64>();
        self.rupees += back;
        // base commune avec les autres appareils : ils se remboursent aussi, `merge` ne doit pas additionner les deux
        if let Some(c) = self.cloud.as_mut() {
            c.rupees = c.rupees.map(|r| r + back);
            c.sent = c.sent.map(|(code, r)| (code, r + back));
        }
        self.shop.insert(id.into(), max);
        self.shop.insert(mark, done.max(extra));
    }

    /// Met a jour un profil d'une version precedente.
    fn migrate(&mut self) {
        self.drop_old_runs();
        // perdu pour une autre raison : un prestige demande douze victoires, bien plus d'une heure de jeu
        let lost = self.totals.time < 3600.0 * self.prestige as f64;
        if self.prestige > 0 && (!self.past_kept || lost) {
            self.totals.time = self.totals.time.max(LONG_TIME as f64);
        }
        self.past_kept = true;
        if self.version < 3 {
            // 0.6.3 : l'ancienne fusion « Master Sword » (epee + receptacle) s'appelle l'Epee de combat ;
            // la Master Sword devient la fusion ultime, offerte a ceux qui ont deja vaincu Ganon.
            if self.evolutions.remove("master_sword") {
                self.evolutions.insert("combat_sword".to_string());
            }
            if let Some(n) = self.armory.remove("master_sword") {
                *self.armory.entry("combat_sword".to_string()).or_default() += n;
            }
            if self.bestiary.get("ganon").is_some_and(|&n| n > 0) {
                self.weapons.insert("master_sword".to_string());
            }
        }
        if self.version < 4 {
            // 0.6.4 : le voleur de rubis n'est plus un Pikit mais un Boo (victoires et figurine gardees)
            if let Some(n) = self.bestiary.remove("pikit") {
                *self.bestiary.entry("boo".to_string()).or_default() += n;
            }
            if self.figurines.remove("pikit") {
                self.figurines.insert("boo".to_string());
            }
        }
        // 0.8 : la couleur rouge de Bowsette a son propre sprite (elle reprenait celui de Bowsette Red).
        // Sans condition de version : un code importe en 0.8.0 etait marque v5 sans cette migration, et
        // l'ancien nom n'est jamais une tenue valide (c'est le sprite de base d'un autre personnage).
        if self.wardrobe.remove("zspr_bowsette_red") {
            self.wardrobe.insert("zspr_bowsette_red_skin".to_string());
        }
        // 1.0.10 : Link adulte retire du jeu ; ses deux tenues achetees sont remboursees (3000 chacune)
        for outfit in ["link_adult_goron", "link_adult_zora"] {
            if self.wardrobe.remove(outfit) {
                self.rupees += 3000;
            }
        }
        if self.character == "link_adult" {
            self.character.clear();
        }
        self.skins.remove("link_adult");
        self.new_chars.remove("link_adult");
        // 1.7.0 : Vaati transfigure change de forme sans mourir : ses victoires sont celles de la Colere de Vaati
        if let Some(&n) = self.bestiary.get("mc_vaati_wrath").filter(|&&n| n > 0) {
            self.bestiary.entry("mc_vaati_orb".to_string()).or_insert(n);
        }
        // 1.1.3 : Baril de poudre, debloque par Arrghus : offert a ceux qui l'ont deja vaincu
        if self.bestiary.get("arrghus").is_some_and(|&n| n > 0) {
            self.weapons.insert("powder_keg".to_string());
        }
        // 1.1.2 : « Time of the Falling Rain » retire du juke-box (meme morceau que « Seal of Seven
        // Maidens », offert) : rembourse (300)
        if self.jukebox.remove("time_of_the_falling_rain") {
            self.rupees += 300;
        }
        if self.title_music == "time_of_the_falling_rain" {
            self.title_music.clear();
        }
        // 1.5.0 : la Benediction de celerite est remplacee par la caverne du Mad Batter, offerte a ses proprietaires
        if self.blessings.remove("haste") {
            self.blessings.insert("batter".to_string());
        }
        // 1.5.1 : Bracelet de force : 3 niveaux au lieu de 5, les autres rembourses au prix paye ; `might_refund` : niveaux deja
        // rembourses (range avec la boutique, que toutes les versions gardent : une seule fois, meme si un appareil reste en 1.5.0
        // les renvoie). Sablier enchante : un seul niveau, qui vaut plus que les trois d'avant.
        self.refund_levels("might", 3, &[820, 1310]);
        // 1.5.5 : Bottes : 2 niveaux au lieu de 3, le troisieme rembourse de la meme facon
        self.refund_levels("speed", 2, &[510]);
        if let Some(l) = self.shop.get_mut("cooldown") {
            *l = (*l).min(1);
        }
        // 1.5.0 : le Sceau du hasard devient « Tentez votre chance »
        if self.seals.remove("seal_chance") {
            self.seals.insert("luck".to_string());
        }
        self.version = VERSION;
    }

    pub fn new() -> Profile {
        Profile { version: VERSION, born: VERSION, past_kept: true, difficulty: d_difficulty(), ..Default::default() }
    }

    /// Cadeau des champions du monde : reste-t-il a le demander ? Les cles d'autres appareils d'abord rattachees (`old_keys`).
    pub fn champ_due(&self) -> bool {
        !self.player_key.is_empty() && self.old_keys.is_empty() && self.champ_key != self.champ_mark()
    }
    fn champ_mark(&self) -> String {
        self.player_key.chars().take(6).collect()
    }
    /// Demande reglee : `rupees` au joueur (0 : aucun record).
    pub fn champ_paid(&mut self, rupees: u64) {
        self.rupees += rupees;
        self.champ_key = self.champ_mark();
    }

    /// Demande de recompenses du defi du jour : celle restee sans reponse, sinon une nouvelle (52 bits : exact en JSON).
    pub fn daily_claim(&mut self) -> u64 {
        if self.claim == 0 {
            let t = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            self.claim = (t ^ self.chance_seed).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 12 | 2;
        }
        self.claim
    }
    /// Sa reponse : rubis verses et demande close. Les jours encore a verifier (`pending`) restent a reclamer.
    pub fn daily_paid(&mut self, c: &crate::online::Claim, today: u32) -> u64 {
        self.claim = 0;
        for r in &c.rewards {
            self.daily_days.remove(&r.day);
        }
        // jours plus anciens sans reponse : jamais comptes par le serveur (envoi perdu), oublies
        self.daily_days.retain(|&d| d + 1 >= today || c.pending.contains(&d));
        let total = c.rewards.iter().map(|r| r.rupees).sum();
        self.rupees += total;
        total
    }

    /// Replay qui n'a pas pu etre ecrit : la partie n'y renvoie plus.
    pub fn lose_replay(&mut self, key: &str) {
        let lists = self.scores.values_mut().chain(self.coop_scores.values_mut()).chain([&mut self.daily_runs]);
        for r in lists.flatten().filter(|r| r.replay.as_deref() == Some(key)) {
            r.replay = None;
        }
    }

    /// Joueur d'avant la 1.5.0 qui n'a pas encore recu Magikarp.
    pub fn carp_due(&self) -> bool {
        self.born == 0 && !self.carp_given && self.totals.runs > 0
    }

    /// Effet du pseudo en ligne : celui choisi a la Grande Fee, sinon le dernier achete (0 a 8).
    pub fn worn_title(&self) -> u32 {
        self.title_worn.map_or(self.title, |w| w.min(self.title))
    }

    /// Choisit l'effet du pseudo ; envoye au serveur au retour a l'ecran titre (`sync_name`).
    pub fn wear_title(&mut self, title: u32) {
        self.title_worn = Some(title);
        self.title_at = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.title_due = true;
    }

    /// Titre envoye au classement : l'effet porte (0 a 8), et le prestige au-dessus (x16).
    pub fn badge(&self) -> u32 {
        self.worn_title() | self.prestige.min(PRESTIGE_DARK) << 4
    }

    /// Pseudo tel qu'il s'affiche partout : suivi de la Triforce de prestige.
    pub fn shown_name(&self) -> String {
        crate::hud::with_prestige(&self.name, self.prestige)
    }

    /// Menu ajoute par une mise a jour et pas encore ouvert : il brille en vert.
    pub fn is_new(&self, menu: &str) -> bool {
        NEW_MENUS.contains(&menu) && !self.seen.contains(menu)
    }

    /// Menu ouvert ; vrai la premiere fois (a enregistrer).
    pub fn saw(&mut self, menu: &str) -> bool {
        self.is_new(menu) && self.seen.insert(menu.to_string())
    }

    /// 1.5.3 : stage gagne en Heros avec tous les Sceaux depuis le dernier prestige ; Boss Rush, aux regles fixes : gagne. Avant
    /// la 1.5.3 rien ne le retenait : une des meilleures parties, sans date, en fait foi si le stage est a nouveau gagne en Heros.
    pub fn sealed(&self, id: &str, meta: &crate::meta::Meta) -> bool {
        let Some(r) = self.stages.get(id).filter(|r| r.wins > 0) else { return false };
        let top = meta.difficulties.len().saturating_sub(1);
        let old = |s: &ScoreRecord| s.at == 0 && s.won && s.difficulty >= top && s.seals.as_ref().is_some_and(|v| meta.seals.iter().all(|m| v.contains(&m.id)));
        id == crate::stages::RUSH || r.sealed || (r.best_difficulty >= top as i32 && self.scores.get(id).is_some_and(|l| l.iter().any(old)))
    }

    /// Prestige : tout recommence de zero (stages, personnages, boutique, reliques, rubis...). Restent le joueur
    /// (nom, portrait, cles et sauvegarde en ligne), le titre offert a la Grande Fee avec son cadre, les meilleures
    /// parties, les recompenses du defi pas encore reclamees, les armes, les fusions et le Bestiaire (1.7.1), les auras (1.5.2), `keep_past` et les trophees (1.5.4), et ce
    /// que la fee a deja explique.
    pub fn ascend(&mut self, level: u32) {
        let old = std::mem::replace(self, Profile::new());
        self.quest_open = crate::quest::open(&old);
        (self.quest, self.quest_over, self.quests, self.quest_bag) = (old.quest.clone(), old.quest_over, old.quests.clone(), old.quest_bag.clone());
        self.prestige = level.min(PRESTIGE_DARK);
        self.keep_past(&old);
        self.keep_arms(&old);
        self.bestiary_past = old.bestiary_past;
        for (id, n) in &old.bestiary {
            *self.bestiary_past.entry(id.clone()).or_default() += n;
        }
        self.prestige_runs = old.totals.runs;
        (self.trophies_done, self.trophies_due, self.trophy_best) = (old.trophies_done, old.trophies_due, old.trophy_best);
        (self.title_music, self.shuffle, self.shuffle_off) = (old.title_music, old.shuffle, old.shuffle_off);
        self.slot = old.slot;
        // portrait de Magikarp : il part avec le personnage
        self.avatar = if old.avatar < crate::players::CARP_AVATAR { old.avatar } else { 0 };
        self.name = old.name;
        self.named_at = old.named_at;
        self.named_online = old.named_online;
        self.player_key = old.player_key;
        self.champ_key = old.champ_key;
        self.old_keys = old.old_keys;
        self.cloud = old.cloud;
        self.words = old.words;
        self.words_told = old.words_told;
        self.words_new = old.words_new;
        self.proud_told = old.proud_told;
        self.cloud_off = old.cloud_off;
        self.seen = old.seen;
        self.auto_publish_off = old.auto_publish_off;
        self.title = old.title;
        self.title_worn = old.title_worn;
        self.title_at = old.title_at;
        self.title_due = old.title_due;
        self.scores = old.scores;
        self.coop_scores = old.coop_scores;
        self.daily_runs = old.daily_runs;
        self.daily_days = old.daily_days;
        self.claim = old.claim;
        self.born = old.born;
        self.carp_given = old.carp_given;
        self.gift = old.gift;
        self.fairy_tip = old.fairy_tip;
        self.fairy_intro = old.fairy_intro;
        self.daily_told = old.daily_told;
        self.keg_told = old.keg_told;
        self.merchant_told = old.merchant_told;
        self.fav_chars = old.fav_chars;
        self.char_presets = old.char_presets;
        // 1.5.2 : les auras restent, et a qui elles sont donnees
        self.aura = old.aura;
        self.auras = old.auras;
        self.aura_party = old.aura_party;
        self.auras_seen = old.auras_seen;
        // Triforce entiere : la musique cachee du juke-box devient celle de l'ecran titre (il peut en changer)
        if self.prestige >= PRESTIGE_MAX {
            self.title_music = if self.prestige >= PRESTIGE_DARK { DARK_MUSIC } else { PRESTIGE_MUSIC }.into();
        }
        self.seed_chance();
    }

    /// Heros mis a l'abri par la fee, juste apres `ascend` ; ceux de la boutique (`bought`) restent achetes.
    pub fn shelter(&mut self, ids: &[String], bought: impl Fn(&str) -> bool) {
        self.saved_chars = ids.iter().cloned().collect();
        self.chars_bought.extend(ids.iter().filter(|id| bought(id)).cloned());
    }

    /// Une partie a ete jouee depuis le dernier prestige.
    pub fn settled(&self) -> bool {
        self.prestige == 0 || self.totals.runs > self.prestige_runs
    }

    /// Ecran titre du prestige cache : triforce noire et rouge autour.
    pub fn dark_title(&self) -> bool {
        self.prestige >= PRESTIGE_DARK && !self.title_calm
    }

    /// D'un ecran titre a l'autre ; la musique suit, sauf si le joueur en a choisi une autre au juke-box.
    pub fn flip_title(&mut self) {
        let songs = [DARK_MUSIC, PRESTIGE_MUSIC];
        if self.title_music == songs[self.title_calm as usize] {
            self.title_music = songs[!self.title_calm as usize].into();
        }
        self.title_calm = !self.title_calm;
    }

    /// Cadeau sans message : il garde son portrait, celui de Magikarp s'ajoute a son choix.
    pub fn take_carp(&mut self) {
        self.carp_given = true;
        self.chars_bought.insert(crate::carp::ID.to_string());
        self.new_chars.insert(crate::carp::ID.to_string());
    }

    /// Portraits que ce joueur peut choisir : tous, celui de Magikarp seulement avec le personnage.
    pub fn avatars(&self) -> usize {
        if self.chars_bought.contains(crate::carp::ID) { crate::players::AVATAR_COUNT } else { crate::players::CARP_AVATAR }
    }

    /// Ajoute une partie aux meilleurs scores du stage (coop : a ceux de son nombre de joueurs) ; renvoie
    /// sa place (0 = record) si elle est gardee.
    pub fn add_score(&mut self, map: &str, rec: ScoreRecord) -> Option<usize> {
        let list = match rec.team.len() {
            0 | 1 => self.scores.entry(map.to_string()).or_default(),
            n => self.coop_scores.entry(coop_key(map, n)).or_default(),
        };
        let k = list.iter().position(|r| rec.score > r.score).unwrap_or(list.len());
        if k >= KEEP_SCORES {
            return None;
        }
        list.insert(k, rec);
        list.truncate(KEEP_SCORES);
        Some(k)
    }

    /// 1.4.2 : partie du defi du jour `rec.daily` : gardee si c'est la meilleure de ce jour. Renvoie si elle
    /// est gardee, et le replay a effacer (partie remplacee, ou la plus ancienne sortie de la liste).
    pub fn add_daily(&mut self, rec: ScoreRecord) -> (bool, Option<String>) {
        let day = rec.day();
        if let Some(k) = self.daily_runs.iter().position(|r| r.day() == day) {
            if rec.score <= self.daily_runs[k].score {
                return (false, None);
            }
            return (true, std::mem::replace(&mut self.daily_runs[k], rec).replay);
        }
        let k = self.daily_runs.iter().position(|r| r.day() < day).unwrap_or(self.daily_runs.len());
        self.daily_runs.insert(k, rec);
        let out = if self.daily_runs.len() > KEEP_DAILY { self.daily_runs.pop() } else { None };
        (k < KEEP_DAILY, out.and_then(|r| r.replay))
    }

    /// Master Quest finie : gardee si elle est parmi les meilleures.
    pub fn add_quest(&mut self, d: crate::quest::Done) {
        self.quest_over = self.quest_over.max(d.seed);
        match self.quests.iter_mut().find(|q| q.seed == d.seed) {
            Some(q) => q.sent |= d.sent,
            None => {
                let k = self.quests.iter().position(|q| d.better(q)).unwrap_or(self.quests.len());
                self.quests.insert(k, d);
                self.quests.truncate(crate::quest::KEPT);
            }
        }
    }

    /// Meilleures parties d'un stage : solo (`players` 1) ou coop a `players`.
    pub fn score_list(&self, map: &str, players: usize) -> &[ScoreRecord] {
        let l = if players > 1 { self.coop_scores.get(&coop_key(map, players)) } else { self.scores.get(map) };
        l.map_or(&[], |v| v.as_slice())
    }

    pub fn score_list_mut(&mut self, map: &str, players: usize) -> Option<&mut Vec<ScoreRecord>> {
        if players > 1 {
            self.coop_scores.get_mut(&coop_key(map, players))
        } else {
            self.scores.get_mut(map)
        }
    }

    /// Sauvegarde en ligne jouee sur deux appareils (worker/save.js refuse l'envoi croise) : la
    /// progression de `o` rejoint celle-ci. Achats, deblocages et jours joues : reunis ; compteurs,
    /// rubis et niveaux : le plus haut ; meilleures parties : les deux listes ; reglages : ceux d'ici.
    // shortcut: les compteurs (parties, ennemis...) prennent le plus haut au lieu de s'additionner ; seuls
    // les rubis ont une base commune (`CloudLink.rupees`), a etendre aux compteurs si ca gene.
    /// Conflit a l'envoi : reunit avec la version du serveur (`code` : son code d'export). Si c'est notre
    /// propre envoi reste sans reponse, ses rubis servent de base.
    pub fn merge_server(&mut self, o: &Profile, code: &str) {
        if let Some(c) = &mut self.cloud {
            if let Some((h, r)) = c.sent.take() {
                if h == code_hash(code) {
                    c.rupees = Some(r);
                }
            }
        }
        self.merge(o);
    }

    pub fn merge(&mut self, o: &Profile) {
        // 1.5.0 : prestige pris sur un seul des deux appareils : la progression d'avant ne revient pas
        let crossed = o.prestige != self.prestige;
        let reset;
        let o = if o.prestige < self.prestige {
            let mut p = o.clone();
            p.ascend(self.prestige);
            reset = p;
            &reset
        } else {
            o
        };
        if self.prestige != o.prestige {
            self.ascend(o.prestige);
        }
        fn top<K: Ord + Clone, V: Ord + Copy>(a: &mut BTreeMap<K, V>, b: &BTreeMap<K, V>) {
            for (k, &v) in b {
                let e = a.entry(k.clone()).or_insert(v);
                *e = (*e).max(v);
            }
        }
        fn scores(a: &mut BTreeMap<String, Vec<ScoreRecord>>, b: &BTreeMap<String, Vec<ScoreRecord>>) {
            for (k, list) in b {
                let mine = a.entry(k.clone()).or_default();
                for r in list {
                    let same = |m: &ScoreRecord| m.score == r.score && m.time == r.time && m.kills == r.kills && m.character == r.character;
                    match mine.iter_mut().find(|m| same(m)) {
                        Some(m) => m.published |= r.published,
                        None => mine.push(r.clone()),
                    }
                }
                mine.sort_by_key(|x| std::cmp::Reverse(x.score));
                mine.truncate(KEEP_SCORES);
            }
        }
        self.version = self.version.max(o.version);
        for (k, s) in &o.stages {
            let m = self.stages.entry(k.clone()).or_insert_with(|| s.clone());
            m.wins = m.wins.max(s.wins);
            m.runs = m.runs.max(s.runs);
            if s.best_time > 0.0 && (m.best_time <= 0.0 || s.best_time < m.best_time) {
                m.best_time = s.best_time;
            }
            m.best_difficulty = m.best_difficulty.max(s.best_difficulty);
            m.sealed |= s.sealed;
        }
        self.rupees = match self.cloud.as_ref().and_then(|c| c.rupees).filter(|_| !crossed) {
            Some(base) => (self.rupees as i128 + o.rupees as i128 - base as i128).max(0) as u64,
            None => self.rupees.max(o.rupees),
        };
        top(&mut self.shop, &o.shop);
        top(&mut self.bestiary, &o.bestiary);
        top(&mut self.bestiary_past, &o.bestiary_past);
        top(&mut self.armory, &o.armory);
        top(&mut self.char_runs, &o.char_runs);
        for (id, m) in &o.char_log {
            self.char_log.entry(id.clone()).or_default().keep(m);
        }
        for (a, b) in [
            (&mut self.relics, &o.relics),
            (&mut self.blessings, &o.blessings),
            (&mut self.seals, &o.seals),
            (&mut self.evolutions, &o.evolutions),
            (&mut self.new_chars, &o.new_chars),
            (&mut self.weapons, &o.weapons),
            (&mut self.wardrobe, &o.wardrobe),
            (&mut self.chars_bought, &o.chars_bought),
            (&mut self.saved_chars, &o.saved_chars),
            (&mut self.jukebox, &o.jukebox),
            (&mut self.figurines, &o.figurines),
            (&mut self.fav_chars, &o.fav_chars),
            (&mut self.stat_sets, &o.stat_sets),
            (&mut self.start_weapons, &o.start_weapons),
            (&mut self.seen, &o.seen),
        ] {
            a.extend(b.iter().cloned());
        }
        self.daily_days.extend(o.daily_days.iter().copied());
        // presets : ceux d'ici ; ceux de l'autre appareil dans les cases libres
        for (k, f) in o.char_presets.iter().enumerate().filter(|(_, f)| !f.is_empty()) {
            if self.char_presets.contains(f) {
                continue;
            }
            self.char_presets.resize(self.char_presets.len().max(k + 1), Default::default());
            if self.char_presets[k].is_empty() {
                self.char_presets[k] = f.clone();
            }
        }
        self.keep_keys(o);
        for (k, &v) in &o.skins {
            self.skins.entry(k.clone()).or_insert(v);
        }
        for (a, b) in [(&mut self.auras, &o.auras), (&mut self.char_stats, &o.char_stats), (&mut self.char_weapons, &o.char_weapons)] {
            for (k, v) in b {
                a.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        let (t, u) = (&mut self.totals, &o.totals);
        t.runs = t.runs.max(u.runs);
        t.wins = t.wins.max(u.wins);
        t.deaths = t.deaths.max(u.deaths);
        t.kills = t.kills.max(u.kills);
        t.bosses = t.bosses.max(u.bosses);
        t.elites = t.elites.max(u.elites);
        t.time = t.time.max(u.time);
        t.rupees = t.rupees.max(u.rupees);
        t.banked = t.banked.max(u.banked);
        t.best_level = t.best_level.max(u.best_level);
        t.chests = t.chests.max(u.chests);
        t.captured = t.captured.max(u.captured);
        t.best_score = t.best_score.max(u.best_score);
        self.prestige_runs = self.prestige_runs.max(o.prestige_runs);
        self.trophies_done |= o.trophies_done;
        self.trophies_due |= o.trophies_due;
        top(&mut self.trophy_best, &o.trophy_best);
        scores(&mut self.scores, &o.scores);
        scores(&mut self.coop_scores, &o.coop_scores);
        for r in &o.daily_runs {
            self.add_daily(r.clone());
        }
        // Master Quest : une quete finie sur un appareil ne reprend pas sur l'autre ; sinon la plus avancee
        o.quests.iter().for_each(|q| self.add_quest(q.clone()));
        self.quest_open |= o.quest_open;
        if self.quest_bag.is_empty() || o.quest_over > self.quest_over {
            self.quest_bag = o.quest_bag.clone();
        }
        self.quest_over = self.quest_over.max(o.quest_over);
        let far = |q: &crate::quest::Run| (q.dead, q.wins, q.ready, q.retried, q.started, q.seed);
        self.quest = [self.quest.take(), o.quest.clone()].into_iter().flatten().filter(|q| q.dead || q.seed > self.quest_over).max_by_key(far);
        self.title = self.title.max(o.title);
        // effet du pseudo : le dernier choix l'emporte
        if o.title_at > self.title_at {
            (self.title_worn, self.title_at) = (o.title_worn, o.title_at);
        }
        self.title_due |= o.title_due;
        self.fairy_tip |= o.fairy_tip;
        self.fairy_intro |= o.fairy_intro;
        self.ending |= o.ending;
        self.ending_minish |= o.ending_minish;
        self.daily_told |= o.daily_told;
        self.keg_told |= o.keg_told;
        self.merchant_told |= o.merchant_told;
        self.words_told |= o.words_told;
        self.proud_told |= o.proud_told;
        self.gift |= o.gift;
        self.born = self.born.min(o.born);
        self.carp_given |= o.carp_given;
        self.prestige_told |= o.prestige_told;
        // renomme sur l'autre appareil : son nom l'emporte ; `named_online` reste celui d'ici, si bien que
        // le nom repart au serveur depuis cet appareil (ses parties jouees sous l'ancien nom le rejoignent)
        if o.named_at > self.named_at && o.name != self.name {
            let old = std::mem::replace(&mut self.name, o.name.clone());
            self.rename_in_records(&old, &o.name);
        }
        self.named_at = self.named_at.max(o.named_at);
    }

    /// Renommage local : date, et sauvegarde en ligne a renvoyer (les autres appareils prennent le nom).
    pub fn renamed(&mut self, old: &str) {
        self.rename_in_records(old, &self.name.clone());
        self.named_at = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if let Some(c) = &mut self.cloud {
            c.dirty = true;
        }
    }

    /// Cles de `o` que ce profil ne porte pas : gardees pour rattacher leurs parties en ligne.
    pub fn keep_keys(&mut self, o: &Profile) {
        for k in std::iter::once(&o.player_key).chain(&o.old_keys) {
            if !k.is_empty() && *k != self.player_key && !self.old_keys.contains(k) {
                self.old_keys.push(k.clone());
            }
        }
    }

    /// Profil renomme : son nom dans les equipes de ses parties de coop aussi.
    pub fn rename_in_records(&mut self, old: &str, new: &str) {
        for r in self.coop_scores.values_mut().flatten() {
            for n in r.team.iter_mut().filter(|n| *n == old) {
                *n = new.to_string();
            }
        }
    }

    pub fn to_text(&self) -> String {
        let cfg = ron::ser::PrettyConfig::new().depth_limit(3);
        let body = ron::ser::to_string_pretty(self, cfg).unwrap_or_default();
        format!("// Profil du joueur : progression, boutique, bestiaire. Ne pas modifier pendant une partie.\n{body}\n")
    }

    /// Enregistre un changement : sur l'appareil, et a envoyer a la sauvegarde en ligne des le retour aux
    /// menus (1.3.1 : avant, seules les parties l'etaient ; un achat pouvait etre ecrase par l'autre appareil).
    pub fn save(&mut self, root: &Path) {
        if let Some(c) = &mut self.cloud {
            c.dirty = true;
        }
        self.save_synced(root);
    }

    /// Enregistre sans rien a envoyer : reponse du serveur deja appliquee, ou petite marque (message de la fee, menu vu) qui
    /// partira avec la prochaine partie ou le prochain achat.
    pub fn save_synced(&self, root: &Path) {
        // replay en cours : le profil du spectateur n'est jamais ecrit
        if crate::replay::watching() {
            return;
        }
        match self.try_save(root) {
            Ok(()) => UNSAVED.store(0, Ordering::Relaxed),
            Err(e) => {
                log::warn!("enregistrement du profil impossible : {e}");
                let _ = UNSAVED.compare_exchange(0, 1, Ordering::Relaxed, Ordering::Relaxed);
            }
        }
    }

    pub fn try_save(&self, root: &Path) -> Result<(), String> {
        storage::write(root, &slot_file(self.slot), &self.to_text())
    }

    pub fn won(&self, stage: &str) -> bool {
        self.stages.get(stage).is_some_and(|r| r.wins > 0)
    }

    pub fn shop_level(&self, id: &str) -> u32 {
        self.shop.get(id).copied().unwrap_or(0)
    }

    /// Copie de securite avant un prestige (`profile_1.prestige1.ron`) : en cas de regret, et pour `recover_time`.
    pub fn backup_prestige(&self, root: &Path) {
        if let Err(e) = storage::write(root, &prestige_file(self.slot, self.prestige + 1), &self.to_text()) {
            log::warn!("copie d'avant le prestige impossible : {e}");
        }
    }

    /// Code d'export : le profil entier, en texte copiable (base64).
    pub fn export_code(&self) -> String {
        // sans le lien en ligne : un code partage ne donne pas la cle de la sauvegarde
        let mut p = self.clone();
        p.cloud = None;
        p.words.clear();
        p.cloud_off = false;
        p.claim = 0;
        format!("ASTP1:{}", b64::encode(p.to_text().as_bytes()))
    }

    /// Lit un code d'export ; None s'il est invalide.
    pub fn import_code(code: &str) -> Option<Profile> {
        let body = code.trim().strip_prefix("ASTP1:")?;
        let bytes = b64::decode(body)?;
        let text = String::from_utf8(bytes).ok()?;
        let mut p: Profile = ron::from_str(&text).ok()?;
        // code d'une version precedente : memes migrations qu'un profil lu sur le disque
        p.migrate();
        if p.name.is_empty() {
            p.name = DEFAULT_NAME.to_string();
        }
        Some(p)
    }
}

/// Dernier enregistrement d'un profil : 0 reussi, 1 echoue, 2 echoue et dit au joueur.
static UNSAVED: AtomicU8 = AtomicU8::new(0);

/// Le profil n'a pas pu etre enregistre (stockage plein ou bloque) : a dire au joueur, une fois jusqu'au prochain succes.
pub fn unsaved() -> bool {
    UNSAVED.compare_exchange(1, 2, Ordering::Relaxed, Ordering::Relaxed).is_ok()
}

/// Emplacement du joueur actif.
pub fn active_slot(root: &Path) -> usize {
    storage::read(root, INDEX).and_then(|t| ron::from_str::<Index>(&t).ok()).map(|i| i.active).unwrap_or(0).min(SLOTS - 1)
}

pub fn set_active(root: &Path, slot: usize) {
    let body = ron::to_string(&Index { active: slot }).unwrap_or_default();
    let text = format!("// Joueur actif (emplacement 0 a {}).\n{body}\n", SLOTS - 1);
    if let Err(e) = storage::write(root, INDEX, &text) {
        log::warn!("enregistrement du joueur actif impossible : {e}");
    }
}

/// Efface un emplacement.
pub fn delete_slot(root: &Path, slot: usize) {
    storage::remove(root, &slot_file(slot));
}

/// Les 5 emplacements (None = libre).
pub fn all_slots(root: &Path) -> Vec<Option<Profile>> {
    (0..SLOTS).map(|k| Profile::load_slot(root, k)).collect()
}

/// Score d'une partie : ennemis x10 x poids de vie + secondes x10 + boss x2500 + victoire 15000 (1.3.3 ; avant 1000 et 5000), puis le
/// multiplicateur (difficulte et Sceaux de Ganon). Poids en centiemes, calcul entier : le serveur refait
/// exactement le meme (worker/index.js, expectedScore). 1.1.4, `boss` (ennemis vaincus et temps a
/// l'apparition du boss final, bonus de vitesse en %) : farmer pendant le boss ne rapporte plus rien,
/// le vaincre vite rapporte jusqu'a +50 %.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn score(
    kills: u32,
    time: f32,
    bosses: u32,
    won: bool,
    mult: f32,
    kw: Option<f32>,
    boss: Option<(u32, f32, u32)>,
    falls: Option<u32>,
    difficulty: usize,
    seals: Option<usize>,
) -> u64 {
    score_parts(kills, time, bosses, won, mult, kw, boss, falls, difficulty, seals).total()
}

/// 1.2.3 : bonus d'une victoire sans chute, puis avec une seule (fee en bouteille), par difficulte (Facile a
/// Heros) ; ajoute apres le multiplicateur (les Sceaux ne le changent pas). Le serveur a le meme (CLEAN_BONUS).
pub const CLEAN_BONUS: [[u64; 2]; 4] = [[50_000, 20_000], [100_000, 40_000], [150_000, 60_000], [250_000, 100_000]];

/// Detail du score (bilan de fin de partie) : points des ennemis, du temps, des boss et de la victoire,
/// bonus de vitesse (%) et multiplicateur. `total` est le score lui-meme.
/// 1.2.3 : le serveur renvoie le meme detail (memes noms) pour chaque partie des classements.
#[derive(Default, Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct ScoreParts {
    pub kills: u64,
    pub time: u64,
    pub bosses: u64,
    pub won: u64,
    pub fast: u32,
    /// Bonus sans chute (`CLEAN_BONUS`), ajoute apres le multiplicateur.
    pub clean: u64,
    pub mult: f32,
    /// 1.4.1 : ennemis hors du bonus de vitesse (20 points chacun) ; absent des scores d'avant.
    #[serde(default)]
    pub flat: bool,
    /// 1.5.1 : points des rubis, ajoutes apres le multiplicateur.
    #[serde(default)]
    pub rupees: u64,
    /// 1.6.1 : part de `rupees` qui vient des fusions (deja comptee dans `rupees` : une ligne a part dans le detail).
    #[serde(default)]
    pub fusions: u64,
    /// 1.6.1 : combo et vitesse sur le boss du milieu : points avant le multiplicateur, hors du bonus de vitesse du boss final ;
    /// `mid_fight` : secondes de ce combat (0 : pas vaincu).
    #[serde(default)]
    pub combo: u64,
    #[serde(default)]
    pub mid: u64,
    #[serde(default)]
    pub mid_fight: f32,
    /// 1.5.2 : points du mini-boss, ajoutes apres le multiplicateur.
    #[serde(default)]
    pub guest: u64,
    /// 1.5.1 : instant de la mort du boss final et duree du combat (secondes) ; 0 : inconnus.
    #[serde(default)]
    pub down: f32,
    #[serde(default)]
    pub fight: f32,
}

/// 1.5.1 : points d'un rubis, et du temps d'une partie gagnee (avant : 10 par seconde, comme une partie perdue). Le serveur
/// a les memes (worker/index.js, scoreParts).
pub const RUPEE_POINTS: u64 = 10;
pub const WON_TIME: u64 = 10_000;
/// 1.6.1 : rubis d'une fusion (`fusion_rupees` de `data/rules.ron`) : leur nombre dans le detail du score.
pub const FUSION_RUPEES: u64 = 500;

/// 1.5.2 : mini-boss (ennemi) vaincu : points, sans multiplicateur, et ses stages. Le serveur a les memes (GUESTS).
pub const GUESTS: [(&str, u64, &[&str]); 8] = [
    ("shadow_link", 25_000, &["hyrule_field", "desert", "death_mountain"]),
    ("shadow_zelda", 50_000, &["hyrule_castle", "dark_palace", "swamp"]),
    ("kammy", 100_000, &["lost_woods", "thieves_town", "ice_lake"]),
    ("guardian_stalker", 150_000, &["pyramid"]),
    ("gay_link", 676_767, &["pyramid_wtf"]),
    // stages du DLC
    ("mc_keaton", 60_000, &["mc_hyrule_field", "mc_minish_woods", "mc_melari_mine"]),
    ("mc_darknut_chief", 110_000, &["mc_castor_wilds", "mc_royal_valley", "mc_wind_ruins"]),
    ("mc_keaton_silver", 160_000, &["mc_dark_castle"]),
];

pub fn guest_points(map: &str, won: bool) -> Option<u64> {
    GUESTS.iter().find(|g| won && g.2.contains(&map)).map(|g| g.1)
}

/// Texte du nom du mini-boss qui vaut `points` (chacun a les siens).
pub fn guest_name(points: u64) -> String {
    format!("enemy.{}", GUESTS.iter().find(|g| g.1 == points).map_or("kammy", |g| g.0))
}

impl ScoreParts {
    /// 1.6.1 : ennemis comptes dans le score (vaincus avant le boss final), retrouves d'apres leurs points et le poids `kw`
    /// (`Meta::kill_weight`) : le serveur ne garde que le total de la partie. None : scores d'avant la 1.4.1, ou regles changees.
    pub fn counted_kills(&self, kw: f32, total: u32) -> Option<u32> {
        let kwc = (kw.max(0.0) * 100.0).round() as u64;
        let n = (self.kills * 5).div_ceil(kwc.max(1));
        (self.flat && kwc > 0 && n <= total as u64 && n * kwc / 5 == self.kills).then_some(n as u32)
    }

    pub fn total(&self) -> u64 {
        let base = if self.flat {
            self.kills + (self.time + self.bosses + self.won) * (100 + self.fast as u64) / 100
        } else {
            (self.kills + self.time + self.bosses + self.won) * (100 + self.fast as u64) / 100
        } + self.combo + self.mid;
        (base as f64 * self.mult.max(0.0) as f64).round() as u64 + self.rupees + self.guest + self.clean
    }

    /// 1.6.1 : combo (`combo` : quarts d'ennemi, chacun le quart des points d'un ennemi) et duree du combat contre le boss du milieu.
    /// Le serveur calcule de meme (worker/index.js, scoreParts).
    pub fn add_run(&mut self, combo: Option<u32>, kw: Option<f32>, mid: Option<f32>, difficulty: usize, seals: Option<usize>) {
        self.combo = combo.unwrap_or(0) as u64 * kill_cents(kw) / 20;
        if let (Some(secs), Some(n)) = (mid, seals) {
            self.mid = boss_bonus(difficulty, n).0 * 2 * speed_bonus(secs) as u64 / 100;
            self.mid_fight = secs;
        }
    }

    /// Regles de la 1.5.1 (`rupees` connus) : les rubis comptent, et le temps d'une partie gagnee vaut toujours autant.
    pub fn add_rupees(&mut self, rupees: Option<u32>) {
        let Some(n) = rupees else { return };
        self.rupees = n as u64 * RUPEE_POINTS;
        if self.won > 0 {
            self.time = WON_TIME;
        }
    }
}

/// Poids d'un ennemi vaincu, en centiemes.
fn kill_cents(kw: Option<f32>) -> u64 {
    kw.map_or(100, |w| (w.max(0.0) * 100.0).round() as u64)
}

/// Detail d'un score garde, recalcule ; seulement s'il redonne le score (anciennes formules : rien).
/// 1.4.1 : le nombre de Sceaux (points des boss en Heros) n'est pas garde : celui qui redonne le score.
pub fn parts_of(r: &ScoreRecord) -> Option<ScoreParts> {
    let tries: Vec<Option<usize>> = if crate::update::is_newer(&r.version, "1.4.0") { (0..=6).map(Some).collect() } else { vec![None] };
    tries.into_iter().map(|n| r.parts(n)).find(|p| p.total() == r.score)
}

#[allow(clippy::too_many_arguments)]
pub fn score_parts(
    kills: u32,
    time: f32,
    bosses: u32,
    won: bool,
    mult: f32,
    kw: Option<f32>,
    boss: Option<(u32, f32, u32)>,
    falls: Option<u32>,
    difficulty: usize,
    seals: Option<usize>,
) -> ScoreParts {
    let (kills, time, fast) = boss.unwrap_or((kills, time, 0));
    let (boss_pts, win_pts) = seals.map_or((BOSS_POINTS, WIN_POINTS), |n| boss_bonus(difficulty, n));
    let kwc = kill_cents(kw);
    ScoreParts {
        // 1.4.1 : 20 points par ennemi (10 avant), que le bonus de vitesse ne multiplie plus
        kills: kills as u64 * kwc * if seals.is_some() { 2 } else { 1 } / 10,
        time: (time.max(0.0) as u64) * 10,
        bosses: bosses as u64 * boss_pts,
        won: if won { win_pts } else { 0 },
        fast,
        clean: falls.filter(|_| won).and_then(|f| CLEAN_BONUS.get(difficulty)?.get(f as usize).copied()).unwrap_or(0),
        mult,
        flat: seals.is_some(),
        rupees: 0,
        fusions: 0,
        combo: 0,
        mid: 0,
        mid_fight: 0.0,
        guest: 0,
        down: 0.0,
        fight: 0.0,
    }
}

/// 1.3.3 : points de chaque boss vaincu et de la victoire (avant : 1000 et 5000). Le serveur a les memes
/// pour les versions apres 1.3.2 (worker/index.js, BONUS2_AFTER).
pub const BOSS_POINTS: u64 = 2500;
pub const WIN_POINTS: u64 = 15_000;

/// 1.4.1 : points de chaque boss vaincu et de la victoire selon la difficulte (Facile a Heros) ; en Heros,
/// chaque Sceau de Ganon en ajoute (6 Sceaux : 50 000 et 100 000). `seals` absent des scores d'avant :
/// BOSS_POINTS et WIN_POINTS. Le serveur a le meme bareme (worker/index.js, bossBonus).
pub fn boss_bonus(difficulty: usize, seals: usize) -> (u64, u64) {
    match difficulty {
        0 => (2_500, 15_000),
        1 => (5_000, 15_000),
        2 => (10_000, 30_000),
        _ => {
            let n = seals.min(6) as u64;
            (20_000 + 5_000 * n, 50_000 + (50_000 * n / 6).div_ceil(1_000) * 1_000)
        }
    }
}

/// 1.1.4 : bonus de vitesse (%) pour un boss final vaincu `secs` secondes apres son apparition, rien apres
/// 1 min. 1.2.3 : +100 % en moins de 5 s, 8 % de moins par tranche de 5 s (avant : +50 %, 4 % de moins).
pub fn speed_bonus(secs: f32) -> u32 {
    let tier = (secs.max(0.0) / 5.0) as u32;
    if tier < 12 { 100 - 8 * tier } else { 0 }
}

/// Cle des parties de coop : stage et nombre de joueurs.
pub fn coop_key(map: &str, players: usize) -> String {
    format!("{map}/{players}")
}

/// Base64 standard (sans dependance).
mod b64 {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(data: &[u8]) -> String {
        let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
        for c in data.chunks(3) {
            let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
            out.push(T[(n >> 18) as usize & 63] as char);
            out.push(T[(n >> 12) as usize & 63] as char);
            out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
            out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
        }
        out
    }

    pub fn decode(s: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(s.len() / 4 * 3);
        let mut buf = 0u32;
        let mut bits = 0;
        for ch in s.bytes() {
            if ch == b'=' {
                break;
            }
            if ch.is_ascii_whitespace() {
                continue;
            }
            let v = T.iter().position(|&t| t == ch)? as u32;
            buf = buf << 6 | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((buf >> bits) as u8);
                buf &= (1 << bits) - 1;
            }
        }
        Some(out)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn roundtrip() {
            for s in ["", "a", "ab", "abc", "abcd", "Profil é ✓"] {
                assert_eq!(super::decode(&super::encode(s.as_bytes())).unwrap(), s.as_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_win_opens_no_stage() {
        let ids: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        let mut p = Profile::new();
        // defi du jour gagne sur un stage encore ferme : ni lui ni le suivant ne s'ouvrent
        assert!(!p.stages.entry("c".into()).or_default().played(true, true, 600.0, 2, false));
        assert!(!p.won("c") && [2, 3].iter().all(|&k| !crate::stages::unlocked(&ids, &p, k)));
        // la vraie victoire est bien la premiere ; ensuite, le defi compte comme avant
        let r = p.stages.get_mut("c").unwrap();
        assert!(r.played(true, false, 700.0, 1, false) && !r.played(true, true, 650.0, 2, false) && !r.played(false, false, 9.0, 3, true));
        assert_eq!((r.runs, r.wins, r.best_time, r.best_difficulty, r.sealed), (4, 2, 650.0, 2, false));
        assert!(crate::stages::unlocked(&ids, &p, 3));
    }

    #[test]
    fn combo_and_mid_boss_points() {
        let base = || score_parts(1000, 600.0, 2, true, 5.0, Some(1.0), Some((900, 570.0, 100)), Some(0), 2, Some(6));
        let mut p = base();
        // tous les ennemis a x1,5 : la moitie de leurs points en plus
        p.add_run(Some(1800), Some(1.0), Some(5.62), 2, Some(6));
        assert_eq!((p.combo, p.kills, p.mid), (9_000, 18_000, 18_400));
        // avant le multiplicateur, sans le bonus de vitesse du boss final
        assert_eq!(p.total() - base().total(), (9_000 + 18_400) * 5);
        // trop lent, ou partie d'avant : rien
        p.add_run(None, None, Some(61.0), 2, Some(6));
        assert_eq!(p.total(), base().total());
    }

    #[test]
    fn boss_bonus_by_difficulty_and_seals() {
        // meme bareme que le serveur (worker/test.mjs)
        assert_eq!([0, 1, 2].map(|d| boss_bonus(d, 6)), [(2_500, 15_000), (5_000, 15_000), (10_000, 30_000)]);
        assert_eq!([0, 1, 3, 6].map(|n| boss_bonus(3, n)), [(20_000, 50_000), (25_000, 59_000), (35_000, 75_000), (50_000, 100_000)]);
        assert_eq!(score(1000, 600.0, 2, true, 1.0, None, None, None, 3, Some(3)), 20_000 + 6_000 + 70_000 + 75_000);
        // ennemis hors du bonus de vitesse (+50 %)
        assert_eq!(score(1000, 600.0, 2, true, 1.0, None, Some((1000, 600.0, 50)), None, 1, Some(0)), 20_000 + (6_000 + 10_000 + 15_000) * 3 / 2);
        assert_eq!(score(1000, 600.0, 2, true, 1.0, None, None, None, 3, None), 10_000 + 6_000 + 5_000 + 15_000);
    }

    /// 1.5.1 : bracelets de force en trop rembourses une seule fois, meme si un appareil reste en 1.5.0 les renvoie.
    #[test]
    fn extra_bracelets_are_refunded_once() {
        let with = |might, hourglass| {
            let mut p = Profile::new();
            p.shop.extend([("might".to_string(), might), ("cooldown".to_string(), hourglass)]);
            p.rupees = 100;
            p
        };
        for (might, back) in [(5, 2130), (4, 820), (3, 0), (1, 0)] {
            let mut p = with(might, 3);
            p.migrate();
            assert_eq!((p.shop_level("might"), p.shop_level("cooldown"), p.rupees), (might.min(3), 1, 100 + back));
            p.migrate();
            assert_eq!(p.rupees, 100 + back, "deux fois");
            // l'autre appareil, en 1.5.0, a recu la marque et renvoie ses cinq niveaux
            let mut old = with(5, 3);
            old.shop.extend(p.shop.get("might_refund").map(|&n| ("might_refund".to_string(), n)));
            old.migrate();
            let whole = if might == 5 { 0 } else if might == 4 { 1310 } else { 2130 };
            assert_eq!(old.rupees, 100 + whole);
            p.merge(&old);
            assert_eq!((p.shop_level("might"), p.shop_level("cooldown")), (3, 1));
        }
        // deux appareils lies, mis a jour chacun de son cote : 50 rubis gagnes sur l'un, 30 sur l'autre, un seul remboursement ;
        // le serveur peut aussi avoir garde la sauvegarde d'avant (`import_code` la met a jour)
        let device = |gain| {
            let mut p = with(5, 3);
            p.cloud = Some(CloudLink { rupees: Some(100), ..Default::default() });
            p.rupees += gain;
            p
        };
        let (mut a, b) = (device(50), device(30));
        a.migrate();
        a.merge(&Profile::import_code(&b.export_code()).expect("code"));
        assert_eq!((a.rupees, a.shop_level("might")), (100 + 2130 + 80, 3));
        // prix : ceux de la boutique d'avant (200, x1,6 par niveau, arrondi a 10)
        let price = |l: i32| ((200.0f32 * 1.6f32.powi(l) / 10.0).round() * 10.0) as u64;
        assert_eq!((price(3), price(4)), (820, 1310));
    }

    /// 1.5.5 : troisieme niveau des Bottes rembourse une seule fois, au prix paye.
    #[test]
    fn third_boots_are_refunded_once() {
        for (lv, back) in [(3, 510), (2, 0), (1, 0)] {
            let mut p = Profile::new();
            (p.rupees, _) = (100, p.shop.insert("speed".into(), lv));
            p.migrate();
            p.migrate();
            assert_eq!((p.shop_level("speed"), p.rupees), (lv.min(2), 100 + back));
            // un appareil reste en 1.5.4 renvoie ses trois niveaux
            let mut old = p.clone();
            old.shop.insert("speed".into(), 3);
            let had = if back > 0 { 0 } else { 510 };
            old.migrate();
            assert_eq!((old.shop_level("speed"), old.rupees), (2, p.rupees + had));
        }
        assert_eq!((200.0f32 * 1.6f32.powi(2) / 10.0).round() * 10.0, 510.0);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = crate::meta::Meta::load(&root);
        let boots = meta.shop.iter().find(|i| i.id == "speed").unwrap();
        assert_eq!((boots.max, boots.per_level), (2, 0.025));
    }

    /// 1.5.1 : rubis apres le multiplicateur, temps fixe d'une partie gagnee ; meme partie et meme total que le serveur
    /// (worker/test.mjs). Une partie d'avant garde son score et son detail.
    #[test]
    fn rupees_and_won_time() {
        let run = |rupees| ScoreRecord {
            kills: 2400,
            time: 600.5,
            bosses: 2,
            won: true,
            mult: 1.0,
            kw: Some(1.0),
            boss: Some((2000, 570.0, 84)),
            falls: Some(2),
            difficulty: 1,
            version: "1.5.0".into(),
            rupees,
            down: rupees.map(|_| 582.35),
            ..Default::default()
        };
        let mut new = run(Some(1234));
        new.score = new.parts(Some(0)).total();
        assert_eq!(new.score, 40_000 + 64_400 + 12_340);
        let p = parts_of(&new).expect("detail retrouve");
        assert_eq!((p.time, p.rupees, p.down), (10_000, 12_340, 582.35));
        assert!((p.fight - 12.35).abs() < 0.001);
        let mut old = run(None);
        old.score = score(2400, 600.5, 2, true, 1.0, Some(1.0), old.boss, Some(2), 1, Some(0));
        let p = parts_of(&old).expect("detail d'avant");
        assert_eq!((old.score, p.time, p.rupees, p.down), (40_000 + 30_700 * 184 / 100, 5_700, 0, 0.0));
        // perdue : 10 points par seconde, les rubis comptent aussi
        let lost = ScoreRecord { won: false, time: 420.7, kills: 900, bosses: 1, boss: None, down: None, ..run(Some(1234)) };
        assert_eq!(lost.parts(Some(0)).total(), 18_000 + 4_200 + 5_000 + 12_340);
        // 1.5.2 : mini-boss vaincu a temps : ses points, jamais multiplies ; chaque stage a le sien, sauf le Boss Rush
        for (mult, map, n) in [(1.0, "desert", 25_000), (2.5, "swamp", 50_000), (2.5, "ice_lake", 100_000), (1.0, "pyramid", 150_000), (2.5, "pyramid_wtf", 676_767)] {
            let (with, without) = (ScoreRecord { guest: guest_points(map, true), mult, ..run(Some(1234)) }, ScoreRecord { mult, ..run(Some(1234)) });
            assert_eq!(with.parts(Some(0)).total(), without.parts(Some(0)).total() + n);
        }
        assert_eq!((guest_points("boss_rush", true), guest_points("desert", false)), (None, None));
        let content = crate::content::load_content(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        for (map, def) in &content.maps {
            let g = GUESTS.iter().find(|g| g.2.contains(&map.as_str())).map_or("", |g| g.0);
            assert_eq!(def.guest, g, "{map}");
        }
    }

    /// 1.2.2 : la cle de l'autre appareil (et celles qu'il gardait) reste connue apres la reunion,
    /// sans doublon ni la cle du profil lui-meme.
    #[test]
    fn merge_keeps_newest_name() {
        let mut here = Profile { name: "Poop".into(), named_online: "Poop".into(), ..Profile::new() };
        let mut there = here.clone();
        there.name = "Holy C".into();
        there.renamed("Poop");
        assert!(there.named_at > 0);
        // l'appareil pas encore renomme apprend le nom, et le renverra au serveur
        here.merge(&there);
        assert_eq!((here.name.as_str(), here.named_online.as_str(), here.named_at), ("Holy C", "Poop", there.named_at));
        // dans l'autre sens, le nom recent reste
        there.merge(&Profile { name: "Poop".into(), ..Profile::new() });
        assert_eq!(there.name, "Holy C");
    }

    #[test]
    fn merge_keeps_other_keys() {
        let mut a = Profile { player_key: "a".into(), ..Profile::new() };
        let b = Profile { player_key: "b".into(), old_keys: vec!["c".into(), "a".into()], ..Profile::new() };
        a.merge(&b);
        a.merge(&b);
        assert_eq!((a.player_key.as_str(), a.old_keys.clone()), ("a", vec!["b".to_string(), "c".to_string()]));
        let mut fresh = Profile::new();
        fresh.keep_keys(&Profile::new());
        assert!(fresh.old_keys.is_empty());
    }

    /// Deux appareils lies, joues chacun de leur cote : rien de l'un ni de l'autre ne se perd.
    /// 1.3.1 : un achat (tout enregistrement) part a la sauvegarde en ligne, et l'autre appareil ne le rend
    /// plus : rubis = base commune + depenses et gains des deux cotes.
    #[test]
    fn purchase_is_pushed_and_merged() {
        let dir = std::env::temp_dir().join(format!("astp_cloud_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let mut a = Profile::new();
        a.rupees = 1_000_000;
        a.cloud = Some(CloudLink { rev: 5, rupees: Some(1_000_000), ..Default::default() });
        a.rupees -= 1_000_000;
        a.title = 4;
        a.save(&dir);
        assert!(a.cloud.as_ref().unwrap().dirty);
        let _ = std::fs::remove_dir_all(&dir);
        // l'autre appareil a joue une partie depuis (+3000) : l'achat reste, la depense aussi
        let mut b = Profile::new();
        b.rupees = 1_003_000;
        a.merge(&b);
        assert_eq!((a.rupees, a.title), (3000, 4));
        // sauvegarde d'avant 1.3.1 (pas de base) : le plus haut, comme avant
        let mut c = Profile::new();
        c.cloud = Some(CloudLink::default());
        c.merge(&b);
        assert_eq!(c.rupees, 1_003_000);
    }

    /// 1.3.1 : jeu ferme juste apres un achat : le serveur a recu l'envoi, l'appareil ne l'a pas su. Au
    /// lancement suivant (conflit), la depense n'est pas comptee deux fois, meme apres un autre achat.
    #[test]
    fn unacknowledged_push_not_counted_twice() {
        let mut a = Profile::new();
        a.rupees = 3500;
        a.jukebox.insert("majestic_castle".into());
        let code = a.export_code();
        a.cloud = Some(CloudLink { rev: 4, rupees: Some(3900), sent: Some((code_hash(&code), 3500)), dirty: true, ..Default::default() });
        let server = Profile::import_code(&code).unwrap();
        let mut b = a.clone();
        a.merge_server(&server, &code);
        assert_eq!(a.rupees, 3500);
        assert_eq!(a.cloud.as_ref().unwrap().sent, None);
        // achat de plus (400) depuis l'envoi perdu
        b.rupees = 3100;
        b.merge_server(&server, &code);
        assert_eq!(b.rupees, 3100);
        // version d'un autre appareil : base habituelle (3900), les deux depenses comptent
        let mut c = Profile { rupees: 3500, cloud: Some(CloudLink { rupees: Some(3900), sent: Some((1, 3500)), ..Default::default() }), ..Profile::new() };
        let other = Profile { rupees: 3500, ..Profile::new() };
        c.merge_server(&other, &other.export_code());
        assert_eq!(c.rupees, 3100);
    }

    /// 1.5.4 : le temps de jeu traverse les prestiges ; efface par un prestige d'avant, il revient des copies, 25 h au moins.
    #[test]
    fn play_time_survives_prestige() {
        const H: f64 = 3600.0;
        let mut p = Profile::fresh(0, "ZELDA", 0);
        p.totals.time = 12.0 * H;
        p.ascend(1);
        p.totals.time += H;
        p.ascend(2);
        p.migrate();
        assert_eq!(p.totals.time, 13.0 * H);
        // un appareil reste avant le prestige : le plus long des deux temps
        let mut late = Profile::fresh(0, "ZELDA", 0);
        late.totals.time = 14.0 * H;
        p.merge(&late);
        assert_eq!((p.prestige, p.totals.time), (2, 14.0 * H));

        let dir = std::env::temp_dir().join(format!("astp_time_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // comme la 1.5.3 l'ecrivait : temps remis a zero a chaque prestige
        let old = |name: &str, prestige: u32, h: f64| Profile { name: name.into(), prestige, past_kept: false, totals: Totals { time: h * H, ..Default::default() }, ..Profile::new() };
        let hours = |now: Profile| {
            storage::write(&dir, &slot_file(0), &now.to_text()).unwrap();
            let p = Profile::load_slot(&dir, 0).unwrap();
            // une seule fois : ecrit puis relu, il ne bouge plus
            storage::write(&dir, &slot_file(0), &p.to_text()).unwrap();
            assert_eq!(Profile::load_slot(&dir, 0).unwrap().totals.time, p.totals.time);
            p.totals.time / H
        };
        assert_eq!(hours(old("ZELDA", 2, 3.0)), 25.0);
        old("ZELDA", 0, 30.0).backup_prestige(&dir);
        old("ZELDA", 1, 7.0).backup_prestige(&dir);
        assert_eq!(hours(old("ZELDA", 2, 3.0)), 40.0);
        // temps perdu apres coup, quelle qu'en soit la raison
        assert_eq!(hours(Profile { past_kept: true, ..old("SHEIK", 3, 0.0) }), 25.0);
        // copies d'un autre joueur ; joueur sans prestige
        assert_eq!(hours(old("LINK", 2, 3.0)), 25.0);
        assert_eq!(hours(old("ZELDA", 0, 3.0)), 3.0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn merge_keeps_both_devices() {
        let rec = |score| ScoreRecord { score, character: "link".into(), ..Default::default() };
        let mut a = Profile::new();
        a.rupees = 900;
        a.chars_bought.insert("ashe".into());
        a.shop.insert("hearts".into(), 2);
        a.stages.insert("hyrule".into(), StageRecord { wins: 1, runs: 4, best_time: 500.0, best_difficulty: 1, sealed: false });
        a.totals.kills = 1000;
        a.add_score("hyrule", rec(50));
        a.daily_days.insert(10);
        a.difficulty = 1;
        let mut b = Profile::new();
        b.rupees = 300;
        b.chars_bought.insert("shaco".into());
        b.shop.insert("hearts".into(), 3);
        b.stages.insert("hyrule".into(), StageRecord { wins: 2, runs: 3, best_time: 450.0, best_difficulty: 0, sealed: false });
        b.stages.insert("desert".into(), StageRecord { runs: 1, ..Default::default() });
        b.totals.kills = 700;
        b.add_score("hyrule", rec(80));
        b.add_score("hyrule", rec(50));
        b.daily_days.insert(11);
        b.ending = true;
        b.difficulty = 3;
        a.merge(&b);
        assert_eq!(a.rupees, 900);
        assert!(a.chars_bought.contains("ashe") && a.chars_bought.contains("shaco"));
        assert_eq!(a.shop["hearts"], 3);
        let h = &a.stages["hyrule"];
        assert_eq!((h.wins, h.runs, h.best_time, h.best_difficulty), (2, 4, 450.0, 1));
        assert!(a.stages.contains_key("desert"));
        assert_eq!(a.totals.kills, 1000);
        assert_eq!(a.scores["hyrule"].iter().map(|r| r.score).collect::<Vec<_>>(), [80, 50]);
        assert_eq!(a.daily_days.len(), 2);
        assert!(a.ending);
        // reglages : ceux de l'appareil qui reunit
        assert_eq!(a.difficulty, 1);
    }

    /// 1.7.0 : recompenses du defi du jour : la demande garde son numero jusqu'a la reponse (disque, prestige), sans quitter
    /// l'appareil ; les jours encore a verifier restent a reclamer.
    #[test]
    fn a_daily_claim_is_paid_once() {
        let mut p = Profile::fresh(0, "ZELDA", 0);
        p.daily_days = [90, 95, 98, 99].into();
        let token = p.daily_claim();
        assert!(token > 1 && token < 1 << 53);
        assert_eq!(p.daily_claim(), token);
        // coupure, puis jeu relance
        p = ron::from_str(&p.to_text()).unwrap();
        assert_eq!(p.daily_claim(), token);
        assert_eq!(Profile::import_code(&p.export_code()).unwrap().claim, 0);
        let mut q = p.clone();
        q.ascend(1);
        assert_eq!(q.daily_claim(), token);
        // reponse du serveur (worker/daily.js)
        let reply = r#"{"ok":true,"rewards":[{"day":90,"rank":2,"rupees":500000,"character":"zelda"}],"pending":[95]}"#;
        let c: crate::online::Claim = serde_json::from_str(reply).unwrap();
        assert_eq!((p.daily_paid(&c, 100), p.rupees), (500_000, 500_000));
        assert_eq!(p.daily_days.iter().copied().collect::<Vec<_>>(), [95, 99]);
        assert_ne!(p.daily_claim(), token);
        // serveur de la 1.6.1 : sans `pending`
        let old: crate::online::Claim = serde_json::from_str(r#"{"ok":true,"rewards":[]}"#).unwrap();
        assert_eq!(p.daily_paid(&old, 100), 0);
        assert_eq!(p.daily_days.iter().copied().collect::<Vec<_>>(), [99]);
    }

    /// 1.7.0 : un replay qui n'a pas pu etre ecrit n'est plus propose dans les meilleures parties.
    #[test]
    fn a_lost_replay_is_not_offered() {
        let mut p = Profile::fresh(0, "ZELDA", 0);
        for k in ["a", "b"] {
            p.add_score("desert", ScoreRecord { score: 5, replay: Some(k.into()), ..Default::default() });
        }
        p.lose_replay("a");
        assert_eq!(p.scores["desert"].iter().map(|r| r.replay.as_deref()).collect::<Vec<_>>(), [None, Some("b")]);
    }

    /// Prestige d'avant la 1.7.1 : toutes les armes reviennent, et les fusions de la copie et des meilleures parties ; sans prestige, rien.
    #[test]
    fn old_prestiges_get_their_weapons_back() {
        let content = crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let dir = std::env::temp_dir().join(format!("astp_arms_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut before = Profile::fresh(0, "ZELDA", 0);
        before.evolutions.insert("silver_bow".into());
        before.armory.insert("silver_bow".into(), 4);
        before.bestiary.insert("ganon".into(), 2);
        before.backup_prestige(&dir);
        let build = Build { weapons: vec![("longshot".into(), 8), ("bow".into(), 3)], ..Default::default() };
        let mut p = Profile::fresh(0, "ZELDA", 0);
        p.scores.insert("desert".into(), vec![ScoreRecord { build: Some(build), ..Default::default() }]);
        p.recover_arms(&content, &dir);
        assert!(p.weapons.is_empty() && p.evolutions.is_empty() && p.armory.is_empty());
        p.prestige = 1;
        for _ in 0..2 {
            p.recover_arms(&content, &dir);
            assert!(content.weapons.iter().zip(&content.weapon_ids).all(|(w, id)| w.unlock.is_none() || p.weapons.contains(id)));
            assert_eq!(p.evolutions.iter().map(String::as_str).collect::<Vec<_>>(), ["longshot", "silver_bow"]);
            assert_eq!((p.armory["silver_bow"], p.armory["bow"], p.armory.len()), (4, 1, 3));
            // le Bestiaire aussi, mais ce qui depend d'un monstre vaincu depuis le prestige reste a refaire
            assert_eq!((p.slain("ganon"), p.bestiary.is_empty()), (2, true));
        }
        // chaque boss qui debloque une arme est dans un stage que le prestige demande
        for w in content.weapons.iter().filter_map(|w| w.unlock.as_ref()) {
            let here = |m: &sim::defs::MapDef| m.order > 0 && [&m.boss, &m.final_boss].into_iter().flatten().any(|b| b.enemy == *w);
            assert!(content.maps.values().any(here), "{w}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn prestige_restarts_all_but_the_player() {
        let mut p = Profile::fresh(2, "ZELDA", crate::players::CARP_AVATAR);
        p.stages.insert("desert".into(), StageRecord { wins: 3, ..Default::default() });
        p.shop.insert("attack".into(), 5);
        p.rupees = 9000;
        p.chars_bought.insert(crate::carp::ID.into());
        p.relics.insert("r".into());
        p.figurines.insert("ganon".into());
        p.totals.kills = 10;
        (p.totals.runs, p.totals.wins, p.trophies_done) = (4, 3, true);
        p.trophy_best.insert("wins".into(), 3);
        p.wardrobe.insert("tenue".into());
        p.jukebox.insert("staff_roll".into());
        p.ending = true;
        p.bestiary.insert("ganon".into(), 2);
        p.bestiary_past.insert("ganon".into(), 1);
        p.weapons.insert("hookshot".into());
        p.evolutions.insert("silver_bow".into());
        p.armory = [("silver_bow".to_string(), 3), ("boots".to_string(), 7)].into();
        p.title = 8;
        p.scores.insert("desert".into(), vec![ScoreRecord { score: 500, ..Default::default() }]);
        p.player_key = "cle".into();
        let with_link = crate::charstats::CharStats { runs: 8, wins: 2, best: 700 };
        p.char_log.insert("link".into(), with_link);
        p.cloud = Some(CloudLink { rupees: Some(9000), ..Default::default() });
        let before = p.clone();
        p.ascend(1);
        assert_eq!((p.prestige, p.rupees, p.totals.kills, p.totals.wins, p.slot, p.title), (1, 0, 10, 3, 2, 8));
        assert!(p.stages.is_empty() && p.shop.is_empty() && p.chars_bought.is_empty() && p.relics.is_empty() && p.wardrobe.is_empty() && !p.ending);
        assert_eq!((p.slain("ganon"), p.bestiary.is_empty()), (3, true));
        // 1.7.1 : les armes, les objets et les fusions deja a lui
        assert!(p.weapons.contains("hookshot") && p.evolutions.contains("silver_bow") && p.armory["silver_bow"] == 3 && p.armory["boots"] == 7);
        // 1.5.4 : restent aussi les musiques, les figurines, et les trophees ; les personnages dus aux statistiques attendent une partie jouee
        assert!(p.figurines.contains("ganon") && p.jukebox.contains("staff_roll") && p.trophies_done && p.trophy_best["wins"] == 3);
        assert_eq!((p.totals.runs, p.prestige_runs, p.settled()), (4, 4, false));
        assert!(Profile { totals: Totals { runs: 5, ..p.totals.clone() }, ..p.clone() }.settled());
        assert_eq!((p.name.as_str(), p.player_key.as_str(), p.avatar, p.scores["desert"][0].score), ("ZELDA", "cle", 0, 500));
        assert_eq!((p.badge(), p.char_log["link"]), (8 + 16, with_link));
        // effet du pseudo choisi parmi ceux achetes : garde au prestige, le dernier choix l'emporte entre deux appareils
        let mut q = p.clone();
        q.wear_title(2);
        assert_eq!((q.badge(), q.title, q.title_due), (2 + 16, 8, true));
        q.ascend(2);
        assert_eq!(q.badge(), 2 + 32);
        let mut other = Profile { title: 8, title_worn: Some(5), title_at: 1, ..Profile::new() };
        other.merge(&Profile { title: 3, title_worn: Some(0), title_at: 2, title_due: true, ..Profile::new() });
        assert_eq!((other.title, other.worn_title(), other.title_due), (8, 0, true));
        assert!(p.title_music.is_empty());
        // l'autre appareil, reste au jeu d'avant : sa progression ne revient pas, dans un sens comme dans l'autre
        p.rupees = 40;
        let mut a = p.clone();
        a.merge(&before);
        let mut b = before.clone();
        b.merge(&p);
        for m in [a, b] {
            assert_eq!((m.prestige, m.rupees, m.title), (1, 40, 8));
            assert!(m.stages.is_empty() && m.shop.is_empty() && m.chars_bought.is_empty());
        }
        p.ascend(3);
        assert_eq!((p.prestige, p.title_music.as_str()), (PRESTIGE_MAX, PRESTIGE_MUSIC));
        // Triforce rouge : apres elle, plus rien
        p.ascend(9);
        assert_eq!((p.prestige, p.badge(), p.title_music.as_str()), (PRESTIGE_DARK, 8 + 64, DARK_MUSIC));
        // l'ecran titre se calme et redevient menacant ; une musique choisie au juke-box reste
        assert!(p.dark_title());
        p.flip_title();
        assert_eq!((p.dark_title(), p.title_music.as_str(), p.badge()), (false, PRESTIGE_MUSIC, 8 + 64));
        p.flip_title();
        assert_eq!((p.dark_title(), p.title_music.as_str()), (true, DARK_MUSIC));
        p.title_music = "staff_roll".into();
        p.flip_title();
        assert_eq!((p.dark_title(), p.title_music.as_str()), (false, "staff_roll"));
    }

    /// Triforce rouge : Heros et tous les Sceaux, sur chaque stage, depuis le dernier prestige.
    #[test]
    fn sealed_stages() {
        let meta = crate::meta::Meta::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let all: Vec<String> = meta.seals.iter().map(|s| s.id.clone()).collect();
        let mut p = Profile::new();
        assert!(!p.sealed("desert", &meta) && !p.sealed(crate::stages::RUSH, &meta));
        p.stages.insert("desert".into(), StageRecord { wins: 1, best_difficulty: 3, ..Default::default() });
        p.stages.insert(crate::stages::RUSH.into(), StageRecord { wins: 1, ..Default::default() });
        assert!(!p.sealed("desert", &meta) && p.sealed(crate::stages::RUSH, &meta));
        // partie d'avant la 1.5.3 : il faut tous les Sceaux ; une partie datee passe par `StageRecord::sealed`
        let mut won = ScoreRecord { won: true, difficulty: 3, seals: Some(all[1..].to_vec()), ..Default::default() };
        p.scores.insert("desert".into(), vec![won.clone()]);
        assert!(!p.sealed("desert", &meta));
        won.seals = Some(all);
        p.scores.insert("desert".into(), vec![won.clone()]);
        assert!(p.sealed("desert", &meta));
        won.at = 5;
        p.scores.insert("desert".into(), vec![won]);
        assert!(!p.sealed("desert", &meta));
        p.stages.get_mut("desert").unwrap().sealed = true;
        assert!(p.sealed("desert", &meta));
        let mut q = Profile::new();
        q.merge(&p);
        assert!(q.sealed("desert", &meta));
        p.ascend(1);
        assert!(!p.sealed("desert", &meta));
    }

    #[test]
    fn score_formula() {
        assert_eq!(score(100, 600.9, 2, true, 1.0, None, None, None, 1, None), 1000 + 6000 + 5000 + 15000);
        assert_eq!(score(100, 600.0, 2, true, 1.5, None, None, None, 1, None), 40500);
        assert_eq!(score(0, 0.0, 0, false, 2.0, None, None, None, 1, None), 0);
        // poids de vie : Facile 0,7 ; Heros + Sceau de la Force 2 x 1,5 (f32 : 2,9999998)
        assert_eq!(score(100, 0.0, 0, false, 1.0, Some(0.7), None, None, 1, None), 700);
        assert_eq!(score(101, 0.0, 0, false, 1.0, Some(2.0f32 * 1.5f32), None, None, 1, None), 3030);
        assert_eq!(score(3, 0.0, 0, false, 1.0, Some(1.4f32 * 1.5f32), None, None, 1, None), 63);
        // 1.1.4 : boss final apparu a 540 s avec 1000 ennemis vaincus, abattu vite (+50 %) : les 400 ennemis
        // et 60 s de plus ne comptent pas
        // 1.2.3 : bonus sans chute (le serveur a les memes valeurs : worker/test.mjs)
        // ajoute apres le multiplicateur, selon la difficulte
        let won = |f, d| score(1400, 600.0, 2, true, 2.0, None, Some((1000, 540.0, 50)), Some(f), d, None);
        assert_eq!((won(0, 3), won(1, 3), won(2, 3)), (106200 + 250_000, 106200 + 100_000, 106200));
        assert_eq!((won(0, 0), won(1, 1), won(0, 2)), (106200 + 50_000, 106200 + 40_000, 106200 + 150_000));
        assert_eq!(score(1400, 600.0, 2, false, 2.0, None, Some((1000, 540.0, 50)), Some(0), 3, None), (10000 + 5400 + 5000) * 3);
        assert_eq!(score(1400, 600.0, 2, true, 2.0, None, Some((1000, 540.0, 50)), None, 3, None), (10000 + 5400 + 5000 + 15000) * 3);
        assert_eq!((speed_bonus(0.0), speed_bonus(4.9), speed_bonus(5.0), speed_bonus(59.9), speed_bonus(60.0)), (100, 100, 92, 12, 0));
    }

    #[test]
    fn best_scores_kept_in_order() {
        let mut p = Profile::new();
        let rec = |s| ScoreRecord { score: s, ..Default::default() };
        assert_eq!(p.add_score("a", rec(10)), Some(0));
        assert_eq!(p.add_score("a", rec(30)), Some(0));
        assert_eq!(p.add_score("a", rec(20)), Some(1));
        for s in [5, 6, 7, 8, 9, 11, 12, 13] {
            p.add_score("a", rec(s));
        }
        assert_eq!(p.add_score("a", rec(1)), None);
        let l: Vec<u64> = p.scores["a"].iter().map(|r| r.score).collect();
        assert_eq!(l, vec![30, 20, 13, 12, 11, 10, 9, 8, 7, 6]);
    }

    #[test]
    fn daily_runs_best_per_day_newest_first() {
        let mut p = Profile::new();
        let rec = |s, day| ScoreRecord { score: s, daily: Some((day, "desert".into())), replay: Some(format!("r{s}")), ..Default::default() };
        assert_eq!(p.add_daily(rec(10, 5)), (true, None));
        assert_eq!(p.add_daily(rec(5, 5)), (false, None));
        assert_eq!(p.add_daily(rec(20, 5)), (true, Some("r10".into())));
        assert_eq!(p.add_daily(rec(7, 6)), (true, None));
        assert_eq!(p.add_daily(rec(3, 4)), (true, None));
        let l: Vec<(u32, u64)> = p.daily_runs.iter().map(|r| (r.day(), r.score)).collect();
        assert_eq!(l, vec![(6, 7), (5, 20), (4, 3)]);
        assert!(p.scores.is_empty());
        for d in 100..100 + KEEP_DAILY as u32 {
            p.add_daily(rec(1, d));
        }
        assert_eq!(p.daily_runs.len(), KEEP_DAILY);
        // trop ancien pour la liste pleine : pas garde
        assert_eq!(p.add_daily(rec(9, 1)), (false, Some("r9".into())));
    }

    #[test]
    fn old_master_sword_becomes_combat_sword() {
        let mut p = Profile { version: 2, ..Default::default() };
        p.evolutions.insert("master_sword".into());
        p.armory.insert("master_sword".into(), 4);
        p.bestiary.insert("ganon".into(), 1);
        p.migrate();
        assert!(p.evolutions.contains("combat_sword") && !p.evolutions.contains("master_sword"));
        assert_eq!(p.armory.get("combat_sword"), Some(&4));
        assert!(p.weapons.contains("master_sword"));
        // deja a jour : rien ne bouge (la Master Sword gagnee reste une vraie fusion ultime)
        p.evolutions.insert("master_sword".into());
        p.migrate();
        assert!(p.evolutions.contains("master_sword"));
    }

    /// Code exporte par une version precedente : migre comme un profil sur le disque.
    #[test]
    fn old_export_code_is_migrated() {
        let mut old = Profile { version: 4, ..Default::default() };
        old.wardrobe.insert("zspr_bowsette_red".into());
        old.bestiary.insert("pikit".into(), 3);
        let code = format!("ASTP1:{}", b64::encode(old.to_text().replace("version: 4", "version: 2").as_bytes()));
        let p = Profile::import_code(&code).expect("code valide");
        assert_eq!(p.version, VERSION);
        assert!(p.wardrobe.contains("zspr_bowsette_red_skin") && !p.wardrobe.contains("zspr_bowsette_red"));
        assert_eq!(p.bestiary.get("boo"), Some(&3));
        // deja importe en 0.8.0 (marque v5 sans migration) : corrige au chargement suivant
        let mut bad = Profile { version: VERSION, ..Default::default() };
        bad.wardrobe.insert("zspr_bowsette_red".into());
        bad.migrate();
        assert!(bad.wardrobe.contains("zspr_bowsette_red_skin"));
    }

    #[test]
    fn bowsette_red_color_keeps_its_purchase() {
        let mut p = Profile { version: 4, ..Default::default() };
        p.wardrobe.insert("zspr_bowsette_red".into());
        p.migrate();
        assert!(p.wardrobe.contains("zspr_bowsette_red_skin") && !p.wardrobe.contains("zspr_bowsette_red"));
    }

    #[test]
    fn finished_save_gets_the_powder_keg() {
        // sauvegarde d'avant 1.1.3, jeu termine : Arrghus et Ganon deja vaincus
        let mut p = Profile { version: VERSION, ..Default::default() };
        p.bestiary.extend([("arrghus".to_string(), 3), ("ganon".to_string(), 1)]);
        p.weapons.insert("master_sword".to_string());
        p.migrate();
        assert!(p.weapons.contains("powder_keg") && p.weapons.contains("master_sword"));
        assert!(!p.keg_told, "la fee l'explique au prochain passage sur l'ecran titre");
        // pas encore vaincu : rien d'offert
        let mut q = Profile { version: VERSION, ..Default::default() };
        q.migrate();
        assert!(!q.weapons.contains("powder_keg"));
    }

    #[test]
    fn adult_link_removed_and_outfits_refunded() {
        let mut p = Profile { version: VERSION, rupees: 100, character: "link_adult".into(), ..Default::default() };
        p.wardrobe.extend(["link_adult_goron".to_string(), "link_adult_zora".to_string(), "toon_link_red".to_string()]);
        p.migrate();
        assert_eq!(p.rupees, 6100);
        assert!(p.character.is_empty() && p.wardrobe.len() == 1);
        p.migrate();
        assert_eq!(p.rupees, 6100);
        // 1.1.2 : morceau en double du juke-box rembourse, une seule fois
        p.jukebox.insert("time_of_the_falling_rain".into());
        p.title_music = "time_of_the_falling_rain".into();
        p.migrate();
        p.migrate();
        assert_eq!(p.rupees, 6400);
        assert!(p.jukebox.is_empty() && p.title_music.is_empty());
    }

    /// 1.5.0 : anciennes parties retirees (copie gardee), trophee du score conserve, parties 1.5.0 intactes.
    #[test]
    fn old_runs_leave_and_the_trophy_stays() {
        let dir = std::env::temp_dir().join(format!("astp_old_runs_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let run = |v: &str, score: u64| ScoreRecord { score, time: 600.0, version: v.into(), replay: Some(format!("{score:x}")), ..Default::default() };
        let mut p = Profile::fresh(1, "ZELDA", 1);
        p.born = 0;
        p.scores.insert("pyramid".into(), vec![run("1.4.2", 900), run("1.5.0", 700), run("", 10)]);
        p.scores.insert("desert".into(), vec![run("1.0.10", 400)]);
        p.coop_scores.insert("desert|2".into(), vec![run("1.4.1", 300), run("1.5.1", 200)]);
        p.daily_runs = vec![run("1.4.2", 100)];
        std::fs::write(dir.join("profile_2.ron"), p.to_text()).unwrap();
        std::fs::write(dir.join(crate::replay::file("384")), "{}").unwrap();
        std::fs::write(dir.join(crate::replay::file("2bc")), "{}").unwrap();
        for _ in 0..2 {
            let q = Profile::load_slot(&dir, 1).unwrap();
            assert_eq!(q.scores.len(), 1);
            assert_eq!(q.scores["pyramid"].iter().map(|r| r.score).collect::<Vec<_>>(), [700]);
            assert_eq!(q.coop_scores["desert|2"].iter().map(|r| r.score).collect::<Vec<_>>(), [200]);
            assert!(q.daily_runs.is_empty());
            assert_eq!(q.totals.best_score, 900);
            q.save_synced(&dir);
        }
        assert!(std::fs::read_to_string(dir.join("profile_2.before_1.5.0.ron")).unwrap().contains("1.4.2"));
        assert!(!dir.join(crate::replay::file("384")).exists() && dir.join(crate::replay::file("2bc")).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Ancien profil unique repris dans le premier emplacement, puis plusieurs joueurs.
    #[test]
    fn slots_and_legacy_profile() {
        let dir = std::env::temp_dir().join(format!("astp_profiles_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut old = Profile::new();
        old.rupees = 1234;
        std::fs::write(dir.join(LEGACY), old.to_text()).unwrap();
        let p = Profile::load(&dir);
        assert_eq!((p.slot, p.rupees, p.name.as_str()), (0, 1234, DEFAULT_NAME));
        assert!(!dir.join(LEGACY).exists());
        assert!(dir.join("profile_1.ron").exists() && dir.join("profile.old.ron").exists());
        let q = Profile::fresh(3, "ZELDA", 1);
        q.save_synced(&dir);
        set_active(&dir, 3);
        let q2 = Profile::load(&dir);
        assert_eq!((q2.slot, q2.name.as_str(), q2.avatar), (3, "ZELDA", 1));
        let slots = all_slots(&dir);
        assert!(slots[0].is_some() && slots[3].is_some() && slots[1].is_none());
        delete_slot(&dir, 3);
        assert!(Profile::load_slot(&dir, 3).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
