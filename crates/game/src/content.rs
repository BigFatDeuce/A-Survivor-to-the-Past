//! Chargement du contenu (`data/`) : regles, personnages, armes, objets passifs, ennemis,
//! cartes, audio et touches.
use engine::input::Bindings;
use serde::Deserialize;
use sim::defs::{CharacterDef, Content, EnemyDef, MapDef, PassiveDef, RulesDef, WeaponDef};
use std::collections::BTreeMap;
use std::path::Path;

fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> T {
    let text = engine::vfs::read_string(path).unwrap_or_else(|| panic!("{} introuvable", path.display()));
    ron::from_str(&text).unwrap_or_else(|e| panic!("{} : {e}", path.display()))
}

/// Tous les fichiers `.ron` d'un dossier, indexes par nom de fichier.
fn read_dir<T: for<'de> Deserialize<'de>>(dir: &Path) -> BTreeMap<String, T> {
    let mut out = BTreeMap::new();
    for f in engine::vfs::list(dir) {
        let p = dir.join(&f);
        if p.extension().is_some_and(|x| x == "ron") {
            let id = p.file_stem().unwrap().to_string_lossy().to_string();
            out.insert(id, read(&p));
        }
    }
    out
}

pub fn load_content(root: &Path) -> Content {
    let data = root.join("data");
    let rules: RulesDef = read(&data.join("rules.ron"));
    let mut characters: BTreeMap<String, CharacterDef> = read_dir(&data.join("characters"));
    // 0.6.5 : personnages du Randomizer, generes dans un seul fichier
    if engine::vfs::read_string(&data.join("zspr_characters.ron")).is_some() {
        characters.extend(read::<BTreeMap<String, CharacterDef>>(&data.join("zspr_characters.ron")));
    }
    // 1.3.3 : serie de chaque personnage (research/tools/gen_series.py), pour trier les pages
    let series: BTreeMap<String, String> =
        if engine::vfs::read_string(&data.join("series.ron")).is_some() { read(&data.join("series.ron")) } else { BTreeMap::new() };
    for (id, c) in characters.iter_mut() {
        c.id = id.clone();
        c.series = series.get(id).cloned().unwrap_or_default();
    }
    let (weapon_ids, weapons) = split(read::<BTreeMap<String, WeaponDef>>(&data.join("weapons.ron")));
    let (passive_ids, passives) = split(read::<BTreeMap<String, PassiveDef>>(&data.join("passives.ron")));
    let (enemy_ids, enemies) = split(read::<BTreeMap<String, EnemyDef>>(&data.join("enemies.ron")));
    let maps: BTreeMap<String, MapDef> = read_dir(&data.join("maps"));
    let content = Content { rules, characters, weapons, weapon_ids, passives, passive_ids, enemies, enemy_ids, maps };
    check(&content);
    log::info!(
        "contenu : {} personnage(s), {} arme(s), {} objet(s) passif(s), {} ennemi(s), {} carte(s)",
        content.characters.len(),
        content.weapons.len(),
        content.passives.len(),
        content.enemies.len(),
        content.maps.len()
    );
    content
}

fn split<T>(m: BTreeMap<String, T>) -> (Vec<String>, Vec<T>) {
    m.into_iter().unzip()
}

/// Verifie les references croisees et le signale au journal (`data_references_resolve` les refuse).
fn check(c: &Content) {
    for p in problems(c) {
        log::warn!("{p}");
    }
}

/// References cassees : evolutions, renforts des boss, vagues et boss des cartes, armes de depart.
fn problems(c: &Content) -> Vec<String> {
    let mut out = Vec::new();
    for (id, w) in c.weapon_ids.iter().zip(&c.weapons) {
        for e in w.recipes() {
            if c.passive_index(&e.passive).is_none() {
                out.push(format!("arme {id} : objet d'evolution inconnu {}", e.passive));
            }
            if c.weapon_index(&e.into).is_none() {
                out.push(format!("arme {id} : evolution inconnue {}", e.into));
            }
        }
    }
    for (id, e) in c.enemy_ids.iter().zip(&c.enemies) {
        if let sim::defs::Behavior::Boss { actions, .. } = &e.behavior {
            for a in actions {
                if let sim::defs::BossAction::Summon { enemy, .. } = a {
                    if c.enemy_index(enemy).is_none() {
                        out.push(format!("boss {id} : renfort inconnu {enemy}"));
                    }
                }
            }
        }
        for other in e.split.iter().flat_map(|s| std::iter::once(&s.enemy).chain(&s.other)).chain(e.turns.as_ref().map(|t| &t.1)) {
            if c.enemy_index(other).is_none() {
                out.push(format!("boss {id} : inconnu {other}"));
            }
        }
    }
    for (mid, m) in &c.maps {
        for w in &m.waves {
            if c.enemy_index(&w.enemy).is_none() {
                out.push(format!("carte {mid} : ennemi inconnu {}", w.enemy));
            }
        }
        for b in m.boss.iter().chain(m.final_boss.iter()) {
            if c.enemy_index(&b.enemy).is_none() {
                out.push(format!("carte {mid} : boss inconnu {}", b.enemy));
            }
        }
    }
    for (id, ch) in &c.characters {
        if c.weapon_index(&ch.weapon).is_none() {
            out.push(format!("personnage {id} : arme de depart inconnue {}", ch.weapon));
        }
    }
    out
}

/// Touches par defaut (`data/input.ron`).
pub fn load_bindings(root: &Path) -> Bindings {
    read(&root.join("data/input.ron"))
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize, Clone, Debug)]
pub struct MusicEntry {
    pub file: String,
    #[serde(default)]
    pub loop_start: f64,
    #[serde(default)]
    pub loop_end: Option<f64>,
    #[serde(default)]
    pub once: bool,
    #[serde(default = "one")]
    pub volume: f32,
}

#[derive(Deserialize, Clone, Copy, Debug)]
pub struct SfxRuleDef {
    pub max_voices: usize,
    pub min_interval: f32,
    pub volume: f32,
    #[serde(default)]
    pub pitch_jitter: f32,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct AudioConfig {
    pub music: BTreeMap<String, MusicEntry>,
    /// Musique de l'ecran titre et des menus hors partie.
    #[serde(default = "default_menu_music")]
    pub menu_music: String,
    /// Ambiance sonore de l'ecran titre (une entree de `music`).
    #[serde(default)]
    pub menu_ambience: Option<String>,
    #[serde(default)]
    pub sfx: BTreeMap<String, SfxRuleDef>,
    #[serde(default)]
    pub events: BTreeMap<String, Vec<String>>,
}

fn default_menu_music() -> String {
    "title_link_to_the_past".into()
}

impl AudioConfig {
    pub fn load(root: &Path) -> AudioConfig {
        read(&root.join("data/audio.ron"))
    }

    pub fn music_def(&self, id: &str) -> Option<engine::audio::MusicDef> {
        self.music.get(id).map(|m| engine::audio::MusicDef {
            file: m.file.clone(),
            loop_start: m.loop_start,
            loop_end: m.loop_end,
            looping: !m.once,
            volume: m.volume,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::AudioConfig;
    use std::collections::{BTreeSet, HashMap};
    use std::path::Path;

    /// Tout ce que les donnees nomment existe : evolutions, ennemis, sprites et icones de l'atlas, sons,
    /// textes dans les 7 langues (une reference cassee donnait un carre blanc, un son muet ou un texte
    /// anglais au milieu d'une autre langue, sans faire echouer aucun test).
    /// 1.5.0 : un gros groupe colle ne tire jamais : que des ennemis au corps a corps.
    #[test]
    fn bursts_never_shoot() {
        let c = super::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        for (id, m) in &c.maps {
            for b in &m.bursts {
                assert!(!c.enemies[c.enemy_index(&b.enemy).unwrap() as usize].shoots(), "{id} : {} a {} s", b.enemy, b.at);
            }
        }
    }

    #[test]
    fn data_references_resolve() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = super::load_content(&root);
        let mut bad = super::problems(&c);
        // atlas
        let (atlas, _) = engine::assets::Atlas::load(&root);
        let mut anim = |what: String, sprite: &str| {
            if !sprite.is_empty() && atlas.find(sprite, "0").is_none() {
                bad.push(format!("{what} : animation absente {sprite}/0"));
            }
        };
        for (id, w) in c.weapon_ids.iter().zip(&c.weapons) {
            anim(format!("arme {id}"), &w.icon);
            anim(format!("arme {id}"), &w.sprite);
            if let Some(b) = &w.beam {
                anim(format!("arme {id} (rayon)"), &b.sprite);
            }
        }
        for (id, p) in c.passive_ids.iter().zip(&c.passives) {
            anim(format!("objet {id}"), &p.icon);
        }
        for (mid, m) in &c.maps {
            for p in &m.props {
                anim(format!("carte {mid}"), &p.sprite);
            }
        }
        for (id, e) in c.enemy_ids.iter().zip(&c.enemies) {
            if !atlas.has_sprite(&e.sprite) {
                bad.push(format!("ennemi {id} : sprite absent {}", e.sprite));
            }
        }
        // sons : cle de chaque arme -> evenement -> fichier
        let audio = AudioConfig::load(&root);
        let sfx_file = |n: &str| root.join("assets/audio/sfx").join(format!("{n}.ogg")).is_file();
        for (id, w) in c.weapon_ids.iter().zip(&c.weapons) {
            if !w.sfx.is_empty() && !audio.events.contains_key(&w.sfx) {
                bad.push(format!("arme {id} : son inconnu {}", w.sfx));
            }
        }
        for (ev, names) in &audio.events {
            for n in names.iter().filter(|n| !sfx_file(n)) {
                bad.push(format!("son {ev} : fichier absent {n}.ogg"));
            }
        }
        for n in audio.sfx.keys().filter(|n| !sfx_file(n)) {
            bad.push(format!("reglage de son sans fichier : {n}.ogg"));
        }
        // textes : memes cles dans toutes les langues, et celles que nomment les donnees
        let keys = |code: &str| -> BTreeSet<String> {
            let t = std::fs::read_to_string(root.join(format!("data/lang/{code}.ron"))).unwrap();
            ron::from_str::<HashMap<String, String>>(&t).unwrap().into_keys().collect()
        };
        let en = keys("en");
        for code in crate::lang::LANGS.iter().filter(|l| **l != "en") {
            let other = keys(code);
            bad.extend(en.difference(&other).map(|k| format!("{code} : texte manquant {k}")));
            bad.extend(other.difference(&en).map(|k| format!("{code} : texte absent de en {k}")));
        }
        // memes champs a remplir ({n}, {name}...) dans chaque langue : sinon une valeur manque a l'ecran
        let texts = |code: &str| -> HashMap<String, String> {
            ron::from_str(&std::fs::read_to_string(root.join(format!("data/lang/{code}.ron"))).unwrap()).unwrap()
        };
        let fields = |s: &str| -> BTreeSet<String> { s.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(f, _)| f.to_string()).filter(|f| f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect() };
        let en_texts = texts("en");
        for code in crate::lang::LANGS.iter().filter(|l| **l != "en") {
            for (k, v) in texts(code) {
                if let Some(e) = en_texts.get(&k).filter(|e| fields(e) != fields(&v)) {
                    bad.push(format!("{code} : {k} n'a pas les champs de en ({:?} / {:?})", fields(e), fields(&v)));
                }
            }
        }
        let mut need = |k: String| {
            if !en.contains(&k) {
                bad.push(format!("texte absent : {k}"));
            }
        };
        for id in &c.weapon_ids {
            need(format!("weapon.{id}.name"));
            need(format!("weapon.{id}.desc"));
        }
        for id in &c.passive_ids {
            need(format!("passive.{id}.name"));
            need(format!("passive.{id}.desc"));
        }
        for id in &c.enemy_ids {
            need(format!("enemy.{id}"));
        }
        for id in c.maps.iter().filter(|(id, m)| m.order > 0 || m.dlc > 0 || *id == crate::quest::FIRST).map(|(id, _)| id) {
            need(format!("map.{id}.name"));
            // 1.5.0 : les deux stages caches n'ont pas de description
            if ![crate::stages::RUSH, crate::stages::WTF].contains(&id.as_str()) {
                need(format!("map.{id}.desc"));
            }
        }
        assert!(bad.is_empty(), "{} probleme(s) :\n{}", bad.len(), bad.join("\n"));
    }

    /// Chaque musique de stage et de boss existe, et chaque boucle tient dans son fichier.
    #[test]
    fn stage_music_loops() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let cfg = AudioConfig::load(&root);
        for (id, m) in &cfg.music {
            let path = root.join("assets/audio/music").join(&m.file);
            assert!(path.is_file(), "{id} : {}", m.file);
            if let Some(end) = m.loop_end {
                assert!(end > m.loop_start + 3.0, "{id} : boucle trop courte");
            }
        }
        for f in std::fs::read_dir(root.join("data/maps")).unwrap().flatten() {
            let s = std::fs::read_to_string(f.path()).unwrap();
            for key in ["music", "boss_music", "final_music", "turn_music"] {
                let pat = format!("\n    {key}: \"");
                if let Some(i) = s.find(&pat) {
                    let rest = &s[i + pat.len()..];
                    let id = &rest[..rest.find('"').unwrap()];
                    assert!(cfg.music.contains_key(id), "{:?} : {key} {id}", f.path());
                }
            }
        }
    }
}
