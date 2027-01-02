//! A Survivor to the Past — point d'entree.
//!
//! Options de ligne de commande :
//!   --fullscreen            plein ecran
//!   --window 1920x1080      taille de fenetre
//!   --novsync               sans synchro verticale (images non limitees)
//!   --fps-cap 240           limite d'images sans synchro
//!   --bench 3000            test de charge : 3000 ennemis maintenus, Link invincible
//!   --god                   Link invincible (essais de fin de partie)
//!   --seconds 20            quitte apres 20 s
//!   --shot fichier.png 5    capture d'ecran apres 5 s (option repetable)
//!   --demo                  Link se deplace et choisit seul (captures, essais)
//!   --time 290              commence la partie a 4:50 (essais du boss, de fin de partie)
//!   --give bow,quiver,bow   armes et objets donnes au depart (repetes = niveaux ; chest, big_chest = coffre)
//!                           (star_drop : une etoile a ramasser, pour entendre son jingle)
//!   --lang fr               langue pour cette session (sinon celle des reglages, anglais par defaut)
//!   --menu options          ouvre un ecran au depart (title, about, pause, options, title_options, gameover)
//!   --play                  partie directe, sans ecran titre
//!   --uicheck               verifie les placements de l'interface (toutes langues et vues) puis quitte
//!   --video crt --aspect 4:3  filtre video et format pour cette session (none, snes, rgb, crt, trinitron, arcade, scanlines, gba, sp, gb, pocket)
//!   --map arena_test  --char link  --seed 42
//!   --update-source dir     mises a jour lues dans un dossier (latest.json + archive) : essais
// pas de console derriere la fenetre en version publiee
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(test)]
mod abuse;
mod arrival;
mod aura;
#[cfg(test)]
mod balance;
mod bignum;
mod bossvis;
mod buildview;
mod card;
mod carp;
mod cave;
mod chance_roll;
mod changelog;
mod charfind;
mod chars;
mod chest;
mod charstats;
mod clipboard;
mod combo;
mod content;
mod controls;
mod coop;
mod custom;
mod daily_intro;
mod damage;
mod dailyparty;
mod flourish;
mod shelter;
mod director;
mod ending;
mod fairy_tip;
mod figbuy;
mod fortune;
mod gallery;
mod glade;
mod modes;
mod game;
mod hub;
mod hud;
mod juice;
mod guests;
mod kammy;
#[cfg(any(test, feature = "banc"))]
#[cfg_attr(not(test), allow(dead_code))]
mod lab;
mod lang;
mod malice;
mod mctitle;
mod menus;
mod merchant;
mod meta;
mod namefx;
mod offering;
mod online;
mod players;
mod present;
mod powers;
mod prestige;
mod profile;
mod quest;
mod records;
mod replay;
mod replayui;
mod reward;
mod runs;
mod rush;
mod scores;
mod setfind;
mod settings;
mod shop;
#[cfg(test)]
mod soak;
mod spores;
mod stages;
mod statview;
mod storage;
mod title;
mod touch;
mod trinexx;
mod trophies;
mod uicheck;
mod weather;
mod words;
mod worldboard;
mod worldrec;
// version web : rien a mettre a jour (le site sert la derniere version) ; Android : la nouvelle version est
// signalee, son APK s'ouvre dans le navigateur
#[cfg_attr(target_arch = "wasm32", path = "update_web.rs")]
#[cfg_attr(target_os = "android", path = "update_android.rs")]
mod update;
mod vaatiend;
mod visuals;
mod witch;

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use std::path::PathBuf;

/// Reglages de depart d'une session normale (ecran titre).
fn default_options() -> game::Options {
    game::Options {
        bench: None,
        god: false,
        boss_hp: None,
        spawn: None,
        demo: false,
        cinematic: false,
        seed: 0x5eed,
        seed_fixed: false,
        map: "hyrule_field".into(),
        character: "link".into(),
        skin: None,
        start_time: 0.0,
        gear: None,
        give: Vec::new(),
        menu: None,
        lang: None,
        play: false,
        uicheck: false,
        update_source: None,
        video: None,
        scripted: false,
        replay_out: None,
        replay_in: None,
        verify: false,
        verify_rules: None,
        #[cfg(feature = "banc")]
        banc: None,
    }
}

/// Boite de message systeme (erreurs graves : le jeu n'a pas de console).
#[cfg(windows)]
fn message_box(text: &str) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (t, c) = (wide(text), wide("A Survivor to the Past"));
    // MB_ICONERROR
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10) };
}

#[cfg(all(not(windows), not(target_arch = "wasm32")))]
fn message_box(text: &str) {
    eprintln!("{text}");
}

/// En cas de plantage : `crash.log` a la racine du jeu et message au joueur.
#[cfg(not(target_arch = "wasm32"))]
fn crash_report(root: &Path) {
    let root = root.to_path_buf();
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default(info);
        let msg = format!(
            "A Survivor to the Past v{}
{info}
",
            env!("CARGO_PKG_VERSION")
        );
        let _ = std::fs::write(root.join("crash.log"), &msg);
        message_box(&format!(
            "The game crashed. Details: crash.log
Le jeu a planté. Détails : crash.log

{info}

Discord: About / À propos"
        ));
    }));
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn,naga=warn,symphonia=warn")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // installateur de mise a jour (lance par l'ancienne version, depuis `.update/new/`)
    if args.first().map(String::as_str) == Some("--apply-update") {
        if let Some(root) = args.get(1) {
            update::apply(Path::new(root));
        }
        return;
    }
    let mut cfg = engine::app::Config::default();
    let root = engine::assets::find_root();
    if !root.join("data").is_dir() || !root.join("assets/gen/atlas.ron").is_file() {
        message_box(
            "Game files not found: extract the whole zip archive into a folder, then launch the game from that folder.

             Fichiers du jeu introuvables : extrayez toute l'archive zip dans un dossier, puis lancez le jeu depuis ce dossier.",
        );
        return;
    }
    crash_report(&root);
    // mise a jour telechargee lors d'une session precedente : installation avant tout
    if update::launch_pending(&root) {
        return;
    }
    update::cleanup(&root);
    let set = settings::Settings::load(&root);
    cfg.fullscreen = set.fullscreen;
    cfg.video = set.video;
    cfg.icon = Some(include_bytes!("../../../assets/icons/icon_64.png"));
    cfg.aspect = set.aspect;
    let mut opts = default_options();
    let mut headless = false;
    let mut i = 0;
    let num = |s: Option<&String>| -> f32 { s.and_then(|v| v.parse().ok()).unwrap_or(0.0) };
    while i < args.len() {
        match args[i].as_str() {
            "--fullscreen" => cfg.fullscreen = true,
            "--novsync" => cfg.vsync = false,
            "--demo" => opts.demo = true,
            // essai de bout en bout : partie du robot sans fenetre, aussi vite que possible (avec --demo --replay-out)
            "--headless" => headless = true,
            "--update-source" => {
                opts.update_source = args.get(i + 1).map(PathBuf::from);
                i += 1;
            }
            "--window" => {
                if let Some((w, h)) = args.get(i + 1).and_then(|s| s.split_once('x')) {
                    cfg.window_size = Some((w.parse().unwrap_or(1280), h.parse().unwrap_or(720)));
                }
                i += 1;
            }
            "--fps-cap" => {
                cfg.fps_cap = Some(num(args.get(i + 1)));
                i += 1;
            }
            "--god" => opts.god = true,
            "--spawn" => {
                opts.spawn = Some(num(args.get(i + 1)));
                i += 1;
            }
            "--boss-hp" => {
                opts.boss_hp = Some(num(args.get(i + 1)));
                i += 1;
            }
            // le labo a l'ecran : --banc '{"setup": {...}, "view": {...}}'
            #[cfg(feature = "banc")]
            "--banc" => {
                opts.banc = args.get(i + 1).cloned();
                opts.scripted = true;
                i += 1;
            }
            "--bench" => {
                opts.bench = Some(num(args.get(i + 1)) as u32);
                i += 1;
            }
            "--seconds" => {
                cfg.exit_after = Some(num(args.get(i + 1)));
                opts.scripted = true;
                i += 1;
            }
            "--shot" => {
                let path = PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "capture.png".into()));
                let at = num(args.get(i + 2));
                cfg.captures.push((path, at));
                i += 2;
            }
            "--map" => {
                opts.map = args.get(i + 1).cloned().unwrap_or(opts.map);
                i += 1;
            }
            "--char" => {
                opts.character = args.get(i + 1).cloned().unwrap_or(opts.character);
                i += 1;
            }
            "--skin" => {
                opts.skin = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 1;
            }
            // essais des replays : --replay-out <fichier> <pas>, --replay-in <fichier>
            "--replay-out" => {
                opts.replay_out = args.get(i + 1).map(|p| (std::path::PathBuf::from(p), num(args.get(i + 2)) as u64));
                i += 2;
            }
            // 1.4.1 : verificateur des scores (sans fenetre) : --verify <fichier>
            "--verify" => {
                opts.replay_in = args.get(i + 1).map(std::path::PathBuf::from);
                opts.verify = true;
                i += 1;
            }
            "--rules" => {
                let seals = args.get(i + 2).map_or(Vec::new(), |s| s.split(',').filter(|x| !x.is_empty()).map(String::from).collect());
                opts.verify_rules = Some((num(args.get(i + 1)) as usize, seals));
                i += 2;
            }
            "--replay-in" => {
                opts.replay_in = args.get(i + 1).map(std::path::PathBuf::from);
                i += 1;
            }
            "--seed" => {
                opts.seed = num(args.get(i + 1)) as u64;
                opts.seed_fixed = true;
                i += 1;
            }
            "--time" => {
                opts.start_time = num(args.get(i + 1));
                i += 1;
            }
            "--give" => {
                if let Some(list) = args.get(i + 1) {
                    opts.give.extend(list.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
                }
                i += 1;
            }
            "--gear" => {
                opts.gear = args.get(i + 1).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok());
                i += 1;
            }
            "--menu" => {
                opts.menu = args.get(i + 1).cloned();
                i += 1;
            }
            "--lang" => {
                opts.lang = args.get(i + 1).cloned();
                i += 1;
            }
            "--play" => opts.play = true,
            "--cinematic" => opts.cinematic = true,
            // bande-annonce : video sans perte + journal des effets sonores (voir trailer/)
            "--record" => {
                cfg.record = args.get(i + 1).map(PathBuf::from);
                opts.scripted = true;
                i += 1;
            }
            "--record-from" => {
                cfg.record_from = num(args.get(i + 1));
                i += 1;
            }
            // touches jouees pendant l'enregistrement : fichier RON [(temps, Touche, duree), ...]
            "--script" => {
                let text = args.get(i + 1).and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
                match ron::from_str::<Vec<(f32, engine::input::KeyCode, f32)>>(&text) {
                    Ok(v) => cfg.script = v,
                    Err(e) => log::error!("--script : {e}"),
                }
                i += 1;
            }
            "--uicheck" => opts.uicheck = true,
            "--video" => {
                use engine::gfx::VideoFilter as V;
                cfg.video = match args.get(i + 1).map(|s| s.as_str()) {
                    Some("none") => V::None,
                    Some("crt") => V::Crt,
                    Some("scanlines") => V::Scanlines,
                    Some("gba") => V::Gba,
                    Some("gb") => V::GameBoy,
                    Some("rgb") => V::SnesRgb,
                    Some("trinitron") => V::Trinitron,
                    Some("arcade") => V::Arcade,
                    Some("sp") => V::GbaSp,
                    Some("pocket") => V::Pocket,
                    _ => V::Snes,
                };
                opts.video = Some(cfg.video);
                i += 1;
            }
            "--scenery" => {
                cfg.scenery_from = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                i += 1;
            }
            "--aspect" => {
                use engine::gfx::Aspect as A;
                cfg.aspect = match args.get(i + 1).map(|s| s.as_str()) {
                    Some("4:3") => A::Classic,
                    Some("16:9") => A::Hd,
                    Some("21:9") => A::Ultra,
                    _ => A::Wide,
                };
                i += 1;
            }
            other => log::warn!("option inconnue : {other}"),
        }
        i += 1;
    }
    // robot qui enregistre et publie ses parties : essais seulement, sur un serveur local (jamais le vrai classement)
    if opts.demo && opts.replay_out.is_some() && !online::base().contains("127.0.0.1") {
        log::error!("--demo --replay-out : ASTP_SERVER local seulement");
        return;
    }
    if opts.verify {
        // une partie rejouee ne parle a personne (sauvegarde en ligne, classements)
        std::env::set_var("ASTP_SERVER", "http://127.0.0.1:9");
    }
    if opts.verify || headless {
        // verificateur : sans fenetre ; 2 h de jeu au plus
        engine::app::run_headless(60 * 60 * 120, move |ctx| game::Game::new(ctx, opts));
        return;
    }
    engine::app::run(cfg, move |ctx| game::Game::new(ctx, opts));
}

/// Android (bibliotheque chargee par NativeActivity) : les fichiers du jeu sont dans l'APK (`assets/game.pak`),
/// extraits au premier lancement de chaque version dans le dossier prive de l'appli, qui devient la racine du
/// jeu (reglages et sauvegardes a cote, comme sur ordinateur).
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: engine::app::AndroidApp) {
    let filter = env_filter::Builder::new().parse("info,symphonia=warn,symphonia_format_ogg=warn,wgpu_core=warn,wgpu_hal=warn,naga=warn").build();
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("astp").with_filter(filter));
    let Some(dir) = app.internal_data_path() else {
        log::error!("dossier prive de l'appli introuvable");
        return;
    };
    if let Err(e) = android::install(&app, &dir) {
        log::error!("installation des fichiers du jeu : {e}");
        return;
    }
    let _ = std::env::set_current_dir(&dir);
    let root = engine::assets::find_root();
    crash_report(&root);
    // premier lancement : langue du telephone
    if !root.join("settings.ron").is_file() {
        let mut s = settings::Settings::default();
        if let Some(code) = app.config().language().map(|l| l.to_lowercase()) {
            if crate::lang::LANGS.contains(&code.as_str()) {
                s.lang = code;
            }
        }
        s.save(&root);
    }
    let set = settings::Settings::load(&root);
    let mut cfg = engine::app::Config::default();
    cfg.video = set.video;
    cfg.aspect = set.aspect;
    let _ = engine::app::ANDROID_APP.set(app);
    engine::app::run(cfg, move |ctx| game::Game::new(ctx, default_options()));
}

#[cfg(target_os = "android")]
mod android {
    use std::io::Read;
    use std::path::Path;

    /// Extrait `game.pak` (assets de l'APK) dans `dir` si la version installee n'est pas celle-ci.
    pub fn install(app: &engine::app::AndroidApp, dir: &Path) -> Result<(), String> {
        let stamp = dir.join("installed_version");
        // version + empreinte du paquet (ecrite par make_apk) : un APK de test au meme numero reinstalle aussi
        let mut id = String::new();
        if let Some(mut a) = app.asset_manager().open(c"game.pak.id") {
            let _ = a.read_to_string(&mut id);
        }
        let want = format!("{} {id}", env!("CARGO_PKG_VERSION"));
        if std::fs::read_to_string(&stamp).ok().as_deref() == Some(want.as_str()) {
            return Ok(());
        }
        let mut asset = app.asset_manager().open(c"game.pak").ok_or("game.pak absent de l'APK")?;
        let mut pak = Vec::new();
        asset.read_to_end(&mut pak).map_err(|e| e.to_string())?;
        // anciens fichiers du jeu retires (une version peut en supprimer) ; reglages et profils gardes
        for d in ["data", "assets"] {
            let _ = std::fs::remove_dir_all(dir.join(d));
        }
        let entries = engine::vfs::parse(&pak)?;
        for (name, a, b) in &entries {
            let p = dir.join(name);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&p, &pak[*a..*b]).map_err(|e| format!("{name} : {e}"))?;
        }
        std::fs::write(&stamp, &want).map_err(|e| e.to_string())?;
        log::info!("fichiers du jeu installes : {} (v{want})", entries.len());
        Ok(())
    }
}

/// Navigateur : la page a deja telecharge le paquet du jeu (`window.astpPak`).
#[cfg(target_arch = "wasm32")]
fn main() {
    web::init_log();
    web::crash_hook();
    let Some(pak) = web::take_pak() else {
        web::fail("paquet du jeu absent (window.astpPak)");
        return;
    };
    match engine::vfs::install(pak) {
        Ok(n) => log::info!("paquet du jeu : {n} fichiers"),
        Err(e) => {
            web::fail(&e);
            return;
        }
    }
    #[cfg(feature = "banc")]
    if web_sys::window().is_none() {
        return lab::live::page::worker();
    }
    let root = engine::assets::find_root();
    // premiere visite : langue du navigateur
    if storage::read(&root, "settings.ron").is_none() {
        let mut s = settings::Settings::default();
        if let Some(code) = web::browser_lang() {
            s.lang = code;
        }
        s.save(&root);
    }
    let set = settings::Settings::load(&root);
    let mut cfg = engine::app::Config::default();
    cfg.video = set.video;
    cfg.aspect = set.format(engine::app::page_window());
    let mut opts = default_options();
    opts.lang = web::query("lang");
    #[cfg(feature = "banc")]
    {
        opts.lang = Some("fr".into());
        opts.banc = web::text("astpBanc");
        lab::live::page::screen();
    }
    engine::app::run(cfg, move |ctx| game::Game::new(ctx, opts));
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, JsValue};

    struct Console;

    impl log::Log for Console {
        fn enabled(&self, m: &log::Metadata) -> bool {
            let t = m.target();
            let noisy = t.starts_with("wgpu") || t.starts_with("naga") || t.starts_with("symphonia");
            m.level() <= if noisy { log::Level::Warn } else { log::Level::Info }
        }
        fn log(&self, r: &log::Record) {
            if !self.enabled(r.metadata()) {
                return;
            }
            let s = JsValue::from_str(&format!("[{}] {}", r.level(), r.args()));
            match r.level() {
                log::Level::Error => web_sys::console::error_1(&s),
                log::Level::Warn => web_sys::console::warn_1(&s),
                _ => web_sys::console::log_1(&s),
            }
        }
        fn flush(&self) {}
    }

    static LOGGER: Console = Console;

    pub fn init_log() {
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
    }

    /// Message d'erreur affiche par la page (`window.astpCrash`).
    pub fn fail(msg: &str) {
        web_sys::console::error_1(&JsValue::from_str(msg));
        let Some(w) = web_sys::window() else { return };
        if let Ok(f) = js_sys::Reflect::get(&w, &JsValue::from_str("astpCrash")) {
            if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                let _ = f.call1(&JsValue::NULL, &JsValue::from_str(msg));
            }
        }
    }

    pub fn crash_hook() {
        std::panic::set_hook(Box::new(|info| {
            fail(&format!("A Survivor to the Past v{}\n{info}", env!("CARGO_PKG_VERSION")));
        }));
    }

    /// Texte pose par la page (`window[name]`).
    #[cfg(feature = "banc")]
    pub fn text(name: &str) -> Option<String> {
        js_sys::Reflect::get(&js_sys::global(), &name.into()).ok()?.as_string()
    }

    pub fn take_pak() -> Option<Vec<u8>> {
        // la page, ou un fil du navigateur (labo)
        let w = js_sys::global();
        let key = JsValue::from_str("astpPak");
        let v = js_sys::Reflect::get(&w, &key).ok()?;
        let a: js_sys::Uint8Array = v.dyn_into().ok()?;
        let out = a.to_vec();
        let _ = js_sys::Reflect::set(&w, &key, &JsValue::NULL);
        Some(out)
    }

    /// Parametre de l'adresse de la page (?lang=fr).
    pub fn query(name: &str) -> Option<String> {
        let s = web_sys::window()?.location().search().ok()?;
        let p = web_sys::UrlSearchParams::new_with_str(&s).ok()?;
        p.get(name).filter(|v| crate::lang::LANGS.contains(&v.as_str()))
    }

    /// Langue du navigateur, si le jeu la propose.
    pub fn browser_lang() -> Option<String> {
        let l = web_sys::window()?.navigator().language()?;
        let code = l.split('-').next()?.to_lowercase();
        crate::lang::LANGS.contains(&code.as_str()).then_some(code)
    }
}
