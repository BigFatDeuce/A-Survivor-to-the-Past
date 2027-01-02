//! Classement en ligne : lecture du top 100 d'un stage (par version du jeu) et publication d'un score.
//! Le jeu ne contacte le serveur que quand le joueur ouvre l'onglet Monde ou publie un score.
//! Sur ordinateur : requetes HTTPS en arriere-plan ; dans le navigateur : `fetch` sur le meme domaine.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Adresse du service (le site du jeu) ; `ASTP_SERVER` la remplace pour les essais (serveur local).
/// `ASTP_TEST_SERVER` a la compilation fait de meme la ou l'on ne peut pas passer de variable (APK
/// d'essai sur l'emulateur : http://10.0.2.2:8787) ; jamais defini pour une version publiee.
#[cfg(not(target_arch = "wasm32"))]
pub fn base() -> String {
    std::env::var("ASTP_SERVER")
        .ok()
        .or(option_env!("ASTP_TEST_SERVER").map(String::from))
        .unwrap_or_else(|| "https://a-survivor-to-the-past.holy-c.men".to_string())
}

/// Dans le navigateur, le jeu est servi par le meme domaine que le classement.
#[cfg(target_arch = "wasm32")]
pub fn base() -> String {
    String::new()
}

#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
    pub rank: u32,
    pub name: String,
    pub score: u64,
    #[serde(default)]
    pub character: String,
    #[serde(default)]
    pub time: f32,
    #[serde(default)]
    pub kills: u32,
    #[serde(default)]
    pub won: bool,
    #[serde(default)]
    pub difficulty: usize,
    #[serde(default)]
    pub title: u32,
    /// 1.2.1 : Sceaux et equipement (absents des parties precedentes).
    #[serde(default)]
    pub seals: Option<Vec<String>>,
    #[serde(default)]
    pub build: Option<crate::profile::Build>,
    /// 1.2.1 : id du replay de la partie (`/api/replay?id=`).
    #[serde(default)]
    pub replay: Option<String>,
    /// 1.4.0 : version du jeu de la partie (vide : inconnue) ; d'une autre version, son replay ne se lit pas.
    #[serde(default)]
    pub version: String,
    /// 1.2.3 : chutes et detail du score (absents des parties precedentes).
    #[serde(default)]
    pub falls: Option<u32>,
    #[serde(default)]
    pub parts: Option<crate::profile::ScoreParts>,
    /// 1.5.1, Boss Rush : instant de la mort de chaque boss.
    #[serde(default)]
    pub marks: Vec<f32>,
}

/// Replay demande au serveur (son texte, `replay::Replay::from_text`).
#[derive(Clone, Debug, Deserialize)]
pub struct ReplayText {
    pub data: String,
}

/// 1.4.1 : 3 premiers de chaque stage (grille de l'onglet Monde).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Tops {
    #[serde(default)]
    pub stages: std::collections::HashMap<String, Vec<TopEntry>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TopEntry {
    pub rank: u32,
    pub name: String,
    pub score: u64,
    /// 1.5.0 : titre et prestige (solo).
    #[serde(default)]
    pub title: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Board {
    /// 1.3.0 : place du joueur (`me=`) s'il est classe hors de la liste.
    #[serde(default)]
    pub me: Option<Entry>,
    #[serde(default)]
    pub scores: Vec<Entry>,
}

/// Score envoye : le serveur recalcule le score et refuse les valeurs impossibles.
#[derive(Clone, Debug, Serialize)]
pub struct Submission {
    pub map: String,
    pub version: String,
    pub name: String,
    pub score: u64,
    pub time: f32,
    pub kills: u32,
    pub level: u32,
    pub bosses: u32,
    pub won: bool,
    pub character: String,
    pub difficulty: usize,
    pub mult: f32,
    /// Poids de vie des ennemis (0.9) : absent pour les parties des versions precedentes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kw: Option<f32>,
    /// 1.1.4, boss final apparu : ennemis vaincus et temps a son apparition, bonus de vitesse (%) ; le
    /// score est calcule sur ces valeurs (absents : formule precedente).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bk: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bt: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast: Option<u32>,
    /// 1.2.3 : chutes de la partie (bonus sans chute, `profile::CLEAN_BONUS`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub falls: Option<u32>,
    /// 1.5.2 : mini-boss du stage vaincu a temps.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub guest: bool,
    /// 1.5.1 : rubis a la fin de la partie, instant de la mort du boss final ; Boss Rush : de chaque boss.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rupees: Option<u32>,
    /// 1.6.1 : part de `rupees` donnee par les fusions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusions: Option<u32>,
    /// 1.6.1 : quarts d'ennemi donnes par la jauge de combo, secondes pour vaincre le boss du milieu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combo: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<f32>,
    /// 0.6.3 : titre offert a la Grande Fee (0 : aucun).
    pub title: u32,
    /// 0.9, coop : joueurs de la partie et leurs pseudos (dans l'ordre de la partie) ; `character` liste
    /// alors leurs personnages, separes par des virgules. Solo : absents.
    #[serde(skip_serializing_if = "is_solo")]
    pub players: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub team: Vec<String>,
    /// 1.1.1, solo : cle du joueur (vide au premier envoi : le serveur en cree une et la renvoie).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    /// 1.2.1, solo : Sceaux de la partie (le serveur verifie qu'ils expliquent `mult` et `kw`) et equipement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seals: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<crate::profile::Build>,
    /// 1.2.1, solo : replay de la partie (son texte).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay: Option<String>,
}

fn is_solo(n: &usize) -> bool {
    *n <= 1
}

#[derive(Clone, Debug, Deserialize)]
pub struct SubmitReply {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub rank: Option<u32>,
    /// 1.5.0 : la partie bat toutes celles du classement (`worldrec`).
    #[serde(default)]
    pub record: bool,
    /// 1.6.1 : rubis rouges gagnes en battant le record d'un autre (0 : premier record du stage, ou deja le sien).
    #[serde(default)]
    pub prize: u64,
    #[serde(default)]
    pub error: Option<String>,
    /// 1.1.1 : cle creee pour un premier envoi solo.
    #[serde(default)]
    pub key: Option<String>,
}

/// Reponse a un renommage (POST /api/name).
#[derive(Clone, Debug, Deserialize)]
pub struct Renamed {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
}

/// 1.2.1 : record du monde battu (GET /api/records) : la partie, son stage et son nombre de joueurs.
/// 1.2.2 : la partie entiere (`entry`), absente des serveurs precedents.
#[derive(Clone, Debug, Deserialize)]
pub struct Record {
    pub name: String,
    pub map: String,
    pub score: u64,
    #[serde(default = "one")]
    pub players: usize,
    #[serde(default)]
    pub title: u32,
    #[serde(default)]
    pub character: String,
    #[serde(default)]
    pub time: f32,
    #[serde(default)]
    pub kills: u32,
    #[serde(default)]
    pub won: bool,
    #[serde(default)]
    pub difficulty: usize,
    #[serde(default)]
    pub seals: Option<Vec<String>>,
    #[serde(default)]
    pub build: Option<crate::profile::Build>,
    #[serde(default)]
    pub replay: Option<String>,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub falls: Option<u32>,
    #[serde(default)]
    pub parts: Option<crate::profile::ScoreParts>,
    #[serde(default)]
    pub marks: Vec<f32>,
}

impl Record {
    /// Le record comme une ligne de classement (fenetre de la partie).
    pub fn entry(&self) -> Entry {
        Entry {
            rank: 0,
            name: self.name.clone(),
            score: self.score,
            character: self.character.clone(),
            time: self.time,
            kills: self.kills,
            won: self.won,
            difficulty: self.difficulty,
            title: self.title,
            seals: self.seals.clone(),
            build: self.build.clone(),
            replay: self.replay.clone(),
            version: self.version.clone(),
            falls: self.falls,
            parts: self.parts,
            marks: self.marks.clone(),
        }
    }
}

fn one() -> usize {
    1
}

#[derive(Clone, Debug, Deserialize)]
pub struct Records {
    #[serde(default)]
    pub records: Vec<Record>,
}

/// Defi du jour (worker/daily.js, 1.1.1) : le meme stage, personnage et graine pour tous ce jour-la.
#[derive(Clone, Debug, Deserialize)]
pub struct Daily {
    pub day: u32,
    pub map: String,
    pub character: String,
    /// Sceaux du jour.
    #[serde(default)]
    pub seals: Vec<String>,
    pub seed: u64,
    /// 1.4.2 : difficulte du jour (indice de meta.ron : 2 Difficile ou 3 Heros ; avant : toujours Heros).
    #[serde(default = "hero")]
    pub difficulty: usize,
    /// Secondes avant le defi suivant (a la lecture).
    #[serde(default)]
    pub ends: u32,
    #[serde(default)]
    pub scores: Vec<Entry>,
    /// 1.3.0 : place du joueur hors du top 100.
    #[serde(default)]
    pub me: Option<Entry>,
    /// 1.4.5 : derniers records du monde (`records=1`).
    #[serde(default)]
    pub records: Option<Vec<Record>>,
}

fn hero() -> usize {
    3
}

/// Palmares du defi du jour : medailles par joueur.
#[derive(Clone, Debug, Deserialize)]
pub struct Medal {
    pub rank: u32,
    pub name: String,
    pub gold: u32,
    pub silver: u32,
    pub bronze: u32,
    /// Absent des Legendes d'Hyrule (1.3.0).
    #[serde(default)]
    pub played: u32,
    /// 1.1.3 : offrande du joueur (0 : aucune).
    #[serde(default)]
    pub title: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Medals {
    #[serde(default)]
    pub medals: Vec<Medal>,
    /// 1.3.0 : place du joueur hors du top 500.
    #[serde(default)]
    pub me: Option<Medal>,
}

/// 1.3.3 : podium d'un defi du jour termine (GET /api/daily/history).
#[derive(Clone, Debug, Deserialize)]
pub struct HistoryDay {
    pub day: u32,
    #[serde(default)]
    pub map: String,
    #[serde(default)]
    pub character: String,
    #[serde(default)]
    pub seals: Vec<String>,
    #[serde(default)]
    pub scores: Vec<Entry>,
}

/// 1.3.3 : les 7 derniers defis du jour termines, du plus recent au plus ancien.
#[derive(Clone, Debug, Deserialize)]
pub struct History {
    #[serde(default)]
    pub days: Vec<HistoryDay>,
}

/// 1.3.0 : Legendes d'Hyrule : medailles du top 3 de chaque classement du monde (stage x solo / coop).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Legends {
    /// 1.4.2 : solo seulement (Legendes d'Hyrule) et coop a 2, 3 ou 4 (Chevaliers d'Hyrule) ; la liste commune
    /// `legends` / `me` du serveur (jeux 1.4.1) n'est plus lue
    #[serde(default)]
    pub solo: Vec<Medal>,
    #[serde(default)]
    pub solo_me: Option<Medal>,
    #[serde(default)]
    pub coop: Vec<Medal>,
    #[serde(default)]
    pub coop_me: Option<Medal>,
}

/// Une quete du classement de la Master Quest (worker/quest.js).
#[derive(Clone, Debug, Deserialize)]
pub struct QuestEntry {
    pub rank: u32,
    pub name: String,
    #[serde(default)]
    pub title: u32,
    pub character: String,
    pub wins: u32,
    pub time: f64,
    pub kills: u64,
    pub level: u32,
    #[serde(default)]
    pub fell: Option<String>,
    #[serde(default)]
    pub build: Option<crate::profile::Build>,
    #[serde(default)]
    pub version: String,
    /// Replay de sa derniere partie.
    #[serde(default)]
    pub replay: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct QuestBoard {
    pub runs: Vec<QuestEntry>,
    /// Place du joueur hors de la liste.
    #[serde(default)]
    pub me: Option<QuestEntry>,
}

/// Reponse a une partie du defi : place du jour, et la cle de joueur creee au premier envoi.
#[derive(Clone, Debug, Deserialize)]
pub struct DailyReply {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub rank: Option<u32>,
    /// 1.5.0 : la partie bat toutes celles des autres joueurs, ce jour-la.
    #[serde(default)]
    pub record: bool,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

/// 1.6.1 : rubis du record du monde d'un autre battu, et du premier record d'un classement vide (worker/index.js RECORD_PRIZE, FIRST_PRIZE).
pub const RECORD_PRIZE: u64 = 5_000_000;
pub const FIRST_PRIZE: u64 = 1_000_000;

/// Rubis de simple participation au defi du jour (worker/daily.js PARTICIPATION) : au-dela, le podium.
pub const PARTICIPATION: u64 = 100_000;

/// Recompense d'un defi termine : jour, place, rubis rouges.
#[derive(Clone, Debug, Deserialize)]
pub struct Reward {
    pub day: u32,
    pub rank: u32,
    pub rupees: u64,
    /// 1.3.3 : personnage du jour (absent avant : animation avec le personnage choisi).
    #[serde(default)]
    pub character: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Claim {
    /// Faux pour une erreur du serveur : les jours restent a reclamer.
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub rewards: Vec<Reward>,
    /// 1.7.0 : jours payes plus tard, des parties y attendent encore leur verification.
    #[serde(default)]
    pub pending: Vec<u32>,
}

/// 1.6.1 : records du monde tenus a la sortie de la 1.6.1, encore a payer (worker/index.js `champions`).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Champions {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub records: Vec<ChampRecord>,
}

/// Un record a payer (`amount` : rubis rouges).
#[derive(Clone, Debug, Deserialize)]
pub struct ChampRecord {
    #[serde(default)]
    pub amount: u64,
}

/// Sauvegarde en ligne (worker/save.js) : operation demandee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CloudOp {
    /// `auto` : d'elle-meme, pour un profil qui n'en a pas encore (rien ne s'affiche).
    Create { auto: bool },
    Fetch,
    /// `base` : version du serveur sur laquelle repose ce profil (refus « conflict » si elle a change).
    Push { base: u64 },
    Delete,
    Code,
    Join,
    /// 1.5.1 : code permanent de cette sauvegarde ; sauvegarde d'un code permanent saisi.
    Words,
    Recover,
}

/// Reponse du serveur de sauvegarde (champs presents selon l'operation).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CloudReply {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub rev: u64,
    #[serde(default)]
    pub data: String,
    #[serde(default)]
    pub code: String,
    /// Code permanent (vide : le serveur n'en a pas pour cette sauvegarde).
    #[serde(default)]
    pub words: String,
}

#[derive(Clone, Debug)]
pub enum Status<T> {
    Idle,
    Busy,
    Done(T),
    Failed(String),
}

/// Classement demande : stage, joueurs (1 : solo, 2 a 4 : coop). Toutes versions confondues depuis la 1.0.
pub type BoardKey = (String, usize);
/// 1.4.5 : une reponse sert ce temps (s) avant d'etre redemandee, et seulement si son ecran est ouvert.
const FRESH: f64 = 300.0;
/// 1.4.5 : attente (s) avant de redemander apres un echec (serveur injoignable, quota atteint).
const RETRY: f64 = 30.0;

/// Etat d'une requete et heure (s) de la derniere demande.
type Timed<T> = (f64, Status<T>);

/// Faut-il demander maintenant ? La reponse deja la reste montree pendant la relecture.
fn due<T>(g: &mut Timed<T>, now: f64) -> bool {
    let wait = match g.1 {
        Status::Busy => return false,
        Status::Done(_) => FRESH,
        Status::Failed(_) => RETRY,
        Status::Idle => 0.0,
    };
    if !matches!(g.1, Status::Idle) && now - g.0 < wait {
        return false;
    }
    g.0 = now;
    if !matches!(g.1, Status::Done(_)) {
        g.1 = Status::Busy;
    }
    true
}

/// Reponse arrivee ; une relecture manquee laisse la reponse precedente.
fn settle<T>(g: &mut Status<T>, r: Result<T, String>) {
    match r {
        Ok(v) => *g = Status::Done(v),
        Err(_) if matches!(g, Status::Done(_)) => {}
        Err(e) => *g = Status::Failed(e),
    }
}

/// Classement affiche, et ceux deja lus (changer de stage et revenir ne redemande rien).
type Boards = Mutex<(BoardKey, HashMap<BoardKey, Timed<Board>>)>;

#[derive(Clone)]
pub struct Online {
    board: Arc<Boards>,
    /// 1.4.1 : 3 premiers de chaque stage, par nombre de joueurs.
    tops: Arc<Mutex<HashMap<usize, Timed<Tops>>>>,
    submit: Arc<Mutex<Status<SubmitReply>>>,
    cloud: Arc<Mutex<(CloudOp, Status<CloudReply>)>>,
    pub daily: Slot<Daily>,
    pub medals: Slot<Medals>,
    pub legends: Slot<Legends>,
    /// 1.3.3 : podiums des 7 derniers defis du jour.
    pub history: Slot<History>,
    pub daily_sent: Slot<DailyReply>,
    pub claim: Slot<Claim>,
    /// Master Quest : classement, et reponse a une quete envoyee.
    pub quests: Slot<QuestBoard>,
    pub quest_sent: Slot<SubmitReply>,
    pub champions: Slot<Champions>,
    /// Renommage envoye : le nom qu'il porte, puis la reponse.
    pub renamed: Slot<Renamed>,
    /// 1.2.1 : derniers records du monde battus (ecran titre).
    pub records: Slot<Records>,
    /// 1.2.1 : replay demande (bouton Revoir).
    pub replay: Slot<ReplayText>,
    /// 1.3.0 : pseudo du joueur actif, envoye avec les classements (`me=`) pour connaitre sa place.
    me: Arc<Mutex<String>>,
}

/// Une requete du defi du jour et son etat.
#[derive(Clone)]
pub struct Slot<T>(Arc<Mutex<Timed<T>>>);

impl<T: Clone> Slot<T> {
    pub fn get(&self) -> Status<T> {
        self.0.lock().map(|g| g.1.clone()).unwrap_or(Status::Idle)
    }

    pub fn set(&self, s: Status<T>) {
        if let Ok(mut g) = self.0.lock() {
            // jamais perime : reponse d'essai des captures (--menu)
            *g = (f64::INFINITY, s);
        }
    }

    /// A relire (sauf lecture en cours).
    fn reset(&self) {
        if let Ok(mut g) = self.0.lock() {
            if !matches!(g.1, Status::Busy) {
                g.1 = Status::Idle;
            }
        }
    }

    /// Reponse arrivee (rendue une seule fois, l'etat revient a Idle).
    pub fn take(&self) -> Option<Result<T, String>> {
        let mut g = self.0.lock().ok()?;
        match std::mem::replace(&mut g.1, Status::Idle) {
            Status::Done(v) => Some(Ok(v)),
            Status::Failed(e) => Some(Err(e)),
            other => {
                g.1 = other;
                None
            }
        }
    }

    /// Lance la requete sauf si une est deja en cours ou arrivee (`force` : relit quand meme).
    fn start(&self, force: bool) -> bool {
        let Ok(mut g) = self.0.lock() else { return false };
        if matches!(g.1, Status::Busy) || (!force && matches!(g.1, Status::Done(_))) {
            return false;
        }
        g.1 = Status::Busy;
        true
    }

    /// 1.4.5 : a demander maintenant (`now` en s) ? Appele a chaque image tant que l'ecran est ouvert.
    fn due(&self, now: f64) -> bool {
        self.0.lock().is_ok_and(|mut g| due(&mut g, now))
    }

    fn done(&self) -> impl FnOnce(Result<T, String>) + Send + 'static
    where
        T: Send + 'static,
    {
        let slot = self.0.clone();
        move |r| {
            if let Ok(mut g) = slot.lock() {
                settle(&mut g.1, r);
            }
        }
    }
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Slot(Arc::new(Mutex::new((0.0, Status::Idle))))
    }
}

impl Default for Online {
    fn default() -> Self {
        Online {
            board: Arc::new(Mutex::new(((String::new(), 1), HashMap::new()))),
            tops: Arc::default(),
            submit: Arc::new(Mutex::new(Status::Idle)),
            cloud: Arc::new(Mutex::new((CloudOp::Fetch, Status::Idle))),
            daily: Slot::default(),
            medals: Slot::default(),
            legends: Slot::default(),
            history: Slot::default(),
            daily_sent: Slot::default(),
            claim: Slot::default(),
            quests: Slot::default(),
            quest_sent: Slot::default(),
            champions: Slot::default(),
            renamed: Slot::default(),
            records: Slot::default(),
            replay: Slot::default(),
            me: Arc::default(),
        }
    }
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

impl Online {
    /// 1.3.0 : pseudo du joueur actif ; un autre joueur ensuite : classements relus (avec sa place).
    pub fn set_me(&self, name: &str) {
        let Ok(mut g) = self.me.lock() else { return };
        if *g == name {
            return;
        }
        let first = g.is_empty();
        *g = name.to_string();
        drop(g);
        // premier joueur (demarrage) : rien a relire (et les donnees d'essai de --menu restent)
        if first {
            return;
        }
        if let Ok(mut b) = self.board.lock() {
            *b = ((String::new(), 1), HashMap::new());
        }
        // une lecture en cours arrive quand meme (sans la place) : sans gravite, le jeu verifie le pseudo
        self.daily.reset();
        self.medals.reset();
        self.legends.reset();
        self.quests.reset();
    }

    /// `&me=<pseudo>` (rien sans joueur).
    fn me_q(&self) -> String {
        let me = self.me.lock().map(|g| g.clone()).unwrap_or_default();
        if me.is_empty() { String::new() } else { format!("&me={}", enc(&me)) }
    }

    /// Classement demande et son etat.
    pub fn board(&self) -> (BoardKey, Status<Board>) {
        self.board.lock().map_or(((String::new(), 1), Status::Idle), |g| (g.0.clone(), g.1.get(&g.0).map_or(Status::Idle, |b| b.1.clone())))
    }

    /// 1.4.1 : 3 premiers de chaque stage pour ce nombre de joueurs (Idle : autre nombre demande).
    pub fn tops(&self, players: usize) -> Status<Tops> {
        self.tops.lock().ok().and_then(|g| g.get(&players).map(|t| t.1.clone())).unwrap_or(Status::Idle)
    }

    /// Captures : 3 premiers d'essai.
    pub fn set_tops(&self, players: usize, t: Tops) {
        if let Ok(mut g) = self.tops.lock() {
            g.insert(players, (f64::INFINITY, Status::Done(t)));
        }
    }

    pub fn fetch_tops(&self, players: usize, now: f64) {
        if !self.tops.lock().is_ok_and(|mut g| due(g.entry(players).or_insert((0.0, Status::Idle)), now)) {
            return;
        }
        let slot = self.tops.clone();
        get_json::<Tops>(format!("{}/api/tops?players={players}", base()), move |r| {
            if let Some(t) = slot.lock().ok().as_mut().and_then(|g| g.get_mut(&players)) {
                settle(&mut t.1, r);
            }
        });
    }

    /// Demande le classement d'un stage (`players` : 1 solo, 2 a 4 coop).
    pub fn fetch(&self, map: &str, players: usize, now: f64) {
        let key = (map.to_string(), players);
        let ask = self.board.lock().is_ok_and(|mut g| {
            if g.0 != key {
                g.0 = key.clone();
            }
            due(g.1.entry(key.clone()).or_insert((0.0, Status::Idle)), now)
        });
        if !ask {
            return;
        }
        let url = format!("{}/api/scores?map={}&players={players}{}", base(), enc(map), self.me_q());
        let slot = self.board.clone();
        get_json::<Board>(url, move |r| {
            // joueur change entre-temps : plus attendu, oublie
            if let Some(b) = slot.lock().ok().as_mut().and_then(|g| g.1.get_mut(&key)) {
                settle(&mut b.1, r);
            }
        });
    }

    /// Essais de l'interface : classement fictif.
    pub fn force(&self, map: &str, players: usize, status: Status<Board>) {
        if let Ok(mut g) = self.board.lock() {
            let key = (map.to_string(), players);
            g.0 = key.clone();
            g.1.insert(key, (f64::INFINITY, status));
        }
    }

    /// Oublie le classement en memoire (nouvelle lecture au prochain affichage).
    pub fn refresh(&self) {
        if let Ok(mut g) = self.board.lock() {
            g.1.retain(|_, b| matches!(b.1, Status::Busy));
        }
    }

    pub fn submit_status(&self) -> Status<SubmitReply> {
        self.submit.lock().map(|g| g.clone()).unwrap_or(Status::Idle)
    }

    pub fn clear_submit(&self) {
        if let Ok(mut g) = self.submit.lock() {
            *g = Status::Idle;
        }
    }

    /// Sauvegarde en ligne : une operation a la fois (None si une autre est en cours).
    /// `id`/`key` : la sauvegarde liee (Join, Recover : le code saisi) ; `data` : le code d'export du profil ; `who` : pseudo et
    /// code permanent deja connu, ranges par le serveur.
    pub fn cloud(&self, op: CloudOp, id: &str, key: &str, data: Option<String>, who: (&str, &str)) -> Option<()> {
        let mut g = self.cloud.lock().ok()?;
        // reponse precedente pas encore lue (en partie) : elle n'est pas ecrasee
        if !matches!(g.1, Status::Idle) {
            return None;
        }
        *g = (op, Status::Busy);
        drop(g);
        let (method, path) = match op {
            CloudOp::Create { .. } => ("POST", String::new()),
            CloudOp::Fetch => ("GET", format!("/{}", enc(id))),
            CloudOp::Push { .. } => ("PUT", format!("/{}", enc(id))),
            CloudOp::Delete => ("DELETE", format!("/{}", enc(id))),
            CloudOp::Code => ("POST", format!("/{}/link", enc(id))),
            CloudOp::Join => ("POST", format!("/link/{}", enc(id))),
            CloudOp::Words => ("POST", format!("/{}/words", enc(id))),
            CloudOp::Recover => ("POST", "/words".to_string()),
        };
        let (name, words) = who;
        let body = match op {
            CloudOp::Create { .. } => Some(serde_json::json!({ "data": data, "name": name, "words": words })),
            CloudOp::Push { base } => Some(serde_json::json!({ "data": data, "base": base, "name": name, "words": words })),
            CloudOp::Words => Some(serde_json::json!({ "name": name, "words": words })),
            CloudOp::Recover => Some(serde_json::json!({ "words": id })),
            _ => None,
        }
        .map(|b| b.to_string());
        let slot = self.cloud.clone();
        request_json::<CloudReply>(method, format!("{}/api/save{path}", base()), key.to_string(), body, move |r| {
            if let Ok(mut g) = slot.lock() {
                g.1 = match r {
                    // conflit : la reponse porte la sauvegarde du serveur, a reunir avec celle-ci
                    Ok(rep) if rep.ok || rep.error.as_deref() == Some("conflict") => Status::Done(rep),
                    Ok(rep) => Status::Failed(rep.error.unwrap_or_else(|| "refused".into())),
                    Err(e) => Status::Failed(e),
                };
            }
        });
        Some(())
    }

    /// Operation en cours, ou reponse pas encore lue.
    pub fn cloud_busy(&self) -> bool {
        self.cloud.lock().is_ok_and(|g| !matches!(g.1, Status::Idle))
    }

    /// Reponse arrivee (rendue une seule fois) : l'operation et son resultat.
    pub fn take_cloud(&self) -> Option<(CloudOp, Result<CloudReply, String>)> {
        let mut g = self.cloud.lock().ok()?;
        let r = match std::mem::replace(&mut g.1, Status::Idle) {
            Status::Done(rep) => Ok(rep),
            Status::Failed(e) => Err(e),
            other => {
                g.1 = other;
                return None;
            }
        };
        Some((g.0, r))
    }

    /// Defi du jour et son top 100 (`force` : relu meme s'il est deja la).
    pub fn fetch_daily(&self, force: bool) {
        if self.daily.start(force) {
            self.get_daily();
        }
    }

    /// 1.4.5 : defi du jour et records du monde (panneau du titre) relus s'ils ont vieilli, sans effacer ce qui
    /// est affiche.
    pub fn refresh_daily(&self, now: f64) {
        if self.daily.due(now) {
            self.get_daily();
        }
    }

    /// Defi du jour ; 1.4.5 : les derniers records du monde viennent dans la meme reponse.
    fn get_daily(&self) {
        let (daily, records) = (self.daily.0.clone(), self.records.clone());
        get_json::<Daily>(format!("{}/api/daily?records=1{}", base(), self.me_q()), move |mut r| {
            match r.as_mut().map(|d| d.records.take()) {
                Ok(Some(list)) => records.done()(Ok(Records { records: list })),
                // serveur d'avant la 1.4.5
                Ok(None) => get_json::<Records>(format!("{}/api/records", base()), records.done()),
                Err(e) => records.done()(Err(e.clone())),
            }
            if let Ok(mut g) = daily.lock() {
                settle(&mut g.1, r);
            }
        });
    }

    pub fn fetch_replay(&self, id: &str) {
        if self.replay.start(true) {
            get_json::<ReplayText>(format!("{}/api/replay?id={}", base(), enc(id)), self.replay.done());
        }
    }

    pub fn fetch_medals(&self, now: f64) {
        if self.medals.due(now) {
            get_json::<Medals>(format!("{}/api/daily/medals?{}", base(), self.me_q()), self.medals.done());
        }
    }

    pub fn fetch_history(&self, now: f64) {
        if self.history.due(now) {
            get_json::<History>(format!("{}/api/daily/history", base()), self.history.done());
        }
    }

    pub fn fetch_legends(&self, now: f64) {
        if self.legends.due(now) {
            get_json::<Legends>(format!("{}/api/legends?{}", base(), self.me_q()), self.legends.done());
        }
    }

    /// Partie du defi `day` (la cle du joueur est dans la partie).
    pub fn submit_daily(&self, s: &Submission, day: u32) {
        let mut body = serde_json::to_value(s).unwrap_or_default();
        body["day"] = day.into();
        self.daily_sent.set(Status::Busy);
        let slot = self.daily_sent.clone();
        post_json::<DailyReply>(format!("{}/api/daily", base()), body.to_string(), move |r| {
            slot.set(match r {
                Ok(rep) if rep.ok => Status::Done(rep),
                Ok(rep) => Status::Failed(rep.error.unwrap_or_else(|| "refused".into())),
                Err(e) => Status::Failed(e),
            })
        });
    }

    pub fn fetch_quests(&self, now: f64) {
        if self.quests.due(now) {
            get_json::<QuestBoard>(format!("{}/api/quest?{}", base(), self.me_q()), self.quests.done());
        }
    }

    /// Master Quest finie et le `replay` de sa derniere partie, pour le classement (`key` vide : le serveur en cree une).
    pub fn submit_quest(&self, d: &crate::quest::Done, replay: &str, name: &str, key: &str, title: u32) {
        if !self.quest_sent.start(true) {
            return;
        }
        let mut body = serde_json::json!({
            "version": crate::title::VERSION, "name": name, "title": title,
            // en texte : trop grande pour les nombres du serveur
            "seed": d.seed.to_string(),
            "character": d.character, "wins": d.wins, "time": d.time, "kills": d.kills, "level": d.level, "stages": d.stages, "build": d.build(), "replay": replay,
        });
        if let Some(f) = &d.fell {
            body["fell"] = f.as_str().into();
        }
        if !key.is_empty() {
            body["key"] = key.into();
        }
        let (slot, quests) = (self.quest_sent.clone(), self.quests.clone());
        post_json::<SubmitReply>(format!("{}/api/quest", base()), body.to_string(), move |r| {
            quests.reset();
            slot.set(match r {
                Ok(rep) if rep.ok => Status::Done(rep),
                Ok(rep) => Status::Failed(rep.error.unwrap_or_else(|| "refused".into())),
                Err(e) => Status::Failed(e),
            })
        });
    }

    /// Recompenses des defis termines (une fois par jour et par cle, le serveur y veille) ; `token` : `Profile::daily_claim`.
    pub fn claim_daily(&self, key: &str, token: u64) {
        if self.claim.start(true) {
            let body = serde_json::json!({ "key": key, "token": token }).to_string();
            post_json::<Claim>(format!("{}/api/daily/claim", base()), body, self.claim.done());
        }
    }

    /// 1.6.1 : records du monde a payer a ce joueur ; `done` : credites et enregistres, le serveur les raye.
    pub fn champions(&self, key: &str, done: bool) {
        let url = format!("{}/api/champions", base());
        let body = serde_json::json!({ "key": key, "done": done }).to_string();
        if done {
            post_json::<Champions>(url, body, |r| log::info!("cadeau des champions : {r:?}"));
        } else if self.champions.start(true) {
            post_json::<Champions>(url, body, self.champions.done());
        }
    }

    /// Profil renomme : ses parties en ligne (solo, defi du jour) prennent le nom `name` ; celles des
    /// cles `old` (autres appareils) passent a `key`. 1.5.3 : `title`, l'effet du pseudo (`Profile::badge`).
    pub fn rename(&self, key: &str, name: &str, old: &[String], title: u32) {
        if self.renamed.start(true) {
            let body = serde_json::json!({ "key": key, "name": name, "old": old, "title": title }).to_string();
            post_json::<Renamed>(format!("{}/api/name", base()), body, self.renamed.done());
        }
    }

    pub fn submit(&self, s: Submission) {
        if let Ok(mut g) = self.submit.lock() {
            *g = Status::Busy;
        }
        let body = serde_json::to_string(&s).unwrap_or_default();
        let slot = self.submit.clone();
        post_json::<SubmitReply>(format!("{}/api/scores", base()), body, move |r| {
            if let Ok(mut g) = slot.lock() {
                *g = match r {
                    Ok(rep) if rep.ok => Status::Done(rep),
                    Ok(rep) => Status::Failed(rep.error.unwrap_or_else(|| "refused".into())),
                    Err(e) => Status::Failed(e),
                };
            }
        });
    }
}

// ---------------------------------------------------------------------------------------------
// Transport

#[cfg(not(target_arch = "wasm32"))]
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(12)))
        .http_status_as_error(false)
        .user_agent(concat!("A-Survivor-to-the-Past/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

#[cfg(not(target_arch = "wasm32"))]
fn get_json<T: for<'de> Deserialize<'de> + Send + 'static>(url: String, done: impl FnOnce(Result<T, String>) + Send + 'static) {
    std::thread::spawn(move || {
        let r = agent().get(&url).call().map_err(|e| e.to_string()).and_then(|mut res| {
            let status = res.status().as_u16();
            let text = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
            if status >= 400 {
                return Err(format!("HTTP {status}"));
            }
            serde_json::from_str::<T>(&text).map_err(|e| e.to_string())
        });
        done(r);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn post_json<T: for<'de> Deserialize<'de> + Send + 'static>(url: String, body: String, done: impl FnOnce(Result<T, String>) + Send + 'static) {
    std::thread::spawn(move || {
        let r = agent()
            .post(&url)
            .header("Content-Type", "application/json")
            .send(body.as_str())
            .map_err(|e| e.to_string())
            .and_then(|mut res| {
                let text = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
                serde_json::from_str::<T>(&text).map_err(|e| e.to_string())
            });
        done(r);
    });
}

/// Requete de la sauvegarde en ligne : la reponse JSON est lue meme en cas d'erreur HTTP ({ok: false, error}).
#[cfg(not(target_arch = "wasm32"))]
fn request_json<T: for<'de> Deserialize<'de> + Send + 'static>(
    method: &'static str,
    url: String,
    key: String,
    body: Option<String>,
    done: impl FnOnce(Result<T, String>) + Send + 'static,
) {
    std::thread::spawn(move || {
        let a = agent();
        let b = body.unwrap_or_default();
        let res = match method {
            "GET" => a.get(&url).header("X-Save-Key", &key).call(),
            "DELETE" => a.delete(&url).header("X-Save-Key", &key).call(),
            "PUT" => a.put(&url).header("X-Save-Key", &key).header("Content-Type", "application/json").send(b.as_str()),
            _ => a.post(&url).header("X-Save-Key", &key).header("Content-Type", "application/json").send(b.as_str()),
        };
        let r = res.map_err(|e| e.to_string()).and_then(|mut res| {
            let text = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
            serde_json::from_str::<T>(&text).map_err(|e| e.to_string())
        });
        done(r);
    });
}

#[cfg(target_arch = "wasm32")]
async fn fetch_text(url: String, method: &str, key: Option<String>, body: Option<String>) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let window = web_sys::window().ok_or("window")?;
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    let h = web_sys::Headers::new().map_err(|_| "headers")?;
    if let Some(b) = &body {
        init.set_body(&wasm_bindgen::JsValue::from_str(b));
        h.set("Content-Type", "application/json").map_err(|_| "headers")?;
    }
    if let Some(k) = &key {
        h.set("X-Save-Key", k).map_err(|_| "headers")?;
    }
    init.set_headers(&h);
    let req = web_sys::Request::new_with_str_and_init(&url, &init).map_err(|_| "request")?;
    let resp = JsFuture::from(window.fetch_with_request(&req)).await.map_err(|_| "offline".to_string())?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| "response")?;
    let status = resp.status();
    let text = JsFuture::from(resp.text().map_err(|_| "text")?).await.map_err(|_| "text")?;
    let text = text.as_string().unwrap_or_default();
    // classement : erreur HTTP ; publication et sauvegarde : la reponse JSON dit l'erreur
    if status >= 400 && body.is_none() && key.is_none() {
        return Err(format!("HTTP {status}"));
    }
    Ok(text)
}

#[cfg(target_arch = "wasm32")]
fn get_json<T: for<'de> Deserialize<'de> + 'static>(url: String, done: impl FnOnce(Result<T, String>) + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        let r = fetch_text(url, "GET", None, None).await.and_then(|t| serde_json::from_str::<T>(&t).map_err(|e| e.to_string()));
        done(r);
    });
}

#[cfg(target_arch = "wasm32")]
fn post_json<T: for<'de> Deserialize<'de> + 'static>(url: String, body: String, done: impl FnOnce(Result<T, String>) + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        let r = fetch_text(url, "POST", None, Some(body)).await.and_then(|t| serde_json::from_str::<T>(&t).map_err(|e| e.to_string()));
        done(r);
    });
}

#[cfg(target_arch = "wasm32")]
fn request_json<T: for<'de> Deserialize<'de> + 'static>(method: &'static str, url: String, key: String, body: Option<String>, done: impl FnOnce(Result<T, String>) + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        let r = fetch_text(url, method, Some(key), body).await.and_then(|t| serde_json::from_str::<T>(&t).map_err(|e| e.to_string()));
        done(r);
    });
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn requests_are_spaced() {
        // appele a chaque image : une seule demande tant que la reponse n'a pas vieilli, ni juste apres un echec
        let mut g: Timed<u32> = (0.0, Status::Idle);
        assert!(due(&mut g, 1.0));
        assert!(!due(&mut g, 2.0), "deja en cours");
        settle(&mut g.1, Err("HTTP 429".into()));
        assert!(!due(&mut g, RETRY) && due(&mut g, 1.0 + RETRY));
        settle(&mut g.1, Ok(7));
        assert!(!due(&mut g, FRESH) && due(&mut g, FRESH + 100.0));
        assert!(matches!(g.1, Status::Done(7)), "l'ancienne reponse reste montree");
        settle(&mut g.1, Err("HTTP 500".into()));
        assert!(matches!(g.1, Status::Done(7)));
    }

    /// Sauvegarde en ligne contre un serveur local (meme commande que submit_then_read) : creation, code de
    /// liaison, liaison d'un « autre appareil », envoi, relecture, effacement.
    #[test]
    #[ignore]
    fn cloud_link_roundtrip() {
        let o = Online::default();
        let run = |op: CloudOp, id: &str, key: &str, data: Option<String>| -> Result<CloudReply, String> {
            o.cloud(op, id, key, data, ("Essai", "")).expect("libre");
            for _ in 0..100 {
                if let Some((got, r)) = o.take_cloud() {
                    assert_eq!(got, op);
                    return r;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            panic!("pas de reponse");
        };
        let mut p = crate::profile::Profile::fresh(0, "Essai", 0);
        p.rupees = 123;
        let made = run(CloudOp::Create { auto: true }, "", "", Some(p.export_code())).unwrap();
        assert_eq!(made.rev, 1);
        let code = run(CloudOp::Code, &made.id, &made.key, None).unwrap().code;
        assert_eq!(code.len(), 6);
        let joined = run(CloudOp::Join, &code, "", None).unwrap();
        assert_eq!((joined.id.as_str(), joined.key.as_str()), (made.id.as_str(), made.key.as_str()));
        assert_eq!(crate::profile::Profile::import_code(&joined.data).unwrap().rupees, 123);
        // un code ne sert qu'une fois
        assert!(run(CloudOp::Join, &code, "", None).is_err());
        // 1.5.1 : code permanent, donne des la creation, toujours le meme, qui redonne la sauvegarde
        assert_eq!(crate::words::read(&made.words).as_deref(), Some(made.words.as_str()));
        assert_eq!(joined.words, made.words);
        assert_eq!(run(CloudOp::Words, &made.id, &made.key, None).unwrap().words, made.words);
        let back = run(CloudOp::Recover, &made.words, "", None).unwrap();
        assert_eq!((back.id.as_str(), back.key.as_str(), back.data.as_str()), (made.id.as_str(), made.key.as_str(), joined.data.as_str()));
        p.rupees = 456;
        assert_eq!(run(CloudOp::Push { base: 1 }, &made.id, &made.key, Some(p.export_code())).unwrap().rev, 2);
        // envoi d'un appareil reste a la version 1 : refuse, avec la sauvegarde du serveur
        let stale = run(CloudOp::Push { base: 1 }, &made.id, &made.key, Some(crate::profile::Profile::new().export_code())).unwrap();
        assert_eq!((stale.error.as_deref(), stale.rev), (Some("conflict"), 2));
        assert_eq!(crate::profile::Profile::import_code(&stale.data).unwrap().rupees, 456);
        let got = run(CloudOp::Fetch, &made.id, &made.key, None).unwrap();
        assert_eq!((got.rev, crate::profile::Profile::import_code(&got.data).unwrap().rupees), (2, 456));
        assert_eq!(run(CloudOp::Fetch, &made.id, &"0".repeat(32), None).unwrap_err(), "not_found");
        run(CloudOp::Delete, &made.id, &made.key, None).unwrap();
        assert_eq!(run(CloudOp::Fetch, &made.id, &made.key, None).unwrap_err(), "not_found");
        assert_eq!(run(CloudOp::Recover, &made.words, "", None).unwrap_err(), "bad_code");
    }

    /// Essai contre un serveur local : ASTP_SERVER=http://127.0.0.1:8787 cargo test -p game online -- --ignored
    #[test]
    #[ignore]
    fn submit_then_read() {
        let o = Online::default();
        let s = Submission {
            map: "lost_woods".into(),
            version: std::env::var("ASTP_VERSION").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").into()),
            name: "Essai".into(),
            score: crate::profile::score(1200, 420.25, 1, false, 1.0, Some(1.0), None, None, 1, Some(0)) + 1000,
            time: 420.25,
            kills: 1200,
            level: 30,
            bosses: 1,
            won: false,
            character: "link".into(),
            difficulty: 1,
            mult: 1.0,
            kw: Some(1.0),
            bk: None,
            bt: None,
            fast: None,
            falls: None,
            rupees: Some(100),
            fusions: None,
            combo: None,
            mid: None,
            guest: false,
            down: None,
            marks: Vec::new(),
            title: 0,
            players: 1,
            team: Vec::new(),
            key: String::new(),
            seals: None,
            build: None,
            // 1.4.1 : replay obligatoire
            replay: Some(replay_text("lost_woods", "link")),
        };
        let text = s.replay.clone().unwrap_or_default();
        o.submit(s);
        let wait = |f: &dyn Fn() -> bool| {
            for _ in 0..100 {
                if f() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            panic!("pas de reponse");
        };
        wait(&|| !matches!(o.submit_status(), Status::Busy | Status::Idle));
        let st = o.submit_status();
        assert!(matches!(&st, Status::Done(r) if r.rank.is_some()), "{st:?}");
        confirm(&text);
        o.fetch("lost_woods", 1, 0.0);
        wait(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
        let (_, b) = o.board();
        let Status::Done(b) = b else { panic!("{b:?}") };
        assert!(b.scores.iter().any(|e| e.name == "Essai"), "{b:?}");
        // 1.1.1 : profil renomme avec la cle recue, ses parties aussi
        let Status::Done(rep) = st else { unreachable!() };
        let key = rep.key.expect("cle du joueur");
        o.rename(&key, "Renomme", &[], 0);
        wait(&|| !matches!(o.renamed.get(), Status::Busy | Status::Idle));
        assert!(matches!(o.renamed.get(), Status::Done(r) if r.ok));
        o.refresh();
        o.fetch("lost_woods", 1, 0.0);
        wait(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
        let Status::Done(b) = o.board().1 else { panic!() };
        assert!(b.scores.iter().any(|e| e.name == "Renomme") && !b.scores.iter().any(|e| e.name == "Essai"), "{b:?}");
    }

    /// 1.4.1 : une partie envoyee reste cachee jusqu'a la verification de son replay ; l'essai la confirme
    /// lui-meme avec la cle du verificateur (VERIFY_KEY : celle du serveur essaye).
    fn confirm(text: &str) {
        let key = std::env::var("VERIFY_KEY").expect("VERIFY_KEY : cle du verificateur du serveur essaye");
        let auth = format!("Bearer {key}");
        let url = format!("{}/api/verify/pending?version={}&n=50", base(), env!("CARGO_PKG_VERSION"));
        let mut res = agent().get(&url).header("Authorization", &auth).call().expect("parties en attente");
        let v: serde_json::Value = serde_json::from_str(&res.body_mut().read_to_string().unwrap()).unwrap();
        let run = v["runs"].as_array().and_then(|l| l.iter().find(|r| r["replay"] == text)).expect("partie en attente");
        let body = serde_json::json!({ "table": run["table"], "id": run["id"], "ok": true, "got": null }).to_string();
        let res = agent().post(&format!("{}/api/verify", base())).header("Authorization", &auth).header("Content-Type", "application/json").send(body.as_str());
        assert_eq!(res.map(|r| r.status().as_u16()).ok(), Some(200));
    }

    fn wait_for(f: &dyn Fn() -> bool) {
        for _ in 0..100 {
            if f() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("pas de reponse");
    }

    /// Partie solo de 5 min, avec son replay (`time` et `mult`, `kw` : ceux du defi du jour s'il le faut).
    fn with_replay(map: &str, character: &str, name: &str, mult: f32, kw: f32, replay: Option<String>) -> Submission {
        // un score different a chaque essai (le serveur refuse deux fois la meme partie)
        let kills = 900 + std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() % 1000) as u32;
        Submission {
            map: map.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            name: name.into(),
            score: crate::profile::score(kills, 300.5, 0, false, mult, Some(kw), None, None, if mult == 1.0 { 1 } else { 3 }, Some(0)) + 1000,
            time: 300.5,
            kills,
            level: 25,
            bosses: 0,
            won: false,
            character: character.into(),
            difficulty: if mult == 1.0 { 1 } else { 3 },
            mult,
            kw: Some(kw),
            bk: None,
            bt: None,
            fast: None,
            falls: None,
            rupees: Some(100),
            fusions: None,
            combo: None,
            mid: None,
            guest: false,
            down: None,
            marks: Vec::new(),
            title: 0,
            players: 1,
            team: Vec::new(),
            key: String::new(),
            seals: None,
            build: None,
            replay,
        }
    }

    /// 1.2.2 : profil joue sur deux appareils, chacun avec sa cle ; le renommage avec l'ancienne cle
    /// rattache ses parties au profil. ASTP_SERVER=http://127.0.0.1:8787 cargo test -p game rename_old_keys -- --ignored
    #[test]
    #[ignore]
    fn rename_old_keys() {
        let o = Online::default();
        let mut keys = Vec::new();
        for (map, name) in [("lost_woods", "Appareil A"), ("desert", "Appareil B")] {
            o.clear_submit();
            // 1.4.1 : toute partie arrive avec son replay et n'est montree qu'une fois verifiee
            let text = replay_text(map, "link");
            o.submit(with_replay(map, "link", name, 1.0, 1.0, Some(text.clone())));
            wait_for(&|| !matches!(o.submit_status(), Status::Busy | Status::Idle));
            let Status::Done(r) = o.submit_status() else { panic!("{:?}", o.submit_status()) };
            confirm(&text);
            keys.push(r.key.expect("cle du joueur"));
        }
        o.rename(&keys[0], "Profil uni", &keys[1..], 0);
        wait_for(&|| !matches!(o.renamed.get(), Status::Busy | Status::Idle));
        assert!(matches!(o.renamed.get(), Status::Done(r) if r.ok), "{:?}", o.renamed.get());
        for map in ["lost_woods", "desert"] {
            o.refresh();
            o.fetch(map, 1, 0.0);
            wait_for(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
            let Status::Done(b) = o.board().1 else { panic!() };
            assert!(b.scores.iter().any(|e| e.name == "Profil uni"), "{map} {b:?}");
            assert!(!b.scores.iter().any(|e| e.name.starts_with("Appareil")), "{map} {b:?}");
        }
        // l'ancien pseudo de l'autre appareil est libre, le nouveau appartient a la cle du profil
        o.rename(&keys[1], "Profil uni", &[], 0);
        wait_for(&|| !matches!(o.renamed.get(), Status::Busy | Status::Idle));
        assert!(matches!(o.renamed.get(), Status::Done(r) if !r.ok), "{:?}", o.renamed.get());
    }

    /// Serveur local (ASTP_SERVER) : une quete part, paie le premier record, et attend sa verification.
    #[test]
    #[ignore]
    fn quest_online() {
        let o = Online::default();
        let d = crate::quest::Done {
            character: "link".into(),
            seed: u64::MAX - 5,
            wins: 2,
            time: 1_266.5,
            kills: 18_000,
            level: 92,
            stages: vec![crate::quest::FIRST.into(), "mc_minish_woods".into()],
            fell: Some("swamp".into()),
            weapons: vec![("sword".into(), 8)],
            ..Default::default()
        };
        let quest = Some(Box::new(sim::quest::Quest { game: 3, carry: None }));
        let text = crate::replay::Replay { format: 1, version: crate::title::VERSION.into(), map: "swamp".into(), character: "link".into(), mods: Some(sim::mods::RunMods { quest, ..Default::default() }), ..Default::default() }.to_text();
        o.submit_quest(&d, &text, "Mojo", "", 0);
        wait_for(&|| !matches!(o.quest_sent.get(), Status::Busy | Status::Idle));
        let r = o.quest_sent.take().expect("reponse").expect("acceptee");
        assert!(r.record && r.prize == FIRST_PRIZE && r.rank == Some(1), "{r:?}");
        o.submit_quest(&d, &text, "Mojo", &r.key.expect("cle creee"), 0);
        wait_for(&|| !matches!(o.quest_sent.get(), Status::Busy | Status::Idle));
        assert!(o.quest_sent.take().expect("reponse").is_ok_and(|r| r.record), "la meme quete renvoyee");
        o.fetch_quests(0.0);
        wait_for(&|| !matches!(o.quests.get(), Status::Busy | Status::Idle));
        let Status::Done(b) = o.quests.get() else { panic!("{:?}", o.quests.get()) };
        assert!(b.runs.iter().all(|r| r.name != "Mojo"), "cachee jusqu'a sa verification");
    }

    fn replay_text(map: &str, character: &str) -> String {
        let mut r = crate::replay::Replay { format: crate::replay::FORMAT, version: env!("CARGO_PKG_VERSION").into(), seed: 7, map: map.into(), character: character.into(), ..Default::default() };
        for k in 0..3600u32 {
            r.push_input(k / 50 * 0x0101);
        }
        r.to_text()
    }

    /// Le replay demande au serveur : le meme texte que celui envoye.
    fn fetch_same(o: &Online, id: &str, text: &str) {
        o.fetch_replay(id);
        wait_for(&|| !matches!(o.replay.get(), Status::Busy | Status::Idle));
        let Some(Ok(got)) = o.replay.take() else { panic!("replay {id} introuvable") };
        assert_eq!(got.data, text);
        assert_eq!(crate::replay::Replay::from_text(&got.data).map(|r| r.ticks()), Some(3600));
    }

    /// Replays en ligne contre un serveur local (classement du stage et defi du jour) :
    /// ASTP_SERVER=http://127.0.0.1:8787 cargo test -p game replay_online -- --ignored
    #[test]
    #[ignore]
    fn replay_online() {
        let o = Online::default();
        // classement du stage : la partie et son replay
        let text = replay_text("lost_woods", "link");
        o.submit(with_replay("lost_woods", "link", "Saria", 1.0, 1.0, Some(text.clone())));
        wait_for(&|| !matches!(o.submit_status(), Status::Busy | Status::Idle));
        assert!(matches!(o.submit_status(), Status::Done(r) if r.rank.is_some()), "{:?}", o.submit_status());
        confirm(&text);
        o.fetch("lost_woods", 1, 0.0);
        wait_for(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
        let Status::Done(b) = o.board().1 else { panic!() };
        // en production, la partie d'essai n'est pas toujours dans le top 100 montre (ni sur une page en cache)
        match b.scores.iter().find(|e| e.name == "Saria").and_then(|e| e.replay.clone()) {
            Some(id) => fetch_same(&o, &id, &text),
            None => assert!(!base().contains("127.0.0.1"), "id du replay"),
        }
        // replay d'une autre partie (autre personnage) : refuse
        o.clear_submit();
        o.submit(with_replay("lost_woods", "link", "Malon", 1.0, 1.0, Some(replay_text("lost_woods", "mario"))));
        wait_for(&|| !matches!(o.submit_status(), Status::Busy | Status::Idle));
        assert!(matches!(o.submit_status(), Status::Failed(_)), "{:?}", o.submit_status());
        // id inconnu ou mal forme : rien
        for bad in ["0123456789abcdef", "../scores"] {
            o.fetch_replay(bad);
            wait_for(&|| !matches!(o.replay.get(), Status::Busy | Status::Idle));
            assert!(matches!(o.replay.take(), Some(Err(_))), "{bad}");
        }
        // defi du jour (difficulte du jour x Sceaux du jour : wrangler.jsonc)
        o.fetch_daily(true);
        wait_for(&|| !matches!(o.daily.get(), Status::Busy | Status::Idle));
        let Status::Done(d) = o.daily.get() else { panic!() };
        let seals = [("seal_might", 0.25, 1.3), ("seal_swarm", 0.25, 1.0), ("seal_fury", 0.25, 1.0), ("seal_haste", 0.25, 1.0), ("seal_famine", 0.25, 1.0), ("seal_negativity", 0.25, 1.0)];
        let on = || seals.iter().filter(|s| d.seals.iter().any(|x| x == s.0));
        let (dm, dh) = ([0.5, 1.0, 2.0, 4.0][d.difficulty], [0.7, 1.0, 1.4, 2.0][d.difficulty]);
        let mult = dm * (1.0 + on().map(|s| s.1).sum::<f32>());
        let kw = dh * on().map(|s| s.2).product::<f32>();
        // 1.4.5 : le serveur compare la graine, la difficulte et les Sceaux du replay a ceux du jour
        let mut r = crate::replay::Replay::from_text(&replay_text(&d.map, &d.character)).unwrap();
        (r.seed, r.difficulty, r.seals) = (d.seed, Some(d.difficulty), d.seals.clone());
        let text = r.to_text();
        let mut sub = with_replay(&d.map, &d.character, "Tingle", mult, kw, Some(text.clone()));
        sub.difficulty = d.difficulty;
        o.submit_daily(&sub, d.day);
        wait_for(&|| !matches!(o.daily_sent.get(), Status::Busy | Status::Idle));
        assert!(matches!(o.daily_sent.get(), Status::Done(_)), "{:?}", o.daily_sent.get());
        confirm(&text);
        o.fetch_daily(true);
        wait_for(&|| !matches!(o.daily.get(), Status::Busy | Status::Idle));
        let Status::Done(d) = o.daily.get() else { panic!() };
        let id = d.scores.iter().find(|e| e.name == "Tingle").and_then(|e| e.replay.clone()).expect("id du replay du defi");
        fetch_same(&o, &id, &text);
    }

    /// 1.4.1 : partie de coop a deux et son replay (heros de l'hote d'abord), relu depuis le classement :
    /// ASTP_SERVER=http://127.0.0.1:8787 cargo test -p game coop_replay_online -- --ignored
    #[test]
    #[ignore]
    fn coop_replay_online() {
        use crate::coop::{Hero, Start};
        let o = Online::default();
        let hero = |slot: u8, name: &str, character: &str| Hero { slot, name: name.into(), character: character.into(), prestige: 0, skin: String::new(), aura: String::new(), mods: Default::default() };
        let start = Start { seed: 7, map: "lost_woods".into(), delay: 4, view: [240.0, 135.0], heroes: vec![hero(0, "Saria", "link"), hero(1, "Malon", "zelda")], difficulty: 1, seals: Vec::new() };
        let mut r = crate::replay::Replay { format: crate::replay::FORMAT, version: env!("CARGO_PKG_VERSION").into(), seed: 7, map: "lost_woods".into(), character: "link".into(), coop: Some(start), ..Default::default() };
        for k in 0..3600u32 {
            r.push_input(k / 50 * 0x0101);
            r.push_input(k / 70);
        }
        let text = r.to_text();
        let mut s = with_replay("lost_woods", "link,zelda", "", 1.0, 1.0, Some(text.clone()));
        (s.players, s.team) = (2, vec!["Saria".into(), "Malon".into()]);
        o.submit(s);
        wait_for(&|| !matches!(o.submit_status(), Status::Busy | Status::Idle));
        assert!(matches!(o.submit_status(), Status::Done(r) if r.rank.is_some()), "{:?}", o.submit_status());
        confirm(&text);
        o.fetch("lost_woods", 2, 0.0);
        wait_for(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
        let Status::Done(b) = o.board().1 else { panic!() };
        let e = b.scores.iter().find(|e| e.name.contains("Saria") && e.name.contains("Malon")).expect("partie de l'equipe");
        let id = e.replay.clone().expect("id du replay de coop");
        fetch_same(&o, &id, &text);
        // relu : les deux heros, l'hote d'abord
        o.fetch_replay(&id);
        wait_for(&|| !matches!(o.replay.get(), Status::Busy | Status::Idle));
        let Some(Ok(got)) = o.replay.take() else { panic!() };
        let back = crate::replay::Replay::from_text(&got.data).expect("relu");
        assert_eq!(back.heroes(), 2);
        assert_eq!(back.inputs, r.inputs);
        assert_eq!(back.coop.map(|c| c.heroes[0].name.clone()).as_deref(), Some("Saria"));
    }
}
