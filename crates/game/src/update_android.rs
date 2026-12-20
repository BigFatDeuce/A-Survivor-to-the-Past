//! Android : un APK ne peut pas se remplacer lui-meme. Le jeu cherche la derniere version publiee sur
//! GitHub ; « Mise a jour » (ecran titre) ouvre le telechargement de l'APK dans le navigateur, et Android
//! l'installe par-dessus l'ancien (meme signature : sauvegardes gardees).
//! Memes types et fonctions que `update.rs` (ecran titre, options, reglages).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const REPO: &str = "BigFatDeuce/A-Survivor-to-the-Past";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const ASSET_SUFFIX: &str = "-android.apk";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum UpdateMode {
    #[default]
    Auto,
    Ask,
    Off,
}

impl UpdateMode {
    pub const ALL: [UpdateMode; 3] = [UpdateMode::Auto, UpdateMode::Ask, UpdateMode::Off];
}

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    url: String,
}

impl Release {
    pub fn sample(version: &str) -> Release {
        Release { version: version.into(), url: String::new() }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum Status {
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading { version: String, done: u64, total: u64 },
    Ready(String),
    Failed(String),
}

pub struct Updater {
    status: Arc<Mutex<Status>>,
    #[allow(dead_code)]
    pub enabled: bool,
}

#[derive(Deserialize)]
struct Latest {
    tag_name: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

fn version_of(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((it.next()??, it.next().unwrap_or(Some(0))?, it.next().unwrap_or(Some(0))?))
}

fn fetch_latest() -> Result<Option<Release>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .user_agent(concat!("A-Survivor-to-the-Past/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let latest: Latest = match agent.get(&url).header("Accept", "application/vnd.github+json").call() {
        Ok(mut r) => r.body_mut().read_json().map_err(|e| e.to_string())?,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    if version_of(&latest.tag_name) <= version_of(VERSION) {
        return Ok(None);
    }
    // seuls les APK du depot officiel sont proposes
    let prefix = format!("https://github.com/{REPO}/releases/download/");
    Ok(latest.assets.into_iter().find(|a| a.name.ends_with(ASSET_SUFFIX) && a.browser_download_url.starts_with(&prefix)).map(|a| Release {
        version: latest.tag_name.trim_start_matches('v').to_string(),
        url: a.browser_download_url,
    }))
}

impl Updater {
    pub fn new(_root: &Path, _source: Option<PathBuf>) -> Updater {
        Updater { status: Arc::new(Mutex::new(Status::Idle)), enabled: true }
    }

    pub fn status(&self) -> Status {
        self.status.lock().map(|g| g.clone()).unwrap_or(Status::Idle)
    }

    pub fn force_status(&self, s: Status) {
        if let Ok(mut g) = self.status.lock() {
            *g = s;
        }
    }

    /// Verification en arriere-plan (une fois).
    pub fn check(&self) {
        if !matches!(self.status(), Status::Idle) {
            return;
        }
        self.force_status(Status::Checking);
        let status = self.status.clone();
        std::thread::spawn(move || {
            let s = match fetch_latest() {
                Ok(Some(r)) => Status::Available(r),
                Ok(None) => Status::UpToDate,
                Err(e) => {
                    log::warn!("verification des mises a jour impossible : {e}");
                    Status::UpToDate
                }
            };
            if let Ok(mut g) = status.lock() {
                *g = s;
            }
        });
    }

    /// Ouvre le telechargement de l'APK (navigateur) ; Android propose ensuite de l'installer.
    pub fn download(&self, rel: Release) {
        if !crate::title::Links::open(&rel.url) {
            self.force_status(Status::Failed("lien".into()));
        }
    }
}

pub fn launch_pending(_root: &Path) -> bool {
    false
}

include!("version_cmp.rs");
