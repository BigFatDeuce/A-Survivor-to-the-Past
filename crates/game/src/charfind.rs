//! 1.5.1 : recherche de personnages : nom, bonus, arme de depart, favoris, debloques ; recherches gardees (presets).
use crate::hud::{frame_rect, mid_y, tag, text, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::meta::{stat_good, Meta};
use crate::profile::Profile;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use serde::{Deserialize, Serialize};
use sim::defs::{CharacterDef, Content, Stat};

const SOFT: Color = rgb(210, 210, 236);
const DIMMED: Color = rgb(120, 116, 140);
const GREEN: Color = rgb(120, 232, 130);

/// Bonus proposes, dans l'ordre de la fenetre, et leur nom.
pub const STATS: [(Stat, &str); 13] = [
    (Stat::Might, "stat.might"),
    (Stat::Cooldown, "stat.cooldown"),
    (Stat::Area, "stat.area"),
    (Stat::Duration, "stat.duration"),
    (Stat::Speed, "stat.speed"),
    (Stat::MaxHp, "stat.max_hp"),
    (Stat::Armor, "stat.armor"),
    (Stat::Regen, "stat.regen"),
    (Stat::MoveSpeed, "stat.move_speed"),
    (Stat::DashCooldown, "stat.dash_cd"),
    (Stat::Luck, "stat.luck"),
    (Stat::Growth, "stat.growth"),
    (Stat::Magnet, "stat.magnet"),
];

/// Recherches gardees par joueur.
pub const PRESETS: usize = 5;

/// Criteres d'une recherche ; tout vide : aucune.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    pub text: String,
    /// Seulement les favoris ; seulement les debloques.
    pub fav: bool,
    pub open: bool,
    /// Tous ces bonus a la fois.
    pub stats: Vec<Stat>,
    /// Une de ces armes de depart.
    pub weapons: Vec<String>,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        *self == Filter::default()
    }

    /// Sans les bonus (ou les armes) : la grille sert a en donner (`hide` : `custom::STATS` ou `WEAPON`).
    pub fn without(mut self, hide: Option<usize>) -> Filter {
        match hide {
            Some(crate::custom::STATS) => self.stats.clear(),
            Some(crate::custom::WEAPON) => self.weapons.clear(),
            _ => {}
        }
        self
    }

    fn accepts(&self, content: &Content, lang: &Lang, p: &Profile, id: &str, def: &CharacterDef) -> bool {
        (!self.fav || p.fav_chars.contains(id))
            && (self.weapons.is_empty() || self.weapons.contains(&def.weapon))
            && self.stats.iter().all(|&s| bonus(def, s) > 0.0)
            && (!self.open || crate::chars::unlocked(content, def, p))
            && (self.text.is_empty() || crate::menus::hit(&format!("{} {id} {}", crate::chars::name(lang, id), lang.english(&format!("char.{id}.name"))), &self.text))
    }

    /// Personnages trouves, tels que le joueur les a modifies (`custom::worn`). Avec des bonus : les debloques d'abord, puis du plus fort au moins fort.
    pub fn find(&self, content: &Content, meta: &Meta, lang: &Lang, p: &Profile) -> Vec<String> {
        let worn = |id: &str| crate::custom::worn(content, meta, p, id, None);
        let mut ids = crate::chars::roster(content);
        ids.retain(|id| self.accepts(content, lang, p, id, &worn(id)));
        if !self.stats.is_empty() {
            // chaque bonus compte autant : rapporte au plus grand des personnages trouves
            let top: Vec<f32> = self.stats.iter().map(|&s| ids.iter().map(|id| bonus(&worn(id), s)).fold(0.001, f32::max)).collect();
            ids.sort_by_cached_key(|id| {
                let def = &worn(id);
                let score: f32 = self.stats.iter().zip(&top).map(|(&s, t)| bonus(def, s) / t).sum();
                (!crate::chars::unlocked(content, def, p), std::cmp::Reverse((score * 1000.0) as u32))
            });
        }
        ids
    }

    /// Criteres en une ligne.
    pub fn summary(&self, lang: &Lang) -> String {
        let mut v = Vec::new();
        if !self.text.is_empty() {
            v.push(self.text.clone());
        }
        if self.fav {
            v.push(lang.get("ui.find.fav").to_string());
        }
        if self.open {
            v.push(lang.get("ui.find.open").to_string());
        }
        v.extend(self.stats.iter().map(|&s| stat_name(lang, s).to_string()));
        v.extend(self.weapons.iter().map(|w| lang.get(&format!("weapon.{w}.name")).to_string()));
        v.join(", ")
    }
}

/// Bonus d'un personnage dans une statistique (0 : aucun, ou un malus).
fn bonus(def: &CharacterDef, s: Stat) -> f32 {
    def.stats.iter().filter(|&&(k, v)| k == s && stat_good(s, v)).map(|x| x.1.abs()).sum()
}

pub fn stat_name(lang: &Lang, s: Stat) -> &str {
    lang.get(STATS.iter().find(|x| x.0 == s).map_or("stat.might", |x| x.1))
}

/// Armes de depart portees par au moins un personnage (celles que le joueur a donnees comprises), dans l'ordre des armes du jeu.
pub fn weapons(content: &Content, p: &Profile) -> Vec<String> {
    let given = p.char_weapons.values().filter(|w| p.start_weapons.contains(*w));
    let ids: std::collections::BTreeSet<u16> = content.characters.values().map(|d| &d.weapon).chain(given).filter_map(|w| content.weapon_index(w)).collect();
    ids.into_iter().map(|i| content.weapon_ids[i as usize].clone()).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Name,
    Fav,
    Open,
    Stat(usize),
    Weapon(usize),
    Preset(usize),
    Back,
    Clear,
    Show,
}

pub struct Layout {
    pub items: Vec<(Item, Vec2, Vec2)>,
    /// Hauteur des titres : bonus, armes, presets.
    pub heads: [f32; 3],
    /// Personnages trouves.
    pub strip: (Vec2, Vec2),
}

const M: f32 = 14.0;
/// Titre d'une partie absente.
pub const NO_HEAD: f32 = -1.0;
const GAP: f32 = 4.0;
/// Croix d'un preset (effacer), au bout de sa case.
const CROSS: f32 = 18.0;

/// Cases cote a cote, de largeur donnee.
pub fn inside_row(items: &mut Vec<(Item, Vec2, Vec2)>, list: &[(Item, f32)], mut x: f32, y: f32, h: f32) {
    for &(it, iw) in list {
        items.push((it, Vec2::new(x.round(), y), Vec2::new((x + iw).round() - x.round(), h)));
        x += iw + GAP;
    }
}

/// Cases des bonus sur `w` px : colonnes et largeur ; le moins de lignes possible, remplies au mieux.
pub fn stat_cells(font: &assetkit::meta::Font, lang: &Lang, w: f32) -> (usize, f32) {
    let widest = STATS.iter().map(|s| font.measure(lang.get(s.1))).max().unwrap_or(0) as f32 + 10.0;
    let cols = (((w + GAP) / (widest + GAP)) as usize).clamp(4, 7);
    let cols = STATS.len().div_ceil(STATS.len().div_ceil(cols));
    (cols, (w - GAP * (cols - 1) as f32) / cols as f32)
}

/// Fond et cadre d'une case ; rend la couleur de son texte.
pub fn cell(list: &mut DrawList, ctx: &Ctx, p: Vec2, s: Vec2, on: bool, hot: bool, dead: bool) -> Color {
    let white = &ctx.atlas.white;
    list.rect(white, p, s, with_alpha(BACK, if hot || on { 0.95 } else { 0.75 }));
    if on {
        list.rect(white, p, s, with_alpha(GREEN, 0.18));
        frame_rect(list, white, p, s, with_alpha(GREEN, 0.95));
    } else if !hot {
        frame_rect(list, white, p, s, with_alpha(SOFT, 0.18));
    }
    if hot {
        crate::hub::focus_frame(list, ctx, p, s);
    }
    list.probe_panel(p, s, "case de recherche");
    if dead {
        DIMMED
    } else if on {
        GREEN
    } else if hot {
        GOLD
    } else {
        SOFT
    }
}

/// `hide` : partie absente (voir `Filter::without`).
pub fn layout(font: &assetkit::meta::Font, lang: &Lang, view: Vec2, weapons: usize, hide: Option<usize>) -> Layout {
    let (stats_on, arms_on) = (hide != Some(crate::custom::STATS), hide != Some(crate::custom::WEAPON));
    let w = (view.x - 2.0 * M).min(700.0);
    let x0 = ((view.x - w) * 0.5).round();
    let mut items = Vec::new();
    let mut row = |list: &[(Item, f32)], x: f32, y: f32, h: f32| inside_row(&mut items, list, x, y, h);
    let mut y = 36.0;
    // favoris et debloques : selon leur texte (coche ou etoile comprise) ; le nom prend le reste
    let tw = |k: &str| font.measure(lang.get(k)) as f32 + 30.0;
    let (fw, ow) = (tw("ui.find.fav"), tw("ui.find.open"));
    row(&[(Item::Name, w - fw - ow - 2.0 * GAP), (Item::Fav, fw), (Item::Open, ow)], x0, y, 20.0);
    y += 22.0;
    let head1 = if stats_on { y } else { NO_HEAD };
    y += if stats_on { 16.0 } else { 0.0 };
    let (cols, cw) = stat_cells(font, lang, w);
    let all: Vec<_> = (0..if stats_on { STATS.len() } else { 0 }).map(|k| (Item::Stat(k), cw)).collect();
    for r in all.chunks(cols) {
        row(r, x0, y, 18.0);
        y += 18.0 + 3.0;
    }
    let head2 = if arms_on { y } else { NO_HEAD };
    y += if arms_on { 16.0 } else { 0.0 };
    let cols = weapons.div_ceil(weapons.div_ceil(((w + GAP) / (24.0 + GAP)) as usize).max(1)).max(1);
    let cw = (w - GAP * (cols - 1) as f32) / cols as f32;
    let all: Vec<_> = (0..if arms_on { weapons } else { 0 }).map(|k| (Item::Weapon(k), cw)).collect();
    for r in all.chunks(cols) {
        row(r, x0, y, 24.0);
        y += 24.0 + GAP;
    }
    y -= if arms_on { 1.0 } else { 0.0 };
    let head3 = y;
    y += 16.0;
    let pw = (w - GAP * (PRESETS - 1) as f32) / PRESETS as f32;
    row(&(0..PRESETS).map(|k| (Item::Preset(k), pw)).collect::<Vec<_>>(), x0, y, 20.0);
    y += 20.0 + 6.0;
    let by = view.y - 27.0;
    let bw = (w - 2.0 * GAP) / 3.0;
    row(&[(Item::Back, bw), (Item::Clear, bw), (Item::Show, bw)], x0, by, 20.0);
    Layout { items, heads: [head1, head2, head3], strip: (Vec2::new(x0, y), Vec2::new(w, by - 6.0 - y)) }
}

pub enum Act {
    None,
    Moved,
    Pick(Item),
    /// Efface un preset.
    Drop(usize),
}

fn inside(m: Vec2, p: Vec2, s: Vec2) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

/// Fleches : la case voisine la plus proche ; souris et doigt : la case touchee.
pub fn input(nav: &NavIn, l: &Layout, sel: &mut usize) -> Act {
    let before = *sel;
    *sel = (*sel).min(l.items.len() - 1);
    let mid = |k: usize| l.items[k].1.x + l.items[k].2.x * 0.5;
    if nav.left || nav.right {
        let y = l.items[*sel].1.y;
        let line: Vec<usize> = (0..l.items.len()).filter(|&k| l.items[k].1.y == y).collect();
        let at = line.iter().position(|k| k == sel).unwrap_or(0);
        *sel = line[crate::menus::row_nav(nav, at, line.len(), line.len())];
    }
    if nav.up || nav.down {
        // lignes de haut en bas (les cases sont rangees ainsi)
        let mut ys: Vec<f32> = l.items.iter().map(|i| i.1.y).collect();
        ys.dedup();
        let at = ys.iter().position(|&y| y == l.items[*sel].1.y).unwrap_or(0);
        let y = ys[(at + if nav.down { 1 } else { ys.len() - 1 }) % ys.len()];
        let x = mid(*sel);
        *sel = (0..l.items.len()).filter(|&k| l.items[k].1.y == y).min_by(|&a, &b| (mid(a) - x).abs().total_cmp(&(mid(b) - x).abs())).unwrap_or(*sel);
    }
    let at = |m: Vec2| l.items.iter().position(|&(_, p, s)| inside(m, p, s));
    if let Some(k) = nav.hover.and_then(at) {
        *sel = k;
    }
    if nav.click {
        if let Some(k) = at(nav.mouse) {
            *sel = k;
            let (it, p, s) = l.items[k];
            return match it {
                Item::Preset(n) if nav.mouse.x >= p.x + s.x - CROSS => Act::Drop(n),
                _ => Act::Pick(it),
            };
        }
    }
    let it = l.items[*sel].0;
    if nav.confirm {
        return Act::Pick(it);
    }
    if let (true, Item::Preset(n)) = (nav.skin, it) {
        return Act::Drop(n);
    }
    if *sel != before {
        Act::Moved
    } else {
        Act::None
    }
}

/// Etoile de 9 x 9 px (favori) : pleine et doree, ou son seul contour.
pub fn star(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, on: bool) {
    // lignes : (debut, largeur)
    let rows: [&[(f32, f32)]; 9] =
        [&[(4.0, 1.0)], &[(4.0, 1.0)], &[(3.0, 3.0)], &[(0.0, 9.0)], &[(1.0, 7.0)], &[(2.0, 5.0)], &[(2.0, 5.0)], &[(1.0, 3.0), (5.0, 3.0)], &[(1.0, 1.0), (7.0, 1.0)]];
    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        for (r, spans) in rows.iter().enumerate() {
            for &(x, w) in *spans {
                list.rect(white, at + Vec2::new(x, r as f32) + d, Vec2::new(w, 1.0), if on { rgb(70, 40, 8) } else { DIMMED });
            }
        }
    }
    for (r, spans) in rows.iter().enumerate() {
        for &(x, w) in *spans {
            let c = match (on, r) {
                (false, _) => rgb(24, 20, 40),
                (true, 0..=3) => rgb(255, 236, 130),
                (true, _) => rgb(248, 196, 56),
            };
            list.rect(white, at + Vec2::new(x, r as f32), Vec2::new(w, 1.0), c);
        }
    }
}

/// Fenetre de recherche : `f` : criteres choisis, `sel` : case sous le curseur.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, meta: &Meta, profile: &Profile, f: &Filter, sel: usize, t: f32, hide: Option<usize>) {
    let (view, atlas) = (ctx.view, &ctx.atlas);
    let (white, main) = (&atlas.white, atlas.font("main"));
    let clip = |s: &str, w: f32| crate::worldboard::clip(main, s, w);
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.7]);
    text(list, main, lang.get("ui.find.title"), Vec2::new(view.x * 0.5, 3.0), 2.0, WHITE, Align::Center);
    let arms = weapons(content, profile);
    let l = layout(main, lang, view, arms.len(), hide);
    let found = f.find(content, meta, lang, profile);
    let cur = l.items[sel.min(l.items.len() - 1)].0;
    let (x0, w) = (l.strip.0.x, l.strip.1.x);
    // titres : ce qui est choisi (ou, sur une arme ou un preset, ce qu'il y a sous le curseur)
    let weapon = |id: &String| lang.get(&format!("weapon.{id}.name")).to_string();
    let chosen = |v: Vec<String>| v.join(", ");
    let stats = chosen(f.stats.iter().map(|&s| tag(crate::card::stat_code(s), stat_name(lang, s))).collect());
    let arm = match cur {
        Item::Weapon(k) => weapon(&arms[k]),
        _ => chosen(f.weapons.iter().map(weapon).collect()),
    };
    let preset = |k: usize| profile.char_presets.get(k).filter(|p| !p.is_empty());
    let pad = ctx.input.last_device == engine::input::Device::Gamepad;
    let kept = match cur {
        Item::Preset(k) => match preset(k) {
            Some(p) => {
                let del = if ctx.input.last_device == engine::input::Device::Touch { String::new() } else { format!(" - {} : {}", if pad { "Y" } else { "R" }, lang.get("ui.find.drop")) };
                format!("{}{del}", clip(&p.summary(lang), w - 150.0 - main.measure(&del) as f32))
            }
            None => lang.get("ui.find.keep").to_string(),
        },
        _ => String::new(),
    };
    for (y, key, more) in [(l.heads[0], "ui.find.stats", stats), (l.heads[1], "ui.char_weapon", arm), (l.heads[2], "ui.find.presets", kept)] {
        if y == NO_HEAD {
            continue;
        }
        let lw = text(list, main, lang.get(key), Vec2::new(x0, y), 1.0, GOLD, Align::Left);
        // les codes de couleur ne se coupent pas : texte simple s'il est trop long
        let room = w - lw - 12.0;
        let more = if main.measure(&more) as f32 <= room { more } else { clip(&more.chars().filter(|c| !c.is_control()).collect::<String>(), room) };
        text(list, main, &more, Vec2::new(x0 + lw + 12.0, y), 1.0, SOFT, Align::Left);
    }
    for (k, &(it, p, s)) in l.items.iter().enumerate() {
        let hot = k == sel;
        let on = match it {
            Item::Name => !f.text.is_empty(),
            Item::Fav => f.fav,
            Item::Open => f.open,
            Item::Stat(k) => f.stats.contains(&STATS[k].0),
            Item::Weapon(k) => f.weapons.contains(&arms[k]),
            Item::Preset(k) => preset(k).is_some_and(|p| p == f),
            _ => false,
        };
        let dead = match it {
            Item::Clear => f.is_empty(),
            Item::Show => found.is_empty(),
            _ => false,
        };
        let c = cell(list, ctx, p, s, on, hot, dead);
        let ty = mid_y(main, p.y, s.y, 1.0);
        let center = Vec2::new((p.x + s.x * 0.5).round(), ty);
        match it {
            Item::Name => {
                let label = if f.text.is_empty() { lang.get("ui.find.name").to_string() } else { f.text.clone() };
                loupe(list, white, p + Vec2::new(7.0, 5.0), c);
                text(list, main, &clip(&label, s.x - 30.0), Vec2::new(p.x + 23.0, ty), 1.0, c, Align::Left);
            }
            Item::Fav => {
                star(list, white, p + Vec2::new(7.0, 5.0), f.fav);
                text(list, main, lang.get("ui.find.fav"), Vec2::new(p.x + 22.0, ty), 1.0, c, Align::Left);
            }
            Item::Open => {
                // case a cocher
                let b = p + Vec2::new(6.0, 5.0);
                frame_rect(list, white, b, Vec2::splat(10.0), c);
                if f.open {
                    list.rect(white, b + Vec2::splat(2.0), Vec2::splat(6.0), GREEN);
                }
                text(list, main, lang.get("ui.find.open"), Vec2::new(p.x + 22.0, ty), 1.0, c, Align::Left);
            }
            Item::Stat(k) => {
                // 1.5.2 : dans sa couleur (choisie : le cadre et le fond verts suffisent)
                let c = crate::hud::stat_col(crate::card::stat_code(STATS[k].0)).unwrap_or(c);
                text(list, main, &clip(lang.get(STATS[k].1), s.x - 6.0), center, 1.0, c, Align::Center);
            }
            Item::Weapon(k) => {
                let icon = content.weapon_index(&arms[k]).and_then(|i| atlas.find(&content.weapons[i as usize].icon, "0"));
                if let Some(a) = icon {
                    let faded = !f.weapons.is_empty() && !on && !hot;
                    list.frame(atlas.frame(a, 0.0), (p + s * 0.5).round(), &Params::default().color([1.0, 1.0, 1.0, if faded { 0.55 } else { 1.0 }]));
                }
            }
            Item::Preset(k) => {
                if let Some(v) = preset(k) {
                    text(list, main, &clip(&v.summary(lang), s.x - CROSS - 8.0), Vec2::new(p.x + 6.0, ty), 1.0, c, Align::Left);
                    // croix : effacer
                    let q = (p + Vec2::new(s.x - 12.0, s.y * 0.5 - 3.0)).round();
                    for j in 0..6 {
                        let j = j as f32;
                        list.rect(white, q + Vec2::new(j, j), Vec2::ONE, SOFT);
                        list.rect(white, q + Vec2::new(5.0 - j, j), Vec2::ONE, SOFT);
                    }
                } else {
                    text(list, main, "+", center, 1.0, if f.is_empty() && !hot { DIMMED } else { c }, Align::Center);
                }
            }
            Item::Back => {
                text(list, main, lang.get("ui.back"), center, 1.0, c, Align::Center);
            }
            Item::Clear => {
                text(list, main, lang.get("ui.find.clear"), center, 1.0, c, Align::Center);
            }
            Item::Show => {
                text(list, main, &format!("{} ({})", lang.get("ui.find.show"), found.len()), center, 1.0, c, Align::Center);
            }
        }
    }
    // apercu : les premiers personnages trouves
    let (sp, ss) = l.strip;
    list.rect(white, sp, ss, with_alpha(BACK, 0.75));
    frame_rect(list, white, sp, ss, with_alpha(GOLD, 0.35));
    if found.is_empty() {
        text(list, main, lang.get("ui.search_none"), Vec2::new((sp.x + ss.x * 0.5).round(), mid_y(main, sp.y, ss.y, 1.0)), 1.0, DIMMED, Align::Center);
        return;
    }
    let cell = Vec2::new(30.0, 38.0);
    let (cols, rows) = (((ss.x - 8.0) / cell.x) as usize, (((ss.y - 4.0) / cell.y) as usize).max(1));
    let room = cols * rows;
    let shown = if found.len() > room { room - 1 } else { found.len() };
    let left = (sp.x + (ss.x - cols as f32 * cell.x) * 0.5).round();
    let top = (sp.y + (ss.y - rows as f32 * cell.y) * 0.5).round();
    let foot = |k: usize| Vec2::new(left + ((k % cols) as f32 + 0.5) * cell.x, top + ((k / cols) as f32 + 1.0) * cell.y - 5.0);
    for (k, id) in found.iter().take(shown).enumerate() {
        let def = &content.characters[id];
        let Some(a) = atlas.find(&def.sprite, "walk_down") else { continue };
        let open = crate::chars::unlocked(content, def, profile);
        let fr = atlas.frame(a, if open { t } else { 0.0 });
        let mut prm = Params::default().scale(Vec2::splat(crate::chars::list_scale(crate::chars::tallest(atlas.anim(a)), cell.y - 5.0, 1.0)));
        if !open {
            prm = prm.flash([0.24, 0.22, 0.32], 1.0);
        }
        list.frame(fr, foot(k), &prm);
    }
    if shown < found.len() {
        let q = foot(shown);
        text(list, main, &format!("+{}", found.len() - shown), Vec2::new(q.x, q.y - 22.0), 1.0, SOFT, Align::Center);
    }
}

/// Petite loupe de 10 px (nom).
fn loupe(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, c: Color) {
    for (x, y, w, h) in [(2.0, 0.0, 3.0, 1.0), (2.0, 6.0, 3.0, 1.0), (0.0, 2.0, 1.0, 3.0), (6.0, 2.0, 1.0, 3.0), (1.0, 1.0, 1.0, 1.0), (5.0, 1.0, 1.0, 1.0), (1.0, 5.0, 1.0, 1.0)] {
        list.rect(white, at + Vec2::new(x, y), Vec2::new(w, h), c);
    }
    for j in 0..5 {
        list.rect(white, at + Vec2::splat(5.0 + j as f32), Vec2::new(if j == 0 { 1.0 } else { 2.0 }, 1.0), c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn content() -> Content {
        crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    #[test]
    fn filters_combine() {
        let c = content();
        let meta = Meta::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let lang = Lang::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), "de");
        let mut p = Profile::new();
        let find = |f: &Filter, p: &Profile| f.find(&c, &meta, &lang, p);
        assert_eq!(find(&Filter::default(), &p).len(), crate::chars::roster(&c).len(), "aucun critere : tout le monde");
        // deux bonus : chaque personnage a les deux, en avantage
        let two = Filter { stats: vec![Stat::Luck, Stat::Cooldown], ..Default::default() };
        let one = Filter { stats: vec![Stat::Luck], ..Default::default() };
        assert!(find(&two, &p).len() < find(&one, &p).len());
        for id in find(&two, &p) {
            let d = &c.characters[&id];
            assert!(d.stats.iter().any(|&(s, v)| s == Stat::Luck && v > 0.0) && d.stats.iter().any(|&(s, v)| s == Stat::Cooldown && v < 0.0), "{id}");
        }
        // une arme, puis deux : l'une ou l'autre
        let arms = weapons(&c, &p);
        assert!(arms.len() >= 15 && arms.iter().any(|w| w == "bow"));
        let bow = Filter { weapons: vec!["bow".into()], ..Default::default() };
        let both = Filter { weapons: vec!["bow".into(), "sword".into()], ..Default::default() };
        assert!(find(&bow, &p).iter().all(|id| c.characters[id].weapon == "bow"));
        assert!(find(&both, &p).len() > find(&bow, &p).len());
        // toutes les armes de depart ensemble : personne n'est oublie
        assert_eq!(find(&Filter { weapons: arms, ..Default::default() }, &p).len(), crate::chars::roster(&c).len());
        // favoris et debloques
        let fav = Filter { fav: true, ..Default::default() };
        assert!(find(&fav, &p).is_empty());
        p.fav_chars.insert("link".into());
        assert_eq!(find(&fav, &p), ["link"]);
        let open = find(&Filter { open: true, ..Default::default() }, &p);
        assert!(!open.is_empty() && open.iter().all(|id| crate::chars::unlocked(&c, &c.characters[id], &p)));
        // debloques en premier
        let l = find(&one, &p);
        let locked: Vec<bool> = l.iter().map(|id| !crate::chars::unlocked(&c, &c.characters[id], &p)).collect();
        assert!(locked.windows(2).all(|w| w[0] <= w[1]));
        // chaque statistique proposee est le bonus de quelqu'un
        for (s, k) in STATS {
            assert!(!find(&Filter { stats: vec![s], ..Default::default() }, &p).is_empty(), "{k}");
        }
    }

    /// Fleches : toutes les cases s'atteignent ; un clic choisit la bonne, la croix efface.
    #[test]
    fn every_box_is_reachable() {
        let lang = Lang::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), "de");
        let font = assetkit::meta::Font { space: 6, ..Default::default() };
        for (view, hide) in crate::uicheck::VIEWS.into_iter().flat_map(|v| [None, Some(crate::custom::STATS), Some(crate::custom::WEAPON)].map(|h| (v, h))) {
            let l = layout(&font, &lang, Vec2::new(view.0, view.1), 20, hide);
            let mut seen = std::collections::BTreeSet::from([0usize]);
            let mut todo = vec![0usize];
            while let Some(k) = todo.pop() {
                for d in 0..4 {
                    let mut sel = k;
                    input(&NavIn { up: d == 0, down: d == 1, left: d == 2, right: d == 3, ..NavIn::default() }, &l, &mut sel);
                    if seen.insert(sel) {
                        todo.push(sel);
                    }
                }
            }
            assert_eq!(seen.len(), l.items.len(), "{view:?}");
            for &(it, p, s) in &l.items {
                assert!(p.x >= 0.0 && p.y + s.y <= view.1 && p.x + s.x <= view.0, "{it:?} {view:?}");
                let nav = NavIn { click: true, mouse: p + Vec2::splat(3.0), ..NavIn::default() };
                assert!(matches!(input(&nav, &l, &mut 0), Act::Pick(k) if k == it));
            }
            let (_, p, s) = l.items.iter().copied().find(|i| i.0 == Item::Preset(2)).unwrap();
            let nav = NavIn { click: true, mouse: p + s - Vec2::splat(4.0), ..NavIn::default() };
            assert!(matches!(input(&nav, &l, &mut 0), Act::Drop(2)));
            assert!(l.strip.1.y >= 38.0, "apercu trop petit : {view:?} {}", l.strip.1.y);
        }
    }
}
