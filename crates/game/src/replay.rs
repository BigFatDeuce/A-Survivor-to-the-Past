//! Replays (1.2.1) : une partie solo rejouee a l'identique. La simulation est deterministe (comme pour la
//! coop en ligne) : il suffit du depart (graine, stage, personnage, modificateurs), de la commande de
//! chaque pas (compressee en plages) et des choix faits hors simulation (niveaux, coffres, recompenses,
//! sorciere...) au pas ou ils ont eu lieu. Une empreinte de l'etat tous les `SUM_EVERY` pas repere un
//! ecart. Un replay ne se lit qu'avec la version du jeu qui l'a enregistre.
use crate::reward::Reward;
use crate::witch::Potion;
use serde::{Deserialize, Serialize};
use sim::glam::Vec2;
use sim::mods::RunMods;
use sim::upgrades::Offer;
use std::sync::atomic::{AtomicBool, Ordering};

/// Format du fichier (change si sa forme change).
pub const FORMAT: u32 = 1;
/// Pas entre deux empreintes.
pub const SUM_EVERY: u64 = 120;
/// Taille maximale d'un replay envoye (le serveur refuse au-dela) ; Boss Rush : partie deux a trois fois plus longue.
pub fn max_bytes(map: &str) -> usize {
    if map == crate::stages::RUSH { 1_000_000 } else { 400_000 }
}
/// Vitesses du lecteur.
pub const SPEEDS: [f32; 6] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
pub const SPEED_1: usize = 2;

/// D'ou vient le replay d'une partie des classements : fichier de cet appareil ou serveur (son id).
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Local(String),
    Online(String),
}

/// Fichier local d'un replay (cle : `ScoreRecord::replay`).
pub fn file(key: &str) -> String {
    format!("replay_{key}.json")
}

/// Cle d'un replay : empreinte de son texte (FNV-1a), unique pour chaque partie.
pub fn key_of(text: &str) -> String {
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}

static WATCHING: AtomicBool = AtomicBool::new(false);

/// Un replay est en cours : rien du profil du spectateur n'est enregistre.
pub fn watching() -> bool {
    WATCHING.load(Ordering::Relaxed)
}

pub fn set_watching(on: bool) {
    WATCHING.store(on, Ordering::Relaxed);
}

/// Choix d'un ecran de niveau.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", content = "o", rename_all = "snake_case")]
pub enum LevelAct {
    Reroll,
    Skip,
    Card(Offer),
}

/// Choix fait hors simulation, joue au pas ou il a eu lieu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Act {
    Level { a: LevelAct },
    Reward { r: Reward },
    /// Fusion choisie dans un coffre (case de l'arme).
    Evo { w: usize },
    /// Potion bue (None : partie sans achat).
    Witch { p: Option<Potion> },
    /// Depart de chez la diseuse.
    Fortune,
    /// 1.3.0 : arme achetee au marchand (son id), ou rien.
    Merchant { w: Option<String> },
    /// Bonus de niveau garde (Fee ou Rubis), change depuis la pause.
    Fallback { o: Offer },
    /// Zone d'apparition des ennemis (taille de l'ecran) changee.
    View { x: f32, y: f32 },
}

/// 1.4.0 : un replay ne se lit qu'avec la version qui l'a enregistre (les regles des versions precedentes,
/// gardees pour leurs replays, sont retirees ; leurs scores restent dans les classements), ou avec une
/// version suivante qui garde ses regles : 1.4.1 rejoue les replays 1.4.0 sans `Replay::rules_141` ; 1.4.2
/// rejoue ceux de 1.4.0 et 1.4.1 avec leurs 25 rubis du niveau maximum (`LEGACY_FALLBACK_RUPEES`).
pub const SAME_SIM: &[&str] = &["1.4.0", "1.4.1", "1.4.2"];

/// Rubis du choix « niveau maximum » des versions d'avant 1.4.2 (250 depuis) : rendus a leurs replays.
pub const LEGACY_FALLBACK_RUPEES: u32 = 25;
pub const LEGACY_FALLBACK: &[&str] = &["1.4.0", "1.4.1"];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Replay {
    pub format: u32,
    pub version: String,
    pub seed: u64,
    pub map: String,
    pub character: String,
    /// Couleur du personnage (indice dans ses couleurs).
    #[serde(default)]
    pub skin: Option<usize>,
    /// 1.5.0 : aura portee (visuelle).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub aura: String,
    pub mods: Option<RunMods>,
    pub locked: Vec<u16>,
    pub view: [f32; 2],
    /// 1.3.1 : pas de simulation entre un champion vaincu et son menu (animation) ; 0 dans les replays
    /// d'avant, ou le menu s'ouvrait aussitot : chaque replay rejoue la regle de son enregistrement.
    #[serde(default)]
    pub reward_wait: u64,
    /// 1.3.1 : tirage du marchand propre a la partie (0 : replays d'avant, defi du jour).
    #[serde(default)]
    pub merchant_salt: u64,
    /// Reliques actives (icones du HUD).
    #[serde(default)]
    pub relics: Vec<String>,
    /// Bonus de niveau garde au depart (Fee / Rubis, menu Pause) : celui du joueur, pas du spectateur.
    #[serde(default)]
    pub fallback: Option<Offer>,
    /// Regles 1.4.1 (`World::rules_141` : immunite des boss au controle, degats subis) : absentes des replays 1.4.0.
    #[serde(default)]
    pub rules_141: bool,
    /// 1.4.1 : difficulte et Sceaux de la partie (score recalcule par `--verify`) ; absents avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seals: Vec<String>,
    /// Essais --demo --replay-out seulement : invincible et objets donnes au depart (--god, --give).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub god: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub give: Vec<String>,
    /// 1.4.1 : partie de coop (lancement : heros, graine, regles de l'hote) ; le replay suit l'hote (heros 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coop: Option<crate::coop::Start>,
    /// Coop : choix des heros (pas, heros, choix), joues sans menu.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_cmds: Vec<(u64, u8, crate::coop::Cmd)>,
    /// Coop : heros partis (pas, heros).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<(u64, u8)>,
    /// Commande compacte de chaque pas (`coop::pack`) ; coop : celles de tous les heros, pas apres pas.
    #[serde(skip)]
    pub inputs: Vec<u32>,
    /// Les memes, compressees (deflate puis base64) pour le fichier.
    #[serde(default)]
    pub(crate) input_z: String,
    pub acts: Vec<(u64, Act)>,
    /// Empreintes (pas, valeur en hexadecimal : un entier de 64 bits ne passe pas par JavaScript).
    pub sums: Vec<(u64, String)>,
}

impl Replay {
    pub fn push_input(&mut self, v: u32) {
        self.inputs.push(v);
    }

    /// Heros de la partie (1 en solo).
    pub fn heroes(&self) -> usize {
        self.coop.as_ref().map_or(1, |c| c.heroes.len().max(1))
    }

    pub fn ticks(&self) -> u64 {
        (self.inputs.len() / self.heroes()) as u64
    }

    pub fn push_act(&mut self, tick: u64, a: Act) {
        self.acts.push((tick, a));
    }

    pub fn push_sum(&mut self, tick: u64, sum: u64) {
        self.sums.push((tick, format!("{sum:x}")));
    }

    pub fn to_text(&self) -> String {
        use base64::Engine;
        // coop : heros apres heros (les longues suites identiques de chacun se compriment mieux)
        let n = self.heroes();
        let order = (0..n).flat_map(|h| self.inputs.iter().skip(h).step_by(n));
        let raw: Vec<u8> = order.flat_map(|v| v.to_le_bytes()).collect();
        let z = miniz_oxide::deflate::compress_to_vec(&raw, 9);
        let mut out = self.clone();
        out.inputs.clear();
        out.input_z = base64::engine::general_purpose::STANDARD.encode(z);
        serde_json::to_string(&out).unwrap_or_default()
    }

    pub fn from_text(s: &str) -> Option<Replay> {
        use base64::Engine;
        let mut r: Replay = serde_json::from_str(s).ok()?;
        let z = base64::engine::general_purpose::STANDARD.decode(r.input_z.as_bytes()).ok()?;
        // 2 heures de partie au plus : un fichier abime ne remplit pas la memoire
        let n = r.heroes().min(crate::coop::MAX);
        let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(&z, 4 * 60 * 60 * 120 * n).ok()?;
        if raw.len() % (4 * n) != 0 {
            return None;
        }
        let byhero: Vec<u32> = raw.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect();
        let per = byhero.len() / n;
        r.inputs = (0..per).flat_map(|t| (0..n).map(move |h| (t, h))).map(|(t, h)| byhero[h * per + t]).collect();
        r.input_z.clear();
        Some(r)
    }

    /// Lisible par ce jeu (meme format, meme version, ou une version a la simulation identique).
    pub fn playable(&self, version: &str) -> bool {
        // reliques changees en 1.4.1 : un replay 1.4.0 avec une relique gagnee diverge
        self.format == FORMAT && (self.version == version || (SAME_SIM.contains(&self.version.as_str()) && !(self.version == "1.4.0" && self.relic_taken())))
    }

    /// Relique gagnee en cours de partie (champion) : enregistree par son rang, ses bonus sont lus dans les
    /// donnees du jeu ; ceux de 1.4.1 ont change (`data/meta.ron`), le replay d'une version precedente diverge.
    fn relic_taken(&self) -> bool {
        self.acts.iter().any(|(_, a)| matches!(a, Act::Reward { r: Reward::Relic(_) }))
    }
}

/// Lecture d'un replay : position dans les commandes, choix et empreintes.
#[derive(Clone, Debug)]
pub struct Player {
    pub rep: Replay,
    act: usize,
    /// Coop : prochains choix et departs a jouer.
    cmd: usize,
    gone: usize,
    sum: usize,
    pub tick: u64,
    pub speed: usize,
    pub paused: bool,
    /// Premier pas ou l'etat differe de l'enregistrement.
    pub desync: Option<u64>,
    /// Choix que le jeu n'aurait pas propose a ce pas (replay ecrit a la main) : `--verify` le refuse.
    pub forged: bool,
    /// Plus de commande : la partie enregistree s'arrete ici.
    pub ended: bool,
    /// Saut demande (+/- 30 s, clic sur la barre) : pas a atteindre, joues sans attendre.
    pub seek: Option<u64>,
}

impl Player {
    pub fn new(rep: Replay) -> Player {
        Player { rep, act: 0, cmd: 0, gone: 0, sum: 0, tick: 0, speed: SPEED_1, paused: false, desync: None, forged: false, ended: false, seek: None }
    }

    /// Commande du pas suivant (None : fin de l'enregistrement).
    pub fn next_input(&mut self) -> Option<u32> {
        let v = self.rep.inputs.get(self.tick as usize).copied();
        match v {
            Some(_) => self.tick += 1,
            None => self.ended = true,
        }
        v
    }

    /// Coop : commandes de tous les heros au pas suivant (None : fin de l'enregistrement).
    pub fn next_inputs(&mut self) -> Option<Vec<u32>> {
        let n = self.rep.heroes();
        let at = self.tick as usize * n;
        let Some(v) = self.rep.inputs.get(at..at + n) else {
            self.ended = true;
            return None;
        };
        self.tick += 1;
        Some(v.to_vec())
    }

    /// Coop : heros partis puis choix a jouer avant le pas suivant (etat apres le pas `tick`).
    pub fn take_team(&mut self, tick: u64) -> (Vec<u8>, Vec<(u8, crate::coop::Cmd)>) {
        let mut gone = Vec::new();
        while let Some(&(_, h)) = self.rep.retired.get(self.gone).filter(|g| g.0 <= tick) {
            gone.push(h);
            self.gone += 1;
        }
        let mut cmds = Vec::new();
        while let Some((_, h, c)) = self.rep.team_cmds.get(self.cmd).filter(|c| c.0 <= tick) {
            cmds.push((*h, c.clone()));
            self.cmd += 1;
        }
        (gone, cmds)
    }

    /// Prochain choix s'il a eu lieu a ce pas (ou avant : rattrape).
    pub fn take_act(&mut self, tick: u64) -> Option<Act> {
        let (at, a) = self.rep.acts.get(self.act)?;
        if *at > tick {
            return None;
        }
        self.act += 1;
        Some(a.clone())
    }

    /// Prochain choix, sans le consommer, s'il a eu lieu a ce pas.
    pub fn peek_act(&self, tick: u64) -> Option<&Act> {
        self.rep.acts.get(self.act).filter(|(at, _)| *at <= tick).map(|(_, a)| a)
    }

    /// Compare l'empreinte du pas `tick` a celle de l'enregistrement.
    pub fn check_sum(&mut self, tick: u64, sum: u64) {
        while let Some((at, h)) = self.rep.sums.get(self.sum) {
            if *at > tick {
                return;
            }
            self.sum += 1;
            if *at == tick && *h != format!("{sum:x}") && self.desync.is_none() {
                log::warn!("replay : ecart au pas {tick}");
                self.desync = Some(tick);
            }
        }
    }

    /// Saut de `secs` secondes (negatif : en arriere), borne au debut et a la fin.
    pub fn jump(&mut self, secs: i64) {
        let from = self.seek.unwrap_or(self.tick) as i64;
        self.seek_to((from + secs * 60).max(0) as u64);
    }

    pub fn seek_to(&mut self, tick: u64) {
        let tick = tick.min(self.rep.ticks());
        self.seek = (tick != self.tick).then_some(tick);
    }

    pub fn progress(&self) -> f32 {
        self.tick as f32 / self.rep.ticks().max(1) as f32
    }
}

pub fn view_act(v: Vec2) -> Act {
    Act::View { x: v.x, y: v.y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_round_trip_compressed() {
        let mut r = Replay { format: FORMAT, version: "x".into(), ..Default::default() };
        for v in [1, 1, 1, 2, 2, 7, 1] {
            r.push_input(v);
        }
        r.push_act(3, Act::Level { a: LevelAct::Card(Offer::Heal) });
        r.push_sum(4, 0xdead_beef_0123_4567);
        let back = Replay::from_text(&r.to_text()).expect("relu");
        assert_eq!(back.acts, r.acts);
        let mut p = Player::new(back);
        let got: Vec<u32> = std::iter::from_fn(|| p.next_input()).collect();
        assert_eq!(got, vec![1, 1, 1, 2, 2, 7, 1]);
        assert!(p.ended);
        assert!(p.take_act(2).is_none() && p.take_act(3).is_some());
        p.check_sum(4, 0xdead_beef_0123_4567);
        assert!(p.desync.is_none());
        assert!(!r.playable("y") && r.playable("x"));
        // 1.4.0 : lisible, sauf avec une relique gagnee en cours de partie (bonus changes en 1.4.1)
        let mut old = Replay { format: FORMAT, version: "1.4.0".into(), ..Default::default() };
        old.push_act(9, Act::Reward { r: Reward::Blessing(sim::defs::Stat::Might, 0.1) });
        assert!(old.playable("1.4.1"));
        old.push_act(20, Act::Reward { r: Reward::Relic(3) });
        assert!(!old.playable("1.4.1"));
        // 1.4.2 : 1.4.1 lisible, relique comprise (reliques inchangees depuis)
        let mut prev = Replay { format: FORMAT, version: "1.4.1".into(), ..Default::default() };
        prev.push_act(20, Act::Reward { r: Reward::Relic(3) });
        assert!(prev.playable("1.4.2") && !old.playable("1.4.2"));
        // une heure de commandes au clavier : quelques Ko
        let mut big = Replay::default();
        for k in 0..216_000u32 {
            big.push_input(if (k / 300) % 2 == 0 { 0x0100_7f00 } else { 0x0000_0081 });
        }
        let t = big.to_text();
        assert!(t.len() < 20_000, "{}", t.len());
        assert_eq!(Replay::from_text(&t).expect("relu").inputs, big.inputs);
    }
}
