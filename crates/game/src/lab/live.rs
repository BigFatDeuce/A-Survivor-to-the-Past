//! Le banc a l'ecran : ce que la page du labo demande (`research/lab/live.html`, ou `--banc` sur ordinateur) et ce que le jeu lui
//! rend. Le dessin est dans `game/bench_view.rs`.
use super::bench::{self, Bench, Setup};
use serde::Deserialize;
use sim::glam::Vec2;
use sim::probe::{Shape, Touch, BURN};
use sim::{Event, World};
use std::cell::RefCell;

/// Ce qui se montre par-dessus le jeu.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct View {
    /// Formes testees par la simulation, et corps des ennemis.
    pub zones: bool,
    pub bodies: bool,
    /// Trace de tout ce qui a ete couvert.
    pub area: bool,
    /// Cercles de distance.
    pub rings: bool,
    pub numbers: bool,
    pub zoom: f32,
    pub speed: f32,
    pub paused: bool,
    /// Volume des sons (0 : muet).
    pub sound: f32,
}

impl Default for View {
    fn default() -> Self {
        View { zones: true, bodies: true, area: false, rings: true, numbers: true, zoom: 1.0, speed: 1.0, paused: false, sound: 0.0 }
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub enum Cmd {
    Setup(Box<Setup>),
    View(View),
    /// Avance d'autant de pas, en pause.
    Step(u32),
}

/// Pas pendant lesquels un coup reste visible.
const FADE: u64 = 20;

pub struct Live {
    pub setup: Setup,
    pub bench: Bench,
    pub view: View,
    /// Formes encore visibles, et le pas ou elles ont ete testees.
    pub shapes: Vec<(Shape, u64)>,
    /// Ennemis touches, et quand.
    pub hits: Vec<(Vec2, u64)>,
}

impl Live {
    pub fn new(setup: Setup, bench: Bench, view: View) -> Live {
        Live { setup, bench, view, shapes: vec![], hits: vec![] }
    }

    /// Apres un pas : garde ce qui doit rester visible.
    pub fn note(&mut self, now: u64, events: &[Event]) {
        self.shapes.retain(|&(s, t)| now - t < Self::life(s.touch));
        self.shapes.extend(self.bench.shapes.iter().map(|&s| (s, now)));
        self.hits.retain(|h| now - h.1 < FADE);
        self.hits.extend(events.iter().filter_map(|e| if let Event::EnemyHit { pos, .. } = e { Some((*pos, now)) } else { None }));
    }

    fn life(t: Touch) -> u64 {
        match t {
            Touch::Contact => 1,
            Touch::Blow => FADE,
            Touch::Burn => BURN,
        }
    }

    /// 1 : a l'instant ; 0 : va disparaitre. Un contact dure un pas : toujours plein.
    pub fn fresh(s: &Shape, age: u64) -> f32 {
        if s.touch == Touch::Blow { 1.0 - age as f32 / FADE as f32 } else { 1.0 }
    }

    pub fn state(&self, w: &World) -> String {
        let mut v = self.bench.report(w);
        let o = v.as_object_mut().expect("bilan");
        let close = w.horde.pos.iter().filter(|p| (**p - w.player.pos).length() < 160.0).count();
        o.insert("sheet".into(), bench::sheet(w));
        o.insert("around".into(), close.into());
        o.insert("ticks".into(), w.ticks.into());
        v.to_string()
    }
}

thread_local! {
    static INBOX: RefCell<Vec<Cmd>> = const { RefCell::new(vec![]) };
    static STATE: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn inbox() -> Vec<Cmd> {
    INBOX.take()
}

pub fn publish(s: String) {
    STATE.replace(s);
}

/// Reglages de depart : `{"setup": {...}, "view": {...}}`.
pub fn first(text: &str) -> (Setup, View) {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct First {
        setup: Setup,
        view: View,
    }
    let f: First = serde_json::from_str(text).unwrap_or_else(|e| panic!("banc : {e}"));
    (f.setup, f.view)
}

/// `window.banc` : la page parle au jeu par du texte JSON ; chaque fonction rend du texte.
#[cfg(target_arch = "wasm32")]
pub mod page {
    use super::*;
    use sim::defs::Content;
    use std::path::Path;
    use wasm_bindgen::closure::Closure;

    fn put(o: &js_sys::Object, name: &str, f: impl Fn(String) -> String + 'static) {
        let f = Closure::<dyn Fn(String) -> String>::new(f);
        js_sys::Reflect::set(o, &name.into(), f.as_ref()).expect("banc");
        f.forget();
    }

    fn send(c: Result<Cmd, String>) -> String {
        match c {
            Ok(c) => {
                INBOX.with_borrow_mut(|i| i.push(c));
                String::new()
            }
            Err(e) => e,
        }
    }

    fn read<T: for<'a> Deserialize<'a>>(s: &str) -> Result<T, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    fn share(o: js_sys::Object) {
        js_sys::Reflect::set(&js_sys::global(), &"banc".into(), &o).expect("banc");
    }

    /// Dans la page : le jeu a l'ecran.
    pub fn screen() {
        let o = js_sys::Object::new();
        put(&o, "set", |s| send(read::<Setup>(&s).map(|s| Cmd::Setup(Box::new(s)))));
        put(&o, "view", |s| send(read(&s).map(Cmd::View)));
        put(&o, "step", |s| send(Ok(Cmd::Step(s.parse().unwrap_or(1)))));
        put(&o, "state", |_| STATE.with_borrow(String::clone));
        share(o);
    }

    #[derive(Deserialize)]
    struct Ask {
        setup: Setup,
        #[serde(default)]
        secs: f32,
        #[serde(default)]
        seeds: u64,
        #[serde(default)]
        zone: bool,
        #[serde(default)]
        ways: u32,
    }

    /// Dans un fil du navigateur : mesures sans image.
    pub fn worker() {
        let c = crate::content::load_content(Path::new(""));
        let atlas = engine::vfs::read_string(Path::new("assets/gen/atlas.ron")).unwrap_or_default();
        let shot_hit = crate::lab::shot_sizes(&c, &atlas);
        // ce que le jeu peut donner de mieux dans chaque caracteristique, et le rang de chaque relique
        let meta = crate::meta::Meta::load(Path::new(""));
        let tiers: std::collections::HashMap<&str, usize> = meta.relics.iter().map(|r| (r.id.as_str(), crate::meta::relic_tier(r))).collect();
        let most = serde_json::json!({ "stats": crate::lab::most(&c, &meta), "tiers": tiers }).to_string();
        let c = std::rc::Rc::new((crate::lab::lite(&c, &["link"]), shot_hit));
        let o = js_sys::Object::new();
        put(&o, "most", move |_| most.clone());
        let ask = |name: &str, f: fn(&Content, &[f32], Ask) -> serde_json::Value| {
            let c = c.clone();
            put(&o, name, move |s| match read::<Ask>(&s) {
                Ok(a) => f(&c.0, &c.1, a).to_string(),
                Err(e) => serde_json::json!({ "error": e }).to_string(),
            });
        };
        ask("measure", |c, h, a| bench::measure(c, h, &a.setup, a.secs, a.seeds, a.zone));
        ask("distances", |c, h, a| serde_json::json!({ "at": bench::SPOTS, "dps": bench::distances(c, h, &a.setup, a.ways.max(1)) }));
        ask("ground", |c, h, a| bench::ground(c, h, &a.setup, a.secs));
        ask("sheet", |c, h, a| bench::sheet(&a.setup.world(c, h)));
        share(o);
    }
}
