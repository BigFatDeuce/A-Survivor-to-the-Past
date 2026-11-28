//! Classement en ligne : lecture du top 100 d'un stage (par version du jeu) et publication d'un score.
//! Le jeu ne contacte le serveur que quand le joueur ouvre l'onglet Monde ou publie un score.
//! Sur ordinateur : requetes HTTPS en arriere-plan ; dans le navigateur : `fetch` sur le meme domaine.
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// Adresse du service (le site du jeu) ; `ASTP_SERVER` la remplace pour les essais (serveur local).
#[cfg(not(target_arch = "wasm32"))]
pub fn base() -> String {
    std::env::var("ASTP_SERVER").unwrap_or_else(|_| "https://a-survivor-to-the-past.holy-c.men".to_string())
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
}

#[derive(Clone, Debug, Deserialize)]
pub struct Board {
    pub version: String,
    /// Versions qui ont des scores (de la plus recente a la plus ancienne).
    #[serde(default)]
    pub versions: Vec<String>,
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
    /// 0.6.3 : titre offert a la Grande Fee (0 : aucun).
    pub title: u32,
    /// 0.9, coop : joueurs de la partie et leurs pseudos (dans l'ordre de la partie) ; `character` liste
    /// alors leurs personnages, separes par des virgules. Solo : absents.
    #[serde(skip_serializing_if = "is_solo")]
    pub players: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub team: Vec<String>,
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
    #[serde(default)]
    pub error: Option<String>,
}

/// Sauvegarde en ligne (worker/save.js) : operation demandee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CloudOp {
    Create,
    Fetch,
    Push,
    Delete,
    Code,
    Join,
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
}

#[derive(Clone, Debug)]
pub enum Status<T> {
    Idle,
    Busy,
    Done(T),
    Failed(String),
}

/// Classement demande : stage, version (vide : la plus recente), joueurs (1 : solo, 2 a 4 : coop).
pub type BoardKey = (String, String, usize);
/// Dernier classement demande et son etat.
type BoardSlot = Mutex<(BoardKey, Status<Board>)>;

#[derive(Clone)]
pub struct Online {
    board: Arc<BoardSlot>,
    submit: Arc<Mutex<Status<SubmitReply>>>,
    cloud: Arc<Mutex<(CloudOp, Status<CloudReply>)>>,
}

impl Default for Online {
    fn default() -> Self {
        Online { board: Arc::new(Mutex::new(((String::new(), String::new(), 1), Status::Idle))), submit: Arc::new(Mutex::new(Status::Idle)), cloud: Arc::new(Mutex::new((CloudOp::Fetch, Status::Idle))) }
    }
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

impl Online {
    /// Classement demande et son etat.
    pub fn board(&self) -> (BoardKey, Status<Board>) {
        self.board.lock().map(|g| g.clone()).unwrap_or(((String::new(), String::new(), 1), Status::Idle))
    }

    /// Demande le classement d'un stage (version vide : la plus recente du serveur ; `players` : 1 solo,
    /// 2 a 4 coop).
    pub fn fetch(&self, map: &str, version: &str, players: usize) {
        let key = (map.to_string(), version.to_string(), players);
        if let Ok(mut g) = self.board.lock() {
            if g.0 == key && matches!(g.1, Status::Busy | Status::Done(_)) {
                return;
            }
            *g = (key.clone(), Status::Busy);
        }
        let url = format!("{}/api/scores?map={}&version={}&players={players}", base(), enc(map), enc(version));
        let slot = self.board.clone();
        get_json::<Board>(url, move |r| {
            if let Ok(mut g) = slot.lock() {
                if g.0 == key {
                    g.1 = match r {
                        Ok(b) => Status::Done(b),
                        Err(e) => Status::Failed(e),
                    };
                }
            }
        });
    }

    /// Essais de l'interface : classement fictif.
    pub fn force(&self, map: &str, version: &str, players: usize, status: Status<Board>) {
        if let Ok(mut g) = self.board.lock() {
            *g = ((map.to_string(), version.to_string(), players), status);
        }
    }

    /// Oublie le classement en memoire (nouvelle lecture au prochain affichage).
    pub fn refresh(&self) {
        if let Ok(mut g) = self.board.lock() {
            g.1 = Status::Idle;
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
    /// `id`/`key` : la sauvegarde liee (Join : le code saisi) ; `data` : le code d'export du profil.
    pub fn cloud(&self, op: CloudOp, id: &str, key: &str, data: Option<String>) -> Option<()> {
        let mut g = self.cloud.lock().ok()?;
        // reponse precedente pas encore lue (en partie) : elle n'est pas ecrasee
        if !matches!(g.1, Status::Idle) {
            return None;
        }
        *g = (op, Status::Busy);
        drop(g);
        let (method, path) = match op {
            CloudOp::Create => ("POST", String::new()),
            CloudOp::Fetch => ("GET", format!("/{}", enc(id))),
            CloudOp::Push => ("PUT", format!("/{}", enc(id))),
            CloudOp::Delete => ("DELETE", format!("/{}", enc(id))),
            CloudOp::Code => ("POST", format!("/{}/link", enc(id))),
            CloudOp::Join => ("POST", format!("/link/{}", enc(id))),
        };
        let body = data.map(|d| serde_json::json!({ "data": d }).to_string());
        let slot = self.cloud.clone();
        request_json::<CloudReply>(method, format!("{}/api/save{path}", base()), key.to_string(), body, move |r| {
            if let Ok(mut g) = slot.lock() {
                g.1 = match r {
                    Ok(rep) if rep.ok => Status::Done(rep),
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

    /// Sauvegarde en ligne contre un serveur local (meme commande que submit_then_read) : creation, code de
    /// liaison, liaison d'un « autre appareil », envoi, relecture, effacement.
    #[test]
    #[ignore]
    fn cloud_link_roundtrip() {
        let o = Online::default();
        let run = |op: CloudOp, id: &str, key: &str, data: Option<String>| -> Result<CloudReply, String> {
            o.cloud(op, id, key, data).expect("libre");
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
        let made = run(CloudOp::Create, "", "", Some(p.export_code())).unwrap();
        assert_eq!(made.rev, 1);
        let code = run(CloudOp::Code, &made.id, &made.key, None).unwrap().code;
        assert_eq!(code.len(), 6);
        let joined = run(CloudOp::Join, &code, "", None).unwrap();
        assert_eq!((joined.id.as_str(), joined.key.as_str()), (made.id.as_str(), made.key.as_str()));
        assert_eq!(crate::profile::Profile::import_code(&joined.data).unwrap().rupees, 123);
        // un code ne sert qu'une fois
        assert!(run(CloudOp::Join, &code, "", None).is_err());
        p.rupees = 456;
        assert_eq!(run(CloudOp::Push, &made.id, &made.key, Some(p.export_code())).unwrap().rev, 2);
        let got = run(CloudOp::Fetch, &made.id, &made.key, None).unwrap();
        assert_eq!((got.rev, crate::profile::Profile::import_code(&got.data).unwrap().rupees), (2, 456));
        assert_eq!(run(CloudOp::Fetch, &made.id, &"0".repeat(32), None).unwrap_err(), "not_found");
        run(CloudOp::Delete, &made.id, &made.key, None).unwrap();
        assert_eq!(run(CloudOp::Fetch, &made.id, &made.key, None).unwrap_err(), "not_found");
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
            score: crate::profile::score(1200, 420.25, 1, false, 1.0, Some(1.0)),
            time: 420.25,
            kills: 1200,
            level: 30,
            bosses: 1,
            won: false,
            character: "link".into(),
            difficulty: 1,
            mult: 1.0,
            kw: Some(1.0),
            title: 0,
            players: 1,
            team: Vec::new(),
        };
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
        o.fetch("lost_woods", "", 1);
        wait(&|| !matches!(o.board().1, Status::Busy | Status::Idle));
        let (_, b) = o.board();
        let Status::Done(b) = b else { panic!("{b:?}") };
        assert!(b.scores.iter().any(|e| e.name == "Essai"), "{b:?}");
    }
}
