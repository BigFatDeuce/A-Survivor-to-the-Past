//! Fichiers du joueur (reglages, profil) : a cote du jeu sur ordinateur, dans le stockage du
//! navigateur pour la version web. Ecriture atomique sur disque (fichier temporaire puis
//! renommage) : un plantage pendant l'enregistrement ne corrompt jamais une sauvegarde.
use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
pub fn read(root: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(root.join(name)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write(root: &Path, name: &str, text: &str) -> Result<(), String> {
    let path = root.join(name);
    let tmp = root.join(format!("{name}.tmp"));
    // contenu sur le disque avant le renommage : sans cela, une coupure de courant juste apres peut
    // laisser un fichier vide a la place de la sauvegarde (ext4 / f2fs, Android)
    let written = std::fs::File::create(&tmp).and_then(|mut f| {
        std::io::Write::write_all(&mut f, text.as_bytes())?;
        f.sync_all()
    });
    written.map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn remove(root: &Path, name: &str) {
    let _ = std::fs::remove_file(root.join(name));
}

/// Date d'un fichier (secondes) ; le navigateur n'en garde pas.
pub fn modified(root: &Path, name: &str) -> Option<u64> {
    let at = std::fs::metadata(root.join(name)).ok()?.modified().ok()?;
    at.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

#[cfg(target_arch = "wasm32")]
pub fn remove(_root: &Path, name: &str) {
    if let Some(s) = store() {
        let _ = s.remove_item(&key(name));
    }
}

#[cfg(target_arch = "wasm32")]
fn store() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn key(name: &str) -> String {
    format!("a-survivor-to-the-past/{name}")
}

#[cfg(target_arch = "wasm32")]
pub fn read(_root: &Path, name: &str) -> Option<String> {
    store()?.get_item(&key(name)).ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn write(_root: &Path, name: &str, text: &str) -> Result<(), String> {
    let s = store().ok_or("stockage du navigateur indisponible")?;
    let full = "stockage du navigateur plein ou bloque";
    // plein (~5 Mo) : les replays laissent leur place un par un, jamais l'inverse (le profil n'etait plus enregistre)
    while s.set_item(&key(name), text).is_err() {
        if name.starts_with("replay_") {
            return Err(full.into());
        }
        let old = (0..s.length().unwrap_or(0)).filter_map(|i| s.key(i).ok()?).find(|k| k.starts_with(&key("replay_")));
        s.remove_item(&old.ok_or(full)?).map_err(|_| full)?;
    }
    Ok(())
}
