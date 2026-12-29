//! Ecrans par-dessus le jeu : choix de niveau (1 parmi 3), coffre, pause, options, fin de partie.
//! Navigation au clavier, a la manette et a la souris.
use crate::hud::{frame_rect, text, wrap, BACK, GOLD};
use assetkit::meta::Font;
use crate::lang::Lang;
use crate::visuals::Vis;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::input::{Bindings, KeyCode, MouseButton};
use engine::Vec2;
use sim::defs::{Mod, Stat, WeaponKind};
use sim::upgrades::{ChestReward, Offer};
use sim::World;

pub const DIM: Color = [0.02, 0.0, 0.06, 0.72];
const CARD_BG: Color = [0.09, 0.07, 0.18, 0.94];
const NEW_GREEN: Color = rgb(120, 240, 120);
const SOFT: Color = rgb(200, 200, 230);
/// Cartes qui fusionnent avec un objet deja possede.
const FUSION: Color = rgb(255, 120, 230);
const FUSION_LIGHT: Color = rgb(255, 190, 245);
/// Meme objet de fusion qu'une arme possedee (une seule des deux fusionnera).
const CLASH: Color = rgb(255, 150, 60);
/// Objet de fusion deja pris par une autre fusion.
const TAKEN: Color = rgb(140, 140, 155);
const FUSION_BG: Color = [0.2, 0.06, 0.22, 0.95];
/// Cartes d'objets gardes apres la partie (reliques) : or de la Triforce.
const KEEP: Color = rgb(255, 215, 80);
const KEEP_BG: Color = [0.24, 0.17, 0.03, 0.96];

// ---------------------------------------------------------------------------------------------
// Navigation

/// Commandes de menu lues pour une image.
#[derive(Default, Clone, Copy)]
pub struct NavIn {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    /// Souris deplacee : position en coordonnees d'interface.
    pub hover: Option<Vec2>,
    pub click: bool,
    pub mouse: Vec2,
    /// Touche 1..9 : choix direct.
    pub digit: Option<usize>,
    /// Onglet precedent / suivant (L / R, Q / E).
    pub tab_prev: bool,
    pub tab_next: bool,
    /// 1.5.1 : musique suivante (R2, M) du juke-box au hasard.
    pub next_track: bool,
    /// 1.4.2 : replays : recule / avance (L2 / R2, Page prec. / suiv. ; pas les touches du zoom).
    pub jump_back: bool,
    pub jump_fwd: bool,
    /// Couleur suivante du personnage (R, Y).
    pub skin: bool,
    /// Recherche (F, X).
    pub search: bool,
    /// 1.3.3 : filtre « pas encore achetes » (Boutique).
    pub unowned: bool,
    /// Molette : lignes a faire defiler (positif = vers le bas de la liste).
    pub wheel: i32,
    /// Bouton gauche de la souris (ou doigt) tenu : glisser la barre de defilement.
    pub held: bool,
}

/// Recherche : minuscules sans accents ni balises.
pub fn fold(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Le libelle contient la recherche (sans tenir compte des majuscules ni des accents).
pub fn hit(label: &str, q: &str) -> bool {
    fold(label).contains(&fold(q.trim()))
}

#[test]
fn hit_ignores_case_and_accents() {
    assert!(hit("Isaac isaac", "ISA"));
    assert!(hit("Pokémon Pikachu", "pokemon"));
    assert!(hit("\u{1}Zelda", "elda"));
    assert!(!hit("Link", "xyz"));
}

/// Stick analogique transforme en appuis (avec repetition quand on le maintient).
pub struct Nav {
    held: [f32; 4],
    /// Temps depuis le dernier pas par direction : deux sources pour un meme appui (manette lue par le jeu
    /// et touches envoyees par gptokeyb sur les consoles PortMaster) ne comptent qu'une fois.
    since: [f32; 4],
    last_mouse: Vec2,
    /// Reste de molette (pave tactile : fractions de cran).
    wheel_acc: f32,
}

impl Nav {
    pub fn new() -> Nav {
        Nav { held: [-1.0; 4], since: [1.0; 4], last_mouse: Vec2::ZERO, wheel_acc: 0.0 }
    }

    pub fn read(&mut self, ctx: &Ctx, b: &Bindings, dt: f32) -> NavIn {
        let i = &ctx.input;
        let s = i.stick(false);
        let dirs = [s.y < -0.6, s.y > 0.6, s.x < -0.6, s.x > 0.6];
        let mut stick = [false; 4];
        for k in 0..4 {
            if dirs[k] {
                if self.held[k] < 0.0 {
                    stick[k] = true;
                    self.held[k] = 0.0;
                } else {
                    self.held[k] += dt;
                    if self.held[k] > 0.4 {
                        stick[k] = true;
                        self.held[k] = 0.28;
                    }
                }
            } else {
                self.held[k] = -1.0;
            }
        }
        let mouse_btn = i.mouse_pressed(MouseButton::Left) || i.mouse_pressed(MouseButton::Right);
        let m = ctx.mouse_ui();
        let hover = ((m - self.last_mouse).length_squared() > 0.25).then_some(m);
        self.last_mouse = m;
        // 1.3.1 : le stick droit fait defiler les listes a ascenseur (jusqu'a 14 lignes par seconde)
        self.wheel_acc += i.scroll_axis() * 14.0 * dt;
        self.wheel_acc -= i.wheel();
        let wheel = self.wheel_acc.trunc();
        self.wheel_acc -= wheel;
        let mut dir = [
            i.action_pressed(b, "menu_up") || stick[0],
            i.action_pressed(b, "menu_down") || stick[1],
            i.action_pressed(b, "menu_left") || stick[2],
            i.action_pressed(b, "menu_right") || stick[3],
        ];
        for (d, t) in dir.iter_mut().zip(&mut self.since) {
            *t += dt;
            *d &= *t >= 0.09;
            if *d {
                *t = 0.0;
            }
        }
        let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5];
        NavIn {
            up: dir[0],
            down: dir[1],
            left: dir[2],
            right: dir[3],
            // la souris valide par clic sur un element, pas n'importe ou
            confirm: i.action_pressed(b, "confirm") && !mouse_btn,
            back: i.action_pressed(b, "back") || i.action_pressed(b, "pause"),
            hover,
            click: i.mouse_pressed(MouseButton::Left),
            mouse: m,
            digit: digits.iter().position(|&k| i.key_pressed(k)),
            tab_prev: i.action_pressed(b, "tab_prev"),
            tab_next: i.action_pressed(b, "tab_next"),
            next_track: i.action_pressed(b, "next_track"),
            jump_back: i.action_pressed(b, "replay_back"),
            jump_fwd: i.action_pressed(b, "replay_fwd"),
            skin: i.action_pressed(b, "skin"),
            search: i.action_pressed(b, "search"),
            unowned: i.action_pressed(b, "unowned"),
            wheel: wheel as i32,
            held: i.mouse(MouseButton::Left),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Defilement des listes longues : la liste ne bouge que pour garder la selection visible (clavier,
// manette) ou a la molette ; survoler une ligne la choisit sans faire defiler (sinon la ligne suivante
// arrive sous la souris et la liste part toute seule).

/// Listes qui defilent (une seule de chaque sorte a l'ecran a la fois).
#[derive(Clone, Copy)]
pub enum List {
    /// Ecrans du hub (boutique, reliques, bestiaire, parties, classements...).
    Hub = 1,
    /// Grille des portraits (1.3.3), en rangees.
    Avatars = 2,
}

thread_local! {
    static SCROLL: [std::cell::Cell<usize>; 3] = const { [std::cell::Cell::new(0), std::cell::Cell::new(0), std::cell::Cell::new(0)] };
}

/// Premiere ligne visible : celle retenue, decalee juste assez pour montrer `sel` (sans recentrer).
/// `sel >= n` (bouton Retour, onglets) ne deplace pas la liste.
pub fn first_row(list: List, n: usize, fit: usize, sel: usize) -> usize {
    if n <= fit {
        return 0;
    }
    let mut f = SCROLL.with(|s| s[list as usize].get()).min(n - fit);
    if sel < n {
        if sel < f {
            f = sel;
        } else if sel >= f + fit {
            f = sel + 1 - fit;
        }
    }
    f
}

/// Retient la premiere ligne visible apres les entrees de l'image.
pub fn keep_scroll(list: List, n: usize, fit: usize, sel: usize) {
    let f = first_row(list, n, fit, sel);
    SCROLL.with(|s| s[list as usize].set(f));
}

thread_local! {
    /// Barre de defilement saisie a la souris (jusqu'au relachement du bouton).
    static DRAG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Barre de defilement (`hub::scrollbar` en `x`, de `top` sur `h` pixels) cliquee ou glissee : premiere
/// ligne a montrer, le curseur centre sous la souris. La saisie commence par un clic sur la barre (un peu
/// plus large qu'elle) et dure tant que le bouton reste tenu.
pub fn bar_drag(nav: &NavIn, (x, top, h): (f32, f32, f32), fit: usize, n: usize) -> Option<usize> {
    if nav.click {
        let m = nav.mouse;
        DRAG.with(|d| d.set(n > fit && m.x >= x - 4.0 && m.x < x + 8.0 && m.y >= top - 2.0 && m.y < top + h + 2.0));
    }
    if !nav.held && !nav.click {
        DRAG.with(|d| d.set(false));
    }
    if n <= fit || !DRAG.with(|d| d.get()) {
        return None;
    }
    // memes mesures que le dessin du curseur
    let bh = (h * fit as f32 / n as f32).max(8.0).round();
    let at = ((nav.mouse.y - top - bh * 0.5) / (h - bh).max(1.0)).clamp(0.0, 1.0);
    Some((at * (n - fit) as f32).round() as usize)
}

/// Barre de defilement d'une liste `List` : fait defiler et garde la selection dans la partie visible.
/// Renvoie vrai si la selection a change.
pub fn bar_scroll(list: List, nav: &NavIn, bar: Option<(f32, f32, f32)>, n: usize, fit: usize, sel: &mut usize) -> bool {
    let Some(f) = bar.and_then(|b| bar_drag(nav, b, fit, n)) else { return false };
    SCROLL.with(|s| s[list as usize].set(f));
    if *sel < n {
        let s = (*sel).clamp(f, f + fit - 1);
        if s != *sel {
            *sel = s;
            return true;
        }
    }
    false
}

/// Saisie de la barre en cours : les clics et survols ne choisissent rien d'autre.
pub fn dragging() -> bool {
    DRAG.with(|d| d.get())
}

/// Molette : fait defiler la liste et garde la selection dans la partie visible.
/// Renvoie vrai si la selection a change.
pub fn wheel_scroll(list: List, wheel: i32, n: usize, fit: usize, sel: &mut usize) -> bool {
    if wheel == 0 || n <= fit {
        return false;
    }
    let f0 = first_row(list, n, fit, *sel);
    let f = (f0 as i64 + wheel as i64).clamp(0, (n - fit) as i64) as usize;
    SCROLL.with(|s| s[list as usize].set(f));
    if *sel < n {
        let s = (*sel).clamp(f, f + fit - 1);
        if s != *sel {
            *sel = s;
            return true;
        }
    }
    false
}

fn inside(p: Vec2, pos: Vec2, size: Vec2) -> bool {
    p.x >= pos.x && p.y >= pos.y && p.x < pos.x + size.x && p.y < pos.y + size.y
}

fn dim(list: &mut DrawList, vis: &Vis, view: Vec2, c: Color) {
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(&vis.white, Vec2::ZERO, view, c);
}

// ---------------------------------------------------------------------------------------------
// Descriptions des propositions

pub struct OfferInfo {
    pub icon: AnimId,
    pub name: String,
    /// « Nouveau ! » ou « Nv 3 ».
    pub tag: String,
    pub is_new: bool,
    pub desc: String,
    /// Niveau apres le choix et niveau maximal (0 = sans niveaux).
    pub level: u32,
    pub max: u32,
    /// Partenaire d'evolution : (icone, nom, deja possede). Le nom d'un partenaire possede porte
    /// son niveau (« Abeilles 3/8 ») : la fusion demande les deux au niveau maximal.
    /// Partenaires de fusion : icone, (niveau, niveau maximal) (niveau 0 : pas possede), possede, etat
    /// (`EVO_*` : normal, inconnu pour une arme pas encore debloquee, dispute par une autre arme possedee,
    /// deja pris par une autre fusion, en attente de la fusion ultime). 1.1.4 : icones et points de niveau,
    /// sans les noms (ecran moins charge).
    pub evo: Vec<(AnimId, (u32, u32), bool, u8)>,
    /// Texte devant `evo` (vide : « Evolue avec »).
    pub evo_label: String,
    /// Objet garde apres la partie (relique) : carte doree, bandeau et etincelles.
    pub keep: bool,
    /// Fusion proposee (1) ou fusion ultime (2) : la carte la plus mise en valeur de l'ecran.
    pub fusion: u8,
    /// Bandeau orange : un objet de fusion est vise par deux armes possedees (un objet ne sert qu'a une
    /// fusion par partie) ; texte complet, vide : rien a signaler.
    pub clash: String,
    /// Bandeau gris : un objet de fusion de cette arme a deja servi a une autre fusion (vide : rien).
    pub note: String,
    /// Bandeau dore : la fusion ultime passe avant la fusion normale (son objet est en main).
    pub prio: bool,
    /// 1.5.0 : armes possedees qui se servent vraiment des bonus de cet objet (`WeaponDef::share`).
    pub boosts: Vec<AnimId>,
    /// 1.5.1 : bonus et malus que la carte donne au joueur (`statview` : ce qu'ils changeraient, et les maximums).
    pub stats: Vec<(Stat, f32)>,
}

pub const EVO_OK: u8 = 0;
pub const EVO_HIDDEN: u8 = 1;
pub const EVO_CLASH: u8 = 2;
pub const EVO_TAKEN: u8 = 3;
/// Fusion normale en attente : la fusion ultime de la meme arme passe d'abord.
pub const EVO_WAIT: u8 = 4;

fn signed(v: f32) -> String {
    if (v - v.round()).abs() < 0.001 {
        format!("{:+}", v.round() as i32)
    } else {
        format!("{v:+.1}")
    }
}

fn pct(v: f32) -> String {
    format!("{:+}%", (v * 100.0).round() as i32)
}

fn mod_text(lang: &Lang, m: &Mod, kind: WeaponKind) -> String {
    let (k, v) = match *m {
        Mod::Damage(d) => ("stat.damage", signed(d)),
        Mod::Cooldown(c) => ("stat.cooldown", pct(c)),
        Mod::Amount(n) => ("stat.amount", signed(n as f32)),
        Mod::Area(a) => ("stat.area", pct(a)),
        Mod::Speed(s) => ("stat.speed", pct(s)),
        Mod::Duration(d) => ("stat.duration", pct(d)),
        Mod::Pierce(n) => (if kind == WeaponKind::Swing { "stat.targets" } else { "stat.pierce" }, signed(n as f32)),
        Mod::Knockback(k) => ("stat.knockback", pct(k)),
        Mod::Crit(c) => ("stat.crit", pct(c)),
    };
    crate::hud::tag(crate::card::mod_code(m), &format!("{} {v}", lang.get(k)))
}

pub fn stat_text(lang: &Lang, s: Stat, v: f32) -> String {
    let (name, val) = stat_parts(lang, s, v);
    format!("{name} {val}")
}

/// Le meme texte dans la couleur de la caracteristique, en rouge si c'est un malus.
pub fn stat_fx(lang: &Lang, s: Stat, v: f32) -> String {
    crate::meta::stat_mark(s, v, &stat_text(lang, s, v))
}

/// Nom d'une statistique et sa valeur, a part.
pub fn stat_parts(lang: &Lang, s: Stat, v: f32) -> (&str, String) {
    let (k, val) = match s {
        Stat::Might => ("stat.might", pct(v)),
        Stat::Area => ("stat.area", pct(v)),
        Stat::Cooldown => ("stat.cooldown", pct(v)),
        Stat::Amount => ("stat.amount", signed(v)),
        Stat::Duration => ("stat.duration", pct(v)),
        Stat::Speed => ("stat.speed", pct(v)),
        Stat::MoveSpeed => ("stat.move_speed", pct(v)),
        Stat::MaxHp => ("stat.max_hp", signed(v / 10.0)),
        Stat::Armor => ("stat.armor", signed(v)),
        Stat::Magnet => ("stat.magnet", pct(v)),
        Stat::DashCooldown => ("stat.dash_cd", pct(v)),
        // vie par seconde -> coeurs par minute
        Stat::Regen => ("stat.regen", format!("{}/min", signed(v * 6.0))),
        Stat::Luck => ("stat.luck", pct(v)),
        Stat::Growth => ("stat.growth", pct(v)),
    };
    (lang.get(k), val)
}

/// 1.5.2 : bourse de rubis : ses points au score sont ecrits (Boss Rush : le score est un temps, les rubis n'y comptent pas).
fn rupees_desc(world: &World, lang: &Lang) -> String {
    let n = world.content.rules.fallback_rupees;
    let s = lang.get("ui.rupees_desc").replace("{n}", &n.to_string());
    if !world.map.rush.is_empty() {
        return s;
    }
    let p = crate::scores::fmt_score(n as u64 * crate::profile::RUPEE_POINTS);
    format!("{s}\n{}", crate::hud::hl_good(&lang.get("ui.rupees_points").replace("{p}", &p)))
}

pub fn offer_info(world: &World, vis: &Vis, lang: &Lang, o: Offer) -> OfferInfo {
    let c = &world.content;
    let new_tag = lang.get("ui.new").to_string();
    let lv_tag = |l: u32| format!("{} {l}", lang.get("ui.level"));
    match o {
        Offer::NewWeapon(id) | Offer::UpgradeWeapon(id) => {
            let def = &c.weapons[id as usize];
            let wid = &c.weapon_ids[id as usize];
            let cur = world.weapon_level(id);
            let level = cur.map_or(1, |l| l + 1);
            let is_new = cur.is_none();
            let desc = if is_new {
                lang.get(&format!("weapon.{wid}.desc")).to_string()
            } else {
                def.levels
                    .get(level as usize - 2)
                    .map(|ms| ms.iter().map(|m| mod_text(lang, m, def.kind)).collect::<Vec<_>>().join(", "))
                    .unwrap_or_default()
            };
            // autre arme possedee qui vise le meme objet : une seule des deux fusionnera
            let rival = |p: u16| {
                world
                    .weapons
                    .iter()
                    .find(|w| w.id != id && !world.fusion_waits(w.id, p) && world.recipes_of(w.id).iter().any(|e| c.passive_index(&e.passive) == Some(p)))
                    .map(|w| w.id)
            };
            let (mut evo, mut rivals, mut note) = (Vec::new(), Vec::new(), String::new());
            for pid in world.recipes_of(id).iter().filter_map(|e| c.passive_index(&e.passive)) {
                let pmax = c.passives[pid as usize].max_level();
                // 1.4.2 : fusion ultime encore possible : l'objet de la fusion normale, pris ou garde, n'est pas montre
                if world.normal_set_aside(id, pid) {
                    continue;
                }
                if !world.partner_free(pid) {
                    // deja pris par une autre fusion
                    note = lang.get("ui.fusion_taken").to_string();
                    evo.push((vis.passives[pid as usize], (0, pmax), false, EVO_TAKEN));
                    continue;
                }
                let lv = world.passive_level(pid);
                let r = rival(pid);
                rivals.extend(r);
                let wait = world.fusion_waits(id, pid);
                let state = if wait { EVO_WAIT } else if r.is_some() { EVO_CLASH } else { EVO_OK };
                evo.push((vis.passives[pid as usize], (lv.unwrap_or(0), pmax), lv.is_some(), state));
            }
            // dispute : bandeau orange sur une nouvelle arme seulement (amelioration : partenaire en orange)
            let clash = if is_new && !rivals.is_empty() { lang.get("ui.fusion_one").to_string() } else { String::new() };
            let prio = evo.iter().any(|e: &(AnimId, (u32, u32), bool, u8)| e.3 == EVO_WAIT);
            OfferInfo {
                icon: vis.weapons[id as usize].icon,
                name: lang.get(&format!("weapon.{wid}.name")).to_string(),
                tag: if is_new { new_tag } else { lv_tag(level) },
                is_new,
                desc,
                level,
                max: def.max_level(),
                evo,
                evo_label: String::new(),
                keep: false,
                fusion: 0,
                clash,
                note,
                prio,
                boosts: Vec::new(),
                stats: Vec::new(),
            }
        }
        Offer::NewPassive(id) | Offer::UpgradePassive(id) => {
            let def = &c.passives[id as usize];
            let pid = &c.passive_ids[id as usize];
            let cur = world.passive_level(id);
            let level = cur.map_or(1, |l| l + 1);
            let is_new = cur.is_none();
            let mut desc = if is_new { lang.get(&format!("passive.{pid}.desc")).to_string() } else { String::new() };
            if let Some(stats) = def.levels.get(level as usize - 1) {
                let s = stats.iter().map(|&(st, v)| stat_fx(lang, st, v)).collect::<Vec<_>>().join(", ");
                if is_new {
                    desc = format!("{desc} ({s})");
                } else {
                    desc = s;
                }
            }
            // armes qui evoluent grace a cet objet
            let evo = c
                .weapons
                .iter()
                .enumerate()
                .filter(|(k, _)| world.partner_free(id) && world.recipes_of(*k as u16).iter().any(|e| &e.passive == pid))
                // 1.4.2 : arme possedee qui ira a sa fusion ultime : cet objet n'est pas pour elle
                .filter(|(k, _)| world.weapon_level(*k as u16).is_none() || !world.normal_set_aside(*k as u16, id))
                .map(|(k, w)| {
                    // arme pas encore debloquee (boss intermediaire) : le joueur ne peut pas l'avoir
                    if world.locked_weapons.contains(&(k as u16)) {
                        return (vis.weapons[k].icon, (0, 0), false, EVO_HIDDEN);
                    }
                    let lv = world.weapon_level(k as u16);
                    // fusion ultime de cette arme en attente : cet objet (fusion normale) attend
                    let wait = lv.is_some() && world.fusion_waits(k as u16, id);
                    (vis.weapons[k].icon, (lv.unwrap_or(0), w.max_level()), lv.is_some(), if wait { EVO_WAIT } else { EVO_OK })
                })
                .collect();
            let boosts = world
                .weapons
                .iter()
                .map(|w| (w.id as usize, &c.weapons[w.id as usize]))
                .filter(|(_, w)| def.levels.iter().flatten().any(|&(s, _)| w.share(s) >= 0.3))
                .map(|(k, _)| vis.weapons[k].icon)
                .collect();
            // deux armes possedees visent cet objet : une seule fusionnera
            let mut evo: Vec<(AnimId, (u32, u32), bool, u8)> = evo;
            let prio = evo.iter().any(|e| e.3 == EVO_WAIT);
            // une arme en attente (fusion ultime prioritaire) ne dispute pas l'objet
            let owners: Vec<usize> = (0..evo.len()).filter(|&k| evo[k].2 && evo[k].3 != EVO_WAIT).collect();
            let clash = if owners.len() >= 2 {
                for &k in &owners {
                    evo[k].3 = EVO_CLASH;
                }
                lang.get("ui.fusion_one").to_string()
            } else {
                String::new()
            };
            OfferInfo {
                icon: vis.passives[id as usize],
                name: lang.get(&format!("passive.{pid}.name")).to_string(),
                tag: if is_new { new_tag } else { lv_tag(level) },
                is_new,
                desc,
                level,
                max: def.max_level(),
                evo,
                evo_label: String::new(),
                keep: false,
                fusion: 0,
                clash,
                note: String::new(),
                prio,
                boosts,
                stats: def.levels.get(level as usize - 1).cloned().unwrap_or_default(),
            }
        }
        Offer::Heal => OfferInfo {
            icon: vis.specials[1], // fee : ne pas confondre avec le Receptacle de coeur
            name: lang.get("ui.heal").to_string(),
            tag: String::new(),
            is_new: false,
            desc: lang.get("ui.heal_desc").to_string(),
            level: 0,
            max: 0,
            evo: Vec::new(),
            evo_label: String::new(),
            keep: false,
            fusion: 0,
            clash: String::new(),
            note: String::new(),
            prio: false,
            boosts: Vec::new(),
            stats: Vec::new(),
        },
        Offer::Rupees => OfferInfo {
            icon: vis.rupees[0], // dessine avec un rouge (`draw_cards_ex`)
            name: lang.get("ui.rupees").to_string(),
            tag: String::new(),
            is_new: false,
            desc: rupees_desc(world, lang),
            level: 0,
            max: 0,
            evo: Vec::new(),
            evo_label: String::new(),
            keep: false,
            fusion: 0,
            clash: String::new(),
            note: String::new(),
            prio: false,
            boosts: Vec::new(),
            stats: Vec::new(),
        },
        Offer::Evolve(into) => {
            let id = &c.weapon_ids[into as usize];
            // recette : l'arme et son partenaire, tous deux en main
            let (from, recipe) = c
                .weapons
                .iter()
                .enumerate()
                .find_map(|(k, w)| w.recipes().find(|e| &e.into == id).map(|e| (k, e)))
                .map_or((None, None), |(k, e)| (Some(k), Some(e)));
            let mut evo = Vec::new();
            if let Some(k) = from {
                let m = c.weapons[k].max_level();
                evo.push((vis.weapons[k].icon, (world.weapon_level(k as u16).unwrap_or(m), m), true, EVO_OK));
            }
            if let Some(pid) = recipe.and_then(|e| c.passive_index(&e.passive)) {
                let m = c.passives[pid as usize].max_level();
                evo.push((vis.passives[pid as usize], (world.passive_level(pid).unwrap_or(m), m), true, EVO_OK));
            }
            let ultimate = from.is_some_and(|k| c.weapons[k].ultimate.as_ref().is_some_and(|u| &u.into == id));
            OfferInfo {
                icon: vis.weapons[into as usize].icon,
                name: crate::hud::hl_fusion(lang.get(&format!("weapon.{id}.name"))),
                tag: lang.get("ui.evolution").to_string(),
                is_new: true,
                desc: lang.get(&format!("weapon.{id}.desc")).to_string(),
                level: 0,
                max: 0,
                evo,
                evo_label: lang.get("ui.fusion_of").to_string(),
                keep: false,
                fusion: if ultimate { 2 } else { 1 },
                clash: String::new(),
                note: String::new(),
                prio: false,
                boosts: Vec::new(),
                stats: Vec::new(),
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Choix de niveau

/// Disposition des cartes : (position, taille) de chacune.
pub fn card_rects(view: Vec2, n: usize) -> Vec<(Vec2, Vec2)> {
    card_rects_ex(view, n, 0.0)
}

/// Largeur des cartes de choix, et leur ecart avec les colonnes des bonus.
const CARD_W: f32 = 400.0;
const SIDE_GAP: f32 = 12.0;

/// Ecran trop etroit pour une colonne de bonus de chaque cote des cartes (4:3).
pub fn narrow_cards(view: Vec2) -> bool {
    view.x < CARD_W + 2.0 * (SIDE_GAP + crate::statview::CELL.x + 4.0)
}

/// 1.5.1 : colonnes des bonus autour des cartes (`statview`) : une de chaque cote ; ecran etroit : une seule, a droite.
/// Rend le bord gauche des cartes, leur largeur, et le bord gauche de chaque colonne.
fn card_columns(view: Vec2) -> (f32, f32, Vec<f32>) {
    use crate::statview::CELL;
    let (w, gap) = (CARD_W, SIDE_GAP);
    if !narrow_cards(view) {
        let x = ((view.x - w) * 0.5).round();
        return (x, w, vec![x - gap - CELL.x, x + w + gap]);
    }
    let w = w.min(view.x - 10.0 - gap - CELL.x);
    let x = ((view.x - w - gap - CELL.x) * 0.5).round();
    (x, w, vec![x + w + gap])
}

/// Bonus du joueur et maximums autour des cartes, avec ce que changerait la carte visee.
/// Rend la phrase qui dit que la carte visee ne servirait a rien (bonus deja au maximum).
fn draw_card_columns(list: &mut DrawList, ctx: &Ctx, world: &World, lang: &Lang, infos: &[OfferInfo], sel: usize, a: f32) -> Option<String> {
    use crate::statview::{View, CELL, HERO, WEAPON};
    let item = infos.get(sel).map_or(&[][..], |i| &i.stats);
    let v = View { lang, rules: &world.content.rules, now: world.bonus(), item };
    let (x, w, at) = card_columns(ctx.view);
    // en bas de l'ecran, sous les armes et les objets, a la meme hauteur ; une seule : du niveau jusqu'en bas. Celle de droite a
    // une case de moins : les caracteristiques sans maximum la prennent (ecran etroit : une ligne, a gauche du niveau)
    let wide = at.len() == 2;
    let sides = if wide { vec![v.capped(&WEAPON), v.capped(&HERO)] } else { vec![v.all()] };
    let n = sides.iter().map(Vec::len).max().unwrap_or(0).max(if wide { sides[1].len() + 1 } else { 0 });
    let top = ctx.view.y - if wide { 6.0 } else { 0.0 } - CELL.y * n as f32;
    for (left, stats) in at.iter().zip(&sides).filter(|s| !s.1.is_empty()) {
        v.column(list, ctx, stats, Vec2::new(*left, top), a);
    }
    if wide {
        v.amounts(list, ctx, Vec2::new(at[1], top + CELL.y * sides[1].len() as f32), a);
    } else {
        v.amounts_line(list, ctx, Vec2::new(at[0] - 8.0, 1.0), a);
    }
    // la phrase est centree sur l'ecran, entre les rubis (`hud` : les verts seuls dans un ecran etroit) et le bord des cartes
    let mid = ctx.view.x * 0.5;
    v.full(ctx, 2.0 * (mid - if wide { 182.0 } else { 96.0 }).min(x + w - mid))
}

/// Cartes de choix avec `extra` pixels reserves dessous (boutons Relancer / Passer).
pub fn card_rects_ex(view: Vec2, n: usize, extra: f32) -> Vec<(Vec2, Vec2)> {
    let (x, w, _) = card_columns(view);
    let gap = 12.0;
    let place = |h: f32| {
        let total = n as f32 * h + (n.saturating_sub(1)) as f32 * gap + extra;
        ((78.0f32).max(((view.y - total) * 0.5 + 18.0).round()), total)
    };
    // 70 de haut quand la vue le permet : les icones de fusion (bas de carte) ne touchent plus la 2e ligne de la
    // description (1.3.0) ; sinon 64
    // (le haut reste celui des cartes de 64 : titre et sous-titre ne bougent pas, elles grandissent vers le bas)
    let y0 = place(64.0).0;
    // 1.3.1 : 4 cartes en 640x360 (sorciere) depassaient en bas : ecart reduit a 6, puis cartes moins hautes
    // (54 au moins : la case d'icone fait 44)
    let room = view.y - 8.0 - y0 - extra;
    let fits = |h: f32, g: f32| n as f32 * h + n.saturating_sub(1) as f32 * g <= room;
    let (h, gap) = [(72.0, gap), (64.0, gap), (64.0, 6.0)]
        .into_iter()
        .find(|&(h, g)| fits(h, g))
        .unwrap_or_else(|| (((room - n.saturating_sub(1) as f32 * 6.0) / n.max(1) as f32).floor().max(54.0), 6.0));
    (0..n).map(|k| (Vec2::new(x, y0 + k as f32 * (h + gap)), Vec2::new(w, h))).collect()
}

#[cfg(test)]
mod card_fit {
    #[test]
    fn four_cards_fit_640x360() {
        for extra in [0.0, super::LEVELUP_EXTRA] {
            let r = super::card_rects_ex(engine::Vec2::new(640.0, 360.0), 4, extra);
            let (p, s) = r[3];
            assert!(p.y + s.y + extra <= 352.0, "{extra}: {p:?} {s:?}");
            assert!(s.y >= 54.0);
        }
    }
}

/// Delai avant d'accepter un choix ou de bouger le curseur (evite de valider par erreur en attaquant) ;
/// 1.4.2 : 0,3 -> 0,5 s.
pub const LEVELUP_LOCK: f32 = 0.5;

/// Place reservee sous les cartes de montee de niveau pour Relancer / Passer.
pub const LEVELUP_EXTRA: f32 = 30.0;

/// Choix a la montee de niveau : une carte, ou l'un des deux boutons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LevelPick {
    Card(usize),
    Reroll,
    Skip,
}

/// 1.5.2 : image de la bourse de rubis : un vert et un rouge cote a cote, centres sur `at` (18 px de large a l'echelle 1).
fn rupee_pair(list: &mut DrawList, ctx: &Ctx, vis: &Vis, at: Vec2, scale: f32, a: f32) {
    let params = Params::default().scale(Vec2::splat(scale)).color([1.0, 1.0, 1.0, a]);
    // leur pied est en bas : descendus d'une demi-hauteur
    for (k, dx) in [(0, -4.5), (2, 4.5)] {
        list.frame(ctx.atlas.frame(vis.rupees[k], 0.0), at + Vec2::new(dx, 6.0) * scale, &params);
    }
}

/// Tout est au maximum : il ne reste que le soin et les rubis (sans Relancer ni Passer).
pub fn only_fallback(offers: &[Offer]) -> bool {
    offers.iter().all(|o| matches!(o, Offer::Heal | Offer::Rupees))
}

/// Boutons Relancer et Passer, sous les cartes.
pub fn levelup_buttons(view: Vec2, n: usize) -> [(Vec2, Vec2); 2] {
    let rects = card_rects_ex(view, n, LEVELUP_EXTRA);
    let (p, s) = rects.last().copied().unwrap_or((Vec2::new(20.0, 80.0), Vec2::new(view.x - 40.0, 64.0)));
    let y = p.y + s.y + 10.0;
    let bw = ((s.x - 8.0) * 0.5).floor();
    [(Vec2::new(p.x, y), Vec2::new(bw, 20.0)), (Vec2::new(p.x + s.x - bw, y), Vec2::new(bw, 20.0))]
}

#[allow(clippy::too_many_arguments)]
pub fn draw_levelup(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, offers: &[Offer], sel: usize, t: f32) {
    let infos: Vec<OfferInfo> = offers.iter().map(|&o| offer_info(world, vis, lang, o)).collect();
    // une fusion est proposee : le sous-titre l'annonce
    let sub = if infos.iter().any(|i| i.fusion > 0) {
        crate::hud::hl_fusion(lang.get("ui.choose_fusion"))
    } else if only_fallback(offers) {
        lang.get("ui.choose_fallback").to_string()
    } else {
        lang.get("ui.choose").to_string()
    };
    draw_cards_ex(list, ctx, world, vis, lang, (lang.get("ui.levelup"), &sub, GOLD), &infos, sel, t, LEVELUP_EXTRA, None);
    if only_fallback(offers) {
        return;
    }
    // Relancer / Passer : nombre restant dans la partie ; grise quand il n'en reste plus
    let main = ctx.atlas.font("main");
    let white = &vis.white;
    let n = offers.len();
    let u = ((t - n as f32 * 0.05) / 0.18).clamp(0.0, 1.0);
    let rt = ctx.real_time as f32;
    let counts = [world.mods.rerolls, world.mods.skips];
    let labels = [lang.get("ui.reroll"), lang.get("ui.skip")];
    for (k, (pos, size)) in levelup_buttons(ctx.view, n).into_iter().enumerate() {
        let on = counts[k] > 0;
        let selected = sel == n + k;
        let a = u * if on { 1.0 } else { 0.45 };
        list.rect(white, pos, size, with_alpha(CARD_BG, a));
        let border = if selected {
            with_alpha(GOLD, a * if t < LEVELUP_LOCK { 0.6 } else { 0.75 + 0.25 * (rt * 6.0).sin() })
        } else {
            [1.0, 1.0, 1.0, 0.3 * a]
        };
        frame_rect(list, white, pos, size, border);
        if selected && t >= LEVELUP_LOCK {
            crate::hub::focus_frame(list, ctx, pos, size);
        }
        let label = format!("{}  ({})", labels[k], counts[k]);
        let c = if selected { WHITE } else { SOFT };
        text(list, main, &label, Vec2::new(pos.x + size.x * 0.5, crate::hud::mid_y(main, pos.y, size.y, 1.0)), 1.0, with_alpha(c, a), Align::Center);
    }
}

/// Choix de l'arme qui evolue quand plusieurs partagent le meme objet partenaire : une carte par
/// arme evoluee, l'arme actuelle en dessous.
#[allow(clippy::too_many_arguments)]
pub fn draw_evo_choice(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, options: &[(usize, u16)], sel: usize, t: f32) {
    let c = &world.content;
    let partner = options
        .first()
        .and_then(|&(slot, into)| {
            let w = world.weapons.get(slot)?;
            c.weapons[w.id as usize].recipes().find(|e| e.into == c.weapon_ids[into as usize])
        })
        .map(|e| lang.get(&format!("passive.{}.name", e.passive)).to_string())
        .unwrap_or_default();
    let infos: Vec<OfferInfo> = options
        .iter()
        .map(|&(slot, into)| {
            let from = world.weapons.get(slot).map_or(0, |w| w.id);
            OfferInfo {
                icon: vis.weapons[into as usize].icon,
                name: lang.get(&format!("weapon.{}.name", c.weapon_ids[into as usize])).to_string(),
                tag: lang.get("ui.evolution").to_string(),
                is_new: true,
                desc: lang.get(&format!("weapon.{}.desc", c.weapon_ids[into as usize])).to_string(),
                level: 0,
                max: 0,
                evo: vec![(vis.weapons[from as usize].icon, (world.weapon_level(from).unwrap_or(0), c.weapons[from as usize].max_level()), true, EVO_OK)],
                evo_label: lang.get("ui.evo_from").to_string(),
                keep: false,
                fusion: 1,
                clash: String::new(),
                note: String::new(),
                prio: false,
                boosts: Vec::new(),
                stats: Vec::new(),
            }
        })
        .collect();
    let sub = lang.get("ui.evo_choose").replace("{a}", &crate::hud::hl(&partner));
    draw_cards(list, ctx, world, vis, lang, (lang.get("ui.evolution"), &sub, rgb(255, 160, 255)), &infos, sel, t);
}

/// Cote de la pastille « deja possede » (bord dore compris) ; 1.4.2 : 8 (etait 10, jugee trop grosse).
const OWNED_BOX: f32 = 8.0;
/// Coche de 4 x 3 px (branche courte a gauche) dans l'interieur de 6 x 6, a 1 px des bords gauche, droit et haut.
const OWNED_TICK: [(f32, f32); 4] = [(0.0, 1.0), (1.0, 2.0), (2.0, 1.0), (3.0, 0.0)];

/// Pastille « deja possede » : fond vert, bord dore, coche blanche ; `p` : son coin haut gauche.
/// 1.4.2 : un peu transparente (ressortait trop) : bord et fond a 55 %, coche a 80 %.
fn owned_check(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, a: f32) {
    // bord en quatre traits (pas sous le fond : les deux transparents se melangeraient)
    let (n, gold) = (OWNED_BOX, with_alpha(GOLD, 0.55 * a));
    for (at, size) in [(Vec2::ZERO, Vec2::new(n, 1.0)), (Vec2::new(0.0, n - 1.0), Vec2::new(n, 1.0)), (Vec2::Y, Vec2::new(1.0, n - 2.0)), (Vec2::new(n - 1.0, 1.0), Vec2::new(1.0, n - 2.0))] {
        list.rect(white, p + at, size, gold);
    }
    list.rect(white, p + Vec2::ONE, Vec2::splat(n - 2.0), with_alpha(rgb(40, 130, 60), 0.55 * a));
    for (x, y) in OWNED_TICK {
        list.rect(white, p + Vec2::new(2.0 + x, 2.0 + y), Vec2::ONE, with_alpha(WHITE, 0.8 * a));
    }
}

/// Coop, choix en cours : protection restante, puis (vrai) l'avertissement qu'elle est finie.
pub fn choice_timer(world: &World, lang: &Lang) -> (String, Color, bool) {
    let left = sim::world::CHOICE_SHIELD - world.player.choose_t;
    if left > 0.0 {
        (lang.get("ui.coop.shield").replace("{n}", &format!("{}", left.ceil() as u32)), GOLD, false)
    } else {
        (lang.get("ui.coop.exposed").to_string(), rgb(255, 120, 110), true)
    }
}

/// Cartes de choix (montee de niveau, recompense de rencontre) : titre, sous-titre et couleur du titre.
#[allow(clippy::too_many_arguments)]
pub fn draw_cards(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, head: (&str, &str, Color), infos: &[OfferInfo], sel: usize, t: f32) {
    draw_cards_ex(list, ctx, world, vis, lang, head, infos, sel, t, 0.0, None);
}

/// Cartes d'un choix a part (butin d'un champion) : fond, bordure, coins ornes et etiquettes a la
/// couleur de chaque carte (`themes`, une par carte : le genre de butin), fond de l'ecran teinte de
/// `theme` ; on ne les confond pas avec une montee de niveau.
#[allow(clippy::too_many_arguments)]
pub fn draw_cards_themed(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, head: (&str, &str, Color), infos: &[OfferInfo], sel: usize, t: f32, theme: Color, themes: &[Color]) {
    draw_cards_ex(list, ctx, world, vis, lang, head, infos, sel, t, 0.0, Some((theme, themes)));
}

#[allow(clippy::too_many_arguments)]
fn draw_cards_ex(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, head: (&str, &str, Color), infos: &[OfferInfo], sel: usize, t: f32, extra: f32, themes: Option<(Color, &[Color])>) {
    let theme = themes.map(|t| t.0);
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let white = &vis.white;
    // choix a part : l'ecran entier prend un voile de sa couleur
    let veil = theme.map_or(DIM, |c| [c[0] * 0.12, c[1] * 0.06, c[2] * 0.16, DIM[3]]);
    dim(list, vis, view, with_alpha(veil, (t / 0.15).min(1.0)));
    let full = draw_card_columns(list, ctx, world, lang, infos, sel, (t / 0.2).min(1.0));
    let rects = card_rects_ex(view, infos.len(), extra);
    // bandeau a cheval sur le haut de la premiere carte (8 px au-dessus) : titre et sous-titre remontent (1.3.0) ; moins dans un
    // ecran etroit, ou les caracteristiques sans maximum sont au-dessus du titre
    let lift = if !infos.first().is_some_and(|i| i.keep || i.fusion > 0) { 0.0 } else if narrow_cards(view) { 8.0 } else { 13.0 };
    let y0 = rects.first().map_or(94.0, |r| r.0.y) - lift;
    let big = crate::hud::title_scale(main, head.0, view.x, 2.0);
    let pop = if t < 0.1 { big + 1.0 } else { big };
    let gap = if lift == 8.0 { 51.0 } else { 54.0 };
    text(list, main, head.0, Vec2::new(view.x * 0.5, y0 - gap - (pop - 2.0) * 7.0 + (2.0 - big) * 7.0), pop, head.2, Align::Center);
    // coop, ecran etroit : la protection restante a la place du sous-titre (en haut, les caracteristiques sans maximum)
    let timer = (narrow_cards(view) && !world.others.is_empty() && world.player.choosing()).then(|| choice_timer(world, lang));
    let (sub, ink) = match (&full, &timer) {
        (Some(f), None | Some((.., false))) => (f.as_str(), CLASH),
        (_, Some((s, c, _))) => (s.as_str(), *c),
        _ => (head.1, SOFT),
    };
    text(list, main, sub, Vec2::new(view.x * 0.5, y0 - 19.0), 1.0, ink, Align::Center);
    let locked = t < LEVELUP_LOCK;
    let rt = ctx.real_time as f32;
    for (k, ((pos, size), info)) in rects.into_iter().zip(infos).enumerate() {
        let theme = themes.map(|(c, v)| v.get(k).copied().unwrap_or(c));
        // fusion possible avec un objet (ou une arme) deja possede : la carte brille en rose
        let star = info.fusion;
        // meme objet de fusion qu'une arme possedee : pas de rose « fusion possible », le bandeau orange previent
        let fusion = info.evo.iter().any(|e| e.2 && e.3 == EVO_OK) && !info.keep && star == 0 && info.clash.is_empty();
        let keep = info.keep;
        // fusion proposee : couleur de la carte (rose ; or pour la fusion ultime)
        let hc_star = if star == 2 { KEEP } else { FUSION };
        // entree echelonnee par la droite
        let u = ((t - k as f32 * 0.05) / 0.18).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - u) * (1.0 - u);
        let selected = k == sel;
        let pos = pos + Vec2::new(((1.0 - e) * 60.0).round() + if selected { 4.0 } else { 0.0 }, 0.0);
        let a = e;
        let bg = if keep || star == 2 {
            KEEP_BG
        } else if fusion || star > 0 {
            FUSION_BG
        } else if let Some(c) = theme {
            [c[0] * 0.22, c[1] * 0.12, c[2] * 0.26, 0.95]
        } else {
            CARD_BG
        };
        list.rect(white, pos, size, with_alpha(bg, a));
        let pulse = 0.75 + 0.25 * (rt * 6.0).sin();
        let border = if selected {
            with_alpha(GOLD, a * if locked { 0.6 } else { pulse })
        } else if star > 0 {
            with_alpha(hc_star, a * (0.75 + 0.25 * (rt * 5.0).sin()))
        } else if keep {
            with_alpha(KEEP, a * (0.7 + 0.3 * (rt * 4.0).sin()))
        } else if let Some(c) = theme {
            with_alpha(c, a * (0.6 + 0.2 * (rt * 3.0).sin()))
        } else if fusion {
            with_alpha(FUSION, a * (0.55 + 0.35 * (rt * 4.0).sin()))
        } else {
            [1.0, 1.0, 1.0, 0.3 * a]
        };
        frame_rect(list, white, pos, size, border);
        if selected && !locked {
            crate::hub::focus_frame(list, ctx, pos, size);
        } else if selected {
            frame_rect(list, white, pos + Vec2::ONE, size - Vec2::splat(2.0), with_alpha(border, 0.5));
        }
        if let Some(c) = theme {
            // coins ornes, hors de la carte : la forme dit « choix a part » avant la couleur
            let cc = with_alpha(c, a);
            for (x, y, sx, sy) in [(0.0, 0.0, -1.0, -1.0), (1.0, 0.0, 1.0, -1.0), (0.0, 1.0, -1.0, 1.0), (1.0, 1.0, 1.0, 1.0)] {
                let corner = pos + Vec2::new(x * size.x, y * size.y);
                let o = corner + Vec2::new(if sx < 0.0 { -4.0 } else { 2.0 }, if sy < 0.0 { -4.0 } else { 2.0 });
                let hx = if sx < 0.0 { o.x } else { o.x - 8.0 };
                let vy = if sy < 0.0 { o.y } else { o.y - 8.0 };
                list.rect(white, Vec2::new(hx, o.y), Vec2::new(10.0, 2.0), cc);
                list.rect(white, Vec2::new(o.x, vy), Vec2::new(2.0, 10.0), cc);
            }
        }
        if fusion || keep || star > 0 {
            // halo qui respire autour de la carte (rose : fusion possible ; or : objet garde) et des
            // etincelles qui en font le tour ; fusion proposee : le halo le plus fort, reflet compris
            let strong = keep || star > 0;
            let hc = if star > 0 { hc_star } else if keep { KEEP } else { FUSION };
            let glow = if strong { 0.4 + 0.25 * (rt * 4.0).sin() } else { 0.25 + 0.2 * (rt * 4.0).sin() };
            list.set(Space::Ui, Blend::Add);
            frame_rect(list, white, pos - Vec2::splat(2.0), size + Vec2::splat(4.0), with_alpha(hc, glow * a));
            frame_rect(list, white, pos - Vec2::splat(3.0), size + Vec2::splat(6.0), with_alpha(hc, glow * 0.5 * a));
            if strong {
                frame_rect(list, white, pos - Vec2::splat(5.0), size + Vec2::splat(10.0), with_alpha(hc, glow * 0.25 * a));
                // reflet qui balaie la carte
                let sweep = ((rt * 0.6).fract() * (size.x + 60.0)) - 30.0;
                for i in 0..6 {
                    let x = (pos.x + sweep + i as f32 * 3.0).clamp(pos.x, pos.x + size.x - 2.0);
                    list.rect(white, Vec2::new(x.round(), pos.y + 1.0), Vec2::new(2.0, size.y - 2.0), with_alpha(hc, 0.05 * a));
                }
            }
            let per = 2.0 * (size.x + size.y);
            let n = if star > 0 { 6 } else if keep { 4 } else { 2 };
            for s in 0..n {
                let d = ((rt * 140.0 + s as f32 * per / n as f32) % per + per) % per;
                let q = if d < size.x {
                    pos + Vec2::new(d, 0.0)
                } else if d < size.x + size.y {
                    pos + Vec2::new(size.x, d - size.x)
                } else if d < 2.0 * size.x + size.y {
                    pos + Vec2::new(size.x - (d - size.x - size.y), size.y)
                } else {
                    pos + Vec2::new(0.0, size.y - (d - 2.0 * size.x - size.y))
                };
                list.rect(white, (q - Vec2::splat(1.5)).round(), Vec2::splat(3.0), with_alpha(WHITE, 0.9 * a));
                list.rect(white, (q - Vec2::splat(3.0)).round(), Vec2::splat(6.0), with_alpha(hc, 0.35 * a));
            }
            list.set(Space::Ui, Blend::Alpha);
        }
        if keep || star > 0 {
            // bandeau a cheval sur le bord haut : « Gardee apres la partie » (or), « Fusion ! » (rose),
            // « Fusion ultime ! » (or)
            let label = match star {
                1 => lang.get("ui.fusion_banner"),
                2 => lang.get("ui.fusion_ultimate"),
                _ => lang.get("ui.keep_banner"),
            };
            let (fill, edge, ink) = if star == 1 { (FUSION, rgb(110, 20, 95), rgb(60, 0, 50)) } else { (KEEP, rgb(120, 70, 0), rgb(60, 30, 0)) };
            let lw = main.measure(label) as f32 + 12.0;
            let bp = Vec2::new((pos.x + size.x * 0.5 - lw * 0.5).round(), pos.y - 12.0);
            list.rect(white, bp, Vec2::new(lw, 16.0), with_alpha(fill, a));
            frame_rect(list, white, bp, Vec2::new(lw, 16.0), with_alpha(edge, a));
            text(list, main, label, Vec2::new(bp.x + lw * 0.5, crate::hud::mid_y(main, bp.y, 16.0, 1.0)), 1.0, with_alpha(ink, a), Align::Center);
        }
        // icone x2 dans sa case
        let ib = Vec2::new(44.0, 44.0);
        // carte etroite (4:3) : moins de marge, les descriptions gardent leurs deux lignes
        let pad = if size.x < 400.0 { 6.0 } else { 10.0 };
        let ip = pos + Vec2::new(pad, (size.y - ib.y) * 0.5);
        list.rect(white, ip, ib, [0.0, 0.0, 0.0, 0.5 * a]);
        frame_rect(list, white, ip, ib, [1.0, 1.0, 1.0, 0.25 * a]);
        let mut icon_at = ip + ib * 0.5;
        if star > 0 {
            // l'arme obtenue rayonne dans sa case et flotte doucement
            list.set(Space::Ui, Blend::Add);
            let glow = 0.18 + 0.1 * (rt * 4.0).sin();
            for r in [18.0f32, 13.0, 8.0] {
                let gp = (ip + ib * 0.5 - Vec2::splat(r)).round();
                list.rect(white, gp, Vec2::splat(r * 2.0), with_alpha(hc_star, glow * a));
            }
            list.set(Space::Ui, Blend::Alpha);
            icon_at.y -= (1.5 * (rt * 3.0).sin()).round();
        }
        let twice = Params::default().scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, a]);
        if info.icon == vis.rupees[0] {
            rupee_pair(list, ctx, vis, icon_at, 2.0, a);
        } else {
            list.frame(atlas.frame(info.icon, 0.0), icon_at, &twice);
        }
        // 1.4.2 : deja possede (montee de niveau) : coche verte dans le coin haut droit de la case
        if !info.is_new && info.level >= 2 {
            owned_check(list, white, ip + Vec2::new(ib.x - 2.0 - OWNED_BOX, 2.0), a);
        }
        // touche directe
        text(list, atlas.font("hud"), &(k + 1).to_string(), pos + Vec2::new(4.0, 4.0), 1.0, [1.0, 1.0, 1.0, 0.4 * a], Align::Left);
        let tx = ip.x + ib.x + pad;
        let name_c = if keep || star == 2 { KEEP } else if star == 1 { FUSION_LIGHT } else if selected { WHITE } else { SOFT };
        text(list, main, &info.name, Vec2::new(tx, pos.y + 4.0), 1.0, with_alpha(name_c, a), Align::Left);
        let mut tag_w = 0.0;
        if !info.tag.is_empty() {
            let c = if star > 0 { hc_star } else if let (Some(c), false) = (theme, keep) { c } else if info.is_new { NEW_GREEN } else { GOLD };
            tag_w = text(list, main, &info.tag, Vec2::new(pos.x + size.x - 8.0, pos.y + 4.0), 1.0, with_alpha(c, a), Align::Right);
        }
        // pastilles de niveau, sur la ligne du nom, a gauche de l'etiquette
        if info.max > 1 {
            let right = pos.x + size.x - 8.0 - tag_w - 8.0;
            list.probe_block(Vec2::new(right - info.max as f32 * 6.0 + 2.0, pos.y + 8.0), Vec2::new(info.max as f32 * 6.0 - 2.0, 4.0), "niveaux");
            for l in 1..=info.max {
                let px = right - (info.max - l + 1) as f32 * 6.0 + 2.0;
                let c = if l < info.level {
                    [1.0, 1.0, 1.0, 0.8 * a]
                } else if l == info.level {
                    let blink = (ctx.real_time as f32 * 5.0).fract() < 0.6;
                    with_alpha(if blink { GOLD } else { WHITE }, a)
                } else {
                    [1.0, 1.0, 1.0, 0.18 * a]
                };
                list.rect(white, Vec2::new(px, pos.y + 8.0), Vec2::new(4.0, 4.0), c);
            }
        }
        let width = size.x - (tx - pos.x) - pad;
        let lines = wrap(main, &info.desc, width, 1.0);
        // lignes qui tiennent au-dessus du partenaire d'evolution (ou du bas de la carte)
        let floor = if info.evo.is_empty() { size.y - 3.0 } else { size.y - 17.0 - 3.0 };
        let fit = ((floor - 21.0 - 14.0) / crate::hud::LINE).floor().max(0.0) as usize + 1;
        for (li, l) in lines.iter().take(fit).enumerate() {
            let y = pos.y + 4.0 + crate::hud::LINE + li as f32 * crate::hud::LINE;
            text(list, main, l, Vec2::new(tx, y), 1.0, with_alpha(rgb(230, 230, 240), a), Align::Left);
        }
        // partenaire d'evolution : c'est la que les choix prennent du sens
        if !info.evo.is_empty() {
            let y = pos.y + size.y - 17.0;
            let lbl = if !info.evo_label.is_empty() {
                info.evo_label.as_str()
            } else if fusion {
                lang.get("ui.fusion_with")
            } else {
                lang.get("ui.evolves")
            };
            let lc = if star > 0 { hc_star } else if fusion { FUSION } else { rgb(190, 170, 110) };
            let mut x = tx + text(list, main, lbl, Vec2::new(tx, y), 1.0, with_alpha(lc, a), Align::Left) + 14.0;
            // pastille au bout de la ligne, dans la carte : orange (une seule fusion), doree (fusion ultime
            // d'abord), grise (objet deja pris)
            let pill = if !info.clash.is_empty() {
                Some((info.clash.as_str(), CLASH, rgb(120, 50, 0), rgb(60, 20, 0)))
            } else if info.prio {
                Some((lang.get("ui.fusion_prio"), KEEP, rgb(120, 70, 0), rgb(60, 30, 0)))
            } else if !info.note.is_empty() {
                Some((info.note.as_str(), rgb(150, 150, 165), rgb(70, 70, 85), rgb(30, 30, 40)))
            } else {
                None
            };
            if let Some((label, fill, edge, ink)) = pill {
                let lw = main.measure(label) as f32 + 10.0;
                let bp = Vec2::new(pos.x + size.x - 8.0 - lw, y - 1.0);
                list.rect(white, bp, Vec2::new(lw, 14.0), with_alpha(fill, a));
                frame_rect(list, white, bp, Vec2::new(lw, 14.0), with_alpha(edge, a));
                text(list, main, label, Vec2::new(bp.x + lw * 0.5, crate::hud::mid_y(main, bp.y, 14.0, 1.0)), 1.0, with_alpha(ink, a), Align::Center);
            }
            for (k, (icon, (lv, max), owned, state)) in info.evo.iter().enumerate() {
                // partenaires possibles : l'un OU l'autre (une seule fusion par arme) ; recette d'une fusion
                // proposee (« Fusion de ») : l'arme + son objet
                if k > 0 {
                    let sep = if info.evo_label.is_empty() { lang.get("ui.or") } else { "+" };
                    x += text(list, main, sep, Vec2::new(x, y), 1.0, with_alpha(SOFT, a), Align::Left) + 14.0;
                }
                let c = match *state {
                    EVO_CLASH => CLASH,
                    EVO_TAKEN | EVO_WAIT => TAKEN,
                    _ if *owned => FUSION_LIGHT,
                    _ => [1.0, 1.0, 1.0, 0.55],
                };
                // l'objet deja possede sautille ; inconnu : silhouette sombre ; deja pris : grise
                // (carte etroite : la 2e ligne de la description peut passer juste au-dessus, l'icone descend d'un pixel)
                let under = lines.iter().take(fit).nth(1).is_some_and(|l| tx + main.measure(l) as f32 > x - 8.0);
                let hop = if under { -1.0 } else if *owned && *state == EVO_OK { (2.0 * (rt * 6.0).sin().abs()).round() } else { 0.0 };
                let ic = match *state {
                    EVO_HIDDEN => [0.05, 0.05, 0.1, 0.9],
                    EVO_TAKEN | EVO_WAIT => [0.35, 0.35, 0.4, 0.8],
                    _ if *owned => WHITE,
                    _ => c,
                };
                list.frame(atlas.frame(*icon, 0.0), Vec2::new(x, y + 6.0 - hop), &Params::default().color(with_alpha(ic, a)));
                // disputee par une autre arme : cadre orange autour de l'icone
                if *state == EVO_CLASH {
                    frame_rect(list, white, Vec2::new(x - 9.0, y - 4.0), Vec2::new(18.0, 18.0), with_alpha(CLASH, a));
                }
                x += 11.0;
                // partenaire possede : ses points de niveau (la fusion demande le maximum)
                if *owned && *max > 1 {
                    for l in 1..=*max {
                        let on = l <= *lv;
                        list.rect(white, Vec2::new(x + (l - 1) as f32 * 4.0, y + 4.0), Vec2::new(3.0, 3.0), with_alpha(c, if on { a } else { 0.25 * a }));
                    }
                    x += *max as f32 * 4.0 + 2.0;
                }
                x += 4.0;
            }
            // a droite : les armes que l'objet renforce (rien si une pastille ou les partenaires prennent la place)
            let lbl = lang.get("ui.boosts");
            let icons = info.boosts.len() as f32 * 14.0;
            let left = pos.x + size.x - 10.0 - icons;
            if !info.boosts.is_empty() && info.clash.is_empty() && !info.prio && left > x {
                let lw = main.measure(lbl) as f32 + 6.0;
                if left - lw > x {
                    text(list, main, lbl, Vec2::new(left - lw, y), 1.0, with_alpha(NEW_GREEN, a), Align::Left);
                }
                for (k, icon) in info.boosts.iter().enumerate() {
                    let at = Vec2::new(left + k as f32 * 14.0 + 7.0, y + 6.0);
                    list.frame(atlas.frame(*icon, 0.0), at, &Params::default().scale(Vec2::splat(0.75)).color([1.0, 1.0, 1.0, a]));
                }
            }
        }
    }
}

/// Lit le choix ; renvoie l'indice valide le cas echeant.
pub fn input_levelup(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize, t: f32) -> (Option<usize>, bool) {
    // 1.4.2 : pendant le delai, ni choix ni deplacement du curseur (haut/bas involontaires)
    if t < LEVELUP_LOCK {
        return (None, false);
    }
    let mut moved = false;
    if nav.up && *sel > 0 {
        *sel -= 1;
        moved = true;
    }
    if nav.down && *sel + 1 < n {
        *sel += 1;
        moved = true;
    }
    let rects = card_rects(view, n);
    if let Some(m) = nav.hover {
        for (k, (p, s)) in rects.iter().enumerate() {
            if inside(m, *p, *s) && *sel != k {
                *sel = k;
                moved = true;
            }
        }
    }
    if t < LEVELUP_LOCK {
        return (None, moved);
    }
    if let Some(d) = nav.digit.filter(|&d| d < n) {
        return (Some(d), moved);
    }
    if nav.click {
        for (k, (p, s)) in rects.iter().enumerate() {
            if inside(nav.mouse, *p, *s) {
                return (Some(k), moved);
            }
        }
    }
    (nav.confirm.then_some(*sel), moved)
}

/// Montee de niveau : cartes (haut / bas), puis les boutons Relancer et Passer dessous
/// (gauche / droite entre les deux). `avail` : il en reste dans la partie.
pub fn input_levelup_ex(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize, t: f32, avail: [bool; 2]) -> (Option<LevelPick>, bool) {
    let mut moved = false;
    let last = n.saturating_sub(1);
    // bouton epuise : le curseur revient sur l'autre, ou sur la derniere carte
    if *sel >= n && !avail.get(*sel - n).copied().unwrap_or(false) {
        let other = if *sel == n { n + 1 } else { n };
        *sel = if avail[other - n] { other } else { last };
    }
    // 1.4.2 : pendant le delai, ni choix ni deplacement du curseur (haut/bas involontaires)
    if t < LEVELUP_LOCK {
        return (None, false);
    }
    if nav.up {
        if *sel >= n {
            *sel = last;
            moved = true;
        } else if *sel > 0 {
            *sel -= 1;
            moved = true;
        }
    } else if nav.down {
        if *sel + 1 < n {
            *sel += 1;
            moved = true;
        } else if *sel == last && *sel < n {
            if avail[0] {
                *sel = n;
                moved = true;
            } else if avail[1] {
                *sel = n + 1;
                moved = true;
            }
        }
    } else if (nav.left || nav.right) && *sel >= n {
        let other = if *sel == n { n + 1 } else { n };
        if avail[other - n] {
            *sel = other;
            moved = true;
        }
    }
    let rects = card_rects_ex(view, n, LEVELUP_EXTRA);
    let buttons = levelup_buttons(view, n);
    if let Some(m) = nav.hover {
        for (k, (p, s)) in rects.iter().enumerate() {
            if inside(m, *p, *s) && *sel != k {
                *sel = k;
                moved = true;
            }
        }
        for (k, (p, s)) in buttons.iter().enumerate() {
            if avail[k] && inside(m, *p, *s) && *sel != n + k {
                *sel = n + k;
                moved = true;
            }
        }
    }
    if t < LEVELUP_LOCK {
        return (None, moved);
    }
    let pick = |k: usize| if k < n { LevelPick::Card(k) } else if k == n { LevelPick::Reroll } else { LevelPick::Skip };
    if let Some(d) = nav.digit.filter(|&d| d < n) {
        return (Some(LevelPick::Card(d)), moved);
    }
    if nav.click {
        for (k, (p, s)) in rects.iter().enumerate() {
            if inside(nav.mouse, *p, *s) {
                return (Some(LevelPick::Card(k)), moved);
            }
        }
        for (k, (p, s)) in buttons.iter().enumerate() {
            if avail[k] && inside(nav.mouse, *p, *s) {
                return (Some(pick(n + k)), moved);
            }
        }
    }
    (nav.confirm.then(|| pick(*sel)), moved)
}

// ---------------------------------------------------------------------------------------------
// Coffre

/// Instant ou le coffre s'ouvre, puis ou l'on peut continuer.
pub const CHEST_OPEN: f32 = 0.7;
pub const CHEST_DONE: f32 = 1.5;

#[allow(clippy::too_many_arguments)]
pub fn draw_chest(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, reward: &ChestReward, big: bool, t: f32) {
    if let Some((from, into)) = reward.evolution {
        draw_evolution(list, ctx, world, vis, lang, reward, big, t, from, into);
        return;
    }
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let white = &vis.white;
    dim(list, vis, view, with_alpha(DIM, (t / 0.2).min(1.0)));
    let center = Vec2::new((view.x * 0.5).round(), (view.y * 0.4).round());
    let open = t >= CHEST_OPEN;
    let b = big as usize;
    // une fois ouvert : lueur, gerbe d'or, puis de la poussiere qui s'en echappe ; le grand coffre en a plus
    if open {
        let (since, at) = (t - CHEST_OPEN, center + Vec2::new(0.0, 4.0));
        let u = (since / 0.4).min(1.0);
        let light = |k: u32| if k.is_multiple_of(4) { WHITE } else { rgb(255, 226, 120) };
        crate::flourish::halo(list, ctx, at - Vec2::new(0.0, 8.0), Vec2::new(96.0, 62.0), GOLD, 0.40 * u);
        crate::flourish::fling(list, ctx, at, since, if big { 110 } else { 60 }, Vec2::new(210.0, 200.0), 7, 1.0, light);
        crate::flourish::motes(list, ctx, at - Vec2::new(38.0, 10.0), Vec2::new(76.0, 16.0), since + 1.2, if big { 60 } else { 36 }, 30.0, u, light);
        crate::flourish::sprinkle(list, ctx, "fx_twinkle", at - Vec2::new(90.0, 46.0), Vec2::new(180.0, 60.0), since, if big { 10 } else { 5 }, 1.0, u);
    }
    // le coffre tremble de plus en plus avant de s'ouvrir
    let shake = if open { Vec2::ZERO } else { Vec2::new(((t * 60.0).sin() * (t / CHEST_OPEN) * 2.0).round(), 0.0) };
    let anim = if open { vis.chest_open[b] } else { vis.chest[b] };
    let sc = if big { 2.0 } else { 3.0 };
    list.frame(atlas.frame(anim, 0.0), center + Vec2::new(0.0, 20.0) + shake, &Params::default().scale(Vec2::splat(sc)));

    let title = if reward.evolution.is_some() { lang.get("ui.evolution") } else { lang.get("ui.chest") };
    let tc = if reward.evolution.is_some() { rgb(255, 160, 255) } else { GOLD };
    text(list, main, title, Vec2::new(view.x * 0.5, 46.0), crate::hud::title_scale(main, title, view.x, 2.0), tc, Align::Center);
    if !open {
        return;
    }
    let u = ((t - CHEST_OPEN) / 0.35).clamp(0.0, 1.0);
    let rise = (1.0 - u) * 16.0;
    let mut y = center.y + 46.0;
    if let Some((from, into)) = reward.evolution {
        // l'arme d'origine se transforme : icones et nom
        let c = &world.content;
        let fi = vis.weapons[from as usize].icon;
        let ii = vis.weapons[into as usize].icon;
        let iy = center.y - 40.0 - rise;
        let flash = if u < 1.0 { 1.0 - u } else { 0.0 };
        list.frame(atlas.frame(fi, 0.0), Vec2::new(center.x - 44.0, iy), &Params::default().scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, 0.6]));
        text(list, main, "▶", Vec2::new(center.x, iy - 6.0), 1.0, WHITE, Align::Center);
        list.frame(
            atlas.frame(ii, 0.0),
            Vec2::new(center.x + 44.0, iy),
            &Params::default().scale(Vec2::splat(3.0)).flash([1.0, 1.0, 1.0], flash),
        );
        let name = lang.get(&format!("weapon.{}.name", c.weapon_ids[into as usize]));
        text(list, main, name, Vec2::new(view.x * 0.5, y), 2.0, with_alpha(GOLD, u), Align::Center);
        y += 30.0;
        let desc = lang.get(&format!("weapon.{}.desc", c.weapon_ids[into as usize]));
        for l in wrap(main, desc, view.x - 80.0, 1.0) {
            text(list, main, &l, Vec2::new(view.x * 0.5, y), 1.0, with_alpha(SOFT, u), Align::Center);
            y += crate::hud::LINE;
        }
        y += 6.0;
    }
    // ameliorations obtenues
    for (k, &o) in reward.upgrades.iter().enumerate() {
        let uu = ((t - CHEST_OPEN - 0.15 - k as f32 * 0.12) / 0.25).clamp(0.0, 1.0);
        if uu <= 0.0 {
            continue;
        }
        // niveau atteint par CETTE amelioration (le meme objet peut revenir plusieurs fois)
        let later = reward.upgrades[k + 1..].iter().filter(|&&x| x == o).count() as u32;
        let (icon, name, lv) = match o {
            Offer::UpgradeWeapon(id) | Offer::NewWeapon(id) => (
                vis.weapons[id as usize].icon,
                lang.get(&format!("weapon.{}.name", world.content.weapon_ids[id as usize])).to_string(),
                world.weapon_level(id).unwrap_or(1).saturating_sub(later),
            ),
            Offer::UpgradePassive(id) | Offer::NewPassive(id) => (
                vis.passives[id as usize],
                lang.get(&format!("passive.{}.name", world.content.passive_ids[id as usize])).to_string(),
                world.passive_level(id).unwrap_or(1).saturating_sub(later),
            ),
            Offer::Heal => (vis.specials[1], lang.get("ui.heal").to_string(), 0),
            Offer::Rupees => (vis.icon_rupees, lang.get("ui.rupees").to_string(), 0),
            Offer::Evolve(id) => (vis.weapons[id as usize].icon, lang.get(&format!("weapon.{}.name", world.content.weapon_ids[id as usize])).to_string(), 0),
        };
        let line = if lv > 0 { format!("{name}  {} {lv}", lang.get("ui.level")) } else { name };
        // bourse : deux rubis, la ligne s'elargit
        let pair = o == Offer::Rupees;
        let left = if pair { 29.0 } else { 20.0 };
        let w = main.measure(&line) as f32 + left + 2.0;
        let x = ((view.x - w) * 0.5).round();
        let yy = y + (1.0 - uu) * 8.0;
        list.rect(white, Vec2::new(x - 6.0, yy - 4.0), Vec2::new(w + 12.0, 20.0), with_alpha(BACK, uu * 0.8));
        if pair {
            rupee_pair(list, ctx, vis, Vec2::new(x + 10.5, yy + 6.0), 1.0, uu);
        } else {
            list.frame(atlas.frame(icon, 0.0), Vec2::new(x + 6.0, yy + 6.0), &Params::default().color([1.0, 1.0, 1.0, uu]));
        }
        text(list, main, &line, Vec2::new(x + left, crate::hud::mid_y(main, yy - 4.0, 20.0, 1.0)), 1.0, with_alpha(WHITE, uu), Align::Left);
        y += 24.0;
    }
    if t >= CHEST_DONE && (ctx.real_time * 2.0).fract() < 0.7 {
        text(list, main, lang.get("ui.continue"), Vec2::new(view.x * 0.5, view.y - 26.0), 1.0, SOFT, Align::Center);
    }
}

// ---------------------------------------------------------------------------------------------
// Fusion (coffre avec evolution) : retour 0.6.2, un moment fort. L'arme et son objet partenaire
// sortent du coffre, tournent l'un autour de l'autre en se rapprochant, se fondent dans un eclair,
// puis l'arme evoluee apparait avec son nom, la fusion, ce qui change et sa description.

/// La fusion a lieu ; on peut continuer a partir de EVO_DONE.
pub const EVO_MERGE: f32 = 1.9;
pub const EVO_DONE: f32 = 3.2;

const FUSION_PINK: Color = rgb(255, 130, 240);

/// Point de couleur additif (etincelles, trainees).
pub(crate) fn spark(list: &mut DrawList, white: &assetkit::meta::Frame, p: Vec2, size: f32, c: Color) {
    list.rect(white, (p - Vec2::splat(size * 0.5)).round(), Vec2::splat(size), c);
}

/// Ligne « Degats  24 ▶ 48 » centree : ancienne valeur grise, nouvelle en vert.
#[allow(clippy::too_many_arguments)]
fn stat_line(list: &mut DrawList, font: &Font, label: &str, old: &str, new: &str, cx: f32, y: f32, a: f32) {
    let parts = [(label.to_string(), SOFT), (old.to_string(), rgb(150, 150, 170)), ("▶".to_string(), FUSION_PINK), (new.to_string(), rgb(120, 255, 150))];
    let gap = 6.0;
    let total: f32 = parts.iter().map(|(s, _)| font.measure(s) as f32).sum::<f32>() + gap * 3.0;
    let mut x = (cx - total * 0.5).round();
    for (s, c) in parts {
        x += text(list, font, &s, Vec2::new(x, y), 1.0, with_alpha(c, a), Align::Left) + gap;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_evolution(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, reward: &ChestReward, big: bool, t: f32, from: u16, into: u16) {
    use std::f32::consts::{PI, TAU};
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let white = &vis.white;
    let rt = ctx.real_time as f32;
    let c = &world.content;
    dim(list, vis, view, with_alpha(DIM, (t / 0.2).min(1.0)));
    // le fond vire au rose pendant la fusion
    let pink = ((t - CHEST_OPEN) / 1.0).clamp(0.0, 1.0);
    list.rect(white, Vec2::ZERO, view, [0.35, 0.04, 0.32, 0.22 * pink]);
    let cx = (view.x * 0.5).round();
    let merge = Vec2::new(cx, 96.0);
    let chest_pos = Vec2::new(cx, (view.y * 0.5).round());
    let open = t >= CHEST_OPEN;
    let merged = t >= EVO_MERGE;
    let since = t - EVO_MERGE;
    // secousse au moment de la fusion
    let shake = if merged && since < 0.35 {
        let k = 1.0 - since / 0.35;
        Vec2::new(((t * 90.0).sin() * 3.0 * k).round(), ((t * 77.0).cos() * 2.0 * k).round())
    } else {
        Vec2::ZERO
    };
    // titre qui chatoie
    let ts = if merged && since < 0.12 { 3.0 } else { 2.0 };
    text(list, main, &crate::hud::hl_fusion(lang.get("ui.evolution")), Vec2::new(cx, 18.0) + shake, ts, WHITE, Align::Center);

    // le coffre : tremble, s'ouvre, puis s'efface pendant que les objets en sortent
    let ca = if open { (1.0 - (t - CHEST_OPEN) / 0.9).clamp(0.0, 1.0) } else { 1.0 };
    if ca > 0.0 {
        let sh = if open { Vec2::ZERO } else { Vec2::new(((t * 60.0).sin() * (t / CHEST_OPEN) * 2.0).round(), 0.0) };
        let anim = if open { vis.chest_open[big as usize] } else { vis.chest[big as usize] };
        let sc = if big { 2.0 } else { 3.0 };
        list.frame(atlas.frame(anim, 0.0), chest_pos + sh, &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, ca]));
    }
    if !open {
        return;
    }
    let partner = c.weapons[from as usize].recipes().find(|e| e.into == c.weapon_ids[into as usize]).and_then(|e| c.passive_index(&e.passive));
    let from_name = lang.get(&format!("weapon.{}.name", c.weapon_ids[from as usize])).to_string();
    let partner_name = partner.map(|p| lang.get(&format!("passive.{}.name", c.passive_ids[p as usize])).to_string()).unwrap_or_default();
    let fi = vis.weapons[from as usize].icon;
    let ii = vis.weapons[into as usize].icon;

    if !merged {
        // approche : les deux objets spiralent l'un vers l'autre, de plus en plus vite
        let u = ((t - CHEST_OPEN) / (EVO_MERGE - CHEST_OPEN)).clamp(0.0, 1.0);
        let pos_at = |u: f32, side: f32| {
            let e = u * u;
            let r = 84.0 * (1.0 - e);
            let ang = if side < 0.0 { PI } else { 0.0 } + e * TAU * 1.5;
            let orbit = merge + Vec2::new(ang.cos() * r, ang.sin() * r * 0.55);
            chest_pos.lerp(orbit, (u / 0.18).min(1.0))
        };
        // la fusion attire toute la lumiere autour d'elle
        crate::flourish::comets(list, ctx, merge, 60.0 + 110.0 * u, t, 30 + (70.0 * u) as u32, u, |k| if k % 2 == 0 { FUSION_PINK } else { GOLD });
        // eclair entre les deux quand ils se rapprochent
        let pa = pos_at(u, -1.0);
        let pb = pos_at(u, 1.0);
        if u > 0.45 {
            list.set(Space::Ui, Blend::Add);
            let n = 14;
            for k in 0..=n {
                let f = k as f32 / n as f32;
                let jit = ((rt * 40.0 + k as f32 * 7.3).sin() * 4.0).round();
                let p = pa.lerp(pb, f) + Vec2::new(0.0, jit * (1.0 - (2.0 * f - 1.0).abs()));
                spark(list, white, p, 2.0, [1.0, 0.8, 1.0, 0.8 * (u - 0.45) / 0.55]);
            }
            list.set(Space::Ui, Blend::Alpha);
        }
        for (side, icon, col, label) in [(-1.0, fi, GOLD, &from_name), (1.0, partner.map_or(fi, |p| vis.passives[p as usize]), FUSION_PINK, &partner_name)] {
            // trainee
            list.set(Space::Ui, Blend::Add);
            for k in 1..10 {
                let q = pos_at((u - k as f32 * 0.018).max(0.0), side);
                spark(list, white, q, 3.0 - k as f32 * 0.2, with_alpha(col, 0.5 * (1.0 - k as f32 / 10.0)));
            }
            list.set(Space::Ui, Blend::Alpha);
            let p = pos_at(u, side);
            list.frame(atlas.frame(icon, 0.0), p.round(), &Params::default().scale(Vec2::splat(2.0)).flash([1.0, 1.0, 1.0], u * u));
            // nom sous chaque objet, au debut
            let la = (1.0 - u / 0.5).clamp(0.0, 1.0);
            // pas sur le coffre tant qu'il s'efface (1.3.0 : le nom passait dessus)
            let at = (p + Vec2::new(0.0, 20.0)).round();
            let half = Vec2::new(main.measure(label) as f32 * 0.5 + 1.0, 0.0);
            let on_chest = ca > 0.05 && {
                let f = atlas.frame(vis.chest_open[big as usize], 0.0);
                let sc = if big { 2.0 } else { 3.0 };
                let lo = chest_pos - Vec2::new(f.px as f32, f.py as f32) * sc;
                let hi = lo + Vec2::new(f.w as f32, f.h as f32) * sc;
                at.x + half.x > lo.x && at.x - half.x < hi.x && at.y - 3.0 < hi.y && at.y + 17.0 > lo.y
            };
            if la > 0.0 && !on_chest {
                let name = if side < 0.0 { crate::hud::hl(label) } else { crate::hud::hl_fusion(label) };
                text(list, main, &name, at, 1.0, with_alpha(WHITE, la), Align::Center);
            }
        }
        return;
    }

    // eclair blanc, anneaux et gerbe d'etincelles
    if since < 0.4 {
        list.rect(white, Vec2::ZERO, view, [1.0, 1.0, 1.0, 0.9 * (1.0 - since / 0.4)]);
    }
    list.set(Space::Ui, Blend::Add);
    if since < 0.9 {
        for (k, col) in [(0, WHITE), (1, FUSION_PINK), (2, GOLD)] {
            let r = since * (180.0 + k as f32 * 90.0);
            let a = (1.0 - since / 0.9) * 0.8;
            let n = 48;
            for s in 0..n {
                let ang = s as f32 / n as f32 * TAU;
                spark(list, white, merge + Vec2::new(ang.cos() * r, ang.sin() * r * 0.7), 3.0, with_alpha(col, a));
            }
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    crate::flourish::fling(list, ctx, merge, since, 110, Vec2::new(300.0, 210.0), from as u32 + 1, 1.0, |k| if k % 5 == 0 { WHITE } else if k % 2 == 0 { FUSION_PINK } else { GOLD });
    // l'arme evoluee : lueur, deux rubans qui se croisent autour d'elle, encore charges d'electricite au debut
    crate::flourish::halo(list, ctx, merge + shake, Vec2::new(62.0, 46.0), FUSION_PINK, 0.42 + 0.06 * (rt * 2.3).sin());
    let calm = (1.0 - since / 2.2).clamp(0.12, 1.0);
    crate::flourish::arcs(list, ctx, merge + shake, 22.0, 26.0 + 50.0 * calm, rt, 3 + (9.0 * calm) as u32, 0.9, |k| if k % 3 == 0 { WHITE } else { FUSION_PINK });
    crate::flourish::motes(list, ctx, merge - Vec2::new(74.0, 26.0), Vec2::new(148.0, 56.0), rt, 44, 15.0, (since / 0.5).min(1.0), |k| if k % 2 == 0 { FUSION_PINK } else { GOLD });
    let path = |k: f32, t: f32| merge + shake + Vec2::new((t * 2.1 + k * PI).cos() * (50.0 + 7.0 * (t * 1.3 + k).sin()), (t * 2.1 + k * PI).sin() * 15.0 + (t * 1.45 + k * 2.6).sin() * 13.0);
    list.set(Space::Ui, Blend::Add);
    for k in 0..2 {
        for g in 0..40 {
            let back = g as f32 * 0.02;
            let c = if k == 0 { FUSION_PINK } else { GOLD };
            spark(list, white, path(k as f32, rt - back), if g < 5 { 4.0 } else if g < 18 { 3.0 } else { 2.0 }, with_alpha(if g < 3 { WHITE } else { c }, (since / 0.4).min(1.0) * (1.0 - g as f32 / 40.0)));
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    let sc = if since < 0.12 { 5.0 } else { 4.0 };
    let bob = ((rt * 2.2).sin() * 2.0).round();
    list.frame(atlas.frame(ii, 0.0), merge + shake + Vec2::new(0.0, bob), &Params::default().scale(Vec2::splat(sc)).flash([1.0, 1.0, 1.0], (1.0 - since / 0.3).max(0.0)));

    let fade = |start: f32| ((since - start) / 0.3).clamp(0.0, 1.0);
    let mut y = merge.y + 44.0;
    let name = lang.get(&format!("weapon.{}.name", c.weapon_ids[into as usize]));
    text(list, main, &crate::hud::hl_fusion(name), Vec2::new(cx, y), 2.0, with_alpha(WHITE, fade(0.1)), Align::Center);
    // sous les jambages x2 (« j ») et l'ombre du nom : les accents de la ligne suivante ne les touchent plus (1.3.0)
    y += 34.0;
    let fusion = lang.get("ui.evo_fusion").replace("{a}", &crate::hud::hl(&from_name)).replace("{b}", &crate::hud::hl(&partner_name));
    text(list, main, &fusion, Vec2::new(cx, y), 1.0, with_alpha(SOFT, fade(0.25)), Align::Center);
    y += 18.0;
    // ce qui change : arme d'origine au niveau maximal contre l'arme evoluee
    if let Some(slot) = world.weapons.iter().position(|w| w.id == into) {
        let ws = &world.weapons[slot];
        let new = ws.stats;
        let fd = &c.weapons[from as usize];
        let old = sim::upgrades::resolve(fd, fd.max_level(), &world.player.stats, &ws.boost);
        use crate::hud::{tag, C_AREA, C_COOLDOWN, C_COUNT, C_DAMAGE};
        let mut lines: Vec<(String, String, String)> = Vec::new();
        if (new.damage - old.damage).abs() >= 0.5 {
            lines.push((tag(C_DAMAGE, lang.get("stat.damage")), format!("{:.0}", old.damage), format!("{:.0}", new.damage)));
        }
        if new.amount != old.amount {
            lines.push((tag(C_COUNT, lang.get("stat.amount")), old.amount.to_string(), new.amount.to_string()));
        }
        if (new.cooldown - old.cooldown).abs() >= 0.05 {
            lines.push((tag(C_COOLDOWN, lang.get("stat.cooldown")), format!("{:.1} s", old.cooldown), format!("{:.1} s", new.cooldown)));
        }
        if (new.area - old.area).abs() >= 1.0 {
            lines.push((tag(C_AREA, lang.get("stat.area")), format!("{:.0}", old.area), format!("{:.0}", new.area)));
        }
        for (k, (l, o, n)) in lines.iter().take(4).enumerate() {
            let a = fade(0.4 + k as f32 * 0.12);
            stat_line(list, main, l, o, n, cx, y + (1.0 - a) * 6.0, a);
            y += 13.0;
        }
    }
    y += 6.0;
    let desc = lang.get(&format!("weapon.{}.desc", c.weapon_ids[into as usize]));
    for l in wrap(main, desc, view.x - 80.0, 1.0).iter().take(2) {
        text(list, main, l, Vec2::new(cx, y), 1.0, with_alpha(rgb(230, 230, 240), fade(0.8)), Align::Center);
        y += crate::hud::LINE;
    }
    // grand coffre : les ameliorations en plus, sur une ligne d'icones
    if !reward.upgrades.is_empty() {
        y += 6.0;
        let n = reward.upgrades.len() as f32;
        let x0 = cx - (n - 1.0) * 14.0;
        for (k, &o) in reward.upgrades.iter().enumerate() {
            let a = fade(1.0 + k as f32 * 0.1);
            let icon = match o {
                Offer::UpgradeWeapon(id) | Offer::NewWeapon(id) => vis.weapons[id as usize].icon,
                Offer::UpgradePassive(id) | Offer::NewPassive(id) => vis.passives[id as usize],
                Offer::Heal => vis.specials[1],
                Offer::Rupees => vis.icon_rupees,
                Offer::Evolve(id) => vis.weapons[id as usize].icon,
            };
            let p = Vec2::new(x0 + k as f32 * 28.0, y + 8.0);
            list.rect(white, p - Vec2::splat(11.0), Vec2::splat(22.0), with_alpha(BACK, 0.8 * a));
            if o == Offer::Rupees {
                rupee_pair(list, ctx, vis, p - Vec2::new(0.5, 0.0), 1.0, a);
            } else {
                list.frame(atlas.frame(icon, 0.0), p, &Params::default().color([1.0, 1.0, 1.0, a]));
            }
        }
    }
    if t >= EVO_DONE && (ctx.real_time * 2.0).fract() < 0.7 {
        text(list, main, lang.get("ui.continue"), Vec2::new(cx, view.y - 26.0), 1.0, SOFT, Align::Center);
    }
}

// ---------------------------------------------------------------------------------------------
// Deblocages de fin de partie : personnages et armes, tous affiches, l'un apres l'autre.

/// Ce qu'une partie a debloque.
#[derive(Clone, Debug, PartialEq)]
pub enum Unlock {
    Char(String),
    Weapon(u16),
}

/// Ecran qui suit l'ecran de deblocage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AfterUnlock {
    Victory,
    Dead,
    Title,
    /// « Recommencer » depuis la pause : nouvelle partie ensuite.
    Restart,
}

/// Ecart entre deux apparitions : plus la page est pleine, plus elles s'enchainent (une page
/// pleine se revele en 4 s environ).
pub fn unlock_gap(n: usize) -> f32 {
    (4.0 / n.max(1) as f32).clamp(0.15, 0.55)
}

/// Instant d'apparition du deblocage `i` d'une page de `n`.
pub fn unlock_at(i: usize, n: usize) -> f32 {
    0.5 + i as f32 * unlock_gap(n)
}

/// Fin de l'animation d'une page de `n` deblocages.
pub fn unlocks_done(n: usize) -> f32 {
    unlock_at(n.saturating_sub(1), n) + 0.6
}

/// Pas d'appui au debut de l'ecran (boutons encore martelés pendant la partie), ni juste apres
/// la fin de l'animation : « Continuer » n'apparait qu'a ce moment-la.
pub const UNLOCK_LOCK: f32 = 0.6;
pub const UNLOCK_SETTLE: f32 = 0.3;

/// Deblocages par page : autant que la grille en tient avec les plus petites figures (3 rangees
/// en 16:9) ; les suivants viennent sur les pages d'apres.
pub fn unlocks_per_page(view: Vec2) -> usize {
    let cols = (((view.x - 16.0) / 84.0).floor() as usize).clamp(3, 8);
    // memes mesures que draw_unlocks a l'echelle 1, trois notes sous la grille
    let room = (view.y - 32.0 - crate::hud::LINE * 3.0 - 4.0) - 62.0;
    cols * ((room / (26.0 + 10.0 + 4.0 + 2.0 * crate::hud::LINE + 4.0)).floor() as usize).max(1)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_unlocks(list: &mut DrawList, ctx: &Ctx, content: &sim::defs::Content, vis: &Vis, lang: &Lang, all: &[Unlock], t: f32) {
    let items = &all[..all.len().min(unlocks_per_page(ctx.view))];
    let more = all.len() - items.len();
    let n_items = items.len();
    use std::f32::consts::TAU;
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let white = &vis.white;
    let rt = ctx.real_time as f32;
    let fade_in = (t / 0.25).min(1.0);
    dim(list, vis, view, with_alpha(DIM, fade_in * 0.9));
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.02, 0.3 * fade_in]);
    let cx = (view.x * 0.5).round();
    let big = crate::hud::title_scale(main, lang.get("ui.unlocks_title"), view.x, 3.0);
    // grille : autant de colonnes que la largeur le permet, rangees equilibrees ; plus il y a de
    // rangees, plus les figures sont petites, pour que tout tienne entre le titre et les notes
    let n = items.len().max(1);
    let avail = view.x - 16.0;
    let rows = n.div_ceil(((avail / 84.0).floor() as usize).clamp(3, 8));
    let per_row = n.div_ceil(rows);
    let cell = (avail / per_row as f32).min(112.0).floor();
    let mut sc: f32 = match rows {
        1 => 3.0,
        2 => 2.0,
        _ => 1.0,
    };
    let mut kind_label = rows < 3;
    // (au-dessus, hauteur) d'une rangee : figure, nom sur deux lignes au plus (pas des paragraphes), genre
    let row_of = |sc: f32, kind: bool| (26.0 * sc, 26.0 * sc + 10.0 + 4.0 * sc + 2.0 * crate::hud::LINE + if kind { 14.0 } else { 0.0 } + 4.0);
    // notes sous la grille (ce que cela change pour le joueur), au-dessus de « Continuer »
    let ultimate = |u: &Unlock| matches!(u, Unlock::Weapon(w) if content.weapons[*w as usize].evolved);
    let mut notes = Vec::new();
    if items.iter().any(|u| matches!(u, Unlock::Weapon(_)) && !ultimate(u)) {
        notes.push(lang.get("ui.unlocks_weapons_note").to_string());
    }
    // une seule note de fusion ultime (Ganon et Arrghus sont sur des stages differents)
    if let Some(Unlock::Weapon(w)) = items.iter().find(|u| ultimate(u)) {
        notes.push(crate::hud::hl_fusion(lang.get(&ultimate_sub_key(lang, &content.weapon_ids[*w as usize]))));
    }
    if items.iter().any(|u| matches!(u, Unlock::Char(_))) {
        notes.push(lang.get("ui.unlocks_chars_note").to_string());
    }
    let notes_y = view.y - 32.0 - crate::hud::LINE * notes.len() as f32;
    // sous l'encre du titre (jambages et ombre : 16 lignes de police a son echelle) ; titre x2 si la grille ne
    // tient pas sous le titre x3 (1.3.0)
    let below_title = |b: f32| (22.0 + 16.0 * b + 2.0).max(62.0);
    let bottom = notes_y - 4.0;
    // trop haut sous le titre x2 : sans le genre, puis des figures plus petites
    while below_title(big.min(2.0)) + rows as f32 * row_of(sc, kind_label).1 > bottom && (kind_label || sc > 1.0) {
        if kind_label {
            kind_label = false;
        } else {
            sc -= 1.0;
        }
    }
    let (above, row_h) = row_of(sc, kind_label);
    let big = if below_title(big) + rows as f32 * row_h > bottom { big.min(2.0) } else { big };
    let top = below_title(big);
    let ts = if t < 0.12 { big + 1.0 } else { big };
    text(list, main, &crate::hud::hl(lang.get("ui.unlocks_title")), Vec2::new(cx, 22.0), ts, WHITE, Align::Center);
    let y0 = (top + ((bottom - top - rows as f32 * row_h) * 0.5).max(0.0) + above).round();
    for (i, it) in items.iter().enumerate() {
        let ti = unlock_at(i, n_items);
        if t < ti {
            continue;
        }
        let since = t - ti;
        let row = i / per_row;
        let in_row = (items.len() - row * per_row).min(per_row);
        let col = i % per_row;
        let x = cx + (col as f32 - (in_row as f32 - 1.0) * 0.5) * cell;
        let at = Vec2::new(x.round(), y0 + row as f32 * row_h);
        let (col_main, label) = match it {
            Unlock::Char(_) => (GOLD, lang.get("ui.unlock_kind_char")),
            // fusion ultime (Master Sword) : rose des fusions
            Unlock::Weapon(w) if content.weapons[*w as usize].evolved => (rgb(255, 150, 240), lang.get("ui.unlock_kind_ultimate")),
            Unlock::Weapon(_) => (rgb(120, 255, 150), lang.get("ui.unlock_kind_weapon")),
        };
        // apparition : colonne de lumiere qui descend sur la case, anneau et etincelles
        list.set(Space::Ui, Blend::Add);
        if since < 0.6 {
            let k = 1.0 - since / 0.6;
            let bw = (4.0 + 18.0 * k).round();
            let foot = at.y + 4.0;
            list.rect(white, Vec2::new((at.x - bw * 0.5).round(), 0.0), Vec2::new(bw, foot), with_alpha(col_main, 0.45 * k));
            let core = (bw / 3.0).max(2.0).round();
            list.rect(white, Vec2::new((at.x - core * 0.5).round(), 0.0), Vec2::new(core, foot), [1.0, 1.0, 1.0, 0.6 * k]);
        }
        if since < 0.5 {
            let r = since * 160.0;
            for s in 0..32 {
                let ang = s as f32 / 32.0 * TAU;
                spark(list, white, at + Vec2::new(ang.cos() * r, ang.sin() * r * 0.6), 3.0, with_alpha(col_main, 1.0 - since / 0.5));
            }
        }
        list.set(Space::Ui, Blend::Alpha);
        // socle : lueur douce, ombre, etincelles qui montent, chaque case a son rythme
        let (k, own) = (sc / 3.0, rt + i as f32 * 5.3);
        let a = (since / 0.3).min(1.0);
        crate::flourish::halo(list, ctx, at - Vec2::new(0.0, 14.0 * k), Vec2::new(52.0, 40.0) * k, col_main, a * (0.34 + 0.05 * (own * 1.9).sin()));
        crate::flourish::motes(list, ctx, at - Vec2::new(48.0, 22.0) * k, Vec2::new(96.0, 26.0) * k, own, (8.0 + 16.0 * k) as u32, 22.0 * k, a, |j| if j % 3 == 0 { WHITE } else { col_main });
        crate::flourish::fling(list, ctx, at - Vec2::new(0.0, 8.0), since, 26, Vec2::new(150.0, 130.0) * k, i as u32 + 1, 1.0, |j| if j % 3 == 0 { WHITE } else { col_main });
        list.rect(white, at + Vec2::new(-12.0 * sc / 3.0 * 2.0, 2.0), Vec2::new(16.0 * sc, 4.0), [0.0, 0.0, 0.0, 0.35]);
        list.set(Space::Ui, Blend::Add);
        for k in 0..4 {
            let ph = (rt * 0.6 + k as f32 * 0.25 + i as f32 * 0.13).fract();
            let p = at + Vec2::new(((k as f32 * 2.7 + i as f32).sin() * 14.0 * sc / 3.0).round(), -ph * 40.0 * sc / 3.0);
            spark(list, white, p, 2.0, with_alpha(col_main, (1.0 - ph) * 0.9));
        }
        list.set(Space::Ui, Blend::Alpha);
        let pop = if since < 0.1 { sc + 1.0 } else { sc };
        let bob = ((rt * 2.0 + i as f32).sin() * 1.5).round();
        let name = match it {
            Unlock::Char(id) => {
                if let Some(d) = content.characters.get(id) {
                    let anim = atlas.find(&d.sprite, "walk_down").or_else(|| atlas.find(&d.sprite, "idle_down"));
                    if let Some(anim) = anim {
                        list.frame(atlas.frame(anim, rt), at + Vec2::new(0.0, bob), &Params::default().scale(Vec2::splat(pop)));
                    }
                }
                crate::chars::name(lang, id)
            }
            Unlock::Weapon(w) => {
                let icon = vis.weapons[*w as usize].icon;
                list.frame(atlas.frame(icon, 0.0), at - Vec2::new(0.0, 8.0 * sc / 3.0 - bob), &Params::default().scale(Vec2::splat(pop)));
                lang.get(&format!("weapon.{}.name", content.weapon_ids[*w as usize])).to_string()
            }
        };
        let a = (since / 0.3).min(1.0);
        let mut ny = at.y + 10.0 + 4.0 * sc;
        // nom sur deux lignes au plus, dans la largeur de sa case
        for l in wrap(main, &name, cell - 6.0, 1.0).iter().take(2) {
            text(list, main, &crate::hud::hl_new(l), Vec2::new(at.x, ny), 1.0, with_alpha(WHITE, a), Align::Center);
            ny += crate::hud::LINE;
        }
        if kind_label {
            text(list, main, label, Vec2::new(at.x, ny), 1.0, with_alpha(col_main, a * 0.8), Align::Center);
        }
    }
    let done = unlocks_done(n_items);
    if t >= done {
        for (k, s) in notes.iter().enumerate() {
            text(list, main, s, Vec2::new(cx, notes_y + crate::hud::LINE * k as f32), 1.0, SOFT, Align::Center);
        }
        if t >= done + UNLOCK_SETTLE && (ctx.real_time * 2.0).fract() < 0.7 {
            let next = if more > 0 { lang.get("ui.unlocks_more").replace("{n}", &more.to_string()) } else { lang.get("ui.continue").to_string() };
            text(list, main, &next, Vec2::new(cx, view.y - 26.0), 1.0, if more > 0 { GOLD } else { SOFT }, Align::Center);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Pause et options

pub const PAUSE_ITEMS: [&str; 4] = ["ui.resume", "ui.options", "ui.restart", "ui.to_title"];

fn item_rect(view: Vec2, y: f32, w: f32) -> (Vec2, Vec2) {
    (Vec2::new(((view.x - w) * 0.5).round(), y - 3.0), Vec2::new(w, 18.0))
}

/// Liste verticale centree (texte, possible) : cadre et fleche sur la ligne choisie, lignes impossibles grisees.
pub fn draw_items(list: &mut DrawList, ctx: &Ctx, items: &[(String, bool)], sel: usize, y_of: impl Fn(usize) -> f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    for (k, (label, ok)) in items.iter().enumerate() {
        let y = y_of(k);
        let c = match (k == sel, ok) {
            (_, false) => [0.45, 0.45, 0.5, 0.9],
            (true, _) => GOLD,
            _ => SOFT,
        };
        if k == sel {
            let w = main.measure(label) as f32;
            let bw = (w + 48.0).max(160.0);
            crate::hub::focus_frame(list, ctx, Vec2::new(((view.x - bw) * 0.5).round(), y - 3.0), Vec2::new(bw, 20.0));
        }
        let w = text(list, main, label, Vec2::new(view.x * 0.5, y), 1.0, c, Align::Center);
        if k == sel {
            text(list, main, "▶", Vec2::new(((view.x - w) * 0.5 - 14.0).round(), y), 1.0, c, Align::Left);
        }
    }
}

/// 1.4.1 : boite « vraiment quitter ? » (Recommencer : `item` 2, Ecran titre : 3) ; choix 0 : non, 1 : oui.
fn quit_ask_box(view: Vec2) -> (Vec2, Vec2) {
    let s = Vec2::new(300.0, 96.0);
    (((view - s) * 0.5).round(), s)
}

fn quit_ask_y(view: Vec2, k: usize) -> f32 {
    let (p, _) = quit_ask_box(view);
    p.y + 46.0 + k as f32 * 22.0
}

pub fn input_quit_ask(nav: &NavIn, view: Vec2, sel: &mut usize) -> (Option<usize>, bool) {
    input_menu(nav, view, 2, sel, |k| quit_ask_y(view, k), 200.0)
}

pub fn draw_quit_ask(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, item: usize, sel: usize) {
    let view = ctx.view;
    let (white, main) = (&ctx.atlas.white, ctx.atlas.font("main"));
    // seul le titre de la pause : ses lignes passeraient par-dessus la boite (le texte est dessine apres)
    dim(list, vis, view, DIM);
    text(list, main, lang.get("ui.paused"), Vec2::new(view.x * 0.5, (view.y * 0.12).round()), 3.0, WHITE, Align::Center);
    let (p, s) = quit_ask_box(view);
    // opaque : le menu de la pause ne doit pas transparaitre
    list.rect(white, p, s, with_alpha(BACK, 1.0));
    frame_rect(list, white, p, s, GOLD);
    let (ask, yes) = if item == 2 { ("ui.quit_ask.restart", "ui.quit_ask.yes_restart") } else { ("ui.quit_ask.title", "ui.quit_ask.yes_title") };
    for (k, line) in wrap(main, lang.get(ask), s.x - 20.0, 1.0).iter().take(2).enumerate() {
        text(list, main, line, Vec2::new(view.x * 0.5, p.y + 8.0 + k as f32 * crate::hud::LINE), 1.0, WHITE, Align::Center);
    }
    let items = [(lang.get("ui.quit_ask.no").to_string(), true), (lang.get(yes).to_string(), true)];
    draw_items(list, ctx, &items, sel, |k| quit_ask_y(view, k));
}

fn pause_y(view: Vec2, k: usize) -> f32 {
    (view.y * 0.36).round() + k as f32 * 22.0
}

/// 1.5.1 : ecran etroit : le bonus de niveau de la pause sur deux lignes, le tableau des bonus garde sa place.
fn pause_two_lines(view: Vec2) -> bool {
    view.x < 600.0
}

/// 1.5.1 : bonus du joueur et leurs maximums a droite du menu, reliques a gauche (1.5.2 : deux cadres de meme taille), fusions
/// dessous (en bas de l'ecran quand elles sont trop nombreuses pour tenir entre les deux). `top` : haut des deux cadres, sous les
/// armes et les objets du joueur.
#[allow(clippy::too_many_arguments)]
pub fn draw_pause(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, sel: usize, world: &World, top: f32, known: &std::collections::BTreeSet<String>, fallback: Option<Offer>, relics: &[&crate::meta::Relic]) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    dim(list, vis, view, DIM);
    text(list, main, lang.get("ui.paused"), Vec2::new(view.x * 0.5, (view.y * 0.12).round()), 3.0, WHITE, Align::Center);
    // bonus de niveau garde (tout est au maximum) : une ligne de plus, qui l'inverse
    let mut items: Vec<String> = PAUSE_ITEMS.iter().map(|k| lang.get(k).to_string()).collect();
    let mut below = None;
    if let Some(f) = fallback {
        let name = lang.get(if f == Offer::Heal { "ui.heal" } else { "ui.rupees" });
        let row = lang.get("ui.fallback_row");
        if pause_two_lines(view) {
            items.push(row.replace("{a}", "").trim_end().to_string());
            below = Some(crate::hud::hl(name));
        } else {
            items.push(row.replace("{a}", &crate::hud::hl(name)));
        }
    }
    // ecran etroit : cadre du choix plus court, la place va aux panneaux
    let narrow = pause_two_lines(view);
    let frame = |label: &str| (main.measure(label) as f32 + 48.0).max(if narrow { 120.0 } else { 160.0 });
    for (k, label) in items.iter().enumerate() {
        let y = pause_y(view, k);
        let c = if k == sel { GOLD } else { SOFT };
        let second = below.as_deref().filter(|_| k == PAUSE_ITEMS.len());
        if k == sel {
            let bw = frame(label).max(second.map_or(0.0, |s| main.measure(s) as f32 + 12.0));
            crate::hub::focus_frame(list, ctx, Vec2::new(((view.x - bw) * 0.5).round(), y - 3.0), Vec2::new(bw, if second.is_some() { 35.0 } else { 20.0 }));
        }
        if let Some(s) = second {
            text(list, main, s, Vec2::new(view.x * 0.5, y + 15.0), 1.0, c, Align::Center);
        }
        let w = text(list, main, label, Vec2::new(view.x * 0.5, y), 1.0, c, Align::Center);
        if k == sel {
            text(list, main, "▶", Vec2::new(((view.x - w) * 0.5 - 14.0).round(), y), 1.0, GOLD, Align::Left);
        }
    }
    let mid = (view.x * 0.5).round();
    let edge = if narrow { 4.0 } else { 8.0 };
    // moitie de la place du menu entre les panneaux ; ecran large : au moins quatre petites cartes de fusion cote a cote
    let half = (items.iter().map(|l| frame(l)).fold(0.0, f32::max) * 0.5 + edge).max(if narrow { 0.0 } else { 98.0 }).round();
    let v = crate::statview::View { lang, rules: &world.content.rules, now: world.bonus(), item: &[] };
    // fusions possibles avec les armes en main (a la place de l'aide des commandes) : sous le menu en une ligne, sinon en
    // petites cartes sur une ou deux lignes, sinon en bas de l'ecran, sous les panneaux
    let cards = fusion_cards(world);
    let under = pause_y(view, items.len()) + if below.is_some() { 31.0 } else { 16.0 };
    let free = 2.0 * (half - 4.0);
    let per = |c: (f32, f32, f32)| ((free + c.2) / (c.0 + c.2)).floor().max(1.0) as usize;
    // petites cartes sur deux lignes au plus ; 1.5.2 : plus petites encore avant de prendre le bas de l'ecran aux deux cadres
    let small = if cards.len().div_ceil(per(FUSION_SMALL)) > 2 { FUSION_TINY } else { FUSION_SMALL };
    let one_row = cards.len() as f32 * (FUSION_BIG.0 + FUSION_BIG.2) - FUSION_BIG.2 <= free;
    let rows = cards.len().div_ceil(per(small));
    let low = !one_row && (rows > 2 || under + 16.0 + rows as f32 * (small.1 + 3.0) > view.y);
    let band = view.y - 18.0 - FUSION_SMALL.1;
    let bottom = if low { band + 14.0 } else { view.y - 4.0 };
    let w = (mid - half - edge).min(232.0);
    // trop de coeurs sur un petit ecran : le tableau des bonus, sans rien au-dessus de lui, remonte pour rester lisible
    let up = top.min(bottom - v.least());
    v.table(list, ctx, lang.get("ui.caps.title"), Vec2::new(view.x - edge - w, up), Vec2::new(w, bottom - up));
    draw_relics(list, ctx, lang, relics, Vec2::new(edge, top), Vec2::new(w, bottom - top));
    if !cards.is_empty() {
        let y = if low { band } else { under };
        text(list, main, &crate::hud::hl_fusion(lang.get("ui.fusions_title")), Vec2::new(mid, y), 1.0, WHITE, Align::Center);
        let (line, size) = if one_row {
            (cards.len(), FUSION_BIG)
        } else {
            (if low { cards.len() } else { cards.len().div_ceil(rows) }, if low { FUSION_SMALL } else { small })
        };
        for (k, c) in cards.chunks(line).enumerate() {
            draw_fusions(list, ctx, vis, world, known, c, y + 16.0 + k as f32 * (size.1 + 3.0), size);
        }
        return;
    }
    // aide des commandes : en bas, entre les panneaux ; decalee ou sur plus de lignes si elle les toucherait
    let (l, r) = (if relics.is_empty() { edge } else { edge + w + 4.0 }, view.x - edge - w - 4.0);
    let help = ["ui.help.move", "ui.help.attack", "ui.help.dash", "ui.help.auto", "ui.help.keys"];
    let mut lines: Vec<String> = help.iter().flat_map(|h| wrap(main, lang.get(h), r - l, 1.0)).collect();
    lines.truncate(((view.y - 5.0 - under) / 13.0) as usize);
    let w = lines.iter().map(|s| main.measure(s)).max().unwrap_or(0) as f32;
    let cx = mid.min(r - w * 0.5).max(l + w * 0.5).round();
    for (k, s) in lines.iter().enumerate() {
        let y = view.y - 5.0 - (lines.len() - k) as f32 * 13.0;
        text(list, main, s, Vec2::new(cx, y), 1.0, [0.75, 0.75, 0.85, 0.8], Align::Center);
    }
}

/// Carte de fusion de la pause : largeur, hauteur, ecart ; la petite quand elles sont nombreuses.
const FUSION_BIG: (f32, f32, f32) = (52.0, 48.0, 6.0);
const FUSION_SMALL: (f32, f32, f32) = (44.0, 40.0, 4.0);
const FUSION_TINY: (f32, f32, f32) = (38.0, 36.0, 3.0);

/// Fusions possibles avec les armes en main : arme, objet partenaire, arme obtenue.
fn fusion_cards(world: &World) -> Vec<(u16, u16, u16)> {
    let c = &world.content;
    world
        .weapons
        .iter()
        .flat_map(|w| world.recipes_of(w.id).into_iter().filter_map(move |e| Some((w.id, c.passive_index(&e.passive)?, c.weapon_index(&e.into)?))))
        // 1.4.2 : fusion normale mise de cote pour l'ultime de la meme arme : pas montree
        .filter(|&(id, pid, _)| !world.normal_set_aside(id, pid))
        .collect()
}

/// Une carte par arme qui peut evoluer : arme + objet partenaire, et l'arme evoluee en dessous
/// (silhouette tant qu'elle n'a jamais ete obtenue). Rose qui pulse : prete pour le prochain coffre ;
/// partenaire manquant : grise ; partenaire deja utilise par une autre fusion : barree.
#[allow(clippy::too_many_arguments)]
fn draw_fusions(list: &mut DrawList, ctx: &Ctx, vis: &Vis, world: &World, known: &std::collections::BTreeSet<String>, cards: &[(u16, u16, u16)], y: f32, (cw, ch, gap): (f32, f32, f32)) {
    let c = &world.content;
    let atlas = &ctx.atlas;
    let white = &vis.white;
    let rt = ctx.real_time as f32;
    let cx = (ctx.view.x * 0.5).round();
    let n = cards.len() as f32;
    // icones : arme et objet en haut, arme obtenue en bas
    let small = ch < FUSION_BIG.1;
    let tiny = ch < FUSION_SMALL.1;
    let (left, right, up, low) = if tiny { (10.0, cw - 10.0, 9.0, 27.0) } else if small { (11.0, cw - 11.0, 10.0, 30.0) } else { (14.0, 38.0, 12.0, 36.0) };
    let x0 = (cx - (n * cw + (n - 1.0) * gap) * 0.5).round();
    for (k, &(id, pid, into)) in cards.iter().enumerate() {
        let p = Vec2::new(x0 + k as f32 * (cw + gap), y);
        let wl = world.weapon_level(id).unwrap_or(0);
        let wmax = c.weapons[id as usize].max_level();
        let pl = world.passive_level(pid);
        let pmax = c.passives[pid as usize].max_level();
        let used = !world.partner_free(pid);
        let ready = !used && wl >= wmax && pl.is_some_and(|l| l >= pmax);
        list.rect(white, p, Vec2::new(cw, ch), with_alpha(BACK, 0.85));
        let border = if ready {
            with_alpha(FUSION_PINK, 0.6 + 0.4 * (rt * 6.0).sin())
        } else if used {
            [0.5, 0.5, 0.55, 0.6]
        } else {
            with_alpha(GOLD, 0.6)
        };
        frame_rect(list, white, p, Vec2::new(cw, ch), border);
        let dimc = [0.45, 0.45, 0.5, 0.7];
        list.frame(atlas.frame(vis.weapons[id as usize].icon, 0.0), p + Vec2::new(left, up), &Params::default());
        let pc = if pl.is_some() && !used { [1.0, 1.0, 1.0, 1.0] } else { dimc };
        list.frame(atlas.frame(vis.passives[pid as usize], 0.0), p + Vec2::new(right, up), &Params::default().color(pc));
        // signe plus dessine (pas du texte : il est dans la carte)
        let pc2 = if ready { FUSION_PINK } else { SOFT };
        let c0 = p + Vec2::new(cw * 0.5, up - 1.0);
        if !tiny {
            list.rect(white, c0 + Vec2::new(-2.0, 0.0), Vec2::new(5.0, 1.0), pc2);
            list.rect(white, c0 + Vec2::new(0.0, -2.0), Vec2::new(1.0, 5.0), pc2);
        }
        if used {
            // partenaire deja pris par une autre fusion : barre en travers
            list.rect(white, p + Vec2::new(right - 9.0, up - 1.0), Vec2::new(18.0, 2.0), [1.0, 0.4, 0.4, 0.9]);
        }
        let ic = if known.contains(&c.weapon_ids[into as usize]) { [1.0, 1.0, 1.0, 1.0] } else { [0.05, 0.05, 0.1, 0.9] };
        let bob = if ready { ((rt * 4.0).sin() * 1.5).round() } else { 0.0 };
        list.frame(atlas.frame(vis.weapons[into as usize].icon, 0.0), p + Vec2::new(cw * 0.5, low + bob), &Params::default().color(ic));
        if ready {
            list.set(Space::Ui, Blend::Add);
            for s in 0..4 {
                let a = rt * 2.0 + s as f32 * std::f32::consts::FRAC_PI_2;
                spark(list, white, p + Vec2::new(cw * 0.5 + a.cos() * 12.0, low + a.sin() * 7.0), 2.0, [1.0, 0.8, 1.0, 0.9]);
            }
            list.set(Space::Ui, Blend::Alpha);
        }
        list.probe_block(p, Vec2::new(cw, ch), "carte de fusion");
    }
}

/// Bonus les uns a la suite des autres, chacun entier sur sa ligne (coupe seulement s'il est plus large que la place).
fn pack(font: &Font, parts: &[String], width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for part in parts {
        match lines.last_mut() {
            Some(l) if font.measure(&format!("{l}, {part}")) as f32 <= width => *l = format!("{l}, {part}"),
            _ => lines.extend(wrap(font, part, width, 1.0)),
        }
    }
    lines
}

/// Reliques actives de la partie (1.1.1), dans le cadre `p`, `s` (1.5.2) : l'icone, ses bonus dessous, un trait fin entre deux
/// reliques. Trop de bonus pour la hauteur : deux colonnes, un bonus par ligne, puis des noms plus courts (le tableau d'en
/// face a les noms entiers, dans les memes couleurs). Trop encore (beaucoup de reliques gagnees dans la partie) : toutes les icones,
/// puis le total de leurs bonus.
fn draw_relics(list: &mut DrawList, ctx: &Ctx, lang: &Lang, relics: &[&crate::meta::Relic], p: Vec2, s: Vec2) {
    if relics.is_empty() {
        return;
    }
    // icone et premiere ligne ; ecart minimal entre deux reliques, le trait au milieu
    const ONE: f32 = 31.0;
    const GAP: f32 = 4.0;
    const TIGHT: f32 = 15.0;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    crate::statview::panel(list, ctx, lang.get("ui.tab.relics"), "", p, s);
    list.probe_panel(p, s, "reliques");
    let (y0, room) = (p.y + crate::statview::HEAD, s.y - crate::statview::HEAD - 4.0);
    let mid = p.x + s.x * 0.5;
    let half = ((s.x - 10.0) * 0.5).floor();
    let icon = |list: &mut DrawList, r: &crate::meta::Relic, c: Vec2| {
        if let Some(a) = atlas.find(&r.icon, "0") {
            crate::daily_intro::icon_at(list, atlas, a, c.round(), 1.0, 1.0);
        }
    };
    let rule = |list: &mut DrawList, c: Vec2, w: f32| list.rect(&atlas.white, (c - Vec2::new(w * 0.5, 0.0)).floor(), Vec2::new(w.round(), 1.0), with_alpha(GOLD, 0.3));
    let named = |r: &crate::meta::Relic, short: bool| -> Vec<String> {
        let mut fx = crate::meta::relic_fx(lang, r);
        for (long, brief) in [("stat.move_speed", "stat.short.move_speed"), ("stat.dash_cd", "stat.short.dash_cd"), ("stat.speed", "stat.short.speed")] {
            fx.iter_mut().filter(|_| short).for_each(|f| *f = f.replace(lang.get(long), lang.get(brief)));
        }
        fx
    };
    let split = |parts: &[String]| parts.iter().flat_map(|b| wrap(main, b, half, 1.0)).collect::<Vec<String>>();
    const LH: f32 = crate::hud::LINE;
    for (cols, lh, short) in [(1, LH, false), (1, TIGHT, false), (2, LH, false), (2, 16.0, false), (2, LH, true), (2, 16.0, true), (2, TIGHT, true)] {
        let mut all: Vec<(&crate::meta::Relic, Vec<String>)> = relics
            .iter()
            .map(|&r| {
                let fx = named(r, short);
                (r, if cols == 1 { pack(main, &fx, s.x - 12.0) } else { split(&fx) })
            })
            .collect();
        let high = |lines: &[String]| ONE + (lines.len().max(1) - 1) as f32 * lh;
        // deux colonnes : les plus longues d'abord, chacune dans la colonne la moins haute
        type Column<'a> = (f32, Vec<(&'a crate::meta::Relic, Vec<String>)>);
        let mut columns: Vec<Column> = vec![(0.0, Vec::new()); cols];
        if cols > 1 {
            all.sort_by_key(|(_, l)| std::cmp::Reverse(l.len()));
        }
        for (r, lines) in all {
            let k = if cols > 1 && columns[1].0 < columns[0].0 { 1 } else { 0 };
            columns[k].0 += high(&lines) + GAP;
            columns[k].1.push((r, lines));
        }
        // un mot plus large que sa colonne : noms courts
        let wide = |l: &String| cols > 1 && !short && main.measure(l) as f32 > half;
        if columns.iter().any(|c| c.0 - GAP > room || c.1.iter().any(|r| r.1.iter().any(wide))) {
            continue;
        }
        for (k, (used, col)) in columns.iter().enumerate() {
            let n = col.len() as f32;
            let free = room - (used - GAP * n);
            let gap = (free / n).floor().clamp(GAP, 16.0);
            let x = if cols == 1 { mid } else { mid + (half + 2.0) * (k as f32 - 0.5) }.round();
            let mut y = y0 + ((free - gap * (n - 1.0)) * 0.5).floor();
            for (i, (r, lines)) in col.iter().enumerate() {
                if i > 0 {
                    rule(list, Vec2::new(x, y - gap * 0.5), if cols == 1 { s.x } else { half } * 0.4);
                }
                icon(list, r, Vec2::new(x, y + 7.0));
                for (l, line) in lines.iter().enumerate() {
                    text(list, main, line, Vec2::new(x, y + 16.0 + l as f32 * lh), 1.0, SOFT, Align::Center);
                }
                y += high(lines) + gap;
            }
        }
        return;
    }
    // toutes les icones, puis le total
    let per = ((s.x - 12.0) / 18.0).floor() as usize;
    let mut y = y0;
    for row in relics.chunks(per) {
        for (k, r) in row.iter().enumerate() {
            icon(list, r, Vec2::new(mid + (k as f32 - (row.len() - 1) as f32 * 0.5) * 18.0, y + 8.0));
        }
        y += 18.0;
    }
    rule(list, Vec2::new(mid, y + 1.0), s.x * 0.4);
    y += 4.0;
    let mut sum = crate::meta::Relic { stats: Vec::new(), rerolls: 0, skips: 0, ..relics[0].clone() };
    for r in relics {
        for &(stat, v) in &r.stats {
            match sum.stats.iter_mut().find(|x| x.0 == stat) {
                Some(x) => x.1 += v,
                None => sum.stats.push((stat, v)),
            }
        }
        sum.rerolls += r.rerolls;
        sum.skips += r.skips;
    }
    sum.stats.retain(|x| x.1.abs() > 0.001);
    let lines = pack(main, &named(&sum, true), s.x - 12.0);
    let lh = ((p.y + s.y - 4.0 - y) / lines.len() as f32).floor().clamp(TIGHT, 20.0);
    for (l, line) in lines.iter().enumerate() {
        text(list, main, line, Vec2::new(mid.round(), y + l as f32 * lh), 1.0, SOFT, Align::Center);
    }
}

pub fn input_menu(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize, y_of: impl Fn(usize) -> f32, width: f32) -> (Option<usize>, bool) {
    let rects: Vec<(Vec2, Vec2)> = (0..n).map(|k| item_rect(view, y_of(k), width)).collect();
    input_rects(nav, &rects, sel)
}

/// Liste verticale d'elements cliquables : fleches, survol et clic de souris, validation.
/// Case voisine dans la direction de la fleche ou du joystick (`dir` : (-1, 0) gauche, (0, -1) haut...) : parmi
/// les cases dont le centre est dans un cone de 60 degres autour de la direction, la plus proche (l'ecart de
/// cote compte double). Haut / bas sans case dans le cone : la plus proche plus haut / plus bas (rangee
/// suivante decalee). Aucune : None. Pour les grilles aux rangees decalees (derniere rangee centree...).
pub fn step_dir(rects: &[(Vec2, Vec2)], sel: usize, dir: Vec2) -> Option<usize> {
    let c = |k: usize| rects[k].0 + rects[k].1 * 0.5;
    let from = c(sel.min(rects.len().checked_sub(1)?));
    let side = Vec2::new(-dir.y, dir.x);
    let best = |cone: f32| {
        (0..rects.len())
            .filter(|&k| k != sel)
            .filter_map(|k| {
                let d = c(k) - from;
                let (along, across) = (d.dot(dir), d.dot(side).abs());
                (along > 0.5 && across <= along * cone).then_some((k, along + 2.0 * across))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    };
    best(1.733).or_else(|| if dir.y != 0.0 { best(f32::MAX) } else { None })
}

/// 1.4.2 : gauche / droite dans une grille de `cols` colonnes : reste sur la rangee (fait le tour de la rangee)
/// au lieu de passer a la rangee d'avant ou d'apres.
pub fn row_step(sel: usize, n: usize, cols: usize, d: i32) -> usize {
    let start = sel / cols * cols;
    let len = (n - start).min(cols) as i32;
    start + ((sel - start) as i32 + d).rem_euclid(len) as usize
}

/// 1.5.5 : une direction a gauche ou a droite et une en haut ou en bas en meme temps.
pub fn diagonal(nav: &NavIn) -> bool {
    (nav.left != nav.right) && (nav.up != nav.down)
}

/// Gauche / droite sur la rangee ; en diagonale, le bord arrete le curseur (il ne saute pas a l'autre bout de la rangee).
pub fn row_nav(nav: &NavIn, sel: usize, n: usize, cols: usize) -> usize {
    let d = nav.right as i32 - nav.left as i32;
    let to = row_step(sel, n, cols, d);
    if diagonal(nav) && (to as i64 - sel as i64) != d as i64 { sel } else { to }
}

/// Un appui en diagonale en deux pas : de cote, puis en haut ou en bas.
pub fn steps(nav: &NavIn) -> [NavIn; 2] {
    [NavIn { up: false, down: false, ..*nav }, NavIn { left: false, right: false, ..*nav }]
}

/// Direction des fleches / du joystick, ou None.
pub fn nav_dir(nav: &NavIn) -> Option<Vec2> {
    [(nav.left, Vec2::new(-1.0, 0.0)), (nav.right, Vec2::new(1.0, 0.0)), (nav.up, Vec2::new(0.0, -1.0)), (nav.down, Vec2::new(0.0, 1.0))]
        .into_iter()
        .find(|x| x.0)
        .map(|x| x.1)
}

pub fn input_rects(nav: &NavIn, rects: &[(Vec2, Vec2)], sel: &mut usize) -> (Option<usize>, bool) {
    let n = rects.len();
    let mut moved = false;
    if nav.up {
        *sel = (*sel + n - 1) % n;
        moved = true;
    }
    if nav.down {
        *sel = (*sel + 1) % n;
        moved = true;
    }
    if let Some(m) = nav.hover {
        for (k, &(p, s)) in rects.iter().enumerate() {
            if inside(m, p, s) && *sel != k {
                *sel = k;
                moved = true;
            }
        }
    }
    if nav.click {
        for (k, &(p, s)) in rects.iter().enumerate() {
            if inside(nav.mouse, p, s) {
                return (Some(k), moved);
            }
        }
    }
    (nav.confirm.then_some(*sel), moved)
}

pub fn input_pause(nav: &NavIn, view: Vec2, sel: &mut usize, fallback: bool) -> (Option<usize>, bool) {
    // pas plus large que la place entre les panneaux ; la ligne du bonus de niveau est parfois double
    let width = (view.x - 444.0).clamp(140.0, 240.0);
    let mut rects: Vec<(Vec2, Vec2)> = (0..PAUSE_ITEMS.len() + fallback as usize).map(|k| item_rect(view, pause_y(view, k), width)).collect();
    if let (true, Some(r)) = (pause_two_lines(view), rects.get_mut(PAUSE_ITEMS.len())) {
        r.1.y += 14.0;
    }
    input_rects(nav, &rects, sel)
}

/// Lignes du menu Options.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Opt {
    Language,
    Video,
    Aspect,
    /// 1.5.3 : contours de l'ecran autour d'une image plus etroite que lui.
    Bezel,
    Filter,
    Master,
    Music,
    Sfx,
    Fullscreen,
    /// Mode performances.
    Perf,
    /// 1.5.1 : contour des tirs ennemis.
    Shots,
    /// Vibrations de la manette (absentes sous Android, voir `engine::rumble`).
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Rumble,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Updates,
    /// Ecran de reattribution des touches.
    Controls,
    /// Sauvegarde : export / import du profil (0.6.4, avant dans le Profil).
    Save,
    Back,
}

#[cfg(not(target_arch = "wasm32"))]
pub const OPTIONS: [Opt; if cfg!(target_os = "android") { 15 } else { 16 }] = [
    Opt::Language,
    Opt::Video,
    Opt::Aspect,
    Opt::Bezel,
    Opt::Filter,
    Opt::Master,
    Opt::Music,
    Opt::Sfx,
    Opt::Fullscreen,
    Opt::Shots,
    Opt::Perf,
    Opt::Updates,
    Opt::Controls,
    #[cfg(not(target_os = "android"))]
    Opt::Rumble,
    Opt::Save,
    Opt::Back,
];

/// Navigateur : pas de mises a jour (le site sert la derniere version).
#[cfg(target_arch = "wasm32")]
pub const OPTIONS: [Opt; 15] = [
    Opt::Language,
    Opt::Video,
    Opt::Aspect,
    Opt::Bezel,
    Opt::Filter,
    Opt::Master,
    Opt::Music,
    Opt::Sfx,
    Opt::Fullscreen,
    Opt::Shots,
    Opt::Perf,
    Opt::Controls,
    Opt::Rumble,
    Opt::Save,
    Opt::Back,
];

pub fn options_y(view: Vec2, k: usize) -> f32 {
    let top = (view.y * 0.17).round();
    // 1.5.3 : une ligne de plus, un peu plus serrees sur les ecrans bas
    let step = ((view.y - top - 20.0) / (OPTIONS.len() - 1) as f32).min(21.0);
    (top + k as f32 * step).round()
}

const OPT_W: f32 = 360.0;

pub struct OptValues<'a> {
    pub lang_name: &'a str,
    pub video: engine::gfx::VideoFilter,
    pub aspect: engine::gfx::Aspect,
    /// Contours de l'ecran (None : l'image le remplit deja).
    pub bezel: Option<u8>,
    pub filter: engine::audio::AudioFilter,
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    pub fullscreen: bool,
    pub perf: u8,
    pub shots: u8,
    pub rumble: bool,
    pub updates: crate::update::UpdateMode,
    /// Nom de la ligne « Sauvegarde » (vert et brillant : du nouveau).
    pub save: String,
}

pub fn draw_options(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, sel: usize, v: &OptValues) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let white = &vis.white;
    dim(list, vis, view, [0.02, 0.0, 0.06, 0.85]);
    text(list, main, lang.get("ui.options"), Vec2::new(view.x * 0.5, (options_y(view, 0) - 44.0).max(8.0)), 2.0, WHITE, Align::Center);
    let w = OPT_W.min(view.x - 24.0);
    let x0 = ((view.x - w) * 0.5).round();
    for (k, o) in OPTIONS.iter().enumerate() {
        let y = options_y(view, k);
        let selected = k == sel;
        let c = if selected { GOLD } else { SOFT };
        if selected {
            crate::hub::focus_frame(list, ctx, Vec2::new(x0 - 4.0, y - 3.0), Vec2::new(w + 8.0, 20.0));
            text(list, main, "▶", Vec2::new(x0 - 16.0, y), 1.0, GOLD, Align::Left);
        }
        let label = match o {
            Opt::Language => "ui.language",
            Opt::Video => "ui.video_filter",
            Opt::Aspect => "ui.screen_format",
            Opt::Bezel => "ui.bezel",
            Opt::Filter => "ui.audio_filter",
            Opt::Master => "ui.master",
            Opt::Music => "ui.music",
            Opt::Sfx => "ui.sfx",
            Opt::Fullscreen => "ui.fullscreen",
            Opt::Perf => "ui.perf",
            Opt::Shots => "ui.shots",
            Opt::Rumble => "ui.rumble",
            Opt::Updates => "ui.updates",
            Opt::Controls => "ui.controls",
            Opt::Save => "ui.tab.save",
            Opt::Back => "ui.back",
        };
        if *o == Opt::Back {
            text(list, main, lang.get(label), Vec2::new(view.x * 0.5, y), 1.0, c, Align::Center);
            continue;
        }
        let label = if *o == Opt::Save { &v.save } else { lang.get(label) };
        text(list, main, label, Vec2::new(x0, y), 1.0, c, Align::Left);
        let right = x0 + w;
        // 1.2.1 : valeurs a choix entre fleches (clic a gauche : precedente, a droite : suivante)
        if let Some(val) = opt_value(lang, *o, v) {
            text(list, main, &format!("◀ {val} ▶"), Vec2::new(right, y), 1.0, if selected { GOLD } else { WHITE }, Align::Right);
        }
        match o {
            // apercu a droite de la ligne : pierre sombre et fleche, avec le contour choisi
            Opt::Shots if right + 48.0 < view.x => {
                for (j, id) in ["shot_lanmola_rock", "shot_arrow"].iter().enumerate() {
                    if let Some(a) = ctx.atlas.find(id, "0") {
                        crate::visuals::draw_shot(list, ctx.atlas.frame(a, 0.0), Vec2::new(right + 18.0 + 20.0 * j as f32, y + 7.0), &Params::default(), v.shots);
                    }
                }
            }
            Opt::Master | Opt::Music | Opt::Sfx => {
                let val = match o {
                    Opt::Master => v.master,
                    Opt::Music => v.music,
                    _ => v.sfx,
                };
                let (bp, bs) = volume_bar(right, y);
                for s in 0..10 {
                    let on = val >= (s as f32 + 0.5) / 10.0;
                    let c = if on { if selected { GOLD } else { WHITE } } else { [1.0, 1.0, 1.0, 0.15] };
                    list.rect(white, bp + Vec2::new(s as f32 * (bs.x / 10.0), 0.0), Vec2::new(bs.x / 10.0 - 2.0, bs.y), c);
                }
            }
            Opt::Controls | Opt::Save => {
                text(list, main, "▶", Vec2::new(right, y), 1.0, if selected { GOLD } else { SOFT }, Align::Right);
            }
            _ => {}
        }
    }
}

/// Nom des contours (0 : bandes noires).
fn bezel_name(k: u8) -> String {
    format!("ui.bezel.{}", (k as usize).checked_sub(1).and_then(|k| engine::gfx::BEZELS.get(k)).unwrap_or(&"none"))
}

/// Format d'image suivant : large, 21:9, 16:9, 4:3 ; seulement ceux plus etroits que l'ecran (le 4:3, toujours). `page` : page de
/// navigateur, tous (elle taille le canevas pour le format choisi).
pub fn next_format(cur: engine::gfx::Aspect, step: i32, screen: Vec2, page: bool) -> engine::gfx::Aspect {
    use engine::gfx::{side_bars, Aspect};
    let mut all = vec![Aspect::Wide];
    all.extend([Aspect::Ultra, Aspect::Hd].into_iter().filter(|&a| page || side_bars(screen, a)));
    all.push(Aspect::Classic);
    let at = all.iter().position(|&a| a == cur).unwrap_or(0);
    all[(at as i32 + step).rem_euclid(all.len() as i32) as usize]
}

/// Contours suivants : le paysage anime, les illustrations, puis les bandes noires.
pub fn next_bezel(cur: u8, step: i32) -> u8 {
    let n = engine::gfx::BEZELS.len() as i32 + 1;
    // les bandes noires (0) ferment la marche
    ((cur as i32 + step).rem_euclid(n)) as u8
}

/// Texte de la valeur d'une option a choix (None : barre de volume, sous-menu, Retour).
pub fn opt_value(lang: &Lang, o: Opt, v: &OptValues) -> Option<String> {
    use crate::update::UpdateMode;
    use engine::audio::AudioFilter;
    use engine::gfx::{Aspect, VideoFilter};
    let key = match o {
        Opt::Language => return Some(v.lang_name.to_string()),
        Opt::Video => match v.video {
            VideoFilter::None => "ui.video.none",
            VideoFilter::Snes => "ui.video.snes",
            VideoFilter::Crt => "ui.video.crt",
            VideoFilter::Scanlines => "ui.video.scanlines",
            VideoFilter::Gba => "ui.video.gba",
            VideoFilter::GameBoy => "ui.video.gb",
        },
        Opt::Aspect => match v.aspect {
            Aspect::Wide => "ui.aspect.wide",
            Aspect::Ultra => return Some("21:9".into()),
            Aspect::Hd => return Some("16:9".into()),
            Aspect::Classic => "ui.aspect.classic",
        },
        // rien autour de l'image : pas de choix a montrer
        Opt::Bezel => return Some(v.bezel.map_or("-".to_string(), |k| lang.get(&bezel_name(k)).to_string())),
        Opt::Filter => match v.filter {
            AudioFilter::Off => "ui.filter.off",
            AudioFilter::Soft => "ui.filter.soft",
            AudioFilter::Retro => "ui.filter.retro",
            AudioFilter::Gba => "ui.filter.gba",
            AudioFilter::GameBoy => "ui.filter.gb",
        },
        Opt::Perf => ["ui.off", "ui.perf.60", "ui.perf.30", "ui.perf.fx", "ui.perf.nonum"][v.perf.min(4) as usize],
        Opt::Shots => ["ui.shots.white", "ui.shots.red", "ui.shots.thick"][v.shots.min(2) as usize],
        Opt::Rumble => if v.rumble { "ui.on" } else { "ui.off" },
        Opt::Fullscreen => if v.fullscreen { "ui.on" } else { "ui.off" },
        Opt::Updates => match v.updates {
            UpdateMode::Auto => "ui.update.auto",
            UpdateMode::Ask => "ui.update.ask",
            UpdateMode::Off => "ui.off",
        },
        _ => return None,
    };
    Some(lang.get(key).to_string())
}

fn volume_bar(right: f32, y: f32) -> (Vec2, Vec2) {
    (Vec2::new(right - 100.0, y + 1.0), Vec2::new(100.0, 9.0))
}

/// Resultat d'une action dans les options.
pub enum OptAction {
    None,
    /// Changer une valeur : -1 / +1.
    Step(Opt, i32),
    /// Volume regle a la souris (0..1).
    Set(Opt, f32),
    Back,
}

/// `value_w(o)` : largeur dessinee de la valeur « ◀ x ▶ » de l'option (clic : moitie gauche recule).
pub fn input_options(nav: &NavIn, view: Vec2, sel: &mut usize, value_w: impl Fn(Opt) -> Option<f32>) -> (OptAction, bool) {
    let n = OPTIONS.len();
    let w = OPT_W.min(view.x - 24.0);
    let (r, moved) = input_menu(nav, view, n, sel, |k| options_y(view, k), w + 8.0);
    let o = OPTIONS[*sel];
    if nav.back {
        return (OptAction::Back, moved);
    }
    if nav.left {
        return (OptAction::Step(o, -1), moved);
    }
    if nav.right {
        return (OptAction::Step(o, 1), moved);
    }
    if let Some(k) = r {
        let o = OPTIONS[k];
        if o == Opt::Back {
            return (OptAction::Back, moved);
        }
        if nav.click && matches!(o, Opt::Master | Opt::Music | Opt::Sfx) {
            let x0 = ((view.x - w) * 0.5).round();
            let (bp, bs) = volume_bar(x0 + w, options_y(view, k));
            let f = ((nav.mouse.x - bp.x) / bs.x).clamp(0.0, 1.0);
            return (OptAction::Set(o, (f * 10.0).ceil() / 10.0), moved);
        }
        if let (true, Some(vw)) = (nav.click, value_w(o)) {
            let right = ((view.x - w) * 0.5).round() + w;
            return (OptAction::Step(o, if nav.mouse.x < right - vw * 0.5 { -1 } else { 1 }), moved);
        }
        return (OptAction::Step(o, 1), moved);
    }
    (OptAction::None, moved)
}

// ---------------------------------------------------------------------------------------------
// Fin de partie

/// `score` : score de la partie et record du stage.
#[allow(clippy::too_many_arguments)]
pub fn draw_dead(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, t: f32, sel: usize, score: Option<(u64, bool)>, parts: Option<&crate::profile::ScoreParts>, banked: Option<u64>, items: &[&str]) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    dim(list, vis, view, [0.1, 0.0, 0.02, 0.72]);
    text(list, main, lang.get("ui.gameover"), Vec2::new(view.x * 0.5, (view.y * 0.16).round()), crate::hud::title_scale(main, lang.get("ui.gameover"), view.x, 3.0), rgb(255, 90, 90), Align::Center);
    let p = &world.player;
    let secs = world.time as u32;
    let mut rows = vec![
        (lang.get("ui.time_survived"), format!("{:02}:{:02}", secs / 60, secs % 60)),
        (lang.get("ui.level_reached"), p.level.to_string()),
        (lang.get("ui.enemies_defeated"), p.kills.to_string()),
        (lang.get("ui.rupees_collected"), p.rupees.to_string()),
    ];
    // ce que les rubis verts deviennent en banque (rouges)
    rows.extend(banked.map(|b| (lang.get("ui.rupees_banked"), format!("+{b}"))));
    let w = 300.0f32.min(view.x - 40.0);
    let x0 = ((view.x - w) * 0.5).round();
    let y0 = (view.y * 0.38).round();
    for (k, (l, v)) in rows.iter().enumerate() {
        let y = y0 + k as f32 * 18.0;
        text(list, main, l, Vec2::new(x0, y), 1.0, SOFT, Align::Left);
        let vc = match k {
            3 => crate::stages::GREEN_RUPEE,
            4 => rgb(255, 120, 110),
            _ => WHITE,
        };
        text(list, main, v, Vec2::new(x0 + w, y), 1.0, vc, Align::Right);
    }
    let mut ny = y0 + rows.len() as f32 * 18.0;
    // haut du menu (accents compris)
    let menu_top = dead_y(view, 0) - 4.0;
    if let Some((s, record)) = score {
        text(list, main, lang.get("ui.score"), Vec2::new(x0, ny), 1.0, SOFT, Align::Left);
        text(list, main, &crate::scores::fmt_score(s), Vec2::new(x0 + w, ny), 1.0, GOLD, Align::Right);
        if record {
            let blink = (ctx.real_time as f32 * 2.5).fract() < 0.75;
            let label = lang.get("ui.new_record");
            text(list, main, label, Vec2::new(view.x * 0.5, ny + 16.0), 1.0, with_alpha(GOLD, if blink { 1.0 } else { 0.6 }), Align::Center);
            ny += 18.0;
        }
        ny += 18.0;
        if let Some(p) = parts {
            // detail du score : seulement s'il tient au-dessus du menu (sinon il le touchait en 4:3, 1.3.0)
            let lines = crate::hud::wrap(main, &crate::scores::parts_line(lang, p), view.x - 40.0, 1.0);
            if ny - 4.0 + lines.len() as f32 * crate::hud::LINE + 6.0 <= menu_top {
                for line in lines {
                    text(list, main, &line, Vec2::new(view.x * 0.5, ny - 4.0), 1.0, SOFT, Align::Center);
                    ny += crate::hud::LINE;
                }
            }
        }
    }
    // armes et objets de la partie
    let atlas = &ctx.atlas;
    let mut x = (view.x * 0.5 - (world.weapons.len() + world.passives.len()) as f32 * 11.0).round() + 11.0;
    let y = ny + 14.0;
    // icones (16 px, centrees) : seulement si elles ne touchent pas le menu
    let room = y + 10.0 <= menu_top;
    for w in world.weapons.iter().filter(|_| room) {
        list.frame(atlas.frame(vis.weapons[w.id as usize].icon, 0.0), Vec2::new(x, y), &Params::default());
        x += 22.0;
    }
    for p in world.passives.iter().filter(|_| room) {
        list.frame(atlas.frame(vis.passives[p.id as usize], 0.0), Vec2::new(x, y), &Params::default());
        x += 22.0;
    }
    if t > DEAD_LOCK {
        for (k, key) in items.iter().enumerate() {
            let y = dead_y(view, k);
            let c = if k == sel { GOLD } else { SOFT };
            let w = text(list, main, lang.get(key), Vec2::new(view.x * 0.5, y), 1.0, c, Align::Center);
            if k == sel {
                text(list, main, "▶", Vec2::new(((view.x - w) * 0.5 - 14.0).round(), y), 1.0, GOLD, Align::Left);
            }
        }
    }
}

/// Delai avant de pouvoir choisir (evite de relancer par reflexe).
pub const DEAD_LOCK: f32 = 0.8;
pub const DEAD_ITEMS: [&str; 3] = ["ui.to_title", "ui.retry", "ui.world_board"];
/// Les memes places, pour un replay : quitter, revoir depuis le debut, revoir la fin.
pub const WATCH_END: [&str; 3] = ["ui.quit_replay", "ui.replay_again", "ui.replay_last"];

fn dead_y(view: Vec2, k: usize) -> f32 {
    (view.y - 18.0 - DEAD_ITEMS.len() as f32 * 20.0).round() + k as f32 * 20.0
}

pub fn input_dead(nav: &NavIn, view: Vec2, sel: &mut usize) -> (Option<usize>, bool) {
    input_menu(nav, view, DEAD_ITEMS.len(), sel, |k| dead_y(view, k), 220.0)
}

/// Texte d'une fusion ultime debloquee : « weapon.<id>.unlocked » s'il existe (Baril de poudre), sinon celui
/// de la Master Sword.
pub fn ultimate_sub_key(lang: &crate::lang::Lang, wid: &str) -> String {
    let k = format!("weapon.{wid}.unlocked");
    if lang.has(&k) { k } else { "ui.ultimate_unlocked_sub".to_string() }
}

#[cfg(test)]
mod bar_tests {
    use super::*;

    #[test]
    fn scrollbar_click_and_drag() {
        // barre en x 100, de y 0 a 100 ; 10 lignes visibles sur 40 : curseur de 25 px
        let bar = (100.0, 0.0, 100.0);
        let at = |y: f32, click: bool, held: bool| NavIn { click, held, mouse: Vec2::new(101.0, y), ..NavIn::default() };
        assert_eq!(bar_drag(&at(0.0, true, true), bar, 10, 40), Some(0), "clic en haut : debut");
        assert_eq!(bar_drag(&at(100.0, false, true), bar, 10, 40), Some(30), "glisse en bas : fin");
        assert_eq!(bar_drag(&at(50.0, false, true), bar, 10, 40), Some(15), "milieu");
        assert_eq!(bar_drag(&at(50.0, false, false), bar, 10, 40), None, "relache");
        assert_eq!(bar_drag(&at(50.0, false, true), bar, 10, 40), None, "tenu sans saisie : rien");
        let off = NavIn { click: true, held: true, mouse: Vec2::new(50.0, 50.0), ..NavIn::default() };
        assert_eq!(bar_drag(&off, bar, 10, 40), None, "clic a cote de la barre");
        assert_eq!(bar_drag(&at(50.0, true, true), bar, 10, 8), None, "tout tient : pas de barre");
    }
}

/// 1.3.0 : controle commun des menus a la manette et au tactile (tests de chaque ecran).
#[cfg(test)]
pub mod pad_touch {
    use super::*;

    /// `rects` : zones des choix ; `step` : une image de jeu (entrees `nav`), rend le choix valide s'il y en a un.
    /// Manette : depuis le premier choix, la croix (haut, bas, gauche, droite) atteint chacun ; Valider rend le choix
    /// courant. Tactile : doigt pose (survol) : le curseur va sur le choix, rien n'est valide ; doigt leve (clic) : ce
    /// choix, une seule fois (pas de double appui) ; doigt pose ailleurs : rien.
    pub fn check(name: &str, rects: &[(Vec2, Vec2)], mut step: impl FnMut(&NavIn, &mut usize) -> Option<usize>) {
        let n = rects.len();
        let dirs: [fn(&mut NavIn); 4] = [|k| k.up = true, |k| k.down = true, |k| k.left = true, |k| k.right = true];
        let mut seen = std::collections::BTreeSet::from([0usize]);
        let mut todo = vec![0usize];
        while let Some(from) = todo.pop() {
            for d in dirs {
                let mut nav = NavIn::default();
                d(&mut nav);
                let mut sel = from;
                assert_eq!(step(&nav, &mut sel), None, "{name} : une fleche a valide un choix");
                if seen.insert(sel) {
                    todo.push(sel);
                }
            }
        }
        assert_eq!(seen, (0..n).collect(), "{name} : choix hors d'atteinte de la croix");
        for k in 0..n {
            let mut sel = k;
            let ok = NavIn { confirm: true, ..NavIn::default() };
            assert_eq!(step(&ok, &mut sel), Some(k), "{name} : Valider sur le choix {k}");
        }
        for (k, &(p, s)) in rects.iter().enumerate() {
            let c = p + s * 0.5;
            let mut sel = (k + 1) % n;
            let down = NavIn { hover: Some(c), mouse: c, ..NavIn::default() };
            assert_eq!(step(&down, &mut sel), None, "{name} : doigt pose sur {k} : deja valide");
            assert_eq!(sel, k, "{name} : doigt pose sur {k} : curseur ailleurs");
            let up = NavIn { hover: Some(c), mouse: c, click: true, ..NavIn::default() };
            assert_eq!(step(&up, &mut sel), Some(k), "{name} : appui sur {k}");
            assert_eq!(step(&down, &mut sel), None, "{name} : appui sur {k} valide deux fois");
        }
        let away = Vec2::new(-50.0, -50.0);
        let mut sel = 0;
        let tap = NavIn { hover: Some(away), mouse: away, click: true, ..NavIn::default() };
        assert_eq!(step(&tap, &mut sel), None, "{name} : appui hors des choix");
    }

    const VIEWS: [Vec2; 4] = [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0), Vec2::new(568.0, 320.0)];

    #[test]
    fn dead_pause_and_cards() {
        for v in VIEWS {
            let rects: Vec<_> = (0..DEAD_ITEMS.len()).map(|k| item_rect(v, dead_y(v, k), 220.0)).collect();
            check("fin de partie", &rects, |nav, sel| input_dead(nav, v, sel).0);
            for fb in [false, true] {
                let n = PAUSE_ITEMS.len() + fb as usize;
                let rects: Vec<_> = (0..n).map(|k| item_rect(v, pause_y(v, k), 260.0)).collect();
                check("pause", &rects, |nav, sel| input_pause(nav, v, sel, fb).0);
            }
            for n in 1..=4 {
                check("montee de niveau", &card_rects(v, n), |nav, sel| input_levelup(nav, v, n, sel, 1.0).0);
            }
        }
    }
}
