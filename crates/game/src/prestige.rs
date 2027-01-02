//! 1.5.0 : prestige. Les douze stages gagnes, la Triforce du menu cherche a s'eveiller : la toucher ouvre une fenetre ou elle
//! parle, d'une voix brouillee, et demande au joueur s'il veut tout recommencer (`Profile::ascend`). Oui : elle eblouit
//! l'ecran, le temps repart en arriere (le logo se defait, la pluie remonte, les heros et les rubis s'envolent), puis un
//! de ses triangles devient d'or. Trois prestiges, trois triangles ; au dernier, tout se remet en ordre : l'orage s'en va,
//! les heros reviennent et font la fete (`draw_party`). 1.5.3 : un quatrieme, cache (`Game::prestige_ready`) : la Triforce
//! entiere ment au joueur, devient rouge, et la meme scene finit sous la lune de sang (`draw_gloom`, `malice`).
use crate::hud::{frame_rect, text, wrap, GOLD, HL_END, HL_GLITCH};
use crate::lang::Lang;
use crate::malice::{self, BLOOD, GLOW};
use crate::flourish::{birds, comets, motes};
use crate::menus::{spark, NavIn};
use crate::title::{prestige_triforce, Tri};
use crate::worldrec::hash;
use assetkit::meta::Frame;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use std::f32::consts::TAU;

const SOFT: [f32; 4] = rgb(210, 210, 236);
const LINE_H: f32 = crate::hud::LINE;
const RED: [f32; 4] = rgb(255, 96, 84);

/// Musique de la fenetre (le message telepathique de Ganon) et de la Triforce qui s'illumine (la Master Sword descellee).
/// Avant le dernier triangle, la voix est heureuse : la fontaine des fees ; puis la fete (la grande victoire).
/// Triforce rouge : la voix d'Agahnim, le reveil de Ganon, puis le donjon des ombres.
pub fn light_music(level: u32) -> &'static str {
    if level > 3 { "release_of_ganon" } else { "unsealing_the_master_sword" }
}

pub fn party_music(level: u32) -> &'static str {
    if level > 3 { "dungeon_of_shadows" } else { "great_victory" }
}

pub fn voice_music(level: u32) -> &'static str {
    match level {
        0 | 1 => "ganon_s_message",
        2 => "great_fairys_fountain",
        _ => "priest_of_the_dark_order",
    }
}

// ---------------------------------------------------------------------------------------------
// Fenetre

/// Ce que le joueur a en jeu, redit en clair avant la derniere question.
pub struct Stake {
    pub rupees: u64,
    pub heroes: usize,
    pub stages: usize,
    pub trophies: usize,
}

/// Fenetre au milieu de l'ecran : la voix de la Triforce, ce qui part et ce qui reste, deux reponses ; puis, au premier
/// « oui », le dernier avertissement (`warning`) : en clair, la liste de tout ce qui sera perdu.
pub struct Window {
    pos: Vec2,
    size: Vec2,
    voice: Vec<String>,
    facts: Vec<String>,
    /// Titre de l'avertissement, en rouge (vide : la voix parle).
    warn: String,
    /// Non, oui.
    answers: [String; 2],
    /// Dernier triangle : fenetre d'or, voix presque claire.
    joy: bool,
    /// Triforce entiere qui veut etre rouge : fenetre de sang.
    evil: bool,
}

/// Lettres par seconde de la voix ; un appui la montre en entier.
const CPS: f32 = 38.0;
/// La fenetre s'ouvre.
const OPEN: f32 = 0.45;

/// Dernier avertissement : les reponses attendent, le temps de lire (un appui de trop ne passe pas).
const THINK: f32 = 1.6;

pub fn window(ctx: &Ctx, lang: &Lang, level: u32, stake: Option<&Stake>) -> Window {
    let main = ctx.atlas.font("main");
    let w = (ctx.view.x - 40.0).min(430.0).round();
    if let Some(s) = stake {
        let mut lines = vec![lang.get("prestige.sure.lose").to_string()];
        lines.extend(s.lines(lang, &["rupees", "heroes", "stages", "buys", "album"]));
        return warning(ctx, lang.get("prestige.sure"), &lines, lang.get("prestige.sure.keep"), [lang.get("prestige.no"), lang.get("prestige.sure.yes")]);
    }
    // `*mots*` : seuls brouilles (la derniere fois, la voix se retrouve) ; sans etoile, toute la voix l'est
    let voice = lang.get(&format!("prestige.voice.{}", level.min(3) + 1));
    let all = !voice.contains('*');
    let voice: String =
        voice.split('*').enumerate().map(|(k, s)| if all || k % 2 == 1 { format!("{HL_GLITCH}{s}{HL_END}") } else { s.to_string() }).collect();
    let voice = wrap(main, &voice, w - 32.0, 1.0);
    let facts: Vec<String> = ["prestige.lost", "prestige.kept"].iter().flat_map(|k| wrap(main, &marked(lang.get(k), *k == "prestige.kept"), w - 32.0, 1.0)).collect();
    let h = 62.0 + LINE_H * (voice.len() + facts.len() + 2) as f32;
    let pos = Vec2::new((ctx.view.x - w) * 0.5, (ctx.view.y - h) * 0.5).round();
    let answers = ["prestige.no", if level > 2 { "prestige.yes.dark" } else { "prestige.yes" }].map(|k| lang.get(k).to_string());
    Window { pos, size: Vec2::new(w, h), voice, facts, warn: String::new(), answers, joy: level == 2, evil: level > 2 }
}

impl Stake {
    /// Une ligne par chose perdue (`prestige.sure.<cle>`).
    pub fn lines(&self, lang: &Lang, what: &[&str]) -> Vec<String> {
        what.iter()
            .map(|k| {
                lang.get(&format!("prestige.sure.{k}"))
                    .replace("{r}", &crate::scores::fmt_score(self.rupees))
                    .replace("{h}", &self.heroes.to_string())
                    .replace("{s}", &self.stages.to_string())
                    .replace("{t}", &self.trophies.to_string())
            })
            .collect()
    }
}

/// Avertissement rouge : titre, ce qui sera perdu (`*mots*` en rouge), ce qui reste (`keep`, en vert ; peut etre vide), et deux
/// reponses (non, oui) qui se font attendre, le temps de lire.
pub fn warning(ctx: &Ctx, title: &str, lines: &[String], keep: &str, answers: [&str; 2]) -> Window {
    let main = ctx.atlas.font("main");
    let w = (ctx.view.x - 40.0).min(430.0).round();
    let mut facts: Vec<String> = lines.iter().flat_map(|l| wrap(main, &marked(l, false), w - 32.0, 1.0)).collect();
    if !keep.is_empty() {
        facts.extend(wrap(main, &marked(keep, true), w - 32.0, 1.0));
    }
    let h = 48.0 + LINE_H * (facts.len() + 2) as f32;
    let pos = Vec2::new((ctx.view.x - w) * 0.5, (ctx.view.y - h) * 0.5).round();
    Window { pos, size: Vec2::new(w, h), voice: Vec::new(), facts, warn: title.to_string(), answers: answers.map(String::from), joy: false, evil: false }
}

/// `*mot*` : en rouge ce qui est perdu, en vert ce qui reste (`keep`), sans etincelles : les nombres doivent se lire.
fn marked(s: &str, keep: bool) -> String {
    let color = if keep { crate::hud::hl_good } else { crate::hud::hl_bad };
    s.split('*').enumerate().map(|(k, s)| if k % 2 == 1 { color(s) } else { s.to_string() }).collect()
}

impl Window {
    fn sure(&self) -> bool {
        !self.warn.is_empty()
    }

    /// Instant ou la voix a fini de parler : les reponses apparaissent.
    pub fn ready(&self) -> f32 {
        if self.sure() {
            return OPEN + THINK;
        }
        OPEN + crate::fairy_tip::letters(&self.voice.concat()) as f32 / CPS
    }

    /// Lettres dites a l'instant `t`.
    pub fn said(&self, t: f32) -> usize {
        ((t - OPEN).max(0.0) * CPS) as usize
    }

    fn answer(&self, k: usize) -> (Vec2, Vec2) {
        let y = self.pos.y + self.size.y - 10.0 - LINE_H * (2 - k) as f32;
        (Vec2::new(self.pos.x + 16.0, y), Vec2::new(self.size.x - 32.0, LINE_H))
    }

    /// Reponse (0 : non, 1 : oui) et curseur deplace.
    pub fn input(&self, nav: &NavIn, sel: &mut usize) -> (Option<usize>, bool) {
        let mut moved = false;
        let on = |m: Vec2, (p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
        let at = |m: Vec2| (0..2).find(|&k| on(m, self.answer(k)));
        if let Some(k) = nav.hover.and_then(at).filter(|k| k != sel) {
            (*sel, moved) = (k, true);
        }
        if nav.up || nav.down {
            (*sel, moved) = (1 - *sel, true);
        }
        if nav.back {
            return (Some(0), moved);
        }
        // clic : seulement sur une reponse, on ne recommence pas tout d'un clic a cote
        let click = if nav.click { at(nav.mouse) } else { None };
        (click.or(nav.confirm.then_some(*sel)), moved)
    }
}

/// `from` : la Triforce du menu (ou le bouton), d'ou sort la fenetre ; `lit` : triangles deja gagnes.
#[allow(clippy::too_many_arguments)]
pub fn draw_window(list: &mut DrawList, ctx: &Ctx, white: &Frame, w: &Window, from: Vec2, lit: u32, sel: usize, t: f32) {
    let main = ctx.atlas.font("main");
    let sure = w.sure();
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, ctx.view, [0.004, 0.0, 0.012, if sure { 0.72 } else { 0.72 * (t / 0.3).min(1.0) }]);
    // eclair violet : le menu disparait dedans (rouge au dernier avertissement)
    let flash = (1.0 - t / 0.35).max(0.0).powi(2);
    list.rect(white, Vec2::ZERO, ctx.view, if sure { [0.35, 0.01, 0.02, 0.45 * flash] } else if w.evil { [0.5, 0.0, 0.02, 0.85 * flash] } else if w.joy { [1.0, 0.85, 0.40, 0.85 * flash] } else { [0.40, 0.25, 0.85, 0.85 * flash] });
    let e = 1.0 - (1.0 - (t / OPEN).clamp(0.0, 1.0)).powi(3);
    let edge = if sure { RED } else if w.evil { rgb(214, 24, 44) } else if w.joy { GOLD } else { rgb(196, 160, 255) };
    let size = (w.size * Vec2::new(e, e * e)).max(Vec2::splat(4.0)).round();
    let pos = (from.lerp(w.pos + w.size * 0.5, e) - size * 0.5).round();
    if w.evil {
        malice::embers(list, white, ctx.view, t, 60, (t / 0.8).min(1.0));
    }
    list.rect(white, pos, size, if w.evil { [0.014, 0.001, 0.005, 0.97] } else { [0.008, 0.002, 0.02, 0.97] });
    // cadre qui tremble par tranches, comme une image mal captee
    for k in 0..(size.y / 6.0).ceil() as u32 {
        let y = pos.y + k as f32 * 6.0;
        let h = 6.0f32.min(pos.y + size.y - y);
        let r = hash(k ^ ((t * 11.0) as u32).wrapping_mul(977));
        let dx = if r < 0.06 && !sure && !w.joy { ((r / 0.06 - 0.5) * 7.0).round() } else { 0.0 };
        for x in [pos.x + dx, pos.x + size.x - 1.0 + dx] {
            list.rect(white, Vec2::new(x, y), Vec2::new(1.0, h), edge);
        }
        if dx != 0.0 {
            list.rect(white, Vec2::new(pos.x + dx, y), Vec2::new(size.x, 1.0), if w.evil { [0.6, 0.02, 0.06, 0.25] } else { [0.35, 0.2, 0.6, 0.25] });
        }
    }
    for y in [pos.y, pos.y + size.y - 1.0] {
        list.rect(white, Vec2::new(pos.x, y), Vec2::new(size.x, 1.0), edge);
    }
    if e < 0.999 {
        return;
    }
    list.probe_panel(pos, size, "fenetre du prestige");
    frame_rect(list, white, pos + Vec2::splat(3.0), size - Vec2::splat(6.0), if sure || w.evil { rgb(110, 24, 30) } else if w.joy { rgb(130, 92, 24) } else { rgb(74, 52, 120) });
    if sure {
        let beat = 0.75 + 0.25 * (t * 5.0).sin();
        let c = Vec2::new(pos.x + size.x * 0.5, pos.y + 11.0);
        text(list, main, &w.warn, c, 1.0, with_alpha(RED, beat), Align::Center);
        let x = pos.x + 16.0;
        for (i, l) in w.facts.iter().enumerate() {
            text(list, main, l, Vec2::new(x, pos.y + 31.0 + i as f32 * LINE_H), 1.0, SOFT, Align::Left);
        }
        draw_answers(list, ctx, white, w, sel, ((t - OPEN) / THINK).clamp(0.0, 1.0).powi(3));
        return;
    }
    // la Triforce qui respire, en tete de la fenetre
    let tc = Vec2::new(pos.x + size.x * 0.5, pos.y + 24.0);
    prestige_triforce(list, ctx, tc, &Tri { n: 5, lit: lit_of(lit), breath: Some(t), evil: w.evil, ..Default::default() });
    let x = w.pos.x + 16.0;
    let mut y = w.pos.y + 42.0;
    for l in crate::fairy_tip::reveal(&w.voice, w.said(t)) {
        text(list, main, &l, Vec2::new(x, y), 1.0, WHITE, Align::Left);
        y += LINE_H;
    }
    let a = ((t - w.ready()) / 0.3).clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    y += 5.0;
    for l in &w.facts {
        text(list, main, l, Vec2::new(x, y), 1.0, with_alpha(SOFT, a), Align::Left);
        y += LINE_H;
    }
    draw_answers(list, ctx, white, w, sel, a);
}

fn draw_answers(list: &mut DrawList, ctx: &Ctx, white: &Frame, w: &Window, sel: usize, a: f32) {
    let main = ctx.atlas.font("main");
    for (k, answer) in w.answers.iter().enumerate() {
        let (p, s) = w.answer(k);
        let c = with_alpha(if k == sel { GOLD } else { [0.7, 0.7, 0.8, 1.0] }, a);
        if k == sel {
            crate::fairy_tip::arrow_right(list, white, Vec2::new(p.x + 2.0, p.y + 4.0), c);
        }
        text(list, main, answer, Vec2::new(p.x + 14.0, crate::hud::mid_y(main, p.y, s.y, 1.0)), 1.0, c, Align::Left);
    }
}

/// Triangles allumes (haut, gauche, droite) pour `level` prestiges : en bas a gauche, en bas a droite, puis en haut.
pub fn lit_of(level: u32) -> [f32; 3] {
    [3, 1, 2].map(|k| if level >= k { 1.0 } else { 0.0 })
}

// ---------------------------------------------------------------------------------------------
// Remise a zero du temps

/// Ce qui s'en va pendant la scene (`Game::prestige_fx`).
#[derive(Default)]
pub struct Lost {
    /// Prestige atteint (1 a 4).
    pub level: u32,
    pub rupees: u64,
    pub stages: u32,
    /// Trophees : gardes, le texte le dit pendant que le reste s'en va.
    pub trophies: usize,
    pub heroes: Vec<AnimId>,
    /// Ou la Triforce se trouvait dans le menu.
    pub from: Vec2,
}

/// La Triforce quitte le menu et s'emballe, eblouit, puis le temps repart en arriere jusqu'au noir.
const FLASH: f32 = 3.0;
pub const REWIND: f32 = 3.5;
const REWIND_END: f32 = 9.0;
/// Dans le noir, la lumiere des etoiles se rassemble dans le triangle qui s'allume (la musique part avec elle).
pub const MUSIC: f32 = 9.7;
const LIGHT: f32 = 11.2;
/// Troisieme prestige : la Triforce est entiere, le noir s'ouvre sur le lac ensoleille.
pub const PARTY: f32 = LIGHT + 3.0;

/// La Triforce est-elle entiere (tout se remet en ordre) ?
pub fn party(level: u32, t: f32) -> bool {
    level >= 3 && t >= PARTY
}

/// Un appui ferme la scene a partir de cet instant ; elle se ferme seule a la fin de sa musique (`end`).
pub fn ready(level: u32) -> f32 {
    if level >= 3 { PARTY + 4.5 } else { LIGHT + 2.2 }
}

pub fn end(level: u32) -> f32 {
    if level >= 3 { PARTY + 11.8 } else { MUSIC + 13.4 }
}

/// Fusees de la fete : une toutes les `ROCKETS` secondes.
const ROCKETS: f32 = 0.42;

/// Sons entre deux instants : (son, volume, hauteur).
pub fn sounds(level: u32, t0: f32, t1: f32) -> impl Iterator<Item = (&'static str, f32, f32)> {
    let last = level == 3;
    let evil = level > 3;
    let rockets = (0..24u32).map(|n| (PARTY + 0.8 + n as f32 * ROCKETS, "explosion", 0.26 / (1.0 + n as f32 * 0.08), 1.1 + hash(n + 5) * 0.5));
    let party = [
        (LIGHT + 0.5, "roll_energy", 0.8, 1.2),
        (LIGHT + 1.1, "roll_energy", 0.9, 1.45),
        (LIGHT + 1.7, "roll_energy", 1.0, 1.7),
        (PARTY - 0.1, "evo_merge", 1.0, 1.2),
        (PARTY + 0.4, "arrive_burst", 0.7, 1.2),
        (PARTY + 1.2, "arrive_twinkle", 0.7, 1.1),
        (PARTY + 1.9, "arrive_twinkle", 0.6, 1.3),
        (PARTY + 2.6, "arrive_twinkle", 0.6, 1.5),
    ];
    // Triforce rouge : tonnerre et grondements, comme un coeur qui bat de plus en plus lentement
    let gloom = [
        (LIGHT + 0.05, "roll_thunder", 1.0, 0.7),
        (LIGHT + 0.9, "roll_rumble", 0.9, 0.7),
        (LIGHT + 1.7, "roll_energy", 0.8, 0.55),
        (LIGHT + 2.2, "roll_energy", 0.9, 0.45),
        (PARTY - 0.1, "roll_thunder", 1.0, 0.55),
        (PARTY + 1.4, "roll_rumble", 0.7, 0.5),
        (PARTY + 3.4, "storm_thunder", 0.8, 0.8),
        (PARTY + 5.2, "roll_rumble", 0.6, 0.45),
        (PARTY + 8.0, "storm_thunder", 0.6, 0.7),
    ];
    [
        (0.0, "roll_charge", 0.9, 0.8),
        (0.5, "roll_rumble", 0.7, 0.8),
        (1.1, "roll_energy", 0.7, 0.8),
        (1.5, "roll_energy", 0.8, 0.95),
        (1.7, "roll_rumble", 0.9, 1.0),
        (1.9, "roll_energy", 0.8, 1.1),
        (2.2, "roll_energy", 0.9, 1.25),
        (2.45, "roll_energy", 0.9, 1.4),
        (2.7, "roll_energy", 1.0, 1.55),
        (FLASH, "evo_merge", 1.0, 1.0),
        (FLASH, "roll_thunder", 0.7, 1.0),
        (REWIND_END - 0.35, "arrive_burst", 0.8, 0.8),
        (MUSIC + 0.4, "arrive_twinkle", 0.5, 0.8),
        (MUSIC + 0.8, "arrive_twinkle", 0.6, 1.0),
        (MUSIC + 1.15, "arrive_twinkle", 0.7, 1.25),
        (LIGHT, "evolution", 1.0, 1.0),
        (LIGHT + 0.7, "arrive_twinkle", 0.7, 1.0),
        (LIGHT + 1.2, "arrive_twinkle", 0.6, 1.2),
    ]
    .into_iter()
    // les tintements clairs du triangle qui s'allume, trois fois plus graves et sourds
    .map(move |s| if evil && s.0 > MUSIC { (s.0, s.1, s.2 * 0.7, s.3 * 0.4) } else { s })
    .chain(party.into_iter().chain(rockets).filter(move |_| last))
    .chain(gloom.into_iter().filter(move |_| evil))
    .filter(move |s| t0 <= s.0 && s.0 < t1)
    .map(|s| (s.1, s.2, s.3))
}

/// Temps du decor pendant la scene : normal jusqu'a l'eblouissement, puis il recule de plus en plus vite.
/// Rend (temps du decor, temps de l'introduction du logo).
pub fn clock(t: f32) -> (f32, f32) {
    if t < REWIND {
        return (40.0 + t, crate::title::DONE);
    }
    let u = ((t - REWIND) / (REWIND_END - REWIND)).clamp(0.0, 1.0);
    (40.0 - 40.0 * u * u, crate::title::DONE * (1.0 - u * 1.05).max(0.0))
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Le decor est-il visible (sinon : noir) ?
pub fn backdrop(level: u32, t: f32) -> bool {
    t < REWIND_END || party(level, t)
}

/// Demi-base des triangles de la grande Triforce.
const N: i32 = 17;

/// Couleurs de la scene : lumiere, son coeur, et l'eblouissement (or et blanc ; rouges pour le Fleau).
fn tones(level: u32) -> (Color, Color, [f32; 3]) {
    if level > 3 { (GLOW, [1.0, 0.22, 0.14, 1.0], [0.55, 0.004, 0.02]) } else { (GOLD, WHITE, [1.0, 0.98, 0.86]) }
}

/// Lumiere qui tourne : toutes les couleurs, ou du sang.
fn hue(level: u32, x: f32) -> Color {
    if level > 3 { with_alpha(if x.rem_euclid(1.0) < 0.5 { GLOW } else { BLOOD }, 1.0) } else { crate::worldrec::rainbow(x) }
}

fn dazzle(list: &mut DrawList, white: &Frame, view: Vec2, level: u32, a: f32) {
    let c = tones(level).2;
    list.rect(white, Vec2::ZERO, view, [c[0], c[1], c[2], a]);
}

/// Par-dessus le decor du titre (`logo` : centre du logo). `name` : pseudo deja suivi de sa nouvelle Triforce.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, lost: &Lost, name: &str, logo: Vec2, t: f32) {
    let mid = Vec2::new((ctx.view.x * 0.5).round(), (ctx.view.y * 0.44).round());
    list.set(Space::Ui, Blend::Alpha);
    if t < REWIND {
        draw_awaken(list, ctx, white, lost, mid, t);
    } else if t < REWIND_END {
        draw_rewind(list, ctx, lang, white, lost, logo, t);
    } else if !party(lost.level, t) {
        draw_light(list, ctx, white, lost, mid, t);
    } else if lost.level > 3 {
        draw_gloom(list, ctx, white, lost, mid, t - PARTY);
    } else {
        draw_party(list, ctx, white, lost, mid, t - PARTY);
    }
    if t >= LIGHT {
        draw_words(list, ctx, lang, white, lost, name, mid, t);
    }
}

/// La Triforce quitte sa place et vient au centre ; elle tremble, aspire la lumiere, puis eblouit.
fn draw_awaken(list: &mut DrawList, ctx: &Ctx, white: &Frame, lost: &Lost, mid: Vec2, t: f32) {
    let view = ctx.view;
    let (hot, core, _) = tones(lost.level);
    let evil = lost.level > 3;
    let u = ease(t / 1.4);
    let heat = ((t - 0.6) / (FLASH - 0.6)).clamp(0.0, 1.0);
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.01, 0.35 + 0.5 * u]);
    let step = (t * 60.0) as u32;
    let shake = (Vec2::new(hash(step) - 0.5, hash(step + 9999) - 0.5) * 7.0 * heat * heat).round();
    let c = lost.from.lerp(mid, u) + shake;
    comets(list, ctx, c, view.x * 0.55, t, 40 + (110.0 * heat) as u32, heat, |k| if k % 4 == 0 { core } else { hot });
    if lost.level >= 3 {
        // la derniere fois, toutes les couleurs sont de la fete
        comets(list, ctx, c, view.x * 0.6, t + 40.0, 80, heat, |k| hue(lost.level, k as f32 * 0.137 + t * 0.4));
    }
    let tri = Tri { n: N, k: 0.6 + 0.4 * u + 0.12 * heat, lit: lit_of(lost.level - 1), breath: Some(t), glow: heat * 0.75, evil, ..Default::default() };
    prestige_triforce(list, ctx, c, &tri);
    let f = ((t - FLASH + 0.35) / 0.35).clamp(0.0, 1.0);
    dazzle(list, white, view, lost.level, f * f);
}

/// Le noir, puis la Triforce seule : la lumiere des etoiles s'y rassemble, un triangle devient d'or.
fn draw_light(list: &mut DrawList, ctx: &Ctx, white: &Frame, lost: &Lost, mid: Vec2, t: f32) {
    let view = ctx.view;
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 1.0]);
    let (hot, core, _) = tones(lost.level);
    let evil = lost.level > 3;
    let since = t - LIGHT;
    let on = (t - MUSIC).clamp(0.0, 1.0);
    for k in 0..70u32 {
        let p = Vec2::new(hash(k * 3) * view.x, hash(k * 3 + 1) * view.y).round();
        let a = on * (0.25 + 0.35 * (t * (0.8 + hash(k)) + k as f32).sin().max(0.0));
        list.rect(white, p, Vec2::splat(if k % 7 == 0 { 2.0 } else { 1.0 }), if evil { [0.8, 0.05, 0.08, a] } else { [0.6, 0.65, 1.0, a] });
    }
    let rows = (2 * N + 1) as f32;
    let new = [1, 2, 0][lost.level.clamp(1, 3) as usize - 1];
    // centre du triangle (voir `prestige_triforce` : un pixel de plus d'ecart quand le milieu tombe entre deux colonnes)
    let off = N as f32 + if mid.x.fract() == 0.0 { 1.0 } else { 0.0 };
    let target = if evil { mid } else { mid + [Vec2::new(0.0, -rows * 0.4), Vec2::new(-off, rows * 0.6), Vec2::new(off, rows * 0.6)][new] };
    if since > 0.0 {
        let u = (since / 0.5).min(1.0);
        if evil {
            malice::embers(list, white, view, since + 9.0, 90, u);
        } else {
            // le premier matin : l'aube monte derriere la Triforce, des oiseaux passent, deux fees viennent voir
            let dawn = ease(since / 2.4);
            list.set(Space::Ui, Blend::Add);
            let rows = 60;
            for k in 0..rows {
                let (y0, y1) = ((view.y * k as f32 / rows as f32).round(), (view.y * (k + 1) as f32 / rows as f32).round());
                let u = (k as f32 / rows as f32 + 0.25 * dawn - 0.25).max(0.0);
                let c = [0.015 * u + 0.62 * u.powi(5), 0.014 * u + 0.21 * u.powi(6), 0.085 * u + 0.05 * u.powi(3), dawn];
                list.rect(white, Vec2::new(0.0, y0), Vec2::new(view.x, y1 - y0), c);
            }
            list.set(Space::Ui, Blend::Alpha);
            birds(list, ctx, view.y * 0.16, view.y * 0.5, since - 0.8, 9, dawn);
            motes(list, ctx, Vec2::ZERO, view, since + 2.0, 90, 20.0, dawn, |k| if k % 3 == 0 { core } else { hot });
            if let Some(f) = ctx.atlas.find("fairy", "0") {
                for k in 0..2 {
                    let path = |t: f32| mid + Vec2::new((t * (0.8 + 0.23 * k as f32) + k as f32 * 2.4).sin() * (110.0 + 46.0 * k as f32), (t * (1.3 - 0.3 * k as f32) + k as f32).sin() * 34.0 - 8.0);
                    let far = Vec2::new(view.x * if k == 0 { -0.6 } else { 0.6 }, -60.0) * (1.0 - ease((since - 0.5) / 1.6));
                    for g in 1..16u32 {
                        let back = g as f32 * 0.05;
                        let q = path(since - back) + far + Vec2::new((hash(g + k as u32 * 30) - 0.5) * 7.0, back * 22.0);
                        spark(list, white, q, if g < 7 { 2.0 } else { 1.0 }, with_alpha(core, dawn * (1.0 - g as f32 / 16.0)));
                    }
                    let q = path(since) + far;
                    list.frame(ctx.atlas.frame(f, t + k as f32 * 0.1), q.round(), &Params::default().flip(path(since + 0.02).x > path(since).x).color(with_alpha(WHITE, dawn)));
                }
            }
        }
    }
    // des etoiles deviennent d'or, tournoient et plongent toutes dans le triangle endormi
    let gather = ((t - MUSIC - 0.2) / (LIGHT - MUSIC - 0.2)).clamp(0.0, 1.0);
    if since < 0.0 {
        list.set(Space::Ui, Blend::Add);
        for k in 0..90u32 {
            for g in 0..5 {
                let e = (gather * 1.6 - hash(k + 900) * 0.6 - g as f32 * 0.018).clamp(0.0, 1.0);
                if e <= 0.0 || e >= 1.0 {
                    continue;
                }
                let far = (1.0 - e * e) * view.x * (0.18 + 0.36 * hash(k + 990));
                let an = hash(k + 1080) * TAU + e * e * 2.6;
                let c = with_alpha(if k % 4 == 0 { core } else { hot }, (e * 5.0).min(1.0) * (1.0 - g as f32 * 0.19));
                list.rect(white, (target + Vec2::new(an.cos(), an.sin() * 0.8) * far).round(), Vec2::splat(if g == 0 { 3.0 } else { 2.0 }), c);
            }
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    // le nouveau triangle passe du gris a l'or ; au dernier, la Triforce entiere fait un tour sur elle-meme
    let mut lit = lit_of(lost.level - 1);
    let fill = if since < 0.0 { 0.45 * gather.powi(4) } else { 0.45 + 0.55 * ease(since / 0.45) };
    // Triforce rouge : l'or des trois triangles est ronge d'un coup
    let blood = if evil { fill } else { 0.0 };
    if !evil {
        lit[new] = fill;
    }
    let turn = if lost.level >= 3 { ease((since - 0.5) / 1.6) * TAU } else { 0.0 };
    let pop = if since > 0.0 { 0.16 * (1.0 - (since / 0.5).min(1.0)) } else { 0.0 };
    let mut glow = if since > 0.0 { (1.0 - since).max(0.0) } else { 0.0 };
    // Triforce entiere : elle s'emballe jusqu'a ouvrir le noir
    let swell = if lost.level >= 3 { ((t - PARTY + 1.4) / 1.4).clamp(0.0, 1.0) } else { 0.0 };
    if swell > 0.0 {
        glow = swell;
        comets(list, ctx, mid, view.x * 0.6, t, 170, swell, |k| hue(lost.level, k as f32 * 0.137 + t * 0.5));
    }
    let smoke = if evil { ease(since / 2.0) } else { 0.0 };
    if smoke > 0.0 {
        malice::swirl(list, white, mid, 1.0, 50.0, t, false, smoke);
    }
    prestige_triforce(list, ctx, mid, &Tri { n: N, k: 1.0 + pop + 0.25 * swell, lit, breath: (since < 0.0).then_some(t), glow, turn, alpha: on, blood, evil });
    if smoke > 0.0 {
        malice::swirl(list, white, mid, 1.0, 50.0, t, true, smoke);
    }
    if since > 0.0 {
        list.set(Space::Ui, Blend::Add);
        // eclats qui jaillissent du triangle, puis poussiere d'or
        for k in 0..64u32 {
            let v = since / (0.7 + hash(k) * 0.9);
            if v < 1.0 {
                let an = hash(k + 40) * TAU;
                let d = Vec2::new(an.cos(), an.sin()) * (1.0 - (1.0 - v).powi(3)) * (40.0 + 130.0 * hash(k + 80));
                spark(list, white, target + d + Vec2::new(0.0, 26.0 * v * v), 3.0, with_alpha(if k % 3 == 0 { core } else { hot }, 1.0 - v));
            }
        }
        for k in 0..36u32 {
            let ph = (t * 0.16 + hash(k + 500)).fract();
            let x = hash(k + 700) * view.x + (t + k as f32).sin() * 5.0;
            let a = (ph * std::f32::consts::PI).sin() * 0.7 * (since / 1.5).min(1.0);
            list.rect(white, Vec2::new(x, ph * view.y).round(), Vec2::splat(if k % 3 == 0 { 2.0 } else { 1.0 }), with_alpha(hot, a));
        }
        // onde de lumiere
        let v = since / 0.8;
        if v < 1.0 {
            for s in 0..72 {
                let an = s as f32 / 72.0 * TAU;
                spark(list, white, target + Vec2::new(an.cos(), an.sin()) * v * view.x * 0.55, 3.0, with_alpha(core, 1.0 - v));
            }
        }
        let c = if evil { [0.6, 0.01, 0.03] } else { [1.0, 0.95, 0.75] };
        list.rect(white, Vec2::ZERO, view, [c[0], c[1], c[2], 0.8 * (1.0 - since / 0.45).max(0.0)]);
        list.set(Space::Ui, Blend::Alpha);
        dazzle(list, white, view, lost.level, swell.powi(6));
    }
}

/// Le noir s'ouvre en cercle.
fn open(list: &mut DrawList, white: &Frame, view: Vec2, mid: Vec2, level: u32, v: f32) {
    let r = ease(v / 1.1) * view.length() * 0.62;
    if v < 1.1 {
        for y in (0..view.y as i32).step_by(2) {
            let half = (r * r - (y as f32 - mid.y).powi(2)).max(0.0).sqrt().round();
            list.rect(white, Vec2::new(0.0, y as f32), Vec2::new((mid.x - half).max(0.0), 2.0), [0.0, 0.0, 0.0, 1.0]);
            let x = (mid.x + half).min(view.x);
            list.rect(white, Vec2::new(x, y as f32), Vec2::new(view.x - x, 2.0), [0.0, 0.0, 0.0, 1.0]);
        }
        for s in 0..90 {
            spark(list, white, mid + Vec2::from_angle(s as f32 / 90.0 * TAU) * r, 3.0, hue(level, s as f32 / 90.0 + v));
        }
    }
}

/// Triforce rouge, `v` s apres l'ouverture : le meme lac, sous la lune de sang ; la fumee du Fleau s'enroule autour de la
/// Triforce, les braises montent. Les heros reprennent leur place en rang, mais eteints et immobiles ; la matiere noire
/// les gagne, ils ne sont plus que des ombres.
fn draw_gloom(list: &mut DrawList, ctx: &Ctx, white: &Frame, lost: &Lost, mid: Vec2, v: f32) {
    let view = ctx.view;
    let at = Vec2::new(view.x * 0.5, mid.y - 6.0).round();
    malice::moon(list, white, at, (view.y * 0.27).round(), 2.0, ease(v / 1.6));
    // les heros, du milieu vers les bords : ils reviennent lentement
    let cols = ((view.x - 16.0) / 24.0) as usize;
    let n = lost.heroes.len().min(cols);
    let fade = ease((v - 3.2) / 3.5);
    for (i, &h) in lost.heroes.iter().take(n).enumerate() {
        let go = ((v - 0.6 - i as f32 * 0.07) / 1.6).clamp(0.0, 1.0);
        if go <= 0.0 {
            continue;
        }
        let out = (i as f32 / 2.0).ceil() * if i % 2 == 1 { 1.0 } else { -1.0 };
        let x = view.x * 0.5 + (out + if n.is_multiple_of(2) { -0.5 } else { 0.0 }) * 24.0;
        let p = Vec2::new(x, view.y - 27.0 + 6.0 * fade).round();
        let pale = [0.62, 0.40, 0.44, ease(go)];
        list.frame(ctx.atlas.frame(h, 0.0), p, &Params::default().color(pale).flash([0.03, 0.001, 0.006], 0.92 * fade));
    }
    malice::ooze(list, white, view, v, 26.0 * ease(v / 5.0));
    malice::swirl(list, white, mid, 1.0, 50.0, v + PARTY, false, 1.0);
    let k = 1.0 + 0.25 * (1.0 - v / 0.5).max(0.0);
    let tri = Tri { n: N, k, lit: [1.0; 3], glow: (1.0 - v / 0.8).max(0.0), breath: Some(v), blood: 1.0, evil: true, ..Default::default() };
    prestige_triforce(list, ctx, mid, &tri);
    malice::swirl(list, white, mid, 1.0, 50.0, v + PARTY, true, 1.0);
    malice::embers(list, white, view, v + 20.0, 150, (v / 1.5).min(1.0));
    open(list, white, view, mid, lost.level, v);
    dazzle(list, white, view, lost.level, (1.0 - v / 0.45).clamp(0.0, 1.0));
}

/// Troisieme prestige, `v` s apres l'ouverture : le noir s'ecarte sur le lac (soleil et arc-en-ciel : `TitleVis::sun`), les
/// heros ressortent de la Triforce, reprennent leur place en rang et sautent de joie, sous les fusees et les papillotes.
fn draw_party(list: &mut DrawList, ctx: &Ctx, white: &Frame, lost: &Lost, mid: Vec2, v: f32) {
    let view = ctx.view;
    open(list, white, view, mid, lost.level, v);
    crate::worldrec::magic(list, &ctx.atlas, view, v, false);
    for n in 0..24u32 {
        let age = v - 0.8 - n as f32 * ROCKETS;
        if (0.0..crate::worldrec::ROCKET).contains(&age) {
            let side = if n % 2 == 0 { 0.05 + hash(n * 7) * 0.25 } else { 0.70 + hash(n * 7) * 0.25 };
            let c = Vec2::new(side * view.x, (0.12 + 0.35 * hash(n * 7 + 1)) * view.y);
            crate::worldrec::rocket(list, white, c, n, age, crate::worldrec::rainbow(hash(n * 7 + 2)));
        }
    }
    crate::worldrec::confetti(list, white, view, v, 70, |k| crate::worldrec::rainbow(k as f32 * 0.137));
    let rise = (v / 0.6).min(1.0);
    motes(list, ctx, mid - Vec2::new(120.0, 66.0), Vec2::new(240.0, 130.0), v + 2.0, 60, 18.0, rise, |k| if k % 3 == 0 { WHITE } else { GOLD });
    let k = 1.0 + 0.25 * (1.0 - v / 0.5).max(0.0) + 0.04 * (v * 5.0).sin();
    prestige_triforce(list, ctx, mid, &Tri { n: N, k, lit: [1.0; 3], glow: (1.0 - v / 0.8).max(0.0), ..Default::default() });
    // les heros : du milieu vers les bords, en un ou deux rangs
    let rows = if view.y < 340.0 { 1 } else { 2 };
    let cols = ((view.x - 16.0) / 24.0) as usize;
    let n = lost.heroes.len().min(cols * rows);
    for row in (0..rows).rev() {
        let here = (n + rows - 1 - row) / rows;
        for i in 0..here {
            let k = i * rows + row;
            let go = ((v - 0.5 - k as f32 * 0.045) / 0.9).clamp(0.0, 1.0);
            if go <= 0.0 {
                continue;
            }
            let out = (i as f32 / 2.0).ceil() * if i % 2 == 1 { 1.0 } else { -1.0 };
            let x = view.x * 0.5 + (out + if here.is_multiple_of(2) { -0.5 } else { 0.0 } + 0.5 * row as f32) * 24.0;
            let spot = Vec2::new(x, view.y - 28.0 - 22.0 * row as f32);
            let e = 1.0 - (1.0 - go).powi(3);
            let an = k as f32 * 2.4 + (1.0 - e) * 5.0;
            let arc = Vec2::new(an.cos(), an.sin()) * (e * std::f32::consts::PI).sin() * 60.0;
            // ola : le saut passe d'un bout a l'autre du rang
            let hop = if go >= 1.0 { ((v * 5.0 - x * 0.03).sin().max(0.0) * 9.0).round() } else { 0.0 };
            let p = mid.lerp(spot, e) + arc - Vec2::new(0.0, hop);
            list.frame(ctx.atlas.frame(lost.heroes[k], v), p.round(), &Params::default().scale(Vec2::splat(0.4 + 0.6 * e)));
        }
    }
    // sortie de l'eblouissement
    list.rect(white, Vec2::ZERO, view, [1.0, 0.98, 0.86, (1.0 - v / 0.45).clamp(0.0, 1.0)]);
}

/// Titre, pseudo et sa nouvelle Triforce, un mot de la fin ; puis le fondu au noir. Troisieme prestige : pendant la fete.
#[allow(clippy::too_many_arguments)]
fn draw_words(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, lost: &Lost, name: &str, mid: Vec2, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let last = lost.level >= 3;
    let since = t - if last { PARTY } else { LIGHT };
    let rows = (2 * N + 1) as f32;
    list.set(Space::Ui, Blend::Alpha);
    if last {
        list.probe_layer();
    }
    // titre, pseudo et sa Triforce, un mot de la fin
    let evil = lost.level > 3;
    let a = ((since - 0.7) / 0.5).clamp(0.0, 1.0);
    if a > 0.0 {
        // le quatrieme ne dit pas son numero
        let title = if evil { lang.get("prestige.done.dark").to_string() } else { lang.get("prestige.done").replace("{n}", &lost.level.to_string()) };
        let ts = crate::hud::title_scale(main, &title, view.x, 3.0);
        if evil {
            let beat = 0.8 + 0.2 * (since * 2.2).sin();
            text(list, main, &title, Vec2::new(mid.x, 12.0), ts, [0.85 * beat, 0.02, 0.035, a], Align::Center);
        } else if last {
            crate::worldrec::rainbow_text(list, main, &title, Vec2::new(mid.x, 12.0), ts, since, a);
        } else {
            text(list, main, &title, Vec2::new(mid.x, 12.0), ts, with_alpha(GOLD, a), Align::Center);
        }
        let y = (mid.y + rows + 14.0).min(view.y - 92.0).round();
        let ns = if main.measure(name) as f32 * 2.0 < view.x - 16.0 { 2.0 } else { 1.0 };
        text(list, main, name, Vec2::new(mid.x, y), ns, with_alpha(WHITE, a), Align::Center);
        let b = ((since - 1.4) / 0.5).clamp(0.0, 1.0);
        // lignes de longueurs voisines : jamais un mot seul sur la derniere
        let done = lang.get(&format!("prestige.done.{}", lost.level));
        let max = (view.x - 32.0).min(440.0);
        let rows = wrap(main, done, max, 1.0).len();
        let w = (0..20).map(|k| max - 10.0 * k as f32).take_while(|&w| wrap(main, done, w, 1.0).len() == rows).last().unwrap_or(max);
        for (i, l) in wrap(main, done, w, 1.0).iter().enumerate() {
            text(list, main, l, Vec2::new(mid.x, y + 32.0 + i as f32 * LINE_H), 1.0, with_alpha(if last { WHITE } else { SOFT }, b), Align::Center);
        }
    }
    if t >= ready(lost.level) && (t * 2.0).fract() < 0.7 {
        text(list, main, lang.get("ui.continue"), Vec2::new(mid.x, view.y - 16.0), 1.0, SOFT, Align::Center);
    }
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, ((t - end(lost.level) + 0.8) / 0.8).clamp(0.0, 1.0)]);
}

/// Le temps qui recule, par-dessus le decor : cadran dont les aiguilles tournent a l'envers, heros et rubis aspires.
fn draw_rewind(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &Frame, lost: &Lost, logo: Vec2, t: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let u = ((t - REWIND) / (REWIND_END - REWIND)).clamp(0.0, 1.0);
    let (hot, core, _) = tones(lost.level);
    let spin = -(u * u * 9.0 + u * 2.0) * TAU;
    // monde delave
    list.rect(white, Vec2::ZERO, view, if lost.level > 3 { [0.07, 0.002, 0.01, 0.55] } else { [0.03, 0.02, 0.09, 0.35] });
    list.set(Space::Ui, Blend::Add);
    let r0 = (view.y * 0.42).min(150.0);
    let show = (u * 6.0).min(1.0);
    for k in 0..60 {
        let an = k as f32 / 60.0 * TAU + spin * 0.06;
        let d = Vec2::new(an.cos(), an.sin());
        let (long, s) = if k % 5 == 0 { (12, 2.0) } else { (5, 1.0) };
        for j in 0..long {
            list.rect(white, (logo + d * (r0 - j as f32)).round(), Vec2::splat(s), with_alpha(hot, 0.7 * show));
        }
    }
    // deux aiguilles et leur trainee
    for (len, speed) in [(0.82, 1.0), (0.52, 1.0 / 12.0)] {
        for g in 0..6 {
            let an = spin * speed + g as f32 * 0.05 * (1.0 + u * 3.0) - TAU * 0.25;
            let d = Vec2::new(an.cos(), an.sin());
            for j in 3..(r0 * len / 2.0) as i32 {
                let c = with_alpha(if g == 0 { core } else { hot }, show * 0.6 / (1.0 + g as f32 * 1.6));
                list.rect(white, (logo + d * j as f32 * 2.0).round(), Vec2::splat(2.0), c);
            }
        }
    }
    // anneaux qui se resserrent
    for k in 0..4 {
        let ph = (u * 7.0 + k as f32 * 0.25).fract();
        let r = (1.0 - ph) * view.x * 0.6;
        for s in 0..64 {
            let an = s as f32 / 64.0 * TAU + spin * 0.1;
            list.rect(white, (logo + Vec2::new(an.cos(), an.sin()) * r).round(), Vec2::splat(2.0), if lost.level > 3 { [0.8, 0.03, 0.06, 0.5 * ph * show] } else { [0.45, 0.65, 1.0, 0.5 * ph * show] });
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    // les heros, l'un apres l'autre, en spirale jusqu'au coeur du logo, en marchant a reculons
    let count = lost.heroes.len().max(1) as f32;
    for (k, &h) in lost.heroes.iter().enumerate() {
        let v = (u * 1.9 - k as f32 / count * 0.85) / 0.8;
        if !(0.0..1.0).contains(&v) {
            continue;
        }
        let an = k as f32 * 2.4 - v * 5.0;
        let p = logo + Vec2::new(an.cos(), an.sin() * 0.75) * (1.0 - v * v) * view.x * 0.55;
        let s = if v < 0.55 { 1.0 } else { 1.0 - (v - 0.55) / 0.45 * 0.75 };
        let pale = [0.85, 0.9, 1.0, (v * 6.0).min(1.0) * (1.0 - v * 0.35)];
        list.frame(ctx.atlas.frame(h, 60.0 - t * 2.0), p.round(), &Params::default().scale(Vec2::splat(s)).color(pale).flip((v * 9.0) as i32 % 2 == 1));
    }
    // bandes de defilement, comme une image qu'on rembobine
    for k in 0..5u32 {
        let y = ((hash(k) + t * (0.7 + hash(k + 9))).fract() * view.y).round();
        list.rect(white, Vec2::new(0.0, y), Vec2::new(view.x, 1.0 + (k % 3) as f32), [0.7, 0.8, 1.0, 0.10 + 0.08 * show]);
    }
    // compteurs qui retombent a zero
    let left = 1.0 - ease(u * 1.15);
    let a = show * (1.0 - ((u - 0.9) / 0.1).clamp(0.0, 1.0));
    let y = view.y - 40.0;
    let line = lang.get("prestige.stages").replace("{n}", &((lost.stages as f32 * left).ceil() as u32).to_string());
    text(list, main, &line, Vec2::new((view.x * 0.5).round(), y), 1.0, with_alpha(WHITE, a), Align::Center);
    let s = crate::scores::fmt_score((lost.rupees as f64 * (left * left) as f64) as u64);
    let x = ((view.x - main.measure(&s) as f32 - 14.0) * 0.5).round();
    if let Some(r) = ctx.atlas.find("icon_rupees", "0") {
        list.frame(ctx.atlas.frame(r, 0.0), Vec2::new(x + 4.0, y + 24.0), &Params::default().color([1.0, 1.0, 1.0, a]));
    }
    text(list, main, &s, Vec2::new(x + 14.0, crate::hud::mid_y(main, y + 16.0, 16.0, 1.0)), 1.0, with_alpha(GOLD, a), Align::Left);
    // ce qui reste, lui, ne bouge pas
    let line = lang.get("prestige.stays").replace("{t}", &lost.trophies.to_string());
    let w = main.measure(&line) as f32 + 20.0;
    let p = Vec2::new(((view.x - w) * 0.5).round(), 10.0);
    list.rect(white, p, Vec2::new(w, 18.0), [0.0, 0.0, 0.02, 0.7 * a]);
    frame_rect(list, white, p, Vec2::new(w, 18.0), with_alpha(GOLD, 0.8 * a));
    text(list, main, &line, Vec2::new((view.x * 0.5).round(), crate::hud::mid_y(main, p.y, 18.0, 1.0)), 1.0, with_alpha(GOLD, a), Align::Center);
    // sortie de l'eblouissement, puis tout s'eteint
    dazzle(list, white, view, lost.level, (1.0 - (t - REWIND) / 0.7).clamp(0.0, 1.0));
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.0, ((u - 0.88) / 0.12).clamp(0.0, 1.0)]);
}

// ---------------------------------------------------------------------------------------------
// Demonstration de la fee

/// Pseudo tel qu'il serait au bout du chemin : le plus beau cadre et la Triforce entiere, au milieu de la place au-dessus
/// de la boite de la fee (`bottom`).
pub fn demo(list: &mut DrawList, ctx: &Ctx, white: &Frame, bottom: f32, name: &str, a: f32) {
    let view = ctx.view;
    let main = ctx.atlas.font("main");
    let shown = crate::shop::titled_name(8 | 3 << 4, name);
    // cadre dore : quelques pixels de chaque cote du pseudo, hors de la mesure
    let nw = main.measure(&shown) as f32 + 12.0;
    let s = if nw * 2.0 + 32.0 < view.x { 2.0 } else { 1.0 };
    let size = Vec2::new((nw * s + 40.0).max(180.0).min(view.x - 8.0), 34.0 + 18.0 * s).round();
    let pos = Vec2::new((view.x - size.x) * 0.5, ((bottom - size.y) * 0.5).max(4.0)).round();
    let c = pos + size * 0.5;
    let (pad, rt) = (Vec2::new(46.0, 26.0), ctx.real_time as f32);
    motes(list, ctx, pos - pad, size + pad * 2.0, rt, 60, 14.0, a, |k| if k % 3 == 0 { WHITE } else { GOLD });
    crate::flourish::sprinkle(list, ctx, "fx_twinkle", pos - pad, size + pad * 2.0, rt, 9, 1.0, a);
    list.set(Space::Ui, Blend::Alpha);
    list.rect(white, pos, size, [0.012, 0.01, 0.05, 0.95 * a]);
    frame_rect(list, white, pos, size, with_alpha(GOLD, a));
    frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), with_alpha(rgb(120, 84, 20), a));
    list.probe_panel(pos, size, "exemple de prestige");
    text(list, main, &shown, Vec2::new(c.x, crate::hud::mid_y(main, pos.y, size.y, s)), s, with_alpha(WHITE, a), Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangles_light_left_right_top() {
        assert_eq!([0, 1, 2, 3].map(lit_of), [[0.0; 3], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0; 3]]);
    }

    #[test]
    fn time_goes_back_to_the_start() {
        assert_eq!(clock(1.0).1, crate::title::DONE);
        let (mut last, mut logo) = clock(REWIND);
        for k in 1..100 {
            let (t, l) = clock(REWIND + k as f32 * (REWIND_END - REWIND) / 100.0);
            assert!(t < last && l <= logo);
            (last, logo) = (t, l);
        }
        assert_eq!(clock(REWIND_END).1, 0.0);
        // chaque son une seule fois, quel que soit le pas
        for level in 1..=4 {
            let n: usize = (0..3000).map(|k| sounds(level, k as f32 / 60.0, (k + 1) as f32 / 60.0).count()).sum();
            assert_eq!(n, sounds(level, 0.0, 99.0).count());
            assert!(sounds(level, end(level), 99.0).count() == 0 && ready(level) < end(level));
        }
        assert!(sounds(3, 0.0, 99.0).count() > sounds(2, 0.0, 99.0).count());
    }
}
