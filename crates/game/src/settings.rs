//! Reglages du joueur, enregistres dans `settings.ron` a la racine du jeu.
use engine::audio::AudioFilter;
use engine::gfx::{Aspect, VideoFilter};
use crate::update::UpdateMode;
use engine::input::{Binding, Bindings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

fn d_lang() -> String {
    "en".into()
}
fn d_master() -> f32 {
    0.8
}
fn d_music() -> f32 {
    0.7
}
fn d_sfx() -> f32 {
    0.8
}

/// Version du format des reglages (migrations a la lecture).
const VERSION: u32 = 3;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// 0 = reglages ecrits avant la v0.3 (filtre SNES impose par defaut).
    #[serde(default)]
    pub version: u32,
    #[serde(default = "d_lang")]
    pub lang: String,
    /// Filtre sonore old-school (actif par defaut).
    #[serde(default)]
    pub filter: AudioFilter,
    #[serde(default = "d_master")]
    pub master: f32,
    #[serde(default = "d_music")]
    pub music: f32,
    #[serde(default = "d_sfx")]
    pub sfx: f32,
    #[serde(default)]
    pub fullscreen: bool,
    /// Filtre video (aucun par defaut), applique a tous les ecrans, titre compris.
    #[serde(default)]
    pub video: VideoFilter,
    /// Format d'image : large, 21:9, 16:9 ou 4:3.
    #[serde(default)]
    pub aspect: Aspect,
    /// 1.5.3 : format d'image dans une page de navigateur, hors plein ecran (absent : 16:9, ou 4:3 s'il est choisi partout).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_aspect: Option<Aspect>,
    /// 1.5.3 : contours de l'ecran autour d'une image plus etroite que lui : 0 = bandes noires, sinon `engine::gfx::BEZELS`.
    #[serde(default = "d_bezel")]
    pub bezel: u8,
    /// Touches remplacees par le joueur (action -> touches). Vide = `data/input.ron`.
    #[serde(default)]
    pub bindings: BTreeMap<String, Vec<Binding>>,
    /// Mises a jour : automatiques (defaut), sur demande, ou desactivees.
    #[serde(default)]
    pub updates: UpdateMode,
    /// Zoom en partie : 0 = vue normale (la plus large), 1 a 3 = plus pres (`game::ZOOMS`).
    #[serde(default)]
    pub zoom: u8,
    /// Panneau du haut a droite de l'ecran titre replie (1.2.1 : un appui sur son onglet ouvert le replie).
    #[serde(default)]
    pub title_panel_closed: bool,
    /// Mode performances : 0 = non, 1 = effets reduits + rendu a la resolution du jeu (60 images/s),
    /// 2 = idem a 30 images/s, 3 = effets reduits seulement (valeur ajoutee en 1.0.1 : les reglages gardent leur sens),
    /// 4 = sans chiffres de degats, effets intacts (1.2.2).
    /// Ordre dans les Options : `PERF_ORDER`.
    #[serde(default)]
    pub perf: u8,
    /// 1.5.1 : contour des tirs ennemis (`visuals::draw_shot`) : 0 blanc, 1 blanc et rouge, 2 blanc epais.
    #[serde(default)]
    pub shots: u8,
    /// Vibrations de la manette (actives par defaut).
    #[serde(default = "d_rumble")]
    pub rumble: bool,
    /// 1.5.1 : juke-box au hasard : musique du dernier lancement, le suivant en prend une autre.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_track: String,
}

/// Valeurs du mode performances dans l'ordre des Options : non, sans chiffres, effets reduits, puis 60 et 30 images/s.
pub const PERF_ORDER: [u8; 5] = [0, 4, 3, 1, 2];

/// Contours des tirs ennemis.
pub const SHOT_STYLES: u8 = 3;

/// Effets alleges (debris, meteo, images remanentes) : tous les modes sauf « sans chiffres de degats ».
pub fn reduced(perf: u8) -> bool {
    matches!(perf, 1..=3)
}

fn d_rumble() -> bool {
    true
}

fn d_bezel() -> u8 {
    1
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: VERSION,
            lang: d_lang(),
            filter: AudioFilter::default(),
            master: d_master(),
            music: d_music(),
            sfx: d_sfx(),
            fullscreen: false,
            video: VideoFilter::default(),
            aspect: Aspect::default(),
            page_aspect: None,
            bezel: d_bezel(),
            bindings: BTreeMap::new(),
            updates: UpdateMode::default(),
            zoom: 0,
            title_panel_closed: false,
            perf: 0,
            shots: 0,
            rumble: true,
            last_track: String::new(),
        }
    }
}

impl Settings {
    /// Format d'image a montrer ; `page` : dans une page de navigateur, hors plein ecran (`Ctx::page_window`).
    pub fn format(&self, page: bool) -> Aspect {
        let first = if self.aspect == Aspect::Classic { Aspect::Classic } else { Aspect::Hd };
        if page { self.page_aspect.unwrap_or(first) } else { self.aspect }
    }

    pub fn load(root: &Path) -> Settings {
        let mut s = match crate::storage::read(root, "settings.ron") {
            Some(t) => ron::from_str(&t).unwrap_or_else(|e| {
                // copie de secours (touches, options) : le prochain enregistrement l'ecrasera
                log::warn!("settings.ron illisible ({e}) : reglages par defaut, copie dans settings.broken.ron");
                let _ = crate::storage::write(root, "settings.broken.ron", &t);
                Settings::default()
            }),
            None => Settings::default(),
        };
        if s.version < 1 {
            // le filtre SNES etait impose par defaut : on passe au rendu net, sans filtre
            if s.video == VideoFilter::Snes {
                s.video = VideoFilter::None;
            }
        }
        if s.version == 2 {
            // build de test a 5 zooms (0.85 retire : on voyait le bord de la carte) : meme vue qu'avant
            s.zoom = s.zoom.saturating_sub(1);
        }
        s.version = VERSION;
        s
    }

    pub fn save(&self, root: &Path) {
        let cfg = ron::ser::PrettyConfig::new().depth_limit(3);
        match ron::ser::to_string_pretty(self, cfg) {
            Ok(t) => {
                let text = format!("// Reglages du joueur (modifiables depuis le menu Options).\n{t}\n");
                if let Err(e) = crate::storage::write(root, "settings.ron", &text) {
                    log::warn!("ecriture de settings.ron impossible : {e}");
                }
            }
            Err(e) => log::warn!("reglages : {e}"),
        }
    }

    /// Touches effectives : celles du jeu, remplacees action par action par celles du joueur.
    pub fn bindings(&self, base: &Bindings) -> Bindings {
        let mut b = base.clone();
        for (k, v) in &self.bindings {
            b.actions.insert(k.clone(), v.clone());
        }
        b
    }

    pub fn apply_audio(&self, audio: &mut engine::audio::Audio) {
        audio.volumes.master = self.master;
        audio.volumes.music = self.music;
        audio.volumes.sfx = self.sfx;
        audio.apply_volumes();
        audio.set_filter(self.filter);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::Settings;
    use engine::gfx::Aspect;

    /// Navigateur, hors plein ecran : 16:9 sans rien regler, le 4:3 deja choisi reste, et chaque cas garde son propre choix.
    #[test]
    fn page_window_is_16_9() {
        let mut s = Settings::default();
        assert_eq!((s.format(true), s.format(false)), (Aspect::Hd, Aspect::Wide));
        s.aspect = Aspect::Classic;
        assert_eq!(s.format(true), Aspect::Classic);
        s.page_aspect = Some(Aspect::Wide);
        assert_eq!((s.format(true), s.format(false)), (Aspect::Wide, Aspect::Classic));
    }

    /// Reglages illisibles : reglages par defaut, et le fichier abime est garde a cote.
    #[test]
    fn broken_settings_are_kept_aside() {
        let dir = std::env::temp_dir().join(format!("astp_settings_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("settings.ron"), "(lang: \"fr\", oups").unwrap();
        let s = Settings::load(&dir);
        assert_eq!(s.lang, Settings::default().lang);
        let kept = std::fs::read_to_string(dir.join("settings.broken.ron")).unwrap();
        assert!(kept.contains("oups"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
