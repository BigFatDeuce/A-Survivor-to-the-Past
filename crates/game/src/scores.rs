//! Ecran Classements : meilleurs scores par stage. Mes parties (a publier en ligne), monde (top 100 en
//! ligne), defi du jour, palmares et (1.3.3) historique des podiums du defi du jour (a la place de
//! l'onglet des joueurs locaux).
use sim::defs::Content;
use crate::hub::{Row, LOST, PUBLISHED, WON};
use crate::hud::GOLD;
use crate::lang::Lang;
use crate::online::{Board, Daily, Entry, History, Legends, Medal, Medals, Status};
use crate::profile::{Profile, ScoreRecord};
use crate::stages::{fmt_time, stage_name};
use engine::assets::{AnimId, Atlas};
use engine::draw::{rgb, Color};

/// Cinq onglets. « Histoire » montre deux logos (`STORY`) : chacun ouvre les stages de son jeu (`WORLD`, `DLC`) ; l'Historique est une vue
/// du Defi du jour (`HISTORY`, sa premiere ligne y mene).
pub const TABS: [&str; 5] = ["ui.scores_mine", "ui.scores_story", "ui.daily", "ui.master_quest", "ui.medals"];
/// Explication de chaque onglet (cadre du bas, curseur sur les onglets).
pub const TAB_ABOUT: [&str; 8] = [
    "ui.scores_about_mine",
    "ui.scores_about_story",
    "ui.scores_about_daily",
    "ui.scores_about_quest",
    "ui.scores_about_hall",
    "ui.scores_about_history",
    "ui.scores_about_world",
    "ui.scores_about_dlc",
];
pub const MINE: usize = 0;
pub const STORY: usize = 1;
/// 1.1.1 : defi du jour (premiere ligne : le lancer, puis le top du jour) et palmares des medailles.
pub const DAILY: usize = 2;
/// Master Quest : sa meilleure quete, puis le top 100.
pub const QUEST: usize = 3;
pub const MEDALS: usize = 4;
/// 1.3.3 : podiums des 7 derniers defis du jour (un titre par jour, puis ses 3 premiers).
pub const HISTORY: usize = 5;
/// Stages d'A Link to the Past, et (1.6.0) du DLC, dans l'onglet Histoire.
pub const WORLD: usize = 6;
pub const DLC: usize = 7;
/// 1.7.0 : classement a part du premier stage de la Master Quest, le meme pour tous (`quest::FIRST`) ; la premiere ligne de son
/// onglet y mene.
pub const TREE: usize = 8;
pub const TREE_ROW: usize = 0;
/// Onglet Defi du jour : premiere ligne, l'Historique (et dans l'Historique : retour au defi du jour).
pub const HISTORY_ROW: usize = 0;

/// Onglet montre : l'Historique est dans celui du Defi du jour, les stages dans Histoire.
pub fn shown_tab(tab: usize) -> usize {
    match tab {
        HISTORY => DAILY,
        WORLD | DLC => STORY,
        TREE => QUEST,
        _ => tab,
    }
}
/// Premiere ligne : choix du stage ; onglets Mes parties et Monde, deuxieme ligne : solo ou coop (un
/// classement par nombre de joueurs) ; onglet Monde, troisieme ligne : choix de la version.
pub const STAGE_ROW: usize = 0;
pub const MODE_ROW: usize = 1;
/// Onglet Mes scores : publication automatique des victoires (oui / non).
pub const AUTO_ROW: usize = 2;
/// 1.4.2 : « Mes parties » : apres le dernier stage, les defis du jour (la meilleure partie de chacun).
pub const DAILY_STAGE: &str = "@daily";
/// 1.5.3 : et apres eux, « Tous » : l'historique de toutes les parties (`runs`).
pub const ALL_STAGE: &str = "@all";

/// Date d'un jour (jours depuis le 1er janvier 1970) au format de la langue (`ui.date`).
pub fn day_date(l: &Lang, day: u32) -> String {
    // conversion jours -> date civile (algorithme de Howard Hinnant)
    let z = day as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    l.get("ui.date").replace("{d}", &format!("{d:02}")).replace("{m}", &format!("{m:02}")).replace("{y}", &y.to_string())
}

/// Joueurs par partie : 1 (solo) a 4 (coop).
pub const MAX_PLAYERS: usize = 4;

const SILVER: Color = rgb(200, 214, 230);
const BRONZE: Color = rgb(222, 150, 96);

/// Lignes de reglage en tete de liste.
pub fn head(tab: usize) -> usize {
    match tab {
        MINE => 3,
        WORLD | DLC | TREE => 2,
        // 1.4.1 : Hall of Fame : rien a choisir ; Historique : retour au defi du jour
        MEDALS => 0,
        HISTORY => 1,
        _ => 1,
    }
}

/// Le choix du stage existe dans cet onglet (pas pour le defi du jour : un stage impose).
pub fn has_stage(tab: usize) -> bool {
    tab == MINE || is_board(tab)
}

/// Le choix solo / coop existe dans cet onglet.
pub fn has_mode(tab: usize) -> bool {
    tab == MINE || is_board(tab)
}

/// Onglet Histoire (`worldboard`) : ses deux logos, puis les cartes et podiums de chaque jeu ; et le podium de l'arbre Mojo.
pub fn is_board(tab: usize) -> bool {
    matches!(tab, STORY | WORLD | DLC | TREE)
}

/// Equipe courte pour une ligne (« Zelda +2 ») ; le detail donne les pseudos de tous.
fn team_label(name: &str) -> String {
    let names: Vec<&str> = name.split(TEAM_SEP).collect();
    match names.len() {
        0 | 1 => name.to_string(),
        n => format!("{} +{}", names[0], n - 1),
    }
}

/// Separateur des pseudos d'une equipe (comme le serveur).
pub const TEAM_SEP: &str = " + ";

/// 1.3.0 : le joueur `me` est-il dans cette ligne (seul ou dans l'equipe) ?
fn is_me(me: &str, name: &str) -> bool {
    !me.is_empty() && name.split(TEAM_SEP).any(|n| n.eq_ignore_ascii_case(me))
}

/// 1.3.0 : lignes d'un classement : la place du joueur d'abord s'il est classe hors de la liste (le serveur
/// ne la donne qu'alors), puis la liste.
fn with_me<'a, T>(me: &str, mine: &'a Option<T>, list: &'a [T], name: impl Fn(&T) -> &str) -> Vec<&'a T> {
    mine.iter().filter(|e| is_me(me, name(e))).chain(list).collect()
}

/// Score lisible : chiffres groupes par trois (« 12 345 »).
/// Detail d'un score en une ligne : « Ennemis 12 340 + temps 5 400 + boss 2 000 + victoire 5 000,
/// vitesse +46 %, x2.50 » (bonus et multiplicateur seulement s'ils comptent).
pub fn parts_line(lang: &Lang, p: &crate::profile::ScoreParts) -> String {
    let mut s = lang
        .get("ui.score_parts")
        .replace("{k}", &fmt_score(p.kills))
        .replace("{t}", &fmt_score(p.time))
        .replace("{b}", &fmt_score(p.bosses))
        .replace("{v}", &fmt_score(p.won));
    for (key, n) in [("ui.parts_combo", p.combo), ("ui.parts_mid", p.mid)] {
        if n > 0 {
            s += &format!(", {} +{}", lang.get(key), fmt_score(n));
        }
    }
    if p.fast > 0 {
        s += ", ";
        s += &lang.get("ui.score_fast").replace("{n}", &p.fast.to_string());
    }
    if (p.mult - 1.0).abs() > 0.001 {
        s += &format!(", x{:.2}", p.mult);
    }
    // ajoutes apres le multiplicateur
    let rupees = p.rupees.saturating_sub(p.fusions);
    if rupees > 0 {
        s += ", ";
        s += &lang.get("ui.score_rupees").replace("{n}", &fmt_score(rupees));
    }
    if p.fusions > 0 {
        s += &format!(", {} +{}", lang.get("ui.tab.fusions"), fmt_score(p.fusions));
    }
    if p.guest > 0 {
        s += &format!(", {} +{}", lang.get(&crate::profile::guest_name(p.guest)), fmt_score(p.guest));
    }
    if p.clean > 0 {
        s += ", ";
        s += &lang.get("ui.score_clean").replace("{n}", &fmt_score(p.clean));
    }
    s
}

/// 1.5.0 : duree d'une partie dans les menus : « Gagné » (vert discret) si elle est gagnee, son temps sinon.
pub fn run_time(lang: &Lang, time: f32, won: bool) -> String {
    if won { format!("{}{}{}", crate::hud::HL_WON, lang.get("ui.score_won"), crate::hud::HL_END) } else { fmt_time(time) }
}

/// 1.6.1 : ennemis au bilan de fin de partie : ceux d'avant le boss final (ils font le score), le total entre parentheses. Coop :
/// ceux du joueur (le compte d'avant le boss est celui de l'equipe).
pub fn kills_row<'a>(world: &sim::World, lang: &'a Lang) -> (&'a str, String) {
    let all = world.player.kills;
    match world.final_at.filter(|f| world.others.is_empty() && world.map.rush.is_empty() && f.1 < all) {
        Some((_, n)) => (lang.get("ui.kills_before"), format!("{n} {}", lang.get("ui.kills_total").replace("{n}", &all.to_string()))),
        None => (lang.get("ui.enemies_defeated"), all.to_string()),
    }
}

/// 1.6.1 : combo au bilan de fin de partie : ce que chaque ennemi a rapporte en moyenne, et les points gagnes. None : aucun.
pub fn combo_row<'a>(lang: &'a Lang, p: Option<&crate::profile::ScoreParts>) -> Option<(&'a str, String)> {
    let p = p.filter(|p| p.combo > 0)?;
    Some((lang.get("ui.parts_combo"), format!("{} (+{})", combo_mean(p), fmt_score(p.combo))))
}

fn combo_mean(p: &crate::profile::ScoreParts) -> String {
    format!("x{:.2}", 1.0 + p.combo as f64 / p.kills.max(1) as f64)
}

/// 1.3.3 : detail du score en tableau (libelle, detail, points), la derniere ligne etant le score.
/// Les lignes qui ne comptent pas (pas de boss, defaite, pas de bonus) sont omises.
/// 1.6.1 : `kills` : ennemis de toute la partie, et ceux d'avant le boss final (si on le sait) : eux seuls font des points.
pub fn parts_rows(lang: &Lang, p: &crate::profile::ScoreParts, kills: (u32, Option<u32>), score: u64) -> Vec<(String, String, String)> {
    let plus = |n: u64| format!("+{}", fmt_score(n));
    // ennemis, puis ce que le combo leur a ajoute ; temps ; boss du milieu, boss final ; ce qui multiplie ; enfin les ajouts d'apres
    let before = kills.1.filter(|&n| n < kills.0);
    let mut r = vec![match before {
        Some(n) => (lang.get("ui.kills_before").to_string(), fmt_score(n as u64), plus(p.kills)),
        None => (lang.get("ui.enemies_defeated").to_string(), fmt_score(kills.0 as u64), plus(p.kills)),
    }];
    if before.is_some() {
        // pour information : sans points
        r.push((lang.get("ui.kills_all").to_string(), fmt_score(kills.0 as u64), String::new()));
    }
    if p.combo > 0 {
        // ce que chaque ennemi a rapporte en moyenne
        r.push((lang.get("ui.parts_combo").to_string(), combo_mean(p), plus(p.combo)));
    }
    r.push((lang.get("ui.time_survived").to_string(), run_time(lang, (p.time / 10) as f32, p.won > 0), plus(p.time)));
    if p.bosses > 0 {
        r.push((lang.get("ui.parts_bosses").to_string(), String::new(), plus(p.bosses)));
    }
    // 1.6.1 : boss du milieu, avec le temps qu'il a fallu
    if p.mid > 0 {
        r.push((lang.get("ui.parts_mid").to_string(), crate::rush::clock((p.mid_fight as f64 * 100.0).round() as u64), plus(p.mid)));
    }
    if p.won > 0 {
        r.push((lang.get("ui.parts_victory").to_string(), String::new(), plus(p.won)));
    }
    if p.fast > 0 {
        r.push((lang.get("ui.parts_speed").to_string(), String::new(), format!("+{} %", p.fast)));
    }
    if (p.mult - 1.0).abs() > 0.001 {
        r.push((lang.get("ui.parts_mult").to_string(), String::new(), format!("x{:.2}", p.mult)));
    }
    // 1.6.1 : les rubis des fusions a part
    let rupees = p.rupees.saturating_sub(p.fusions);
    if rupees > 0 {
        r.push((lang.get("ui.rupees_collected").to_string(), fmt_score(rupees / crate::profile::RUPEE_POINTS), plus(rupees)));
    }
    if p.fusions > 0 {
        let n = p.fusions.div_ceil(crate::profile::FUSION_RUPEES * crate::profile::RUPEE_POINTS);
        r.push((lang.get("ui.tab.fusions").to_string(), n.to_string(), plus(p.fusions)));
    }
    if p.guest > 0 {
        r.push((lang.get(&crate::profile::guest_name(p.guest)).to_string(), String::new(), plus(p.guest)));
    }
    if p.clean > 0 {
        r.push((lang.get("ui.parts_clean").to_string(), String::new(), plus(p.clean)));
    }
    r.push((lang.get("ui.score").to_string(), String::new(), fmt_score(score)));
    r
}

/// 1.5.1 : tableau de la fenetre d'une partie : partie gagnee : l'instant exact de la mort du boss final a la place de « Gagné »,
/// et le temps exact qu'il a fallu pour le vaincre. Parties d'avant : leur temps entier (`time`), et la tranche de 5 s du bonus.
pub fn window_rows(lang: &Lang, p: &crate::profile::ScoreParts, kills: (u32, Option<u32>), score: u64, time: f32) -> Vec<(String, String, String)> {
    let mut r = parts_rows(lang, p, kills, score);
    if p.won == 0 {
        return r;
    }
    let exact = |s: f32| crate::rush::clock((s as f64 * 100.0).round() as u64);
    let find = |r: &[(String, String, String)], key: &str| r.iter().position(|x| x.0 == lang.get(key));
    if let Some(k) = find(&r, "ui.time_survived") {
        r[k].1 = if p.down > 0.0 { exact(p.down) } else { fmt_time(time) };
    }
    // boss plus lent que le bonus : sa ligne quand meme, pour le temps
    let speed = find(&r, "ui.parts_speed").or_else(|| {
        let k = find(&r, "ui.parts_victory").filter(|_| p.fight > 0.0)? + 1;
        r.insert(k, (lang.get("ui.parts_speed").to_string(), String::new(), "+0 %".into()));
        Some(k)
    });
    if let Some(k) = speed {
        let from = 5 * (100u32.saturating_sub(p.fast) / 8);
        r[k].1 = if p.fight > 0.0 { exact(p.fight) } else { format!("{from}-{} s", from + 5) };
    }
    r
}

/// 1.5.1 : Boss Rush : chaque boss, le temps qu'il a demande depuis le precedent et l'instant de sa mort.
pub fn rush_rows(lang: &Lang, content: &Content, marks: &[f32]) -> Vec<(String, String, String)> {
    let exact = |s: f32| crate::rush::clock((s.max(0.0) as f64 * 100.0).round() as u64);
    let steps = content.maps.get(crate::stages::RUSH).map_or(&[][..], |m| &m.rush);
    let from = std::iter::once(&0.0).chain(marks);
    marks.iter().zip(from).zip(steps).map(|((&m, &f), s)| (lang.get(&format!("enemy.{}", s.boss.enemy)).to_string(), format!("+{}", exact(m - f)), exact(m))).collect()
}

pub fn fmt_score(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, c) in s.chars().enumerate() {
        if k > 0 && (s.len() - k).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn rank_color(rank: usize) -> Option<Color> {
    match rank {
        1 => Some(GOLD),
        2 => Some(SILVER),
        3 => Some(BRONZE),
        _ => None,
    }
}

pub struct View<'a> {
    pub lang: &'a Lang,
    pub content: &'a Content,
    pub meta: &'a crate::meta::Meta,
    pub atlas: &'a Atlas,
    pub stage: &'a str,
    /// Joueur actif (a jour).
    pub profile: &'a Profile,
    /// Historique des parties (« Mes parties », `ALL_STAGE`).
    pub runs: &'a [crate::runs::Run],
    /// Ligne choisie : l'historique n'ecrit que les lignes autour d'elle (jusqu'a mille parties, a chaque image).
    pub near: usize,
    /// Noms des difficultes (dans l'ordre de `meta.ron`).
    pub difficulties: &'a [String],
    /// Titres offerts a la Grande Fee (dans l'ordre de `meta.ron`).
    pub titles: &'a [String],
    pub board: &'a (crate::online::BoardKey, Status<Board>),
    /// Joueurs : 1 (solo) ou 2 a 4 (coop).
    pub players: usize,
    /// Defi du jour et palmares (demandes a l'ouverture de leur onglet).
    pub daily: &'a Status<Daily>,
    pub quests: &'a Status<crate::online::QuestBoard>,
    pub medals: &'a Status<Medals>,
    /// 1.3.0 : Legendes d'Hyrule, montrees a la place du palmares du defi quand `legends_on`.
    pub legends: &'a Status<Legends>,
    /// Cases par ligne de la liste (`hub::set_cols`) : 3, le Hall of Fame en colonnes (1.4.2).
    pub cols: usize,
    /// 1.3.3 : podiums des derniers defis du jour, et le numero du jour en cours (jours ecoules).
    pub history: &'a Status<History>,
    pub today: u32,
}

impl View<'_> {
    /// Personnage (coop : le premier de la liste).
    fn char_icon(&self, id: &str) -> Option<AnimId> {
        let def = self.content.characters.get(id.split(',').next()?)?;
        self.atlas.find(&def.sprite, "idle_down")
    }

    /// Personnage (coop : tous, separes par des virgules).
    fn char_name(&self, id: &str) -> String {
        if id.is_empty() {
            "?".into()
        } else {
            id.split(',').map(|c| crate::chars::name(self.lang, c)).collect::<Vec<_>>().join(", ")
        }
    }

    /// Detail precede de l'equipe (coop).
    fn with_team(&self, team: &str, d: String) -> String {
        if team.contains(TEAM_SEP) {
            format!("{} - {d}", self.lang.get("ui.score_team").replace("{s}", team))
        } else {
            d
        }
    }

    /// 1.3.3 : premiere ligne de la fenetre d'une partie : personnage, temps et difficulte (le reste est
    /// dans le tableau du score).
    fn head(&self, character: &str, time: f32, won: bool, difficulty: usize) -> String {
        format!("{} - {} - {}", self.char_name(character), run_time(self.lang, time, won), self.difficulty(difficulty))
    }

    fn difficulty(&self, k: usize) -> String {
        self.difficulties.get(k).cloned().unwrap_or_default()
    }

    #[allow(clippy::too_many_arguments)]
    fn detail(&self, character: &str, time: f32, kills: (u32, Option<u32>), level: Option<u32>, difficulty: usize, won: bool, seals: Option<&[String]>, falls: Option<u32>) -> String {
        let mut s = self
            .lang
            .get(if kills.1.is_some_and(|n| n < kills.0) { "ui.score_detail_boss" } else { "ui.score_detail" })
            .replace("{c}", &self.char_name(character))
            .replace("{t}", &run_time(self.lang, time, won))
            .replace("{k}", &kills.1.unwrap_or(kills.0).to_string())
            .replace("{d}", &self.difficulty(difficulty));
        if let Some(l) = level {
            s.push_str(&format!(" - {}", self.lang.get("ui.score_level").replace("{n}", &l.to_string())));
        }
        // 1.2.1 : Sceaux de la partie (inconnus avant : rien)
        let st = crate::buildview::seals_text(self.lang, seals);
        if !st.is_empty() {
            s.push_str(&format!(" - {st}"));
        }
        // 1.2.3 : chutes (inconnues avant : rien)
        if let Some(f) = falls {
            let t = match f {
                0 => self.lang.get("ui.falls_0").to_string(),
                1 => self.lang.get("ui.falls_1").to_string(),
                n => self.lang.get("ui.falls_n").replace("{n}", &n.to_string()),
            };
            s.push_str(&format!(" - {t}"));
        }
        s
    }

    fn record_detail(&self, r: &ScoreRecord) -> String {
        let d = self.detail(&r.character, r.time, (r.kills, r.boss.map(|b| b.0)), Some(r.level), r.difficulty, r.won, r.seals.as_deref(), r.falls);
        self.with_team(&r.team.join(TEAM_SEP), d)
    }

    /// 1.6.1 : ennemis vaincus avant le boss final (None : on ne sait pas).
    fn counted(&self, e: &Entry, seals: Option<&[String]>) -> Option<u32> {
        let seals = seals.or(e.seals.as_deref())?;
        e.parts?.counted_kills(self.meta.kill_weight_of(e.difficulty, |s| seals.contains(s)), e.kills)
    }

    /// `seals` : ceux de la partie, ou ceux du defi du jour (les memes pour tous).
    fn entry_detail(&self, e: &Entry, seals: Option<&[String]>) -> String {
        let kills = (e.kills, self.counted(e, seals));
        let d = self.with_team(&e.name, self.detail(&e.character, e.time, kills, None, e.difficulty, e.won, seals.or(e.seals.as_deref()), e.falls));
        match self.titles.get(((e.title & 15) as usize).wrapping_sub(1)) {
            Some(t) => format!("{} - {d}", crate::shop::titled_name(e.title & 15, t)),
            None => d,
        }
    }

    /// Classement en ligne du stage choisi, s'il correspond a la demande.
    pub fn board(&self) -> Option<&Status<Board>> {
        let (key, status) = self.board;
        (key.0 == self.stage && key.1 == self.players).then_some(status)
    }
}

use crate::rush::points;

/// Stage encore derriere son rideau pour ce joueur. 1.5.4 : apres un prestige il les connait, les classements les montrent (le
/// choix du stage garde ses rideaux).
fn hidden(p: &crate::profile::Profile, id: &str) -> bool {
    [crate::stages::WTF, crate::stages::RUSH].contains(&id) && p.prestige == 0 && !p.won("pyramid")
}

/// 1.4.1 : onglet Monde ferme : une carte par stage (`ids`, `bosses` : boss final de chacun), ses 3 premiers.
pub fn world_cards(v: &View, ids: &[String], bosses: &[Vec<(AnimId, engine::Vec2)>], tops: &Status<crate::online::Tops>) -> Vec<crate::worldboard::Card> {
    let l = v.lang;
    ids.iter()
        .enumerate()
        .map(|(k, id)| {
            let (top, note) = match tops {
                Status::Done(t) => match t.stages.get(id) {
                    Some(list) if !list.is_empty() => (
                        list.iter()
                            .map(|e| crate::worldboard::Place {
                                rank: e.rank,
                                name: crate::hud::with_prestige(&team_label(&e.name), e.title >> 4),
                                score: points(id, e.score),
                                icon: None,
                                won: true,
                                me: is_me(&v.profile.name, &e.name),
                                key: 0,
                            })
                            .collect(),
                        None,
                    ),
                    _ => (Vec::new(), Some(l.get("ui.no_scores_card").to_string())),
                },
                Status::Failed(_) => (Vec::new(), Some(l.get("ui.offline_card").to_string())),
                _ => (Vec::new(), Some(l.get("ui.loading").to_string())),
            };
            // stage cache derriere son rideau : ni nom ni image
            if hidden(v.profile, id) {
                return crate::worldboard::Card { name: "? ? ?".into(), boss: Vec::new(), top: Vec::new(), note: Some(l.get("ui.locked").to_string()) };
            }
            crate::worldboard::Card { name: stage_name(l, id), boss: bosses.get(k).cloned().unwrap_or_default(), top, note }
        })
        .collect()
}

/// 1.4.1 : onglet Monde ouvert : les places du stage (meme ordre que `build_view`), ou ce qui les remplace.
pub fn world_places(v: &View) -> (Vec<crate::worldboard::Place>, Option<String>) {
    let l = v.lang;
    match v.board() {
        Some(Status::Done(b)) if b.scores.is_empty() => (Vec::new(), Some(l.get("ui.no_scores_world").to_string())),
        // le podium montre les 3 premiers : la place du joueur hors de la liste vient a la fin
        // (`key` : sa ligne dans `build_view`, ou elle est la premiere)
        Some(Status::Done(b)) => {
            let mine = b.me.as_ref().filter(|e| is_me(&v.profile.name, &e.name));
            (
                b.scores
                    .iter()
                    .enumerate()
                    .map(|(k, e)| (k + usize::from(mine.is_some()), e))
                    .chain(mine.map(|e| (0, e)))
                    .map(|(key, e)| crate::worldboard::Place {
                        key,
                        rank: e.rank,
                        name: crate::shop::titled_name(e.title, &team_label(&e.name)),
                        score: points(v.stage, e.score),
                        icon: v.char_icon(&e.character),
                        won: e.won,
                        me: is_me(&v.profile.name, &e.name),
                    })
                    .collect(),
                None,
            )
        }
        Some(Status::Failed(_)) => (Vec::new(), Some(l.get("ui.online_failed").to_string())),
        _ => (Vec::new(), Some(l.get("ui.loading").to_string())),
    }
}

/// Lignes et details de l'onglet.
pub fn rows(v: &View, tab: usize) -> (Vec<Row>, Vec<String>) {
    let l = v.lang;
    let mut rows = Vec::new();
    let mut details = Vec::new();
    let empty = |rows: &mut Vec<Row>, details: &mut Vec<String>, key: &str| {
        rows.push(Row { label: l.get(key).to_string(), dim: true, ..Default::default() });
        details.push(String::new());
    };
    match tab {
        DAILY => return daily_rows(v),
        QUEST => return quest_rows(v),
        HISTORY => return history_rows(v),
        MEDALS => return hall_rows(v),
        _ => {}
    }
    rows.push(Row {
        label: l.get("ui.stage").to_string(),
        value: format!("◀ {} ▶", if v.stage == DAILY_STAGE { l.get("ui.daily").to_string() } else if v.stage == ALL_STAGE { l.get("ui.scores_all").to_string() } else if hidden(v.profile, v.stage) { "? ? ?".into() } else { stage_name(l, v.stage) }),
        value_color: Some(GOLD),
        ..Default::default()
    });
    details.push(format!("{}\n{}", l.get("ui.scores_stage_hint"), l.get("ui.scores_legend")));
    if v.stage == ALL_STAGE {
        rows.push(Row { label: l.get("ui.score_mode").to_string(), value: l.get("ui.score_both").to_string(), value_color: Some(rgb(228, 228, 244)), ..Default::default() });
        details.push(l.get("ui.scores_all_hint").to_string());
    } else if has_mode(tab) {
        let mode = if v.players > 1 { l.get("ui.score_coop").replace("{n}", &v.players.to_string()) } else { l.get("ui.score_solo").to_string() };
        rows.push(Row { label: l.get("ui.score_mode").to_string(), value: format!("◀ {mode} ▶"), value_color: Some(GOLD), ..Default::default() });
        details.push(l.get("ui.score_mode_hint").to_string());
    }
    match tab {
        MINE => {
            let on = if v.profile.auto_publish_off { l.get("ui.off") } else { l.get("ui.on") };
            rows.push(Row { label: l.get("ui.auto_publish").to_string(), value: format!("◀ {on} ▶"), value_color: Some(GOLD), ..Default::default() });
            details.push(l.get("ui.auto_publish_hint").to_string());
            if v.stage == ALL_STAGE {
                if v.runs.is_empty() {
                    empty(&mut rows, &mut details, "ui.no_runs");
                }
                // hors de la liste (onglets) : le haut
                let near = if v.near > head(MINE) + v.runs.len() { 0 } else { v.near };
                for (k, h) in v.runs.iter().enumerate() {
                    details.push(String::new());
                    if near.abs_diff(head(MINE) + k) > 60 {
                        rows.push(Row::default());
                        continue;
                    }
                    let r = &h.rec;
                    let place = if r.daily.is_some() { format!("{} ({})", l.get("ui.daily"), stage_name(l, &h.map)) } else { stage_name(l, &h.map) };
                    // le temps meme si la partie est gagnee : c'est ici qu'on les compare
                    let score = if h.map == crate::stages::RUSH { String::new() } else { format!(" - {}", fmt_score(r.score)) };
                    rows.push(Row {
                        icon: v.char_icon(&r.character),
                        label: format!("{} - {place}{score}", run_date(v, r)),
                        value: fmt_time(r.down.unwrap_or(r.time)),
                        value_color: Some(if r.published { PUBLISHED } else { rgb(228, 228, 244) }),
                        label_color: Some(if r.won { WON } else { LOST }),
                        mark: r.published,
                        ..Default::default()
                    });
                }
                return (rows, details);
            }
            if v.stage == DAILY_STAGE {
                if v.profile.daily_runs.is_empty() {
                    empty(&mut rows, &mut details, "ui.no_daily_runs");
                }
                for r in &v.profile.daily_runs {
                    let (day, map) = r.daily.clone().unwrap_or_default();
                    let when = if day == v.today { l.get("ui.today").to_string() } else { day_date(l, day) };
                    // comme les autres parties : date, stage et score a gauche, temps (ou Publiee) a droite
                    rows.push(Row {
                        icon: v.char_icon(&r.character),
                        label: format!("{when} - {} - {}", stage_name(l, &map), fmt_score(r.score)),
                        value: if r.published { l.get("ui.published").to_string() } else { run_time(l, r.time, r.won) },
                        value_color: Some(if r.published { PUBLISHED } else { rgb(228, 228, 244) }),
                        label_color: Some(if r.won { WON } else { LOST }),
                        mark: r.published,
                        ..Default::default()
                    });
                    let hint = if r.published { l.get("ui.published_hint") } else { l.get("ui.publish_hint") };
                    details.push(format!("{} - {}\n{}\n{hint}", day_date(l, day), stage_name(l, &map), v.record_detail(r)));
                }
                return (rows, details);
            }
            let list = v.profile.score_list(v.stage, v.players);
            if list.is_empty() {
                empty(&mut rows, &mut details, "ui.no_scores");
            }
            for (k, r) in list.iter().enumerate() {
                rows.push(Row {
                    icon: v.char_icon(&r.character),
                    label: format!("{}. {}", k + 1, points(v.stage, r.score)),
                    value: if r.published { l.get("ui.published").to_string() } else { run_time(l, r.time, r.won) },
                    value_color: Some(if r.published { PUBLISHED } else { rgb(228, 228, 244) }),
                    label_color: Some(if r.won { WON } else { LOST }),
                    mark: r.published,
                    ..Default::default()
                });
                let hint = if r.published { l.get("ui.published_hint") } else { l.get("ui.publish_hint") };
                details.push(format!("{}\n{hint}", v.record_detail(r)));
            }
        }
        _ => {
            match v.board() {
                Some(Status::Done(b)) if b.scores.is_empty() => empty(&mut rows, &mut details, "ui.no_scores_world"),
                Some(Status::Done(b)) => {
                    for e in with_me(&v.profile.name, &b.me, &b.scores, |e| &e.name) {
                        rows.push(Row {
                            icon: v.char_icon(&e.character),
                            label: format!("{}. {}", e.rank, crate::shop::titled_name(e.title, &team_label(&e.name))),
                            value: points(v.stage, e.score),
                            value_color: rank_color(e.rank as usize),
                            label_color: Some(if e.won { WON } else { LOST }),
                            mark: is_me(&v.profile.name, &e.name),
                            ..Default::default()
                        });
                        details.push(format!("{}\n{}", v.entry_detail(e, None), l.get("ui.build_hint")));
                    }
                }
                Some(Status::Failed(_)) => empty(&mut rows, &mut details, "ui.online_failed"),
                _ => empty(&mut rows, &mut details, "ui.loading"),
            }
        }
    }
    (rows, details)
}

/// 1.4.1 : Hall of Fame : medailles du Defi du jour a gauche, Legendes d'Hyrule (solo) au centre ; 1.4.2 :
/// Chevaliers d'Hyrule (coop a 2, 3 ou 4) a droite (trois cases par ligne ; une seule colonne : l'une apres
/// l'autre). Chaque liste commence par son titre.
fn hall_rows(v: &View) -> (Vec<Row>, Vec<String>) {
    let l = v.lang;
    let side = |status: &Status<Medals>, title: &str, about: &str, none: &str, detail: &str| -> Vec<(Row, String)> {
        let mut out = vec![(Row { label: l.get(title).to_string(), label_color: Some(GOLD), ..Default::default() }, l.get(about).to_string())];
        let dim = |key: &str| (Row { label: l.get(key).to_string(), dim: true, ..Default::default() }, String::new());
        match status {
            Status::Done(m) if m.medals.is_empty() => out.push(dim(none)),
            Status::Done(m) => {
                for e in with_me(&v.profile.name, &m.me, &m.medals, |e| &e.name) {
                    let d = l
                        .get(detail)
                        .replace("{g}", &e.gold.to_string())
                        .replace("{s}", &e.silver.to_string())
                        .replace("{b}", &e.bronze.to_string())
                        .replace("{n}", &e.played.to_string());
                    out.push((
                        Row {
                            label: format!("{}. {}", e.rank, crate::shop::titled_name(e.title, &e.name)),
                            value: format!("{} / {} / {}", e.gold, e.silver, e.bronze),
                            value_color: rank_color(e.rank as usize),
                            mark: is_me(&v.profile.name, &e.name),
                            ..Default::default()
                        },
                        d,
                    ));
                }
            }
            Status::Failed(_) => out.push(dim("ui.online_failed")),
            _ => out.push(dim("ui.loading")),
        }
        out
    };
    // Legendes et Chevaliers : meme forme que le palmares (listes `solo` et `coop`)
    let pick = |f: fn(&Legends) -> (Vec<Medal>, Option<Medal>)| -> Status<Medals> {
        match v.legends {
            Status::Done(g) => {
                let (medals, me) = f(g);
                Status::Done(Medals { medals, me })
            }
            Status::Failed(e) => Status::Failed(e.clone()),
            Status::Busy => Status::Busy,
            Status::Idle => Status::Idle,
        }
    };
    let solo = pick(|g| (g.solo.clone(), g.solo_me.clone()));
    let coop = pick(|g| (g.coop.clone(), g.coop_me.clone()));
    let cols = [
        side(v.medals, "ui.daily", "ui.scores_about_medals", "ui.medals_none", "ui.medals_detail"),
        side(&solo, "ui.legends", "ui.legends_about", "ui.legends_none", "ui.legends_detail"),
        side(&coop, "ui.coop_legends", "ui.coop_legends_about", "ui.coop_legends_none", "ui.legends_detail"),
    ];
    if v.cols < 3 {
        return cols.into_iter().flatten().unzip();
    }
    let n = cols.iter().map(|c| c.len()).max().unwrap_or(0);
    let mut its = cols.map(|c| c.into_iter());
    (0..n).flat_map(|_| its.iter_mut().map(|it| it.next().unwrap_or_default()).collect::<Vec<_>>()).unzip()
}

/// Onglet Defi du jour : la ligne qui lance la partie (personnage et stage du jour, regles en detail),
/// puis le top 100 du jour.
fn daily_rows(v: &View) -> (Vec<Row>, Vec<String>) {
    let l = v.lang;
    let mut rows = Vec::new();
    let mut details = Vec::new();
    let Status::Done(d) = v.daily else {
        let key = if matches!(v.daily, Status::Failed(_)) { "ui.online_failed" } else { "ui.loading" };
        rows.push(Row { label: l.get(key).to_string(), dim: true, ..Default::default() });
        details.push(l.get("ui.daily_rules").replace("{h}", "-").replace("{d}", "-"));
        return (rows, details);
    };
    let known = v.content.characters.contains_key(&d.character);
    // 1.4.1 : l'Historique a la place de « Jouer le defi » (deja au menu principal) ; le defi du jour en detail
    rows.push(Row { label: l.get("ui.scores_history").to_string(), value: "▶".into(), value_color: Some(GOLD), ..Default::default() });
    let h = d.ends.div_ceil(3600).max(1);
    let diff = v.difficulties.get(d.difficulty).cloned().unwrap_or_else(|| "?".into());
    let rules = if known { l.get("ui.daily_rules").replace("{h}", &h.to_string()).replace("{d}", &diff) } else { l.get("ui.daily_update").to_string() };
    let today = format!("{} - {}", if known { v.char_name(&d.character) } else { "?".into() }, stage_name(l, &d.map));
    details.push(format!("{today}\n{rules}"));
    if d.scores.is_empty() {
        rows.push(Row { label: l.get("ui.daily_none").to_string(), dim: true, ..Default::default() });
        details.push(String::new());
    }
    for e in with_me(&v.profile.name, &d.me, &d.scores, |e| &e.name) {
        rows.push(Row {
            label: format!("{}. {}", e.rank, crate::shop::titled_name(e.title, &e.name)),
            value: fmt_score(e.score),
            value_color: rank_color(e.rank as usize),
            label_color: Some(if e.won { WON } else { LOST }),
            mark: is_me(&v.profile.name, &e.name),
            ..Default::default()
        });
        details.push(format!("{}\n{}", v.entry_detail(e, Some(&d.seals)), l.get("ui.build_hint")));
    }
    (rows, details)
}

/// Onglet Master Quest : la meilleure quete du joueur (meme pas envoyee), puis le top 100.
fn quest_rows(v: &View) -> (Vec<Row>, Vec<String>) {
    let l = v.lang;
    let wins = |n: u32| crate::glade::wins_line(l, n);
    let detail = |character: &str, time: f64, kills: u64, level: u32, fell: &Option<String>| format!("{}\n{}", quest_detail(v, character, time, kills, level, fell), l.get("ui.build_hint"));
    let tree = Row { label: stage_name(l, crate::quest::FIRST), value: "▶".into(), value_color: Some(GOLD), ..Default::default() };
    let mine = match v.profile.quests.first() {
        Some(q) => (
            Row { icon: v.char_icon(&q.character), label: l.get("ui.quest_best").to_string(), value: format!("{} - {}", wins(q.wins), crate::glade::long_time(q.time)), value_color: Some(GOLD), ..Default::default() },
            detail(&q.character, q.time, q.kills, q.level, &q.fell),
        ),
        None => (Row { label: l.get("ui.quest_none").to_string(), dim: true, ..Default::default() }, l.get("ui.scores_about_quest").to_string()),
    };
    let mut out = vec![(tree, l.get("ui.scores_about_tree").to_string()), mine];
    let note = |key: &str| (Row { label: l.get(key).to_string(), dim: true, ..Default::default() }, String::new());
    match v.quests {
        Status::Done(b) if b.runs.is_empty() => out.push(note("ui.no_scores_card")),
        Status::Done(b) => out.extend(with_me(&v.profile.name, &b.me, &b.runs, |e| &e.name).into_iter().map(|e| {
            let row = Row {
                icon: v.char_icon(&e.character),
                label: format!("{}. {}", e.rank, crate::shop::titled_name(e.title, &e.name)),
                value: format!("{} - {}", wins(e.wins), crate::glade::long_time(e.time)),
                value_color: rank_color(e.rank as usize),
                mark: is_me(&v.profile.name, &e.name),
                ..Default::default()
            };
            (row, detail(&e.character, e.time, e.kills, e.level, &e.fell))
        })),
        Status::Failed(_) => out.push(note("ui.online_failed")),
        _ => out.push(note("ui.loading")),
    }
    out.into_iter().unzip()
}

fn quest_detail(v: &View, character: &str, time: f64, kills: u64, level: u32, fell: &Option<String>) -> String {
    let l = v.lang;
    let mut s = format!("{} - {} - {} : {} - {}", v.char_name(character), crate::glade::long_time(time), l.get("glade.stat.kills"), fmt_score(kills), l.get("ui.score_level").replace("{n}", &level.to_string()));
    if let Some(f) = fell {
        s += &format!(" - {} : {}", l.get("glade.stat.fell"), stage_name(l, f));
    }
    s
}

/// Fenetre d'une quete : son heros, ses chiffres a la place du detail d'un score, son equipement.
#[allow(clippy::too_many_arguments)]
fn quest_view(v: &View, name: String, character: &str, wins: u32, time: f64, kills: u64, level: u32, fell: &Option<String>, build: Option<crate::profile::Build>) -> crate::buildview::BuildView {
    let l = v.lang;
    let line = |k: &str, n: String| (l.get(k).to_string(), String::new(), n);
    let pace = if time > 0.0 { kills as f64 / (time / 60.0) } else { 0.0 };
    let mut rows = vec![
        line("glade.stat.time", crate::glade::long_time(time)),
        line("glade.stat.kills", fmt_score(kills)),
        line("glade.stat.pace", fmt_score(pace as u64)),
        line("glade.stat.level", fmt_score(level as u64)),
    ];
    if let Some(f) = fell {
        rows.push(line("glade.stat.fell", stage_name(l, f)));
    }
    rows.push(line("glade.stat.wins", fmt_score(wins as u64)));
    crate::buildview::BuildView {
        name,
        score: crate::glade::wins_line(l, wins),
        character: character.to_string(),
        detail: quest_detail(v, character, time, kills, level, fell),
        rows,
        build,
        ..Default::default()
    }
}

/// Fenetre d'une quete avec le replay de sa derniere partie, enregistre par la `version`.
fn with_replay(v: &View, w: crate::buildview::BuildView, version: &str, replay: Option<crate::replay::Source>) -> crate::buildview::BuildView {
    let note = version_note(version).filter(|_| replay.is_some());
    let detail = note.map_or(w.detail.clone(), |k| format!("{}\n{}", w.detail, v.lang.get(k).replace("{v}", version)));
    crate::buildview::BuildView { detail, replay: replay.filter(|_| note != Some(UNREADABLE)), ..w }
}

/// 1.3.3 : jour du defi lisible : « Hier », « Il y a 3 jours ».
fn day_label(l: &Lang, today: u32, day: u32) -> String {
    match today.saturating_sub(day) {
        0 | 1 => l.get("ui.yesterday").to_string(),
        n => l.get("ui.days_ago").replace("{n}", &n.to_string()),
    }
}

/// Ligne de l'historique : la partie et les Sceaux du jour (None : titre du jour), la ligne, son detail.
type HistoryLine<'a> = (Option<(&'a Entry, &'a [String])>, Row, String);

/// 1.3.3 : onglet Historique : pour chaque defi termine (le plus recent d'abord), une ligne de titre (jour,
/// personnage et stage) puis ses trois premiers. `entries` donne la partie de chaque ligne (None : titre).
fn history_lines<'a>(v: &View<'a>) -> Vec<HistoryLine<'a>> {
    let l = v.lang;
    let mut out = Vec::new();
    let Status::Done(h) = v.history else {
        let key = if matches!(v.history, Status::Failed(_)) { "ui.online_failed" } else { "ui.loading" };
        out.push((None, Row { label: l.get(key).to_string(), dim: true, ..Default::default() }, String::new()));
        return out;
    };
    if h.days.is_empty() {
        out.push((None, Row { label: l.get("ui.history_none").to_string(), dim: true, ..Default::default() }, String::new()));
    }
    for d in &h.days {
        let known = v.content.characters.contains_key(&d.character);
        let rules = crate::buildview::seals_text(l, Some(&d.seals));
        out.push((
            None,
            Row {
                icon: if known { v.char_icon(&d.character) } else { None },
                label: day_label(l, v.today, d.day),
                value: format!("{} - {}", if known { v.char_name(&d.character) } else { "?".into() }, stage_name(l, &d.map)),
                value_color: Some(GOLD),
                ..Default::default()
            },
            rules,
        ));
        for e in &d.scores {
            out.push((
                Some((e, d.seals.as_slice())),
                Row {
                    label: format!("{}. {}", e.rank, crate::shop::titled_name(e.title, &e.name)),
                    value: fmt_score(e.score),
                    value_color: rank_color(e.rank as usize),
                    label_color: Some(if e.won { WON } else { LOST }),
                    mark: is_me(&v.profile.name, &e.name),
                    ..Default::default()
                },
                format!("{}\n{}", v.entry_detail(e, Some(&d.seals)), l.get("ui.build_hint")),
            ));
        }
    }
    out
}

fn history_rows(v: &View) -> (Vec<Row>, Vec<String>) {
    let back = (
        Row { label: format!("◀ {}", v.lang.get("ui.daily")), label_color: Some(GOLD), ..Default::default() },
        v.lang.get("ui.scores_about_history").to_string(),
    );
    std::iter::once(back).chain(history_lines(v).into_iter().map(|(_, r, d)| (r, d))).unzip()
}

/// Jour d'une partie (« Aujourd'hui », sa date, ou « ? » pour une partie d'avant l'historique).
fn run_date(v: &View, r: &ScoreRecord) -> String {
    match (r.at / 86_400) as u32 {
        0 => "?".into(),
        d if d == v.today => v.lang.get("ui.today").to_string(),
        d => day_date(v.lang, d),
    }
}

/// Partie de la ligne `k` de « Mes parties », avec son stage.
pub fn mine_run<'a>(v: &View<'a>, k: usize) -> Option<(&'a str, &'a ScoreRecord)> {
    let k = k.checked_sub(head(MINE))?;
    match v.stage {
        ALL_STAGE => v.runs.get(k).map(|h| (h.map.as_str(), &h.rec)),
        DAILY_STAGE => v.profile.daily_runs.get(k).map(|r| (r.daily.as_ref().map_or("", |d| d.1.as_str()), r)),
        _ => v.profile.score_list(v.stage, v.players).get(k).map(|r| (v.stage, r)),
    }
}

/// Un Boss Rush perdu n'a pas de score : jamais publie.
fn can_publish(map: &str, r: &ScoreRecord) -> bool {
    !r.published && (r.won || map != crate::stages::RUSH)
}

/// Detail de la ligne `k` de l'historique.
pub fn run_detail(v: &View, tab: usize, k: usize) -> Option<String> {
    let (map, r) = mine_run(v, k).filter(|_| tab == MINE && v.stage == ALL_STAGE)?;
    let hint = if r.published {
        "ui.published_hint"
    } else if can_publish(map, r) {
        "ui.publish_hint"
    } else {
        "ui.run_hint"
    };
    Some(format!("{}\n{}", v.record_detail(r), v.lang.get(hint)))
}

/// 1.2.1 : fenetre de la partie de la ligne `k` (Valider ou clic) ; None : ligne sans partie.
pub fn build_view(v: &View, tab: usize, k: usize) -> Option<crate::buildview::BuildView> {
    use crate::buildview::{seals_text, BuildView};
    let l = v.lang;
    let of_record = |map: &str, r: &ScoreRecord| BuildView {
        name: r.team.first().cloned().unwrap_or_else(|| crate::shop::titled_name(v.profile.badge(), &v.profile.name)),
        score: if map == crate::stages::RUSH && !r.won { fmt_time(r.time) } else { points(map, r.score) },
        points: r.score,
        character: r.character.clone(),
        detail: v.with_team(&r.team.join(TEAM_SEP), v.head(&r.character, r.time, r.won, r.difficulty)),
        seals: seals_text(l, r.seals.as_deref()),
        // recalcule ; seulement s'il redonne le score (parties d'anciennes formules : rien)
        parts: crate::profile::parts_of(r),
        marks: r.marks.clone(),
        rows: Vec::new(),
        time: r.time,
        kills: (r.kills, r.boss.map(|b| b.0)),
        build: r.build.clone(),
        publish: can_publish(map, r),
        replay: r.replay.clone().map(crate::replay::Source::Local),
        sel: 0,
    };
    let of_entry = |e: &Entry, seals: Option<&[String]>| entry_view(v, e, seals);
    match tab {
        MINE => mine_run(v, k).map(|(map, r)| of_record(map, r)),
        WORLD | DLC | TREE => match v.board() {
            Some(Status::Done(b)) => with_me(&v.profile.name, &b.me, &b.scores, |e| &e.name).get(k.checked_sub(head(tab))?).map(|e| of_entry(e, None)),
            _ => None,
        },
        DAILY => match v.daily {
            Status::Done(d) => with_me(&v.profile.name, &d.me, &d.scores, |e| &e.name).get(k.checked_sub(1)?).map(|e| of_entry(e, Some(&d.seals))),
            _ => None,
        },
        QUEST if k == head(tab) => v.profile.quests.first().map(|q| {
            let name = crate::shop::titled_name(v.profile.badge(), &v.profile.name);
            let w = quest_view(v, name, &q.character, q.wins, q.time, q.kills, q.level, &q.fell, Some(q.build()));
            crate::buildview::BuildView { publish: q.publishable(), ..with_replay(v, w, q.replay.as_ref().map_or("", |r| &r.1), q.replay.as_ref().map(|r| crate::replay::Source::Local(r.0.clone()))) }
        }),
        QUEST => match v.quests {
            Status::Done(b) => with_me(&v.profile.name, &b.me, &b.runs, |e| &e.name)
                .get(k.checked_sub(head(tab) + 1)?)
                .map(|e| {
                    let w = quest_view(v, crate::shop::titled_name(e.title, &e.name), &e.character, e.wins, e.time, e.kills, e.level, &e.fell, e.build.clone());
                    with_replay(v, w, &e.version, e.replay.clone().map(crate::replay::Source::Online))
                }),
            _ => None,
        },
        HISTORY => history_lines(v).into_iter().nth(k.checked_sub(head(tab))?)?.0.map(|(e, seals)| of_entry(e, Some(seals))),
        _ => None,
    }
}

/// Fenetre d'une partie du serveur (classement, defi du jour, record de l'ecran titre).
pub fn entry_view(v: &View, e: &Entry, seals: Option<&[String]>) -> crate::buildview::BuildView {
    crate::buildview::BuildView {
        name: crate::shop::titled_name(e.title, &team_label(&e.name)),
        score: points(if seals.is_none() { v.stage } else { "" }, e.score),
        points: e.score,
        character: e.character.clone(),
        detail: {
            let d = v.with_team(&e.name, v.head(&e.character, e.time, e.won, e.difficulty));
            match version_note(&e.version).filter(|&k| k == UNREADABLE || e.replay.is_some()) {
                Some(k) => format!("{d}\n{}", v.lang.get(k).replace("{v}", &e.version)),
                None => d,
            }
        },
        seals: crate::buildview::seals_text(v.lang, seals.or(e.seals.as_deref())),
        parts: e.parts,
        marks: e.marks.clone(),
        rows: Vec::new(),
        time: e.time,
        kills: (e.kills, v.counted(e, seals)),
        build: e.build.clone(),
        publish: false,
        replay: e.replay.clone().filter(|_| version_note(&e.version) != Some(UNREADABLE)).map(crate::replay::Source::Online),
        sel: 0,
    }
}

const UNREADABLE: &str = "ui.replay_old";

/// Replay d'une autre version : ce que la fenetre de la partie en dit (None : rejoue a l'identique) ; illisible
/// (`UNREADABLE`), le bouton Revoir n'est pas montre.
fn version_note(version: &str) -> Option<&'static str> {
    use crate::replay::{exact, loose};
    let game = crate::title::VERSION;
    match () {
        _ if version.is_empty() || exact(version, game) => None,
        _ if loose(version, game) => Some("ui.replay_loose"),
        _ => Some(UNREADABLE),
    }
}

#[cfg(test)]
mod tests {
    /// Bouton Revoir : montre pour la version du jeu et celles que `Replay::playable` accepte.
    #[test]
    fn replays_of_same_sim_versions_are_offered() {
        let note = super::version_note;
        assert!(note("").is_none() && note(crate::title::VERSION).is_none());
        assert!(["1.3.2", "1.4.2", "99.0.0"].iter().all(|v| note(v) == Some(super::UNREADABLE)));
    }

    #[test]
    fn secret_stages_stay_known_after_a_prestige() {
        let mut p = crate::profile::Profile::new();
        assert!(super::hidden(&p, crate::stages::WTF) && super::hidden(&p, crate::stages::RUSH) && !super::hidden(&p, "pyramid"));
        p.ascend(1);
        assert!(!super::hidden(&p, crate::stages::WTF) && !super::hidden(&p, crate::stages::RUSH));
        // le choix du stage garde ses rideaux
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let ids = crate::stages::stage_ids(&crate::content::load_content(root));
        assert!((1..ids.len()).all(|k| !crate::stages::unlocked(&ids, &p, k)));
    }

    #[test]
    fn daily_dates() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fr = crate::lang::Lang::load(&root, "fr");
        let en = crate::lang::Lang::load(&root, "en");
        // jour 20808 du defi : 21 decembre 2026
        assert_eq!(super::day_date(&fr, 20808), "21/12/2026");
        assert_eq!(super::day_date(&en, 20808), "12/21/2026");
        assert_eq!(super::day_date(&fr, 0), "01/01/1970");
        assert_eq!(super::day_date(&fr, 19_417), "01/03/2023");
        assert_eq!(super::day_date(&fr, 19_782), "29/02/2024");
    }

    #[test]
    fn own_place_first_only_when_ranked_elsewhere() {
        let list = ["MM".to_string(), "Zelda + Holy C".to_string()];
        let lonk = Some("Lonk".to_string());
        assert!(super::is_me("holy c", "Zelda + Holy C") && !super::is_me("holy c", "Holy Cow") && !super::is_me("", "MM"));
        assert_eq!(super::with_me("Lonk", &lonk, &list, String::as_str), [&lonk.clone().unwrap(), &list[0], &list[1]]);
        // place d'un autre joueur (profil change) : ignoree
        assert_eq!(super::with_me("MM", &lonk, &list, String::as_str).len(), 2);
    }

    #[test]
    fn team_label_is_short() {
        assert_eq!(super::team_label("Zelda"), "Zelda");
        assert_eq!(super::team_label("Zelda + Link + Impa"), "Zelda +2");
    }

    /// 1.5.0 : le temps compte jusqu'au boss final (9:30) ; une partie gagnee montre « Gagné » a la place.
    #[test]
    fn won_runs_show_no_time() {
        let l = crate::lang::Lang::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")), "fr");
        let p = |won, boss| crate::profile::score_parts(900, if won { 640.0 } else { 501.0 }, 2, won, 1.0, None, boss, None, 1, Some(0));
        let (won, lost) = (p(true, Some((800, 570.0, 0))), p(false, None));
        assert_eq!((won.time, lost.time), (5700, 5010));
        let cell = |p| super::parts_rows(&l, &p, (900, None), p.total()).into_iter().find(|r| r.0 == l.get("ui.time_survived")).unwrap().1;
        assert!(cell(won).contains(l.get("ui.score_won")));
        assert_eq!(cell(lost), "08:21");
        // 1.5.1 : dans la fenetre de la partie seulement : l'instant et la duree exacts, ou ce qu'on sait d'une partie d'avant
        let rows = |p: crate::profile::ScoreParts| super::window_rows(&l, &p, (900, p.counted_kills(1.0, 900)), p.total(), 640.0);
        let get = |r: Vec<(String, String, String)>, k: &str| r.into_iter().find(|r| r.0 == l.get(k)).map(|r| r.1);
        let new = crate::profile::ScoreParts { down: 582.35, fight: 12.35, fast: 84, ..won };
        assert_eq!(get(rows(new), "ui.time_survived").as_deref(), Some("09:42.35"));
        assert_eq!(get(rows(new), "ui.parts_speed").as_deref(), Some("00:12.35"));
        // 1.6.1 : les points a cote des ennemis d'avant le boss final, le total sans points
        let row = |k: &str| rows(won).into_iter().find(|r| r.0 == l.get(k)).map(|r| (r.1, r.2));
        assert_eq!(row("ui.kills_before"), Some(("800".into(), "+16 000".into())));
        assert_eq!((row("ui.kills_all"), row("ui.enemies_defeated")), (Some(("900".into(), String::new())), None));
        assert_eq!(rows(lost).iter().filter(|r| r.0 == l.get("ui.enemies_defeated")).count(), 1);
        // 1.6.1 : fusions sur leur ligne, sans changer le total
        let fused = crate::profile::ScoreParts { rupees: 124_560, fusions: 25_000, ..won };
        assert_eq!(fused.total(), won.total() + 124_560);
        let row = |k: &str| rows(fused).into_iter().find(|r| r.0 == l.get(k)).map(|r| (r.1, r.2));
        assert_eq!(row("ui.tab.fusions"), Some(("5".into(), "+25 000".into())));
        assert_eq!(row("ui.rupees_collected"), Some(("9 956".into(), "+99 560".into())));
        // 1.6.1 : combo et boss du milieu
        let run = crate::profile::ScoreParts { combo: 12_000, mid: 18_400, mid_fight: 5.62, ..won };
        let row = |k: &str| rows(run).into_iter().find(|r| r.0 == l.get(k)).map(|r| (r.1, r.2));
        assert_eq!(row("ui.parts_mid"), Some(("00:05.62".into(), "+18 400".into())));
        assert_eq!(row("ui.parts_combo"), Some(("x1.75".into(), "+12 000".into())));
        // l'ordre : ennemis et combo, temps, boss, boss du milieu avant le boss final, multiplicateur, puis les ajouts
        let full = crate::profile::ScoreParts { rupees: 124_560, fusions: 25_000, guest: 25_000, clean: 250_000, fast: 84, mult: 8.75, ..run };
        let keys = ["kills_before", "kills_all", "parts_combo", "time_survived", "parts_bosses", "parts_mid", "parts_victory", "parts_speed", "parts_mult", "rupees_collected", "tab.fusions"];
        let order: Vec<String> = rows(full).into_iter().map(|r| r.0).collect();
        assert_eq!(order.len(), 14);
        assert_eq!(order[..11], keys.map(|k| l.get(&format!("ui.{k}")).to_string()));
        let slow = crate::profile::ScoreParts { down: 655.5, fight: 85.5, ..won };
        assert_eq!(get(rows(slow), "ui.parts_speed").as_deref(), Some("01:25.50"), "sans bonus : le temps quand meme");
        let old = crate::profile::ScoreParts { fast: 84, ..won };
        assert_eq!((get(rows(old), "ui.time_survived"), get(rows(old), "ui.parts_speed")), (Some("10:40".into()), Some("10-15 s".into())));
        assert_eq!(get(rows(lost), "ui.time_survived").as_deref(), Some("08:21"));
    }

    /// Boss Rush : douze boss, l'instant de chaque mort et le temps depuis la precedente.
    #[test]
    fn rush_window_lists_every_boss() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let (l, c) = (crate::lang::Lang::load(root, "en"), crate::content::load_content(root));
        let marks: Vec<f32> = (0..12).map(|k| 100.0 + 75.5 * k as f32).collect();
        let r = super::rush_rows(&l, &c, &marks);
        assert_eq!(r.len(), 12);
        assert_eq!((r[0].1.as_str(), r[0].2.as_str()), ("+01:40.00", "01:40.00"));
        assert_eq!((r[11].0.as_str(), r[11].1.as_str(), r[11].2.as_str()), (l.get("enemy.ganon"), "+01:15.50", "15:30.50"));
    }

    #[test]
    fn score_grouping() {
        assert_eq!(super::fmt_score(0), "0");
        assert_eq!(super::fmt_score(999), "999");
        assert_eq!(super::fmt_score(1000), "1 000");
        assert_eq!(super::fmt_score(1234567), "1 234 567");
    }
}
