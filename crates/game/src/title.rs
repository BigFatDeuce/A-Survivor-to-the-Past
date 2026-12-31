//! Ecran titre (decor du lac, logo a droite, menu a gauche) et ecran « A propos ».
//! Le decor est un pixel art 256x144 agrandi pour couvrir toute la fenetre, quel que soit son format.
use crate::hud::{frame_rect, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::{input_rects, NavIn};
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use serde::Deserialize;
use std::path::Path;

const SOFT: Color = rgb(228, 228, 244);
/// 1.4.2 : couleur du personnage du defi du jour dans le menu
const DAILY_NAME: Color = rgb(190, 160, 255);
const BG_W: f32 = 256.0;
const BG_H: f32 = 144.0;
/// Position voulue du centre du logo dans le decor (pixels du decor) : a droite, avant le chateau.
const LOGO_AT: Vec2 = Vec2::new(166.0, 70.0);
const LOGO_HALF_W: f32 = 41.0;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Nom de la version, change a chaque release : PNJ important pour une grosse mise a jour (x.y.0),
/// monstre de A Link to the Past pour une petite (x.y.z).
pub const CODENAME: &str = "Lanmola";

/// Entrees du menu titre ; `Update` n'apparait que lorsqu'une mise a jour est en cours ou possible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TitleItem {
    Play,
    /// Defi du jour (1.1.1) : ouvre son onglet des Classements.
    Daily,
    /// Coop en ligne : salle a creer ou a rejoindre.
    Coop,
    /// 1.6.0 : stages de The Minish Cap (un faux DLC : il est gratuit).
    Dlc,
    /// Joueur actif (nom et avatar) : ouvre l'ecran Joueurs.
    Players,
    Shop,
    /// Personnalisation (1.5.1) : statistiques, armes de depart et auras de chaque personnage.
    Custom,
    /// Recueil : bestiaire, armes, objets, fusions, galerie.
    Collection,
    /// Exploits : trophees et statistiques.
    Exploits,
    /// Classements (meilleurs scores locaux et mondiaux).
    Scores,
    Options,
    About,
    Update,
    Quit,
}

/// Liens de `data/links.ron`.
#[derive(Deserialize, Default, Clone)]
pub struct Links {
    pub discord: String,
    pub github: String,
    pub website: String,
    #[allow(dead_code)]
    pub releases: String,
}

impl Links {
    pub fn load(root: &Path) -> Links {
        let p = root.join("data/links.ron");
        engine::vfs::read_string(&p)
            .and_then(|t| ron::from_str(&t).map_err(|e| log::warn!("{} : {e}", p.display())).ok())
            .unwrap_or_default()
    }

    /// Ouvre un lien dans le navigateur ; renvoie faux en cas d'echec.
    pub fn open(url: &str) -> bool {
        if url.is_empty() {
            return false;
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::window().and_then(|w| w.open_with_url_and_target(url, "_blank").ok().flatten()).is_some()
        }
        // Android : Intent ACTION_VIEW par JNI (NativeActivity, pas de code Java), comme le presse-papiers
        #[cfg(target_os = "android")]
        {
            use jni::{jni_sig, jni_str, objects::JObject, JValue, JavaVM};
            let ctx = ndk_context::android_context();
            let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) };
            let r = vm.attach_current_thread(|env| {
                let run = |env: &mut jni::Env<'_>| -> jni::errors::Result<()> {
                    let context = unsafe { JObject::from_raw(env, ctx.context().cast()) };
                    let s = env.new_string(url)?;
                    let uri = env
                        .call_static_method(jni_str!("android/net/Uri"), jni_str!("parse"), jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"), &[(&s).into()])?
                        .l()?;
                    let action = env.new_string("android.intent.action.VIEW")?;
                    let intent = env.new_object(jni_str!("android/content/Intent"), jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"), &[(&action).into(), (&uri).into()])?;
                    // FLAG_ACTIVITY_NEW_TASK
                    env.call_method(&intent, jni_str!("addFlags"), jni_sig!("(I)Landroid/content/Intent;"), &[JValue::Int(0x1000_0000)])?;
                    env.call_method(&context, jni_str!("startActivity"), jni_sig!("(Landroid/content/Intent;)V"), &[(&intent).into()])?;
                    Ok(())
                };
                let r = run(env);
                if env.exception_check() {
                    env.exception_clear();
                }
                r
            });
            r.map_err(|e| log::warn!("ouverture de {url} impossible : {e}")).is_ok()
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        match open::that_detached(url) {
            Ok(()) => true,
            Err(e) => {
                log::warn!("ouverture de {url} impossible : {e}");
                false
            }
        }
    }
}

pub struct TitleVis {
    pub bg: AnimId,
    drop: AnimId,
    splash: AnimId,
    /// 1.5.0 : introduction d'ALttP sur le logo : triangle, Z, epee, Z et epee, reflet, eclats (+, x)
    pub tri: AnimId,
    z: AnimId,
    sword: AnimId,
    front: AnimId,
    gleam: AnimId,
    glints: [AnimId; 2],
    crystal: AnimId,
    /// Bouton « DLC » : le chapeau, puis les trois lettres.
    dlc: [AnimId; 4],
    /// Temps ecoule depuis le debut de l'introduction : une fois par lancement, au premier ecran titre (`DONE` avant :
    /// logo complet). Les retours au titre ne la recommencent pas.
    pub intro: f32,
    /// 1.5.0 : pluie en plus (0 a 1 : jusqu'au double), quand tous les Sceaux sont choisis.
    pub rain: f32,
    /// Ganon vaincu (dernier stage gagne par ce joueur) : temps depuis lequel le titre le sait.
    pub champion: Option<f32>,
    /// 1.5.0 : troisieme prestige : l'orage est fini depuis ce temps (soleil et arc-en-ciel), le decor est seul, sans logo.
    pub sun: Option<f32>,
    /// 1.5.3 : Triforce rouge : lune de sang et fumee du Fleau autour du logo, a la place des cristaux.
    pub dark: bool,
    /// Fin de sa scene : le decor seul, sans logo, sous la lune de sang, depuis ce temps.
    pub gloom: Option<f32>,
}

impl TitleVis {
    pub fn new(ctx: &Ctx) -> TitleVis {
        let a = &ctx.atlas;
        TitleVis {
            bg: a.get("title_bg", "0"),
            drop: a.get("fx_rain_drop", "0"),
            splash: a.get("fx_rain_splash", "0"),
            tri: a.get("title_tri", "0"),
            z: a.get("title_z", "0"),
            sword: a.get("title_sword", "0"),
            front: a.get("title_front", "0"),
            gleam: a.get("title_gleam", "0"),
            glints: [a.get("title_glint", "0"), a.get("title_glint_x", "0")],
            crystal: a.get("icon_crystal", "0"),
            dlc: ["hat", "d", "l", "c"].map(|x| a.get("mc_dlc", x)),
            intro: DONE,
            rain: 0.0,
            champion: None,
            sun: None,
            dark: false,
            gloom: None,
        }
    }
}

/// Premier eclair (s) puis intervalle entre deux eclairs (s, minimum + variation).
const STRIKE_FIRST: f32 = 4.5;
const STRIKE_GAP: (f32, u32) = (9.0, 9);
/// Le tonnerre suit l'eclair de peu (orage proche).
pub const THUNDER_DELAY: f32 = 0.3;

/// Dernier eclair avant `t` : (numero, instant). Sans etat, tout se deduit du temps.
pub fn strike_before(t: f32) -> Option<(u32, f32)> {
    let mut at = STRIKE_FIRST;
    if t < at {
        return None;
    }
    let mut k = 0;
    loop {
        let next = at + STRIKE_GAP.0 + (hash(k, 77) % STRIKE_GAP.1) as f32;
        if next > t {
            return Some((k, at));
        }
        at = next;
        k += 1;
    }
}

/// Intensite de l'eclair (0..1) : double eclat bref puis decroissance.
fn flash(t: f32) -> f32 {
    let Some((_, at)) = strike_before(t) else { return 0.0 };
    match t - at {
        d if d < 0.06 => 1.0,
        d if d < 0.13 => 0.15,
        d if d < 0.22 => 0.75,
        d if d < 0.8 => 0.75 * (1.0 - (d - 0.22) / 0.58),
        _ => 0.0,
    }
}

/// Placement de l'ecran titre pour une taille de vue.
pub struct Layout {
    /// Agrandissement du decor (pixels logiques par pixel du decor).
    pub k: f32,
    pub bg_pos: Vec2,
    pub logo: Vec2,
    /// Grands caracteres (vue assez large).
    pub big: bool,
    pub left: f32,
    pub title_y: f32,
    pub items: Vec<(Vec2, Vec2)>,
}

/// Haut du texte du pied de page (« fan game », bouton Nouveautes, version), depuis le bas de la vue.
pub const FOOT: f32 = 22.0;

/// Bouton « Nouveautes » du pied de page, a gauche de la version, texte sur la meme ligne qu'elle.
pub fn changelog_button(view: Vec2, font: &assetkit::meta::Font, label: &str) -> (Vec2, Vec2) {
    let vw = font.measure(&format!("{VERSION} {CODENAME}")) as f32;
    // 20 de haut (comme les onglets du panneau) : le texte, centre (`hud::mid_y`), reste sur la ligne du pied
    let size = Vec2::new(font.measure(label) as f32 + 16.0, BUTTON_H);
    (Vec2::new(view.x - 10.0 - vw - 10.0 - size.x, view.y - FOOT - 3.0).round(), size)
}

/// Panneau du haut a droite (1.2.1) : deux onglets (defi du jour, derniers records du monde) et la liste.
/// Absent si la vue est trop petite.
pub struct Panel {
    pub tabs: [(Vec2, Vec2); 2],
    pub body: (Vec2, Vec2),
}

pub const PANEL_ROWS: usize = 5;
/// Hauteur des onglets du panneau et du bouton Nouveautes : majuscules et ombre a 3 pixels du cadre.
const BUTTON_H: f32 = 20.0;
/// Hauteur d'une ligne du panneau (nom et score, puis la ligne grise), separation comprise.
const PANEL_ROW_H: f32 = 50.0;
/// Espace entre deux lignes (le trait de separation est au milieu) et marge du haut et du bas du panneau.
const PANEL_GAP: f32 = 6.0;

/// `rows` : lignes affichees (le cadre s'arrete sous la derniere, au moins la hauteur d'un message).
pub fn panel_layout(view: Vec2, rows: usize) -> Option<Panel> {
    // 4:3 (480 de large) compris : le panneau tient a droite du menu
    if view.x < 470.0 || view.y < 300.0 {
        return None;
    }
    let w = 204.0;
    let p = Vec2::new(view.x - 8.0 - w, 8.0);
    let tw = (w - 2.0) * 0.5;
    Some(Panel {
        tabs: [(p, Vec2::new(tw, BUTTON_H)), (p + Vec2::new(tw + 2.0, 0.0), Vec2::new(tw, BUTTON_H))],
        body: (p + Vec2::new(0.0, BUTTON_H + 2.0), Vec2::new(w, PANEL_GAP + rows.clamp(1, PANEL_ROWS) as f32 * PANEL_ROW_H)),
    })
}

/// 1.2.2 : ligne `i` du panneau (cadre du choix, zone du clic).
pub fn panel_row(pl: &Panel, i: usize) -> (Vec2, Vec2) {
    // cadre du choix dans la ligne, coins (3 px dehors) compris : rien ne deborde sur l'onglet ni sur la voisine
    let (bp, bs) = pl.body;
    (Vec2::new(bp.x + 6.0, bp.y + PANEL_GAP + i as f32 * PANEL_ROW_H), Vec2::new(bs.x - 12.0, PANEL_ROW_H - PANEL_GAP))
}

/// Ligne du panneau : nom (deja mis en forme), score, et sous-ligne grise (stage du record).
pub struct PanelRow {
    pub name: String,
    pub score: String,
    pub sub: String,
}

/// Contenu du panneau : onglet choisi, ses lignes, ou un message (chargement, hors ligne, vide).
pub struct PanelView<'a> {
    pub tab: usize,
    /// Replie : seulement les onglets.
    pub open: bool,
    pub labels: [&'a str; 2],
    pub rows: &'a [PanelRow],
    pub msg: &'a str,
    /// Secondes depuis l'arrivee de ces lignes (1.2.2 : elles entrent une a une).
    pub age: f32,
}

impl Layout {
    /// Nom du jeu : a droite du bouton « DLC ».
    fn title_x(&self) -> f32 {
        self.left.max(74.0)
    }
}

pub fn layout(view: Vec2, n: usize) -> Layout {
    let k = (view.x / BG_W).max(view.y / BG_H);
    let bg_pos = ((view - Vec2::new(BG_W, BG_H) * k) * 0.5).round();
    // le logo reste visible quand le decor est rogne (4:3) et ne touche pas le menu
    let right_edge = (view.x - bg_pos.x) / k;
    let lx = LOGO_AT.x.min(right_edge - LOGO_HALF_W - 4.0);
    let logo = (bg_pos + Vec2::new(lx, LOGO_AT.y) * k).round();
    let mut big = view.x >= 560.0;
    let left = (view.x * 0.07).round().max(14.0);
    let title_y = (view.y * 0.06).round();
    let item_w = (logo.x - LOGO_HALF_W * k - left - 4.0).clamp(140.0, 260.0);
    // menu long (mise a jour, petite fenetre) : on remonte jusque sous le nom du jeu, on resserre,
    // et si les grands caracteres n'y tiennent plus, nom du jeu et menu passent en petits caracteres
    // 1.2.1 : pied de page remonte (bouton Nouveautes) : 6 pixels de plus sous le menu
    let foot = view.y - FOOT - 14.0;
    let nf = n.max(1) as f32;
    let place = |big: bool| -> (f32, f32) {
        let item_h: f32 = if big { 30.0 } else { 22.0 };
        let y0 = (view.y * 0.44).round();
        if y0 + nf * item_h <= foot {
            return (y0, item_h);
        }
        // bas de l'encre du nom du jeu (2 lignes de 14, ombre comprise) + 6 d'ecart + 12 de cadre au-dessus
        // du premier choix : le cadre du menu ne recouvre plus le nom
        let top = title_y + 2.0 * 14.0 * if big { 3.0 } else { 2.0 } + 18.0;
        let y0 = (foot - nf * item_h).max(top);
        (y0, item_h.min(((foot - y0) / nf).floor()).max(18.0))
    };
    let (mut y0, mut item_h) = place(big);
    if big && item_h < 28.0 {
        big = false;
        (y0, item_h) = place(false);
    }
    let items = (0..n)
        .map(|i| (Vec2::new(left - 8.0, y0 + i as f32 * item_h - 4.0), Vec2::new(item_w, item_h - 4.0)))
        .collect();
    Layout { k, bg_pos, logo, big, left, title_y, items }
}

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0xc2b2_ae3d);
    h ^ (h >> 13)
}

/// Decor + logo + scintillements (commun au titre et a « A propos »).
fn draw_scene(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, l: &Layout, t: f32) {
    let atlas = &ctx.atlas;
    list.set(Space::Ui, Blend::Alpha);
    list.frame(atlas.frame(v.bg, 0.0), l.bg_pos, &Params::default().scale(Vec2::splat(l.k)));
    // ciel d'orage : decor assombri et bleui, eclaire par les eclairs
    let white = &atlas.white;
    let calm = v.sun.map_or(0.0, |s| (s / 1.2).clamp(0.0, 1.0));
    let f = flash(t) * (1.0 - calm);
    let evil = v.dark || v.gloom.is_some();
    let night = if evil { [0.024, 0.001, 0.005, 0.87] } else { [0.03, 0.05, 0.14, 0.42] };
    list.rect(white, Vec2::ZERO, ctx.view, [night[0], night[1], night[2], night[3] * (1.0 - f * if evil { 0.35 } else { 0.8 }) * (1.0 - calm)]);
    if f > 0.0 {
        // l'eclair illumine le decor (le logo reste net)
        list.set(Space::Ui, Blend::Add);
        list.rect(white, Vec2::ZERO, ctx.view, if evil { [0.9, 0.03, 0.05, 0.22 * f] } else { [0.7, 0.75, 1.0, 0.22 * f] });
        list.set(Space::Ui, Blend::Alpha);
    }
    if let Some(s) = v.sun {
        draw_sun(list, ctx, l, calm, ((s - 0.6) / 1.8).clamp(0.0, 1.0));
        if calm < 1.0 {
            draw_rain(list, ctx, v, l, t);
        }
        return;
    }
    if evil {
        list.set(Space::Ui, Blend::Add);
        list.rect(white, Vec2::ZERO, ctx.view, [0.20, 0.002, 0.008, 0.28 + 0.06 * (t * 0.9).sin()]);
        list.set(Space::Ui, Blend::Alpha);
    }
    if v.gloom.is_some() {
        draw_rain(list, ctx, v, l, t);
        return;
    }
    let bob = ((t * 1.4).sin() * 1.5).round();
    let logo_pos = l.logo + Vec2::new(0.0, bob);
    // Ganon vaincu : les cristaux viennent une fois l'epee plantee
    let won = v.champion.map(|c| c.min(v.intro - SWORD_SET));
    if v.dark {
        // l'epee plantee, la fumee pousse autour de la Triforce, qui reste d'or
        let since = v.intro - SWORD_SET;
        let grow = (since / 2.5).clamp(0.0, 1.0);
        let smoke = |list: &mut DrawList, front: bool| crate::malice::swirl(list, white, logo_pos, l.k, 62.0, t, front, grow);
        smoke(list, false);
        draw_logo(list, ctx, v, l.k, logo_pos, v.intro);
        smoke(list, true);
        draw_rain(list, ctx, v, l, t);
        crate::malice::embers(list, white, ctx.view, t, 90, 1.0);
        return;
    }
    draw_crystals(list, ctx, v, l.k, logo_pos, won, false);
    draw_logo(list, ctx, v, l.k, logo_pos, v.intro);
    draw_crystals(list, ctx, v, l.k, logo_pos, won, true);
    draw_rain(list, ctx, v, l, t);
}

/// Lumiere chaude, et l'arc-en-ciel qui se dessine de gauche a droite (`sweep` : 0 a 1) au-dessus du lac.
fn draw_sun(list: &mut DrawList, ctx: &Ctx, l: &Layout, calm: f32, sweep: f32) {
    let white = &ctx.atlas.white;
    list.set(Space::Ui, Blend::Add);
    list.rect(white, Vec2::ZERO, ctx.view, [0.30, 0.22, 0.08, 0.35 * calm]);
    // un peu a gauche : son pied droit tombe avant le mur du chateau
    let c = Vec2::new(ctx.view.x * 0.43, l.bg_pos.y + LAKE.0 * l.k);
    let r0 = (ctx.view.x * 0.38).min(c.y - 14.0);
    const BANDS: usize = 7;
    let steps = (r0 * 1.6) as usize;
    for i in 0..=(steps as f32 * sweep) as usize {
        let d = Vec2::from_angle(std::f32::consts::PI * (1.0 + i as f32 / steps as f32));
        for b in 0..BANDS {
            let col = crate::worldrec::rainbow(b as f32 / BANDS as f32 * 0.8);
            let p = (c + d * Vec2::new(ctx.view.x * 0.38 / r0, 1.0) * (r0 - b as f32 * 3.0)).round();
            list.rect(white, p, Vec2::new(4.0, 3.0), with_alpha(col, 0.16));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Images par seconde du triangle qui approche ; les trois se posent, le Z apparait, l'epee tombe.
const TRI_FPS: f32 = 50.0;
const TRI_SET: f32 = 171.0 / TRI_FPS;
const Z_AT: f32 = TRI_SET + 0.35;
const SWORD_AT: f32 = Z_AT + 0.75;
const SWORD_FALL: f32 = 0.22;
const SWORD_SET: f32 = SWORD_AT + SWORD_FALL;
/// Ensuite, toutes les `LOOP` secondes : reflet sur la lame puis un tour des trois triangles.
const LOOP: f32 = 14.0;
/// Introduction finie, logo au repos.
pub const DONE: f32 = SWORD_SET + 1.0;
const GLEAM_AT: f32 = 4.0;
const TURN_AT: f32 = 10.0;
/// Images du dernier quart de tour (tranche -> face) : jouees a l'envers puis a l'endroit, un tour sur place.
const TURN: usize = 13;
/// Triangles (centre, pixels du logo) : haut, gauche, droite (retourne), et d'ou ils arrivent. Centres sur l'axe de l'epee,
/// un pixel a gauche du milieu du logo.
const TRIANGLES: [(Vec2, Vec2); 3] =
    [(Vec2::new(-1.0, -22.0), Vec2::new(0.0, -80.0)), (Vec2::new(-21.0, 19.0), Vec2::new(-175.0, 40.0)), (Vec2::new(19.0, 19.0), Vec2::new(100.0, 70.0))];
/// Points du logo ou un eclat peut naitre (pommeau, garde, coins du Z, pointes des triangles, pointe de l'epee).
const GLINTS: [Vec2; 10] = [
    Vec2::new(-1.0, -59.0),
    Vec2::new(-14.0, -36.0),
    Vec2::new(13.0, -36.0),
    Vec2::new(-15.0, -20.0),
    Vec2::new(18.0, -20.0),
    Vec2::new(-20.0, 1.0),
    Vec2::new(20.0, 1.0),
    Vec2::new(-39.0, 36.0),
    Vec2::new(39.0, 36.0),
    Vec2::new(-19.0, 37.0),
];

/// Cristaux des sept Sages (joueur qui a vaincu Ganon) : ils arrivent du ciel l'un apres l'autre puis tournent autour
/// de l'epee, comme devant la tour de Ganon. `front` : moitie de la ronde qui passe devant le logo.
fn draw_crystals(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, k: f32, logo: Vec2, t: Option<f32>, front: bool) {
    const N: usize = 7;
    const PERIOD: f32 = 10.0;
    const FLY: f32 = 0.9;
    let Some(t) = t else { return };
    let one = Params::default().scale(Vec2::splat(k));
    for n in 0..N {
        let age = t - 0.8 - n as f32 * 0.3;
        if age < 0.0 {
            continue;
        }
        let a = (t / PERIOD + n as f32 / N as f32).fract() * std::f32::consts::TAU;
        let near = a.sin() >= 0.0;
        if (near || age < FLY) != front {
            continue;
        }
        let ring = Vec2::new(a.cos() * 41.0, 14.0 + a.sin() * 13.0);
        let e = 1.0 - (age / FLY).min(1.0);
        let p = logo + (ring + Vec2::new(a.cos() * 30.0, -150.0) * e * e).round() * k;
        // facettes retournees tour a tour : le cristal scintille ; plus sombre derriere le logo
        let c = if front { WHITE } else { [0.72, 0.72, 0.85, 1.0] };
        list.frame(ctx.atlas.frame(v.crystal, 0.0), p, &one.flip((t * 3.0 + n as f32 * 0.37).fract() < 0.5).color(c));
        // eclat en prenant sa place, puis a chaque passage devant l'epee
        let pass = (a / std::f32::consts::TAU - 0.25) * PERIOD;
        let glint = ctx.atlas.anim(v.glints[n % 2]);
        let g = if age < FLY + 1.0 { age - FLY } else { pass };
        if g >= 0.0 && g * glint.fps < glint.frames.len() as f32 {
            list.frame(ctx.atlas.frame(v.glints[n % 2], g), p, &one);
        }
    }
}

/// Couleurs d'un triangle, en lumiere lineaire : face, contour.
type Pal = ([f32; 3], [f32; 3]);
/// Or (248, 208, 0) et brun (104, 80, 0) de la planche.
const GOLDEN: Pal = ([0.941, 0.639, 0.0], [0.139, 0.078, 0.0]);
/// 1.5.3 : Triforce rouge.
const CURSED: Pal = ([0.23, 0.004, 0.012], [0.035, 0.001, 0.004]);
/// Triangle eteint (prestige pas encore gagne).
const ASLEEP: Pal = ([0.105, 0.1, 0.13], [0.022, 0.02, 0.03]);

/// 1.5.0 : triangle d'or dessine pixel par pixel, miroir exact autour de `axis` (celui de la planche ne l'est pas : ses bords
/// alternent d'un cote a l'autre, et l'agrandir ou le reduire perd des pixels). `n` : demi-base, soit 2n + 1 lignes et 2n + 1
/// pixels de large ; `even` : un de plus, pour un axe entre deux pixels. `k` : taille du pixel, meme pas entiere (chaque bord
/// est arrondi a l'ecran, pareil des deux cotes) ; `turn` : angle du tour sur place.
#[allow(clippy::too_many_arguments)]
fn gold_triangle(list: &mut DrawList, white: &assetkit::meta::Frame, axis: f32, top: f32, (n, even): (i32, bool), k: f32, turn: f32, alpha: f32, (gold, dark): Pal) {
    let (sin, cos) = turn.sin_cos();
    let edge = if n >= 16 { 2 } else { 1 };
    // tranche visible pendant le tour, d'un cote puis de l'autre
    let side = (n as f32 * 0.35 * sin.abs()).round();
    let half = axis.rem_euclid(1.0);
    // demi-largeur a l'ecran de `w` pixels
    let ext = |w: f32| ((w * 0.5 * k - half).round() + half).max(0.0);
    for r in 0..=2 * n {
        let w = (2 * (r / 2) + 1 + even as i32) as f32;
        let (y0, y1) = (top + (r as f32 * k).round(), top + ((r + 1) as f32 * k).round());
        let mut bar = |x0: f32, x1: f32, c: [f32; 3]| {
            if x1 > x0 {
                list.rect(white, Vec2::new(x0, y0), Vec2::new(x1 - x0, y1 - y0), [c[0], c[1], c[2], alpha]);
            }
        };
        let face = r <= 2 * n - edge;
        if side == 0.0 {
            let e = ext(w);
            bar(axis - e, axis + e, dark);
            let inner = w - 2.0 * edge as f32;
            if face && inner > 0.0 {
                let e = ext(inner);
                bar(axis - e, axis + e, gold);
            }
        } else {
            let fw = (w * cos.abs()).round().max(1.0);
            let x = (axis - (fw + side) * 0.5 * k).round();
            let at = |q: f32| x + (q * k).round();
            bar(at(0.0), at(fw + side), dark);
            if face {
                let from = if sin * cos > 0.0 { 1.0 } else { side };
                let light = 0.6 + 0.4 * cos.abs();
                bar(at(from), at(from + fw - 1.0), gold.map(|v| v * light));
            }
        }
    }
}

/// 1.5.0 : Triforce animee, seule (choix du stage, record du monde), centree en `c` : ses triangles font un tour l'un
/// apres l'autre toutes les 3 s ; `fly` (0 a 1) : ils arrivent d'abord en tournant. `n` : demi-base d'un triangle, en
/// pixels ; la Triforce fait 4n + 2 de haut. Les pointes tombent exactement sur les coins, des deux cotes pareil.
pub fn triforce(list: &mut DrawList, ctx: &Ctx, c: Vec2, n: i32, t: f32, fly: Option<f32>, alpha: f32) {
    // au demi-pixel : un centre entre deux pixels prend un axe de deux pixels
    let cx = (c.x * 2.0).round() * 0.5;
    let even = cx.fract() == 0.0;
    let (rows, off) = ((2 * n + 1) as f32, (n + even as i32) as f32);
    let top = (c.y - rows).round();
    let e = fly.unwrap_or(1.0).clamp(0.0, 1.0);
    let far = (1.0 - e) * (1.0 - e);
    for (j, (home, from)) in [(Vec2::ZERO, Vec2::new(0.0, -3.0)), (Vec2::new(-off, rows), Vec2::new(-8.0, 1.0)), (Vec2::new(off, rows), Vec2::new(8.0, 1.0))].into_iter().enumerate() {
        let u = t.rem_euclid(3.0) - 0.8 - j as f32 * 0.15;
        let turn = if e < 1.0 {
            far * 5.0 * std::f32::consts::TAU
        } else if (0.0..1.0).contains(&u) {
            u * u * (3.0 - 2.0 * u) * std::f32::consts::TAU
        } else {
            0.0
        };
        let at = home + (from * n as f32 * far).round();
        gold_triangle(list, &ctx.atlas.white, cx + at.x, top + at.y, (n, even), 1.0, turn, alpha, GOLDEN);
    }
}

/// 1.5.0 : Triforce du prestige (`prestige_triforce`).
pub struct Tri {
    /// Demi-base d'un triangle, en pixels, et agrandissement.
    pub n: i32,
    pub k: f32,
    /// Triangles gagnes, de 0 (eteint) a 1 (or) : haut, gauche, droite.
    pub lit: [f32; 3],
    /// Elle cherche a s'eveiller : elle respire (temps), toujours grise.
    pub breath: Option<f32>,
    /// Vers le blanc, 0 a 1.
    pub glow: f32,
    /// Tour sur place des trois triangles.
    pub turn: f32,
    pub alpha: f32,
    /// 1.5.3 : l'or tourne au rouge sombre (0 a 1), et le souffle et l'eblouissement sont rouges.
    pub blood: f32,
    pub evil: bool,
}

impl Default for Tri {
    fn default() -> Tri {
        Tri { n: 10, k: 1.0, lit: [0.0; 3], breath: None, glow: 0.0, turn: 0.0, alpha: 1.0, blood: 0.0, evil: false }
    }
}

/// Souffle de la Triforce qui cherche a s'eveiller (0 a 1) : inspire lentement, retient, puis relache.
fn breath(t: f32) -> f32 {
    let u = (t / 3.2).fract();
    let s = |x: f32| x * x * (3.0 - 2.0 * x);
    if u < 0.45 {
        s(u / 0.45)
    } else if u < 0.58 {
        1.0
    } else {
        s(1.0 - (u - 0.58) / 0.42)
    }
}

/// Triforce du prestige, centree en `c` : triangles gagnes en or, les autres eteints.
pub fn prestige_triforce(list: &mut DrawList, ctx: &Ctx, c: Vec2, v: &Tri) {
    let white = &ctx.atlas.white;
    let b = v.breath.map_or(0.0, breath);
    let k = v.k * (1.0 + 0.05 * b);
    let cx = (c.x * 2.0).round() * 0.5;
    let even = cx.fract() == 0.0;
    let (rows, off) = (((2 * v.n + 1) as f32 * k).round(), ((v.n + even as i32) as f32 * k).round());
    let top = (c.y - rows).round();
    let mix = |a: [f32; 3], b: [f32; 3], u: f32| -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u) };
    if b > 0.0 {
        // halo pale autour d'elle, qui enfle avec le souffle
        // rouge : pose, pas ajoute a la lumiere (il virait au rose devant le ciel)
        list.set(Space::Ui, if v.evil { Blend::Alpha } else { Blend::Add });
        for r in 1..=if v.evil && v.n < 8 { 2 } else { 5 } {
            let n = 2 * v.n + 1 + r * 2;
            let h = (2 * n + 1) as f32 * k;
            let tint = if v.evil { [0.75, 0.0, 0.012] } else { [0.5, 0.45, 0.75] };
            gold_triangle(list, white, cx, (top + 2.0 * rows - h + 2.0 * r as f32 * k).round(), (n, even), k, 0.0, if v.evil { 0.09 } else { 0.05 } * b * v.alpha, (tint, tint));
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    for (j, at) in [Vec2::ZERO, Vec2::new(-off, rows), Vec2::new(off, rows)].into_iter().enumerate() {
        // eteint : gris, un peu plus clair a chaque souffle, comme une braise qui ne prend pas
        let wake = 0.75 * b * (0.85 + 0.15 * (v.breath.unwrap_or(0.0) * 9.0 + j as f32 * 2.0).sin());
        let grey = (mix(ASLEEP.0, [0.42, 0.4, 0.5], wake), mix(ASLEEP.1, [0.1, 0.09, 0.14], wake));
        let l = v.lit[j].clamp(0.0, 1.0);
        let on = (mix(GOLDEN.0, CURSED.0, v.blood), mix(GOLDEN.1, CURSED.1, v.blood));
        let hot = if v.evil { ([1.0, 0.10, 0.10], [0.8, 0.02, 0.05]) } else { ([1.0; 3], [1.0, 0.9, 0.6]) };
        let pal = (mix(mix(grey.0, on.0, l), hot.0, v.glow), mix(mix(grey.1, on.1, l), hot.1, v.glow));
        gold_triangle(list, white, cx + at.x, top + at.y, (v.n, even), k, v.turn, v.alpha, pal);
    }
}

/// Logo : l'introduction d'A Link to the Past, avec ses images. Les trois triangles d'or
/// arrivent en tournant et forment la Triforce, le Z apparait, l'Epee de legende tombe et s'y plante ; ensuite, reflet
/// sur la lame, tour des triangles et petits eclats. `t` : depuis le debut ; `k` : taille d'un pixel du decor.
pub fn draw_logo(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, k: f32, logo: Vec2, t: f32) {
    let atlas = &ctx.atlas;
    let one = Params::default().scale(Vec2::splat(k));
    // positions au pixel du decor pres, comme sur la console
    let at = |p: Vec2| logo + p.round() * k;
    let idle = (t - SWORD_SET).rem_euclid(LOOP);
    let steps = &atlas.anim(v.tri).frames;
    let last = steps.len() - 1;
    for (n, (home, from)) in TRIANGLES.iter().enumerate() {
        let turn = (idle - TURN_AT - n as f32 * 0.15) * 26.0;
        let (step, pos, back) = if t < TRI_SET {
            let e = (t / TRI_SET).clamp(0.0, 1.0);
            ((t * TRI_FPS) as usize, *home + (*from - *home) * (1.0 - e) * (1.0 - e), false)
        } else if t > SWORD_SET && turn >= 0.0 && turn < 2.0 * TURN as f32 {
            let q = turn as usize;
            (last - if q < TURN { q } else { 2 * TURN - 1 - q }, *home, q < TURN)
        } else {
            (last, *home, false)
        };
        // image de largeur impaire retournee : un pixel de decalage, a rattraper (les pointes tombent sur les coins)
        let (f, flip) = (&steps[step.min(last)], (n == 2) != back);
        list.frame(f, at(pos + Vec2::new(if flip { (f.w % 2) as f32 } else { 0.0 }, 0.0)), &one.flip(flip));
    }
    let shine = |list: &mut DrawList, id: AnimId, p: Vec2, a: f32| {
        list.set(Space::Ui, Blend::Add);
        list.frame(atlas.frame(id, 0.0), p, &one.color([1.0, 1.0, 1.0, a]));
        list.set(Space::Ui, Blend::Alpha);
    };
    // fondu par paliers, comme les palettes de la console
    let level = |a: f32| (a.clamp(0.0, 1.0) * 8.0).floor() / 8.0;
    let glint = |list: &mut DrawList, kind: usize, p: Vec2, age: f32| {
        let a = atlas.anim(v.glints[kind]);
        if age >= 0.0 && age * a.fps < a.frames.len() as f32 {
            list.frame(atlas.frame(v.glints[kind], age), at(p), &one);
        }
    };
    if t < TRI_SET {
        return;
    }
    // Triforce formee : un eclat a chaque pointe
    if t < Z_AT + 0.4 {
        for (n, p) in [Vec2::new(0.0, -41.0), GLINTS[7], GLINTS[8]].into_iter().enumerate() {
            glint(list, 0, p, t - TRI_SET - n as f32 * 0.08);
        }
    }
    if t < SWORD_SET {
        let a = level((t - Z_AT) / 0.5);
        if a > 0.0 {
            list.frame(atlas.frame(v.z, 0.0), logo, &one.color([1.0, 1.0, 1.0, a]));
        }
        if t >= SWORD_AT {
            let e = (t - SWORD_AT) / SWORD_FALL;
            list.frame(atlas.frame(v.sword, 0.0), at(Vec2::new(-0.5, -170.0 * (1.0 - e * e))), &one);
        }
        return;
    }
    list.frame(atlas.frame(v.front, 0.0), logo, &one);
    // l'epee se plante : le logo blanchit un instant
    let hit = t - SWORD_SET;
    if hit < 0.4 {
        shine(list, v.front, logo, level(1.0 - hit / 0.4));
        for (n, p) in [Vec2::new(-9.0, -20.0), Vec2::new(9.0, -20.0), Vec2::new(0.0, 60.0)].into_iter().enumerate() {
            glint(list, n % 2, p, hit - n as f32 * 0.05);
        }
    }
    // reflet qui descend la lame, eclat a la pointe
    let bands = &atlas.anim(v.gleam).frames;
    let g = (idle - GLEAM_AT) * 30.0;
    if g >= 0.0 && (g as usize) < bands.len() {
        let y = g as usize as f32 * 6.0 + 7.0 - 64.0;
        list.frame(&bands[g as usize], at(Vec2::new(0.0, y)), &one);
    }
    glint(list, 0, Vec2::new(0.0, 60.0), idle - GLEAM_AT - bands.len() as f32 / 30.0);
    // petits eclats, l'un apres l'autre
    let since = hit - 0.8;
    if since > 0.0 {
        let n = (since / 0.9) as u32;
        let h = hash(n, 21);
        glint(list, (h >> 9) as usize % 2, GLINTS[h as usize % GLINTS.len()], since - n as f32 * 0.9);
    }
}

/// Bande du lac dans le decor (pixels du decor) : seules les gouttes qui y tombent eclaboussent.
const LAKE: (f32, f32) = (104.0, 144.0);

/// Pluie de l'introduction d'ALttP : gouttes en biais, eclaboussures sur le lac.
/// Pixels a l'echelle du decor ; quantite proportionnelle a la surface de la vue.
fn draw_rain(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, l: &Layout, t: f32) {
    const SPEED: f32 = 290.0; // pixels du decor par seconde (vertical)
    const SLOPE: f32 = 0.5; // 8 pixels vers la gauche pour 16 vers le bas
    const SPLASH: f32 = 0.25;
    let k = l.k;
    let atlas = &ctx.atlas;
    let vw = ctx.view / k;
    let lake = (l.bg_pos.y / k + LAKE.0, (l.bg_pos.y / k + LAKE.1).min(vw.y));
    let base = (vw.x * vw.y / 210.0) as u32;
    let n = base + (base as f32 * v.rain).ceil() as u32;
    let n = v.sun.map_or(n, |s| (n as f32 * (1.0 - s / 1.2).max(0.0)) as u32);
    let drop = atlas.frame(v.drop, 0.0);
    let ps = Params::default().scale(Vec2::splat(k));
    list.set(Space::Ui, Blend::Add);
    for i in 0..n {
        // gouttes en plus : les dernieres venues apparaissent en fondu
        let a = if i < base { 1.0 } else { ((v.rain - (i - base) as f32 / base as f32) * 8.0).clamp(0.0, 1.0) };
        let cycle = 0.7 + (hash(i, 7) % 500) as f32 / 1000.0;
        let tt = t + (hash(i, 3) % 1000) as f32 / 1000.0 * cycle;
        let c = (tt / cycle).floor() as u32;
        let local = tt - c as f32 * cycle;
        let h = hash(c, i.wrapping_mul(31).wrapping_add(5));
        let fall = 0.22 + (h % 100) as f32 / 100.0 * 0.3;
        // point d'impact (les gouttes viennent du haut a droite)
        let reach = fall * SPEED;
        let gx = ((h >> 7) % 10_000) as f32 / 10_000.0 * (vw.x + reach * SLOPE) - 4.0;
        let gy = ((h >> 14) % 10_000) as f32 / 10_000.0 * (vw.y + 8.0);
        if local < fall {
            let d = (fall - local) * SPEED;
            let p = Vec2::new(gx + d * SLOPE, gy - d) * k;
            list.frame(drop, p.round(), &ps.color([0.9, 0.97, 1.0, 0.8 * a]));
        } else if local < fall + SPLASH && gy >= lake.0 && gy <= lake.1 {
            let f = atlas.frame(v.splash, local - fall);
            list.frame(f, (Vec2::new(gx, gy) * k).round(), &ps.color([0.9, 0.97, 1.0, 0.7 * a]));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
}

/// Decor seul (sous les options ouvertes depuis le titre).
pub fn draw_backdrop(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, t: f32) {
    draw_scene(list, ctx, v, &layout(ctx.view, 4), t);
}

/// Centre du logo du decor seul (`draw_backdrop`).
pub fn logo_at(view: Vec2) -> Vec2 {
    layout(view, 4).logo
}

/// 1.5.0 : choix « Triforce » de l'ecran titre (au-dessus de la premiere entree, a la place du portrait de la 1.4.2) : le prestige.
pub const TRIFORCE: usize = 1000;

/// Place de la Triforce, a droite du nom du jeu ; `n` : nombre d'entrees du menu.
pub fn triforce_rect(view: Vec2, font: &assetkit::meta::Font, n: usize) -> (Vec2, Vec2) {
    let l = layout(view, n);
    let ts = if l.big { 3.0 } else { 2.0 };
    let lh = font.line_height as f32 * ts;
    let tw = font.measure("to the Past") as f32 * ts;
    let (p0, _) = l.items[0];
    let (_, sn) = *l.items.last().unwrap();
    let right = p0.x - 10.0 + sn.x + 20.0;
    // 1.3.3 : centre sur les deux lignes du nom et entre la fin du nom et le bord droit du cadre du menu
    let ph: f32 = if l.big { 66.0 } else { 44.0 };
    let side = crate::players::avatar_px(ph) + Vec2::splat(4.0);
    let name_end = l.title_x() + 10.0 * ts + tw;
    let cx = ((name_end + right) * 0.5).min(right - side.x * 0.5).max(name_end + 6.0 + side.x * 0.5);
    (Vec2::new(cx - side.x * 0.5, l.title_y + lh - side.y * 0.5 + 2.0).round(), side)
}

/// Choix « DLC » de l'ecran titre : Ezlo et le mot dessine comme le logo de The Minish Cap (`research/tools/dlc_logo.py`),
/// a gauche du nom du jeu.
pub const DLC: usize = 1001;

/// Place du bouton « DLC » ; `n` : nombre d'entrees du menu.
pub fn dlc_rect(view: Vec2, n: usize) -> (Vec2, Vec2) {
    let l = layout(view, n);
    let size = Vec2::new(60.0, 76.0);
    let bottom = (l.title_y + 28.0 * if l.big { 3.0 } else { 2.0 }).min(l.items[0].0.y - 13.0);
    (Vec2::new(6.0, (bottom - size.y).max(4.0)).round(), size)
}

/// Ezlo respire ; toutes les quatre secondes (deux une fois choisi) il jacasse en sautillant et les lettres sautent l'une apres
/// l'autre dans un reflet. Un contour dore respire autour, de petites etoiles s'allument sur les bords. `open` : sinon, tout est gris et dort.
fn draw_dlc(list: &mut DrawList, ctx: &Ctx, v: &TitleVis, n: usize, on: bool, open: bool, t: f32) {
    let (p, s) = dlc_rect(ctx.view, n);
    if on {
        crate::hub::focus_frame(list, ctx, p, s);
    }
    list.probe_panel(p, s, "bouton DLC");
    let at = p + Vec2::new(s.x * 0.5, s.y - 1.0);
    if !open {
        let grey = Params::default().flash([0.1, 0.1, 0.13], 0.7);
        for a in v.dlc {
            list.frame(ctx.atlas.frame(a, 0.0), at, &grey);
        }
        return;
    }
    let c = t % if on { 2.0 } else { 4.0 };
    let talk = c < 1.2;
    let hop = if talk { (c / 0.4 * std::f32::consts::PI).sin().abs() * 3.0 } else { (t * 2.0).sin() * 0.6 };
    // bec : ouvert, et il claque quand il parle (images : ferme, a demi, ouvert)
    let beak = if talk { [2, 1, 0, 1][(c / 0.075) as usize % 4] } else { 2 };
    let mut parts = [(ctx.atlas.frame(v.dlc[0], beak as f32), hop, 0.0); 4];
    for k in 0..3 {
        let u = ((c - 0.2 - k as f32 * 0.14) / 0.36).clamp(0.0, 1.0);
        let up = (u * std::f32::consts::PI).sin();
        parts[k + 1] = (ctx.atlas.frame(v.dlc[k + 1], 0.0), up * 4.0, up * 0.55);
    }
    let glow = 0.45 + 0.35 * (t * 3.0).sin();
    for (f, up, _) in &parts {
        let edge = Params::default().flash([1.0, 0.9, 0.45], 1.0).color([1.0, 1.0, 1.0, glow]);
        for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            list.frame(f, at + d - Vec2::new(0.0, up.round()), &edge);
        }
    }
    for (f, up, shine) in &parts {
        list.frame(f, at - Vec2::new(0.0, up.round()), &Params::default().flash([1.0, 1.0, 1.0], *shine));
    }
    // une etoile a la fois, sur les bords du dessin
    let spots = [(9.0, 22.0), (52.0, 52.0), (39.0, 5.0), (4.0, 53.0), (51.0, 24.0), (30.0, 72.0)];
    let step = t / 0.7;
    let (x, y) = spots[step as usize % spots.len()];
    sparkle(list, &ctx.atlas.white, p + Vec2::new(x, y), (step.fract() * std::f32::consts::PI).sin());
}

/// 1.4.2 : nom coupe (avec « ... ») pour tenir dans `room` px a l'echelle 1 ; entier s'il tient.
fn fit_name(font: &assetkit::meta::Font, name: &str, room: f32) -> String {
    if font.measure(name) as f32 <= room {
        return name.to_string();
    }
    let (name, mark) = crate::hud::split_prestige(name);
    let chars: Vec<char> = name.chars().collect();
    (1..chars.len())
        .rev()
        .map(|n| format!("{}...{mark}", chars[..n].iter().collect::<String>().trim_end()))
        .find(|s| font.measure(s) as f32 <= room)
        .unwrap_or_else(|| "...".into())
}

/// Triforce entiere (centre `c`, demi-base `n`) : de petites etoiles s'allument tour a tour sur ses pointes.
fn glitter(list: &mut DrawList, white: &assetkit::meta::Frame, c: Vec2, n: f32, t: f32) {
    let spots = [Vec2::new(0.0, -2.0), Vec2::new(-2.0, 1.9), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.9), Vec2::new(-1.0, 0.0), Vec2::new(2.0, 1.9)];
    let step = t / 0.8;
    sparkle(list, white, c + n * spots[step as usize % spots.len()], (step.fract() * std::f32::consts::PI).sin());
}

/// Petite etoile a quatre branches, `a` (0 a 1) : sa force.
pub(crate) fn sparkle(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, a: f32) {
    let at = at.round();
    let r = (a * 4.0).round();
    list.set(Space::Ui, Blend::Add);
    list.rect(white, at - Vec2::new(r, 0.0), Vec2::new(2.0 * r + 1.0, 1.0), [1.0, 1.0, 0.8, a]);
    list.rect(white, at - Vec2::new(0.0, r), Vec2::new(1.0, 2.0 * r + 1.0), [1.0, 1.0, 0.8, a]);
    list.set(Space::Ui, Blend::Alpha);
}

/// `items` : entrees et libelles deja traduits.
#[allow(clippy::too_many_arguments)]
pub fn draw_title(
    list: &mut DrawList,
    ctx: &Ctx,
    v: &TitleVis,
    lang: &Lang,
    white: &assetkit::meta::Frame,
    items: &[(TitleItem, String)],
    sel: usize,
    (prestige, awake): (u32, bool),
    t: f32,
    locked: &[TitleItem],
    panel: Option<&PanelView>,
) {
    let view = ctx.view;
    let l = layout(view, items.len());
    draw_scene(list, ctx, v, &l, t);
    let main = ctx.atlas.font("main");
    // Localized title within the two original lines, keeping the Triforce target fixed.
    let (first, second) = if lang.is_zh() {
        ("海拉鲁", "幸存者")
    } else {
        ("A Survivor", "to the Past")
    };
    let ts = if l.big { 3.0 } else { 2.0 };
    let lh = main.line_height as f32 * ts;
    text(list, main, first, Vec2::new(l.title_x(), l.title_y), ts, GOLD, Align::Left);
    text(list, main, second, Vec2::new(l.title_x() + 10.0 * ts, l.title_y + lh), ts, GOLD, Align::Left);
    // cadre du menu facon ALttP
    let (p0, _) = l.items[0];
    let (pn, sn) = *l.items.last().unwrap();
    let box_pos = p0 - Vec2::new(10.0, 8.0);
    let box_size = Vec2::new(sn.x + 20.0, pn.y + sn.y - p0.y + 16.0);
    list.rect(white, box_pos, box_size, with_alpha(BACK, 0.82));
    // 1.5.0 : Triforce du prestige a droite du nom du jeu : eteinte, elle s'eveille une fois le jeu termine
    let (pp, side) = triforce_rect(view, main, items.len());
    let tri = Tri { n: if l.big { 14 } else { 9 }, lit: crate::prestige::lit_of(prestige), breath: (awake || prestige > 3).then_some(t), evil: prestige >= 3, blood: (prestige > 3) as u8 as f32, ..Default::default() };
    prestige_triforce(list, ctx, pp + side * 0.5, &tri);
    if prestige == 3 {
        glitter(list, white, pp + side * 0.5, tri.n as f32, t);
    }
    draw_dlc(list, ctx, v, items.len(), sel == DLC, !locked.contains(&TitleItem::Dlc), t);
    list.probe_panel(pp, side, "triforce du prestige");
    if sel == TRIFORCE {
        crate::hub::focus_frame(list, ctx, pp, side);
    }
    frame_rect(list, white, box_pos + Vec2::splat(2.0), box_size - Vec2::splat(4.0), with_alpha(GOLD, 0.8));
    let is = if l.big { 2.0 } else { 1.0 };
    for (k, (item, label)) in items.iter().enumerate() {
        let (p, s) = l.items[k];
        // 1.5.4 : mise a jour : un vrai bouton vert qui respire (le vert de « Partir ! »), pas une ligne comme les autres
        if *item == TitleItem::Update {
            let glow = 0.5 + 0.5 * (t * 3.0).sin();
            list.rect(white, p, s, [0.16 + 0.10 * glow, 0.46 + 0.16 * glow, 0.28 + 0.10 * glow, 0.95]);
            frame_rect(list, white, p, s, with_alpha(crate::hub::GREEN, 0.7 + 0.3 * glow));
        }
        let c = if k == sel {
            GOLD
        } else if *item == TitleItem::Update {
            WHITE
        } else if locked.contains(item) {
            // 1.1.2 : entree pas encore debloquee (defi du jour), grisee
            rgb(110, 110, 125)
        } else {
            SOFT
        };
        // libelle trop long pour le cadre : plus petit (1.4.2 : sauf joueur et defi du jour, dont le nom est coupe)
        let room = s.x - 12.0 - 10.0 * is;
        let cut = matches!(item, TitleItem::Players | TitleItem::Daily);
        let is = if !cut && main.measure(label) as f32 * is > room { 1.0 } else { is };
        let ty = crate::hud::mid_y(main, p.y, s.y, is);
        if k == sel {
            crate::hub::focus_frame(list, ctx, p, s);
            let blink = (t * 3.0).fract() < 0.75;
            text(list, main, "▶", Vec2::new(p.x + 4.0, ty), is, with_alpha(GOLD, if blink { 1.0 } else { 0.6 }), Align::Left);
        }
        let lx = if l.big { p.x + 28.0 } else { p.x + 18.0 };
        // 1.4.2 : « Joueur : » reste blanc, le nom du joueur en or comme le titre ; idem pour le personnage du defi
        let named = match item {
            TitleItem::Players => Some(("ui.player_item", GOLD)),
            TitleItem::Daily if !locked.contains(item) => Some(("ui.daily_item", DAILY_NAME)),
            _ => None,
        };
        let split = named.and_then(|(key, nc)| {
            let prefix = lang.get(key).split("{s}").next().unwrap_or("");
            label.strip_prefix(prefix).filter(|_| !prefix.is_empty()).map(|name| (prefix, name, nc))
        });
        match split {
            Some((prefix, name, nc)) => {
                // japonais : « ： » sans espace apres, le nom ne doit pas toucher le libelle
                let w = text(list, main, prefix, Vec2::new(lx, ty), is, SOFT, Align::Left) + if prefix.ends_with(' ') { 0.0 } else { 2.0 * is };
                let name = fit_name(main, name, (room - w) / is);
                text(list, main, &name, Vec2::new(lx + w, ty), is, nc, Align::Left);
            }
            None => {
                text(list, main, label, Vec2::new(lx, ty), is, c, Align::Left);
            }
        }
    }
    // pied de page : « fan game », bouton Nouveautes et version sur une meme ligne
    let fy = view.y - FOOT;
    text(list, main, lang.get("ui.fangame"), Vec2::new(l.left - 6.0, fy), 1.0, [1.0, 1.0, 1.0, 0.85], Align::Left);
    text(list, main, &format!("{VERSION} {CODENAME}"), Vec2::new(view.x - 10.0, fy), 1.0, [1.0, 1.0, 1.0, 0.85], Align::Right);
    let label = lang.get("ui.changelog");
    let (bp, bs) = changelog_button(view, main, label);
    let on = sel == items.len();
    list.rect(white, bp, bs, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
    frame_rect(list, white, bp, bs, with_alpha(GOLD, if on { 0.0 } else { 0.6 }));
    if on {
        crate::hub::focus_frame(list, ctx, bp, bs);
    }
    list.probe_panel(bp, bs, "bouton nouveautes");
    text(list, main, label, Vec2::new(bp.x + bs.x * 0.5, crate::hud::mid_y(main, bp.y, bs.y, 1.0) - 1.0), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    if let Some((pl, pv)) = panel.and_then(|pv| Some((panel_layout(view, pv.rows.len())?, pv))) {
        draw_panel(list, ctx, white, &pl, pv, sel.checked_sub(items.len() + 1).filter(|_| sel < TRIFORCE));
    }
    // ouverture en fondu
    if t < 0.6 {
        list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 1.0 - t / 0.6]);
    }
}

fn draw_panel(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, pl: &Panel, pv: &PanelView, focus: Option<usize>) {
    let main = ctx.atlas.font("main");
    for (k, &(p, s)) in pl.tabs.iter().enumerate() {
        let on = pv.open && k == pv.tab;
        list.rect(white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.7 }));
        frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.8 } else { 0.3 }));
        if focus == Some(k) {
            crate::hub::focus_frame(list, ctx, p, s);
        }
        list.probe_panel(p, s, "onglet du panneau");
        let c = if on { GOLD } else { SOFT };
        // 1 px plus haut que le centre : l'ombre du texte ne touche pas le bas du cadre
        text(list, main, pv.labels[k], Vec2::new(p.x + s.x * 0.5, crate::hud::mid_y(main, p.y, s.y, 1.0) - 1.0), 1.0, c, Align::Center);
    }
    if !pv.open {
        return;
    }
    let (bp, bs) = pl.body;
    list.rect(white, bp, bs, with_alpha(BACK, 0.82));
    frame_rect(list, white, bp, bs, with_alpha(GOLD, 0.8));
    list.probe_panel(bp, bs, "panneau du titre");
    if pv.rows.is_empty() {
        for (i, line) in wrap(main, pv.msg, bs.x - 16.0, 1.0).iter().enumerate() {
            text(list, main, line, Vec2::new(bp.x + bs.x * 0.5, bp.y + 8.0 + i as f32 * crate::hud::LINE), 1.0, SOFT, Align::Center);
        }
        return;
    }
    for (i, r) in pv.rows.iter().take(PANEL_ROWS).enumerate() {
        // 1.4.2 : arrivee en simple fondu, sans glissade (la ligne sortait du cadre), plus lente et douce,
        // les lignes l'une apres l'autre
        let k = ((pv.age - i as f32 * 0.18) / 1.0).clamp(0.0, 1.0);
        let a = k * k * (3.0 - 2.0 * k);
        let (p, s) = panel_row(pl, i);
        if i > 0 {
            // separation : trait fin et transparent au milieu de l'espace, en fondu avec la ligne
            let w = s.x - 8.0;
            list.rect(white, Vec2::new((p.x + (s.x - w) * 0.5).round(), p.y - PANEL_GAP * 0.5), Vec2::new(w.round(), 1.0), with_alpha(GOLD, 0.28 * a));
        }
        if focus == Some(2 + i) {
            crate::hub::focus_frame(list, ctx, p, s);
        }
        // cadre dore du nom (titres de la Grande Fee, 5 px au plus autour du texte) dans la ligne
        let y = p.y + 8.0;
        text(list, main, &r.score, Vec2::new(p.x + s.x - 5.0, y), 1.0, with_alpha(GOLD, a), Align::Right);
        text(list, main, &r.name, Vec2::new(p.x + 7.0, y), 1.0, with_alpha(WHITE, a), Align::Left);
        text(list, main, &r.sub, Vec2::new(p.x + 7.0, y + 17.0), 1.0, with_alpha(rgb(175, 175, 200), a), Align::Left);
    }
}

/// Message passager au-dessus du pied de page (defi du jour : recompenses, place), en fondu sur la fin.
pub fn draw_note(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, msg: &str, left: f32) {
    let main = ctx.atlas.font("main");
    let view = ctx.view;
    let a = left.min(1.0);
    let w = (main.measure(msg) as f32 + 24.0).min(view.x - 8.0);
    let at = Vec2::new(((view.x - w) * 0.5).round(), view.y - 46.0);
    let size = Vec2::new(w.round(), 20.0);
    list.rect(white, at, size, with_alpha(BACK, 0.9 * a));
    frame_rect(list, white, at, size, with_alpha(GOLD, 0.8 * a));
    list.probe_panel(at, size, "message du titre");
    text(list, main, msg, Vec2::new(view.x * 0.5, crate::hud::mid_y(main, at.y, size.y, 1.0)), 1.0, with_alpha(GOLD, a), Align::Center);
}

/// Choix de l'ecran titre : 0..n les entrees du menu, n le bouton Nouveautes, n + 1 et n + 2 les onglets du
/// panneau (`tab` : celui affiche), puis ses `rows` lignes (1.2.2). Haut / bas : menu et bouton, ou onglet et
/// lignes ; droite : vers les onglets ; gauche : retour au menu. Souris : survol et clic partout.
#[allow(clippy::too_many_arguments)]
/// `TRIFORCE` et `DLC` : la Triforce et le bouton « DLC » (`tops` : leurs places), au-dessus de la premiere entree (haut depuis elle).
pub fn input_title(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize, button: (Vec2, Vec2), tops: [(Vec2, Vec2); 2], tab: usize, rows: usize) -> (Option<usize>, bool) {
    let mut rects = layout(view, n).items;
    rects.push(button);
    let panel = panel_layout(view, rows);
    let rows = if panel.is_some() { rows.min(PANEL_ROWS) } else { 0 };
    if let Some(p) = &panel {
        rects.extend(p.tabs);
        rects.extend((0..rows).map(|i| panel_row(p, i)));
    }
    let before = *sel;
    let inside = |(p, s): (Vec2, Vec2), m: Vec2| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    let top = |m: Vec2| tops.iter().position(|&r| inside(r, m)).map(|k| [TRIFORCE, DLC][k]);
    if *sel >= TRIFORCE {
        // portrait : bas vers la premiere entree, haut vers le bouton Nouveautes (la boucle du menu), gauche et droite entre les deux
        if nav.left || nav.right {
            *sel = if nav.left { DLC } else { TRIFORCE };
        } else if nav.down {
            *sel = 0;
        } else if nav.up {
            *sel = n;
        }
    } else if (nav.up && *sel == 0) || (nav.down && *sel == n) {
        *sel = TRIFORCE;
    } else if nav.left && *sel == 0 {
        *sel = DLC;
    }
    if *sel != before || before >= TRIFORCE {
        let mut moved = *sel != before;
        if let Some(m) = nav.hover {
            if let Some(k) = rects.iter().position(|&r| inside(r, m)).or(top(m)) {
                moved |= *sel != k;
                *sel = k;
            }
        }
        let pick = if nav.click { rects.iter().position(|&r| inside(r, nav.mouse)).or(top(nav.mouse)) } else { None };
        return (pick.or((nav.confirm && *sel >= TRIFORCE).then_some(*sel)), moved);
    }
    *sel = (*sel).min(rects.len() - 1);
    let before = *sel;
    let on_tab = *sel > n;
    let first_row = n + 3;
    if *sel >= first_row {
        if nav.left {
            *sel = 0;
        } else if nav.up {
            *sel = if *sel == first_row { n + 1 + tab.min(1) } else { *sel - 1 };
        } else if nav.down && *sel + 1 < first_row + rows {
            *sel += 1;
        } else if nav.down {
            // 1.3.0 : sous la derniere ligne, le bouton Nouveautes (en bas a droite)
            *sel = n;
        }
    } else if on_tab && nav.down {
        *sel = if rows > 0 { first_row } else { n };
    } else if on_tab {
        if nav.left {
            *sel = if *sel == n + 2 { n + 1 } else { 0 };
        } else if nav.right && *sel == n + 1 {
            *sel = n + 2;
        }
    } else if nav.right && panel.is_some() {
        *sel = n + 1 + tab.min(1);
    } else if nav.up || nav.down {
        // menu et bouton en boucle (le bouton apres la derniere entree)
        let m = n + 1;
        *sel = if nav.up { (*sel + m - 1) % m } else { (*sel + 1) % m };
    }
    let mut moved = *sel != before;
    let mut pick = None;
    if let Some(m) = nav.hover {
        if let Some(k) = rects.iter().position(|&r| inside(r, m)).or(top(m)) {
            moved |= *sel != k;
            *sel = k;
        }
    }
    if nav.click {
        pick = rects.iter().position(|&r| inside(r, nav.mouse)).or(top(nav.mouse));
    }
    (pick.or(nav.confirm.then_some(*sel)), moved)
}

// ---------------------------------------------------------------------------------------------
// A propos

pub const ABOUT_ITEMS: [&str; 5] = ["ui.link.discord", "ui.link.github", "ui.link.website", "ui.credits_play", "ui.back"];
/// Ligne « Voir le generique » de l'ecran A propos.
pub const ABOUT_CREDITS: usize = 3;

pub struct AboutLayout {
    pub panel: (Vec2, Vec2),
    pub text_x: f32,
    pub text_w: f32,
    pub title_y: f32,
    pub para_y: f32,
    pub items: Vec<(Vec2, Vec2)>,
}

pub fn about_layout(view: Vec2, lang: &Lang, font: &assetkit::meta::Font) -> AboutLayout {
    let w = (view.x - 32.0).min(500.0);
    let text_w = w - 32.0;
    let lines: usize = ["ui.about.p1", "ui.about.p2", "ui.about.p3"]
        .iter()
        .map(|k| wrap(font, lang.get(k), text_w, 1.0).len())
        .sum();
    let lh = crate::hud::LINE;
    let para_h = lines as f32 * lh + 2.0 * 8.0;
    let items_h = ABOUT_ITEMS.len() as f32 * 20.0;
    let h = (28.0 + 14.0 + para_h + 10.0 + items_h + 30.0).min(view.y - 16.0);
    let pos = ((view - Vec2::new(w, h)) * 0.5).round();
    let text_x = pos.x + 16.0;
    let title_y = pos.y + 12.0;
    let para_y = title_y + 40.0;
    let items_y = para_y + para_h + 10.0;
    let items = (0..ABOUT_ITEMS.len())
        .map(|i| (Vec2::new(text_x - 4.0, items_y + i as f32 * 20.0 - 3.0), Vec2::new(text_w + 8.0, 18.0)))
        .collect();
    AboutLayout { panel: (pos, Vec2::new(w, h)), text_x, text_w, title_y, para_y, items }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_about(
    list: &mut DrawList,
    ctx: &Ctx,
    v: &TitleVis,
    lang: &Lang,
    white: &assetkit::meta::Frame,
    links: &Links,
    sel: usize,
    t: f32,
    toast: f32,
) {
    let view = ctx.view;
    draw_scene(list, ctx, v, &layout(view, 4), t);
    let main = ctx.atlas.font("main");
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.05, 0.45]);
    let l = about_layout(view, lang, main);
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.94));
    frame_rect(list, white, pp + Vec2::splat(2.0), ps - Vec2::splat(4.0), with_alpha(GOLD, 0.8));
    text(list, main, lang.get("ui.about"), Vec2::new(pp.x + ps.x * 0.5, l.title_y), 2.0, WHITE, Align::Center);
    let mut y = l.para_y;
    for (i, key) in ["ui.about.p1", "ui.about.p2", "ui.about.p3"].iter().enumerate() {
        let col = if i == 1 { rgb(255, 214, 160) } else { SOFT };
        for line in wrap(main, lang.get(key), l.text_w, 1.0) {
            text(list, main, &line, Vec2::new(l.text_x, y), 1.0, col, Align::Left);
            y += crate::hud::LINE;
        }
        y += 8.0;
    }
    let urls = [links.discord.as_str(), links.github.as_str(), links.website.as_str(), ""];
    for (k, key) in ABOUT_ITEMS.iter().enumerate() {
        let (p, s) = l.items[k];
        let c = if k == sel { GOLD } else { SOFT };
        if k == sel {
            crate::hub::focus_frame(list, ctx, p, s);
            text(list, main, "▶", Vec2::new(p.x - 10.0, crate::hud::mid_y(main, p.y, s.y, 1.0)), 1.0, GOLD, Align::Left);
        }
        text(list, main, lang.get(key), Vec2::new(p.x + 4.0, crate::hud::mid_y(main, p.y, s.y, 1.0)), 1.0, c, Align::Left);
    }
    // adresse du lien choisi (ou confirmation d'ouverture)
    // jambages et ombre au-dessus du cadre dore (1.3.0 : ils le touchaient)
    let foot = Vec2::new(pp.x + ps.x * 0.5, pp.y + ps.y - 20.0);
    if toast > 0.0 {
        let a = (toast / 0.3).min(1.0);
        text(list, main, lang.get("ui.link.opened"), foot, 1.0, with_alpha(rgb(150, 240, 150), a), Align::Center);
    } else {
        let url = urls.get(sel).copied().unwrap_or("").trim_start_matches("https://").trim_end_matches('/');
        text(list, main, url, foot, 1.0, [0.7, 0.75, 0.9, 0.9], Align::Center);
    }
}

pub fn input_about(nav: &NavIn, view: Vec2, lang: &Lang, font: &assetkit::meta::Font, sel: &mut usize) -> (Option<usize>, bool) {
    input_rects(nav, &about_layout(view, lang, font).items, sel)
}

pub fn about_url(links: &Links, k: usize) -> Option<&str> {
    match k {
        0 => Some(&links.discord),
        1 => Some(&links.github),
        2 => Some(&links.website),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // le cadre du menu (8 + 4 au-dessus du premier choix) ne recouvre jamais l'encre du nom du jeu
    #[test]
    fn menu_frame_clears_title() {
        for &(w, h) in &[(426.0, 240.0), (640.0, 360.0), (480.0, 360.0), (320.0, 240.0), (854.0, 480.0), (1280.0, 720.0)] {
            for n in 4..=14 {
                let l = layout(Vec2::new(w, h), n);
                let ts = if l.big { 3.0 } else { 2.0 };
                let ink_bottom = l.title_y + 2.0 * 14.0 * ts;
                let box_top = l.items[0].0.y - 8.0;
                assert!(box_top >= ink_bottom, "vue {w}x{h}, {n} choix : cadre {box_top} < nom {ink_bottom}");
            }
        }
    }

    // 1.3.0 : manette et tactile sur tout l'ecran titre (menu, Nouveautes, onglets et lignes du panneau)
    #[test]
    fn title_pad_and_touch() {
        for view in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0)] {
            let n = 8;
            let button = (Vec2::new(view.x - 150.0, view.y - 24.0), Vec2::new(80.0, BUTTON_H));
            for rows in [0, 3] {
                let mut rects = layout(view, n).items;
                rects.push(button);
                if let Some(p) = panel_layout(view, rows) {
                    rects.extend(p.tabs);
                    rects.extend((0..rows.min(PANEL_ROWS)).map(|i| panel_row(&p, i)));
                }
                // 1.4.2 : le portrait (TRIFORCE) en dernier rectangle de l'essai
                let avatar = (Vec2::new(view.x * 0.5, 6.0), Vec2::new(40.0, 40.0));
                let dlc = dlc_rect(view, n);
                rects.extend([avatar, dlc]);
                let last = rects.len() - 2;
                let to = |k: usize| if k >= TRIFORCE { last + k - TRIFORCE } else { k };
                crate::menus::pad_touch::check("titre", &rects, |nav, sel| {
                    let mut s = if *sel >= last { TRIFORCE + *sel - last } else { *sel };
                    let pick = input_title(nav, view, n, &mut s, button, [avatar, dlc], 0, rows).0;
                    *sel = to(s);
                    pick.map(to)
                });
            }
        }
    }

    fn press(f: impl Fn(&mut NavIn)) -> NavIn {
        let mut n = NavIn::default();
        f(&mut n);
        n
    }

    // 1.3.0 : manette / clavier dans le panneau du haut a droite : Bas depuis la derniere ligne (ou depuis
    // l'onglet d'une liste vide) mene au bouton Nouveautes ; Gauche ramene au menu
    #[test]
    fn panel_down_reaches_changelog() {
        let view = Vec2::new(640.0, 360.0);
        let (n, button) = (8, (Vec2::new(400.0, 330.0), Vec2::new(90.0, 20.0)));
        for rows in [0, 1, 3, PANEL_ROWS] {
            for tab in 0..2 {
                let mut sel = n + 1 + tab;
                // Bas jusqu'a sortir du panneau (onglet puis lignes)
                for _ in 0..=rows + 1 {
                    if sel <= n {
                        break;
                    }
                    input_title(&press(|k| k.down = true), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], tab, rows);
                }
                assert_eq!(sel, n, "{rows} ligne(s), onglet {tab}");
            }
        }
        let mut sel = n + 3;
        input_title(&press(|k| k.left = true), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], 0, 3);
        assert_eq!(sel, 0);
        let mut sel = 0;
        input_title(&press(|k| k.right = true), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], 1, 3);
        assert_eq!(sel, n + 2);
        let mut sel = n + 3;
        input_title(&press(|k| k.up = true), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], 1, 3);
        assert_eq!(sel, n + 2);
    }

    /// 1.4.2 : le portrait au-dessus de la premiere entree : haut l'atteint, A et le clic l'ouvrent.
    #[test]
    fn triforce_above_first_item() {
        let view = Vec2::new(640.0, 360.0);
        let (n, button, av) = (8, (Vec2::new(400.0, 330.0), Vec2::new(90.0, 20.0)), (Vec2::new(300.0, 20.0), Vec2::new(40.0, 40.0)));
        let go = |f: &dyn Fn(&mut NavIn), sel: &mut usize| input_title(&press(f), view, n, sel, button, [av, dlc_rect(view, n)], 0, 3);
        let mut sel = 0;
        assert_eq!(go(&|k| k.up = true, &mut sel), (None, true));
        assert_eq!(sel, TRIFORCE);
        assert_eq!(go(&|k| k.confirm = true, &mut sel).0, Some(TRIFORCE));
        go(&|k| k.down = true, &mut sel);
        assert_eq!(sel, 0);
        let mut sel = TRIFORCE;
        go(&|k| k.up = true, &mut sel);
        assert_eq!(sel, n);
        go(&|k| k.down = true, &mut sel);
        assert_eq!(sel, TRIFORCE);
        let at = Vec2::new(320.0, 40.0);
        let mut sel = 3;
        assert_eq!(go(&|k| (k.hover, k.click, k.mouse) = (Some(at), true, at), &mut sel), (Some(TRIFORCE), true));
        assert_eq!(sel, TRIFORCE);
        // le bouton « DLC », a sa gauche ; aussi a gauche de la premiere entree
        go(&|k| k.left = true, &mut sel);
        assert_eq!(sel, DLC);
        assert_eq!(go(&|k| k.confirm = true, &mut sel).0, Some(DLC));
        go(&|k| k.right = true, &mut sel);
        assert_eq!(sel, TRIFORCE);
        let mut sel = 0;
        go(&|k| k.left = true, &mut sel);
        assert_eq!(sel, DLC);
        let (p, s) = dlc_rect(view, n);
        let at = p + s * 0.5;
        let mut sel = 3;
        assert_eq!(go(&|k| (k.hover, k.click, k.mouse) = (Some(at), true, at), &mut sel), (Some(DLC), true));
    }

    // 1.3.0 : tactile : le doigt pose (survol) puis leve (clic) sur un onglet donne un seul choix, cet onglet
    #[test]
    fn tap_on_tab_picks_it_once() {
        let view = Vec2::new(640.0, 360.0);
        let (n, button) = (8, (Vec2::new(400.0, 330.0), Vec2::new(90.0, 20.0)));
        let p = panel_layout(view, 3).unwrap();
        for (k, &(tp, ts)) in p.tabs.iter().enumerate() {
            let at = tp + ts * 0.5;
            let mut sel = 0;
            let (pick, _) = input_title(&press(|i| i.hover = Some(at)), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], 1 - k, 3);
            assert_eq!((pick, sel), (None, n + 1 + k));
            let (pick, _) = input_title(&press(|i| (i.hover, i.click, i.mouse) = (Some(at), true, at)), view, n, &mut sel, button, [(Vec2::ZERO, Vec2::ZERO); 2], 1 - k, 3);
            assert_eq!(pick, Some(n + 1 + k));
        }
    }
}
