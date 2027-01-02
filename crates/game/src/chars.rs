//! Personnages : choix avant la partie, conditions de deblocage (d'apres le profil).
use crate::charfind::Filter;
use crate::custom;
use crate::hud::{frame_rect, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::{self, NavIn};
use crate::profile::Profile;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::{CharacterDef, Content, Stat, UnlockDef};

const SOFT: Color = rgb(210, 210, 236);
const DIMMED: Color = rgb(120, 116, 140);

/// Personnages proposes, dans l'ordre.
pub fn roster(content: &Content) -> Vec<String> {
    let mut v: Vec<(u32, &String)> = content.characters.iter().filter(|(_, c)| !c.hidden).map(|(id, c)| (c.order, id)).collect();
    v.sort();
    v.into_iter().map(|(_, id)| id.clone()).collect()
}

/// Univers (pages de l'ecran des personnages), dans l'ordre ; texte `group.<univers>`.
pub const GROUPS: [&str; 6] = ["zelda", "nintendo", "rpg", "games", "screen", "community"];

pub fn group_of(def: &CharacterDef) -> usize {
    GROUPS.iter().position(|g| *g == def.group).unwrap_or(0)
}

/// Page « Selection » (1.5.5), la premiere : recherches du jour, favoris, les plus joues. Les univers suivent (`1 + rang`).
pub const PICK_PAGE: usize = 0;
pub const PAGES: usize = 1 + GROUPS.len();
/// Personnages recherches chaque jour.
pub const WANTED_COUNT: usize = 8;
/// Les plus joues montres dans la Selection.
const MOST_COUNT: usize = 8;
/// Rubis en banque d'une partie jouee avec un personnage recherche (le score ne change pas).
pub const WANTED_BANK: f32 = 1.5;

/// Personnages d'un univers, tries par serie (la plus fournie d'abord), puis par nom ; les series d'un seul personnage et
/// ceux sans serie ensuite. Zelda : les Link, puis Hyrule. Avec le titre de chaque serie : rang du premier, cle du texte.
fn group_page(content: &Content, group: usize) -> (Vec<String>, Vec<(usize, String)>) {
    let ids: Vec<String> = roster(content).into_iter().filter(|id| group_of(&content.characters[id]) == group).collect();
    let mut size = std::collections::BTreeMap::<&str, usize>::new();
    for id in &ids {
        *size.entry(&content.characters[id].series).or_default() += 1;
    }
    let mut v: Vec<_> = ids
        .iter()
        .map(|id| {
            let c = &content.characters[id];
            let n = size[c.series.as_str()];
            let (rank, key) = match () {
                _ if group == 0 && c.name.contains("Link") => (0, "series.link".to_string()),
                _ if group == 0 => (1, "series.hyrule".to_string()),
                _ if c.series.is_empty() || n < 2 => (usize::MAX, "series.misc".to_string()),
                _ => (usize::MAX - n, format!("series.{}", c.series)),
            };
            ((rank, key), c.order != 0, c.series.is_empty(), c.series.to_lowercase(), c.name.to_lowercase(), id.clone())
        })
        .collect();
    v.sort();
    let mut heads: Vec<(usize, String)> = Vec::new();
    for (k, x) in v.iter().enumerate() {
        if heads.last().is_none_or(|h| h.1 != x.0 .1) {
            heads.push((k, x.0 .1.clone()));
        }
    }
    if heads.len() < 2 {
        heads.clear();
    }
    (v.into_iter().map(|x| x.5).collect(), heads)
}

pub fn group_roster(content: &Content, group: usize) -> Vec<String> {
    group_page(content, group).0
}

/// Personnages d'une page et titres de ses parties (rang du premier, cle du texte).
pub fn page_of(content: &Content, p: &Profile, page: usize) -> (Vec<String>, Vec<(usize, String)>) {
    if page != PICK_PAGE {
        return group_page(content, page - 1);
    }
    let all = roster(content);
    let mut ids: Vec<String> = Vec::new();
    let mut heads = Vec::new();
    let mut most: Vec<&String> = all.iter().filter(|id| p.char_log.get(*id).is_some_and(|l| l.runs > 0) && unlocked(content, &content.characters[*id], p)).collect();
    most.sort_by_key(|id| std::cmp::Reverse(p.char_log[*id].runs));
    let wanted = all.iter().filter(|id| content.characters[*id].wanted).collect();
    let fav = all.iter().filter(|id| p.fav_chars.contains(*id)).collect();
    // un personnage n'y est qu'une fois
    for (key, list, max) in [("ui.wanted_bonus", wanted, WANTED_COUNT), ("ui.find.fav", fav, usize::MAX), ("series.most", most, MOST_COUNT)] {
        let list: Vec<&String> = list;
        let new: Vec<String> = list.into_iter().filter(|id| !ids.contains(id)).take(max).cloned().collect();
        if !new.is_empty() {
            heads.push((ids.len(), key.to_string()));
            ids.extend(new);
        }
    }
    (ids, heads)
}

/// Avis de recherche : nouveau tirage au premier passage d'un nouveau jour (une horloge qui recule ne
/// change rien). Vrai si le profil a change.
pub fn refresh_wanted(content: &Content, p: &mut Profile, today: u32) -> bool {
    if today <= p.wanted_day && !p.wanted.is_empty() {
        return false;
    }
    p.wanted_day = p.wanted_day.max(today);
    p.wanted.clear();
    fill_wanted(content, p, "");
    true
}

/// Partie gagnee avec un personnage recherche : un autre le remplace, a sa place.
pub fn wanted_won(content: &Content, p: &mut Profile, id: &str) {
    if let Some(k) = p.wanted.iter().position(|w| w == id) {
        p.wanted.remove(k);
        let n = p.wanted.len();
        fill_wanted(content, p, id);
        if p.wanted.len() > n {
            let new = p.wanted.pop().expect("ajoute");
            p.wanted.insert(k, new);
        }
    }
}

/// Complete l'avis avec les personnages debloques les moins joues (au hasard entre egaux, tirage fixe pour
/// ce profil et ce jour : relancer le jeu ne change rien).
fn fill_wanted(content: &Content, p: &mut Profile, except: &str) {
    let salt = p.name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let mut rng = sim::rng::Rng::new(salt ^ ((p.wanted_day as u64) << 20) ^ p.wanted.len() as u64);
    let mut pool: Vec<(u32, u32, String)> = roster(content)
        .into_iter()
        .filter(|id| id != except && !p.wanted.contains(id) && unlocked(content, &content.characters[id], p))
        .map(|id| (p.char_runs.get(&id).copied().unwrap_or(0), rng.next_u32(), id))
        .collect();
    pool.sort();
    let room = WANTED_COUNT.saturating_sub(p.wanted.len());
    p.wanted.extend(pool.into_iter().take(room).map(|(_, _, id)| id));
}

/// Taille de l'affiche « Wanted » (feuille « wanted_paper », gen_wanted.py).
pub const POSTER: Vec2 = Vec2::new(80.0, 112.0);

/// 1.4.0 : affiche « Wanted » ecrite par le jeu (police d'ALttP) sur la feuille vierge : titre, Triforce, le
/// personnage recherche en sepia, la prime et le temps avant la nouvelle liste. `c` : centre, `sc` : echelle
/// entiere, `sway` : balancement (radians) autour du clou du haut, `stamp` : tampon « Capture » (0 -> 1 : il
/// s'abat ; l'heure laisse alors sa place).
#[allow(clippy::too_many_arguments)]
pub fn draw_poster(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, id: Option<&str>, c: Vec2, sc: f32, sway: f32, stamp: Option<f32>) {
    let atlas = &ctx.atlas;
    let Some(a) = atlas.find("wanted_paper", "0") else { return };
    let (white, main) = (&atlas.white, atlas.font("ink"));
    let start = list.instances.len();
    let o = (c - POSTER * sc * 0.5).round();
    let at = |x: f32, y: f32| o + Vec2::new(x, y) * sc;
    let one = Params::default().scale(Vec2::splat(sc));
    // couleurs lineaires (l'ecran les eclaircit) : rouge sombre et encre brune a l'affichage
    let (red, ink) = (rgb(54, 2, 1), rgb(15, 6, 2));
    list.frame(atlas.frame(a, 0.0), c.round(), &one);
    list.text_ex(main, lang.get("ui.poster_title"), at(40.0, 5.0), sc, red, Align::Center, None);
    if let Some(a) = atlas.find("icon_triforce_full", "0") {
        list.frame(atlas.frame(a, 0.0), at(40.5, 29.0), &one);
    }
    // portrait : cadre d'encre a la taille du personnage (x2 s'il tient), centre entre la Triforce et la prime
    let mut mid = at(40.0, 55.0);
    if let Some(a) = id.and_then(|i| content.characters.get(i)).and_then(|d| atlas.find(&d.sprite, "walk_down")) {
        let f = atlas.frame(a, 0.0);
        let (fw, fh) = (f.w as f32, f.h as f32);
        let k = if fh * 2.0 <= 28.0 && fw * 2.0 <= 60.0 { 2.0 } else { 1.0 };
        let bx = Vec2::new((fw * k + 8.0).max(28.0), fh * k + 6.0);
        let tl = at(40.0 - (bx.x * 0.5).round(), 55.0 - (bx.y * 0.5).round());
        mid = tl + bx * sc * 0.5;
        list.rect(white, tl, bx * sc, ink);
        list.rect(white, tl + Vec2::splat(sc), (bx - Vec2::splat(2.0)) * sc, rgb(79, 52, 22));
        // centre du dessin (et non son point d'appui) au centre du cadre
        let at_sprite = mid + (Vec2::new(f.px as f32, f.py as f32) - Vec2::new(fw, fh) * 0.5) * k * sc;
        list.frame(f, at_sprite.round(), &Params::default().scale(Vec2::splat(sc * k)).flash([0.12, 0.06, 0.02], 0.55));
    }
    // prime : rubis et multiplicateur
    let s = format!("x{:.1}", WANTED_BANK);
    if let Some(a) = atlas.find("icon_rupees", "0") {
        let f = atlas.frame(a, 0.0);
        let iw = f.w as f32;
        let x = 40.0 - (iw + 2.0 + main.measure(&s) as f32) * 0.5;
        list.frame(f, at((x + iw * 0.5).round(), 83.0), &one);
        list.text_ex(main, &s, at((x + iw + 2.0).round(), 76.0), sc, red, Align::Left, None);
    }
    match stamp {
        None => {
            // temps avant la nouvelle liste (minuit UTC)
            let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let left = 86_400 - now % 86_400;
            let s = format!("{}:{:02}:{:02}", left / 3600, left / 60 % 60, left % 60);
            list.text_ex(main, &s, at(40.0, 94.0), sc, ink, Align::Center, None);
        }
        Some(k) => {
            // tampon rouge penche qui s'abat (grand et transparent -> pose)
            let s0 = list.instances.len();
            let word = lang.get("ui.captured");
            let size = Vec2::new(main.measure(word) as f32 + 10.0, 18.0);
            let col = with_alpha(rgb(134, 2, 2), k.min(1.0));
            let tl = (mid - size * sc * 0.5).round();
            crate::hud::frame_rect(list, white, tl, size * sc, col);
            crate::hud::frame_rect(list, white, tl + Vec2::splat(sc), (size - Vec2::splat(2.0)) * sc, col);
            list.text_ex(main, word, mid - Vec2::new(0.0, 7.0 * sc), sc, col, Align::Center, None);
            transform(list, s0, mid, -0.2, 1.0 + 2.0 * (1.0 - k.min(1.0)).powi(2));
        }
    }
    transform(list, start, at(40.0, 5.5), sway, 1.0);
}

/// Scene du tampon « Capture » apres une victoire avec un personnage recherche (duree, coup de tampon).
pub const CAPTURE_LEN: f32 = 3.0;
pub const CAPTURE_STAMP: f32 = 1.1;

/// L'affiche tombe, se balance, le tampon s'abat (secousse), puis la prime s'affiche dessous. `t` : 0..CAPTURE_LEN.
pub fn draw_capture(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, id: &str, t: f32) {
    let (view, atlas) = (ctx.view, &ctx.atlas);
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.rect(&atlas.white, Vec2::ZERO, view, [0.04, 0.03, 0.0, 0.72 * (t / 0.4).min(1.0)]);
    let sc = ((view.y - 64.0) / POSTER.y).floor().clamp(1.0, 3.0);
    let drop = (1.0 - (t / 0.45).min(1.0)).powi(3);
    let since = t - CAPTURE_STAMP;
    let shake = if (0.0..0.18).contains(&since) { ((since * 90.0).sin() * 3.0).round() } else { 0.0 };
    let c = Vec2::new(view.x * 0.5 + shake, view.y * 0.5 - 16.0 - drop * view.y).round();
    let sway = 0.06 * (t * 5.0).sin() * (-t * 1.6).exp();
    let stamp = (since > -0.14).then(|| ((since + 0.14) / 0.14).min(1.0));
    draw_poster(list, ctx, lang, content, Some(id), c, sc, sway, stamp);
    if since > 0.25 {
        let a = ((since - 0.25) / 0.3).min(1.0);
        let s = lang.get("ui.wanted_caught").replace("{s}", &crate::hud::hl(&name(lang, id))).replace("{m}", &format!("{WANTED_BANK}"));
        let mut y = (c.y + POSTER.y * sc * 0.5 + 8.0).round();
        for line in wrap(main, &s, view.x - 24.0, 1.0) {
            text(list, main, &line, Vec2::new((view.x * 0.5).round(), y), 1.0, with_alpha(GOLD, a), Align::Center);
            y += crate::hud::LINE;
        }
    }
}

/// Tourne et agrandit tout ce qui a ete dessine depuis `from` autour de `anchor` (comme un seul dessin).
fn transform(list: &mut DrawList, from: usize, anchor: Vec2, rot: f32, zoom: f32) {
    if rot == 0.0 && zoom == 1.0 {
        return;
    }
    let (sn, cs) = rot.sin_cos();
    for i in &mut list.instances[from..] {
        let d = (Vec2::from(i.pos) - anchor) * zoom;
        i.pos = (anchor + Vec2::new(d.x * cs - d.y * sn, d.x * sn + d.y * cs)).to_array();
        i.rot += rot;
        i.scale = [i.scale[0] * zoom, i.scale[1] * zoom];
    }
}

/// Personnages affiches : la page, ou (recherche en cours) tous ceux trouves.
pub fn visible(content: &Content, meta: &crate::meta::Meta, lang: &Lang, profile: &Profile, page: usize, query: &Filter) -> Vec<String> {
    if query.is_empty() {
        return page_of(content, profile, page).0;
    }
    query.find(content, meta, lang, profile)
}

/// Forme de la grille affichee : la page avec ses titres, ou (recherche en cours) les personnages trouves, sans titre.
pub fn shape(content: &Content, profile: &Profile, page: usize, query: &Filter, n: usize) -> Shape {
    let starts = if query.is_empty() { page_of(content, profile, page).1.into_iter().map(|h| h.0).collect() } else { Vec::new() };
    Shape { n, starts, cols: (page == PICK_PAGE && query.is_empty()).then_some(WANTED_COUNT) }
}

/// Page (univers) et rang d'un personnage.
pub fn locate(content: &Content, id: &str) -> Option<(usize, usize)> {
    let group = group_of(content.characters.get(id)?);
    Some((1 + group, group_roster(content, group).iter().position(|i| i == id)?))
}

/// Personnages en vente (onglet de la boutique), du moins cher au plus cher ; ceux marques
/// `after_ending` seulement si le jeu est fini (`ended`).
pub fn for_sale(content: &Content, ended: bool) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = roster(content)
        .into_iter()
        .filter(|id| ended || !content.characters[id].after_ending)
        .filter_map(|id| match content.characters[&id].unlock {
            Some(UnlockDef::Shop(n)) => Some((id, n)),
            _ => None,
        })
        .collect();
    v.sort_by_key(|(_, n)| *n);
    v
}

/// Avancement vers le deblocage : (fait, objectif) ; `None` si deja disponible d'office.
pub fn progress(content: &Content, def: &CharacterDef, p: &Profile) -> Option<(u64, u64)> {
    let t = &p.totals;
    let how = def.unlock.as_ref()?;
    // mis a l'abri par la fee au dernier prestige
    if p.saved_chars.contains(&def.id) {
        return None;
    }
    Some(match how {
        // 1.7.1 : ou achete quand il etait encore en boutique
        UnlockDef::Win(s) => ((p.won(s) || p.chars_bought.contains(&def.id)) as u64, 1),
        _ if waits(def, p) => (0, 1),
        UnlockDef::Kills(n) => (t.kills.min(*n), *n),
        UnlockDef::Bosses(n) => (t.bosses.min(*n) as u64, *n as u64),
        UnlockDef::Level(n) => (t.best_level.min(*n) as u64, *n as u64),
        UnlockDef::Slain(e) => (p.bestiary.get(e).copied().unwrap_or(0).min(1), 1),
        UnlockDef::Shop(_) => (p.chars_bought.contains(&def.id) as u64, 1),
        UnlockDef::AllOthers => {
            // personnages d'origine seulement (pas les centaines du Randomizer) ; ceux-la n'ont pas
            // cette condition : pas de recursion
            let others: Vec<&CharacterDef> = content
                .characters
                .values()
                .filter(|d| d.order < 1000 && !matches!(d.unlock, Some(UnlockDef::AllOthers | UnlockDef::Shop(_) | UnlockDef::AllTrophies)))
                .collect();
            let done = others.iter().filter(|d| progress(content, d, p).is_none_or(|(a, b)| a >= b)).count();
            (done as u64, others.len() as u64)
        }
        // revele par `apply_skins` quand tous les trophees sont obtenus
        UnlockDef::AllTrophies => (!def.hidden as u64, 1),
    })
}

/// Statistique gardee au prestige et deja suffisante : le personnage revient apres une partie jouee.
fn waits(def: &CharacterDef, p: &Profile) -> bool {
    let t = &p.totals;
    !p.settled()
        && match def.unlock {
            Some(UnlockDef::Kills(n)) => t.kills >= n,
            Some(UnlockDef::Bosses(n)) => t.bosses >= n,
            Some(UnlockDef::Level(n)) => t.best_level >= n,
            _ => false,
        }
}

/// Couleur choisie (indice dans `skins`) ; la premiere si celle du profil n'est pas (ou plus) achetee.
pub fn skin(def: &CharacterDef, p: &Profile, id: &str, meta: &crate::meta::Meta) -> usize {
    let k = p.skins.get(id).copied().unwrap_or(0).min(def.skins.len().saturating_sub(1));
    if def.skins.get(k).is_some_and(|s| meta.skin_locked(p, &s.0)) {
        0
    } else {
        k
    }
}

/// Tenues a montrer : ses couleurs (sprite, couleur), ou la seule qu'il ait, sans nom de couleur. Jamais vide.
pub fn looks(def: &CharacterDef) -> Vec<(String, String)> {
    if def.skins.is_empty() { vec![(def.sprite.clone(), String::new())] } else { def.skins.clone() }
}

/// Couleurs disponibles : toutes, sauf les tenues de la garde-robe pas encore achetees.
#[cfg(test)]
pub fn owned_skins(def: &CharacterDef, p: &Profile, meta: &crate::meta::Meta) -> Vec<usize> {
    (0..def.skins.len()).filter(|&k| !meta.skin_locked(p, &def.skins[k].0)).collect()
}

/// Remplace le sprite des personnages a couleurs par la couleur choisie dans le profil, et cache les
/// personnages secrets tant que tous les trophees ne sont pas obtenus.
pub fn apply_skins(content: &mut Content, p: &Profile, meta: &crate::meta::Meta) {
    let all = p.trophies_done || crate::trophies::all_done(content, meta, p);
    for def in content.characters.values_mut() {
        def.hidden = def.unlock == Some(UnlockDef::AllTrophies) && !all;
    }
    for (id, def) in content.characters.iter_mut() {
        def.wanted = p.wanted.contains(id);
        if !def.skins.is_empty() {
            let k = skin(def, p, id, meta);
            def.sprite = def.skins[k].0.clone();
        }
    }
}

pub fn unlocked(content: &Content, def: &CharacterDef, p: &Profile) -> bool {
    progress(content, def, p).is_none_or(|(a, b)| a >= b)
}

pub fn name(lang: &Lang, id: &str) -> String {
    lang.get(&format!("char.{id}.name")).to_string()
}

/// Phrase de deblocage (« Gagner la Plaine d'Hyrule »...).
pub fn hint(lang: &Lang, def: &CharacterDef, p: &Profile) -> String {
    match &def.unlock {
        None => String::new(),
        _ if waits(def, p) => lang.get("ui.unlock_run").to_string(),
        Some(UnlockDef::Win(s)) => lang.get("ui.unlock_win").replace("{s}", &crate::hud::hl(&crate::stages::stage_name(lang, s))),
        Some(UnlockDef::Kills(n)) => lang.get("ui.unlock_kills").replace("{n}", &n.to_string()),
        Some(UnlockDef::Bosses(n)) => lang.get("ui.unlock_bosses").replace("{n}", &n.to_string()),
        Some(UnlockDef::Level(n)) => lang.get("ui.unlock_level").replace("{n}", &n.to_string()),
        Some(UnlockDef::Slain(e)) => lang.get("ui.unlock_slain").replace("{s}", &crate::hud::hl(lang.get(&format!("enemy.{e}")))),
        Some(UnlockDef::AllOthers) => lang.get("ui.unlock_all_others").to_string(),
        // jamais annonce
        Some(UnlockDef::AllTrophies) => String::new(),
        Some(UnlockDef::Shop(n)) if def.after_ending => lang.get("ui.unlock_shop_ending").replace("{n}", &crate::hud::hl(&crate::scores::fmt_score(*n))),
        Some(UnlockDef::Shop(n)) => lang.get("ui.unlock_shop").replace("{n}", &crate::hud::hl(&crate::scores::fmt_score(*n))),
    }
}

/// Description d'un personnage, tiree de ses statistiques (`auto_desc`). Ni origine ni auteur ici : ils
/// sont dans CREDITS.md.
pub fn desc(lang: &Lang, def: &CharacterDef) -> String {
    auto_desc(lang, def)
}

/// (vie, vitesse de marche, recharge du dash) au depart, bonus et malus du personnage compris.
pub fn effective(def: &CharacterDef) -> (f32, f32, f32) {
    let sum = |s: Stat| def.stats.iter().filter(|x| x.0 == s).map(|x| x.1).sum::<f32>();
    (def.max_hp + sum(Stat::MaxHp), def.speed * (1.0 + sum(Stat::MoveSpeed)), sim::world::dash_delay(def.dash.cooldown, 1.0 + sum(Stat::DashCooldown)))
}

/// Description dans le style des fiches ecrites (« Mage noir : sorts plus larges..., mais seulement 4
/// coeurs ») : un role, ses deux plus grandes forces, puis son plus grand defaut, tires des statistiques
/// (bonus, coeurs et vitesse de marche par rapport a Link). L'arme de depart est deja affichee a cote.
pub fn auto_desc(lang: &Lang, def: &CharacterDef) -> String {
    auto_desc_with(lang, def, 2, true)
}

/// 1.4.2 : versions de plus en plus courtes de la description, pour la fiche quand elle ne tient pas
/// (beaucoup de bonus et malus) : complete, une seule force, le seul defaut, puis l'accroche seule.
pub fn desc_variants(lang: &Lang, def: &CharacterDef) -> [String; 4] {
    [auto_desc_with(lang, def, 2, true), auto_desc_with(lang, def, 1, true), auto_desc_with(lang, def, 0, true), auto_desc_with(lang, def, 0, false)]
}

/// `goods` forces au plus ; sans force ni defaut retenus, l'accroche seule.
fn auto_desc_with(lang: &Lang, def: &CharacterDef, goods: usize, keep_bad: bool) -> String {
    // (cle, points de research/tools/char_dna.py) : positif = avantage
    let mut traits: Vec<(&str, f32)> = def
        .stats
        .iter()
        .map(|&(s, v)| match s {
            Stat::Might => ("might", v * 6.0),
            Stat::Area => ("area", v * 6.5),
            Stat::Cooldown => ("cooldown", -v * 8.0),
            Stat::Amount => ("amount", v * 1.9),
            Stat::Duration => ("duration", v * 2.5),
            Stat::Speed => ("speed", v * 1.2),
            Stat::MoveSpeed => ("move_speed", v * 4.5),
            Stat::MaxHp => ("max_hp", v * 0.085),
            Stat::Armor => ("armor", v * 0.2),
            // 1.5.1 : bonus baisses, meme place dans la phrase
            Stat::Magnet => ("magnet", v * if v > 0.0 { 1.5 } else { 1.2 }),
            Stat::DashCooldown => ("dash_cd", -v * 1.5),
            Stat::Regen => ("regen", v * 2.0),
            Stat::Luck => ("luck", v * if v > 0.0 { 1.34 } else { 1.0 }),
            Stat::Growth => ("growth", v * 5.0),
        })
        .collect();
    let hearts = (def.max_hp / 10.0).round();
    if hearts <= 4.0 {
        traits.push(("hearts_low", -0.3));
    } else if hearts >= 8.0 {
        traits.push(("hearts_high", 0.3));
    }
    if def.speed <= 80.0 {
        traits.push(("slow", -0.08));
    } else if def.speed >= 92.0 {
        traits.push(("fast", 0.08));
    }
    traits.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    let phrase = |&(k, w): &(&str, f32)| lang.get(&format!("char.auto.{k}.{}", if w > 0.0 { "good" } else { "bad" })).replace("{n}", &hearts.to_string());
    let has_good = traits.iter().any(|t| t.1 > 0.0);
    let goods: Vec<String> = traits.iter().filter(|t| t.1 > 0.0).take(goods).map(phrase).collect();
    let bad = traits.iter().find(|t| t.1 < 0.0).filter(|_| keep_bad).map(phrase);
    let role = match traits.iter().find(|t| t.1 > 0.0).map(|t| t.0) {
        Some("might") => "brute",
        Some("area" | "duration") => "mage",
        Some("cooldown" | "speed" | "amount") => "gunner",
        Some("max_hp" | "armor" | "regen" | "hearts_high") => "tank",
        Some("move_speed" | "dash_cd" | "fast") => "scout",
        Some(_) => "hunter",
        None => "all",
    };
    let form = match (goods.is_empty(), &bad) {
        (false, Some(_)) => "char.auto.full",
        (false, None) => "char.auto.good",
        (true, Some(_)) => "char.auto.bad",
        (true, None) => "char.auto.none",
    };
    // 1.4.0 : l'accroche ecrite du personnage (son univers) remplace le role ; les stats restent calculees
    let tag = lang.get(&format!("char.{}.desc", def.id));
    let tag = if tag.is_empty() { lang.get(&format!("char.auto.role.{role}")) } else { tag };
    if goods.is_empty() && bad.is_none() && (has_good || !keep_bad) {
        return tag.to_string();
    }
    lang.get(form)
        .replace("{r}", tag)
        .replace("{g}", &goods.join(lang.get("char.auto.and")))
        .replace("{b}", bad.as_deref().unwrap_or(""))
}

/// Fiche courte (boutique) : coeurs, vitesse, puis avantages dans leur couleur et defauts en rouge.
pub fn stats_line(lang: &Lang, def: &CharacterDef) -> String {
    let (hp, speed, _) = effective(def);
    let mut parts = vec![
        crate::hud::tag(crate::hud::C_HP, &format!("{} {}", lang.get("ui.char_health"), hp / 10.0)),
        crate::hud::tag(crate::hud::C_MOVE, &format!("{} {}", lang.get("ui.char_speed"), speed.round() as u32)),
    ];
    parts.extend(def.stats.iter().map(|&(s, v)| menus::stat_fx(lang, s, v)));
    parts.join(", ")
}

/// Personnages qui viennent d'etre debloques (entre deux etats du profil).
pub fn newly_unlocked(content: &Content, before: &Profile, after: &Profile) -> Vec<String> {
    roster(content)
        .into_iter()
        .filter(|id| {
            let d = &content.characters[id];
            !unlocked(content, d, before) && unlocked(content, d, after)
        })
        .collect()
}

/// Grille des personnages (a gauche), fiche du personnage choisi (a droite), « Retour » sous la grille,
/// choix de l'univers (page) au-dessus. Seules les lignes visibles ont une case (defilement).
/// Nombre de cases, et rang de la premiere case sous chaque titre (aucun titre : une seule suite).
#[derive(Clone, Default)]
pub struct Shape {
    pub n: usize,
    pub starts: Vec<usize>,
    /// Cases par ligne voulues, si la largeur le permet (Selection : 8 recherches sur une ligne).
    pub cols: Option<usize>,
}

impl From<usize> for Shape {
    fn from(n: usize) -> Shape {
        Shape { n, ..Default::default() }
    }
}

impl From<&Shape> for Shape {
    fn from(s: &Shape) -> Shape {
        s.clone()
    }
}

/// Hauteur d'un titre de serie, au-dessus de sa premiere ligne.
const HEAD: f32 = 18.0;

/// Ligne de la grille : ses cases (debut, fin), et le titre au-dessus (rang dans `Shape::starts`).
pub type Row = (usize, usize, Option<usize>);

fn rows_of(s: &Shape, cols: usize) -> Vec<Row> {
    let one = [0];
    let starts = if s.starts.is_empty() { &one[..] } else { &s.starts };
    let mut v = Vec::new();
    for (h, &a) in starts.iter().enumerate() {
        let b = starts.get(h + 1).copied().unwrap_or(s.n);
        for (j, k) in (a..b).step_by(cols).enumerate() {
            v.push((k, (k + cols).min(b), (j == 0 && !s.starts.is_empty()).then_some(h)));
        }
    }
    v
}

pub struct GridLayout {
    /// Cases visibles : la case `k` est le personnage `first + k`.
    pub cells: Vec<(Vec2, Vec2)>,
    pub first: usize,
    /// Rangee du bas : « Tous » (aura) ou « Personnalisation », Retour au centre, Rechercher (les deux de cote de meme largeur).
    pub back: (Vec2, Vec2),
    pub aura: (Vec2, Vec2),
    pub search: (Vec2, Vec2),
    pub tabs: (Vec2, Vec2),
    pub panel: (Vec2, Vec2),
    pub cols: usize,
    pub rows: Vec<Row>,
    /// Premiere ligne visible.
    pub top: usize,
    /// Lignes visibles (tout en bas).
    pub fit: usize,
    /// Titres visibles : place, rang dans `Shape::starts`.
    pub heads: Vec<(Vec2, usize)>,
    /// Bas et bord droit de la grille (barre de defilement).
    end: Vec2,
    /// Echelle des personnages dans les cases.
    pub scale: f32,
}

// sous le titre et les onglets des univers
const GRID_TOP: f32 = TABS_Y + TABS_H + 8.0;
/// 1.4.1 : onglets des univers (nom, puis personnages debloques), sur toute la largeur sous le titre.
const TABS_Y: f32 = 37.0;
const TABS_H: f32 = 34.0;

/// Nom de chaque page (Selection, puis les univers).
pub fn page_names(lang: &Lang) -> Vec<String> {
    std::iter::once("pick").chain(GROUPS).map(|g| lang.get(&format!("group.{g}")).to_string()).collect()
}

/// Onglets des univers : largeur selon le nom (la place en plus partagee), sinon tous egaux.
pub fn tab_rects(font: &assetkit::meta::Font, lang: &Lang, view: Vec2) -> Vec<(Vec2, Vec2)> {
    let (m, gap) = (14.0, 4.0);
    let names = page_names(lang);
    let avail = view.x - 2.0 * m - gap * (names.len() - 1) as f32;
    let mut w: Vec<f32> = names.iter().map(|s| font.measure(s).max(font.measure("99/99")) as f32 + 12.0).collect();
    let used: f32 = w.iter().sum();
    let extra = (avail - used) / names.len() as f32;
    for x in w.iter_mut() {
        *x = if extra >= 0.0 { *x + extra } else { avail / names.len() as f32 };
    }
    let mut x = m;
    w.iter()
        .map(|&w| {
            let r = (Vec2::new(x.round(), TABS_Y), Vec2::new((x + w).round() - x.round(), TABS_H));
            x += w + gap;
            r
        })
        .collect()
}

/// `top` : premiere ligne visible (voir `follow`).
pub fn grid_layout(view: Vec2, shape: impl Into<Shape>, top: usize) -> GridLayout {
    let shape = shape.into();
    let n = shape.n;
    let m = 14.0;
    let gap = 4.0;
    let pw = (view.x * 0.42).clamp(190.0, 300.0).round();
    let gw = view.x - 2.0 * m - 10.0 - pw;
    let room = view.y - GRID_TOP - 10.0 - 30.0;
    // la plus grande case qui laisse tenir toute la grille : personnages x2 si possible, sinon x1
    let mut pick = (Vec2::new(30.0, 36.0), 1usize, 1.0);
    // la plus petite taille ne tient pas : la grille defile
    let sizes = [(52.0f32, 62.0f32, 2.0f32), (48.0, 58.0, 2.0), (40.0, 46.0, 1.0), (34.0, 40.0, 1.0)];
    let per_row = |cw: f32| (((gw + gap) / (cw + gap)).floor() as usize).max(1);
    let want = shape.cols.filter(|&c| per_row(34.0) >= c);
    for (cw, ch, sc) in sizes.into_iter().filter(|s| want.is_none_or(|c| per_row(s.0) >= c)) {
        let cols = want.unwrap_or(per_row(cw));
        let rows = rows_of(&shape, cols).len();
        pick = (Vec2::new(cw, ch), cols, sc);
        if rows as f32 * (ch + gap) + shape.starts.len() as f32 * HEAD - gap <= room {
            break;
        }
    }
    let (cell, cols, scale) = pick;
    let cols = cols.min(n.max(1));
    let rows = rows_of(&shape, cols);
    let high = |r: &Row| cell.y + gap + if r.2.is_some() { HEAD } else { 0.0 };
    // lignes qui tiennent, en partant du bas puis de la premiere visible (au moins une)
    let count = |it: &mut dyn Iterator<Item = &Row>| {
        let mut h = -gap;
        it.take_while(|r| {
            h += high(r);
            h <= room
        })
        .count()
        .max(1)
    };
    let fit = count(&mut rows.iter().rev());
    let top = top.min(rows.len().saturating_sub(fit));
    let seen = &rows[top..(top + count(&mut rows[top..].iter())).min(rows.len())];
    let first = seen.first().map_or(0, |r| r.0);
    let used = cols as f32 * (cell.x + gap) - gap;
    let x0 = (m + (gw - used) * 0.5).round();
    let (mut cells, mut heads, mut y) = (Vec::new(), Vec::new(), GRID_TOP);
    for r in seen {
        if let Some(h) = r.2 {
            heads.push((Vec2::new(x0, y), h));
            y += HEAD;
        }
        cells.extend((r.0..r.1).map(|k| (Vec2::new(x0 + (k - r.0) as f32 * (cell.x + gap), y), cell)));
        y += cell.y + gap;
    }
    // avec des titres, la hauteur changerait en defilant : les boutons restent en bas
    let by = match () {
        _ if !shape.starts.is_empty() && rows.len() > fit => GRID_TOP + room + gap,
        _ => y.max(GRID_TOP + cell.y + gap),
    };
    let end = Vec2::new(x0 + used, by - gap);
    let by = by + 6.0;
    // Tous (donner une aura) ou Personnalisation, Retour, Rechercher : Retour au centre de la grille
    let side = ((gw - 12.0 - 52.0) * 0.5).floor().min(96.0);
    let bw = (gw - 12.0 - 2.0 * side).min(120.0);
    let bx = (m + (gw - bw) * 0.5).round();
    let back = (Vec2::new(bx, by), Vec2::new(bw, 20.0));
    let (aura, search) = ((Vec2::new(bx - 6.0 - side, by), Vec2::new(side, 20.0)), (Vec2::new(bx + bw + 6.0, by), Vec2::new(side, 20.0)));
    // toute la rangee des onglets (recherche : une seule barre)
    let tabs = (Vec2::new(m, TABS_Y), Vec2::new(view.x - 2.0 * m, TABS_H));
    let px = m + gw + 10.0;
    let panel = (Vec2::new(px, GRID_TOP - 6.0), Vec2::new(view.x - px - m, view.y - GRID_TOP - 4.0));
    GridLayout { cells, first, back, aura, search, tabs, panel, cols, rows, top, fit, heads, end, scale }
}

/// Premiere ligne visible : celle d'avant, decalee juste assez pour montrer le personnage choisi
/// (fleches, manette, molette). Le survol de la souris choisit une case deja visible : il ne fait
/// jamais defiler la grille ; « Retour » et le choix de l'univers non plus.
pub fn follow(view: Vec2, shape: impl Into<Shape>, sel: usize, top: usize) -> usize {
    let shape = shape.into();
    let mut l = grid_layout(view, &shape, top);
    if sel >= shape.n {
        return l.top;
    }
    if sel < l.first {
        return row_at(&l.rows, sel);
    }
    while sel >= l.first + l.cells.len() {
        l = grid_layout(view, &shape, l.top + 1);
    }
    l.top
}

/// Ligne d'une case.
fn row_at(rows: &[Row], sel: usize) -> usize {
    rows.iter().position(|r| sel < r.1).unwrap_or(0)
}

/// Barre de defilement entre la grille et le panneau : x, haut, hauteur (dessin et souris).
pub fn grid_bar(l: &GridLayout) -> Option<(f32, f32, f32)> {
    l.cells.first()?;
    Some((l.end.x + 4.0, GRID_TOP, l.end.y - GRID_TOP))
}

/// Fleches : deplacement dans la grille (« Retour » sous la derniere ligne, choix de l'univers au-dessus
/// de la premiere : `n + 1`, gauche / droite y changent de page) ; souris : survol et clic.
/// `top` : premiere ligne visible (molette : la grille defile d'une ligne, le choix avec elle).
/// Rend (case choisie, curseur deplace, changement de page -1 / 0 / 1).
/// `page`, `tab_rects` : univers montre et ses onglets (clic : cet univers).
pub fn input_select(
    nav: &NavIn,
    view: Vec2,
    shape: impl Into<Shape>,
    sel: &mut usize,
    top: &mut usize,
    (page, tab_rects): (usize, &[(Vec2, Vec2)]),
) -> (Option<usize>, bool, i32) {
    let shape = &shape.into();
    let n = shape.n;
    *top = follow(view, shape, *sel, *top);
    let before = *sel;
    // barre de defilement saisie : la grille suit la souris, le choix reste dans la partie visible
    let l = grid_layout(view, shape, *top);
    if let Some(row) = grid_bar(&l).and_then(|b| crate::menus::bar_drag(nav, b, l.fit, l.rows.len())) {
        *top = row;
        let l = grid_layout(view, shape, row);
        if *sel < n {
            *sel = (*sel).clamp(l.first, l.first + l.cells.len() - 1);
        }
        return (None, *sel != before, 0);
    }
    let (back, tabs) = (n, n + 1);
    // case de la ligne `r`, dans la colonne `c` ou la derniere
    let at = |r: usize, c: usize| (l.rows[r].0 + c).min(l.rows[r].1 - 1);
    let last = l.rows.len().saturating_sub(1);
    let cur = page;
    let mut page = 0;
    if *sel == tabs {
        page = nav.right as i32 - nav.left as i32;
        if nav.down {
            *sel = if n > 0 { at(0, l.cols / 2) } else { back };
        } else if nav.up {
            *sel = back;
        }
    } else if *sel >= n {
        // sur « Retour »
        if nav.up && n > 0 {
            *sel = at(last, l.cols / 2);
        } else if nav.up || nav.down {
            *sel = tabs;
        }
    } else {
        let r = row_at(&l.rows, *sel);
        let (a, z, _) = l.rows[r];
        let c = *sel - a;
        // 1.4.2 : gauche / droite restent sur la rangee
        if nav.left || nav.right {
            *sel = a + crate::menus::row_nav(nav, c, z - a, z - a);
        }
        let c = *sel - a;
        if nav.up {
            *sel = if r > 0 { at(r - 1, c) } else { tabs };
        } else if nav.down {
            *sel = if r < last { at(r + 1, c) } else { back };
        }
        if nav.wheel != 0 {
            *top = (*top as i64 + nav.wheel as i64).max(0) as usize;
            *sel = at((r as i64 + nav.wheel as i64).clamp(0, last as i64) as usize, c);
        }
    }
    *top = follow(view, shape, *sel, *top);
    let l = grid_layout(view, shape, *top);
    let rects: Vec<(usize, (Vec2, Vec2))> = (0..l.cells.len()).map(|k| (l.first + k, l.cells[k])).chain([(back, l.back), (tabs, l.tabs)]).collect();
    let inside = |m: Vec2, (p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    if let Some(m) = nav.hover {
        if let Some(&(k, _)) = rects.iter().find(|(_, r)| inside(m, *r)) {
            *sel = k;
        }
    }
    let mut pick = None;
    if nav.click {
        if let Some(&(k, r)) = rects.iter().find(|(_, r)| inside(nav.mouse, *r)) {
            if k == tabs {
                match tab_rects.iter().position(|t| inside(nav.mouse, *t)) {
                    Some(t) => page = t as i32 - cur as i32,
                    None => page = if nav.mouse.x < r.0.x + r.1.x * 0.5 { -1 } else { 1 },
                }
            } else {
                pick = Some(k);
            }
        }
    }
    let pick = pick.or((nav.confirm && *sel != tabs).then_some(*sel));
    (pick, *sel != before, page)
}

/// Teinte d'une couleur de personnage (bouton des couleurs).
fn skin_rgb(key: &str) -> Color {
    match key {
        "green" => rgb(72, 184, 72),
        "red" => rgb(224, 64, 56),
        "blue" => rgb(72, 120, 240),
        "purple" => rgb(176, 88, 224),
        "pink" => rgb(237, 84, 186),
        "orange" => rgb(239, 125, 13),
        "yellow" => rgb(232, 224, 72),
        "cyan" => rgb(56, 220, 200),
        // Link's Awakening : Game Boy Color (tunique verte vive), Game Boy (vert pale de l'ecran)
        "dx" => rgb(64, 200, 96),
        "gb" => rgb(150, 190, 110),
        "white" => rgb(236, 236, 244),
        "black" => rgb(70, 66, 84),
        "gray" => rgb(150, 150, 160),
        "brown" => rgb(150, 96, 56),
        "dark" => rgb(120, 70, 170),
        // 1.5.4 : tenues du Croise
        "templar" => rgb(224, 64, 56),
        "hospitaller" => rgb(70, 66, 84),
        "teutonic" => rgb(236, 236, 244),
        "jerusalem" => rgb(239, 196, 72),
        "veteran" => rgb(190, 160, 116),
        "dark_crusader" => rgb(150, 16, 28),
        "swagger" => rgb(44, 52, 106),
        _ => rgb(220, 220, 220),
    }
}

/// 1.5.1 : echelle d'un personnage de `h` pixels de haut (la plus haute image de son animation) dans une liste qui en montre
/// d'autres : celle de la liste (`want`) pour tous, meme si ses sauts depassent un peu de sa place (`room`). Seul un geant est
/// reduit, a la plus grande demi-echelle qui tient. `every_hero_has_the_size_of_its_list` essaie chaque personnage.
pub fn list_scale(h: f32, room: f32, want: f32) -> f32 {
    let mut sc = want;
    while sc > 0.5 && h * sc > room + 6.0 {
        sc -= 0.5;
    }
    sc
}

/// Hauteur de la plus haute image d'une animation.
pub fn tallest(anim: &assetkit::meta::Anim) -> f32 {
    anim.frames.iter().map(|f| f.h).max().unwrap_or(1) as f32
}

/// Portrait de la fiche, a gauche : position, taille (le personnage y marche et tourne sur lui-meme) ; ses comptes a droite.
fn portrait_box(l: &GridLayout) -> (Vec2, Vec2, f32) {
    let (pp, ps) = l.panel;
    let sc: f32 = if ps.y > 300.0 { 3.0 } else { 2.0 };
    let bh = (30.0 * sc + 8.0).round();
    // 90 px a droite pour ses comptes (« Mejor puntuación »)
    let bw = (ps.x - 24.0 - 90.0).min(bh * 1.3).round();
    (Vec2::new(pp.x + 12.0, pp.y + 32.0), Vec2::new(bw, bh), sc)
}

/// 1.5.1 : etoile des favoris, coin haut droit du portrait.
pub fn fav_button(l: &GridLayout) -> (Vec2, Vec2) {
    let (bp, bs, _) = portrait_box(l);
    (bp + Vec2::new(bs.x - 20.0, 1.0), Vec2::splat(19.0))
}

/// Choix de la couleur (personnage valide une premiere fois) : case de la grille sous la souris, ou
/// `sel` si la souris est sur le portrait (valider). None : ailleurs.
pub fn lock_click(view: Vec2, shape: impl Into<Shape>, top: usize, sel: usize, m: Vec2) -> Option<usize> {
    let l = grid_layout(view, shape, top);
    let inside = |(p, s): (Vec2, Vec2)| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y;
    let (bp, bs, _) = portrait_box(&l);
    if inside((bp, bs)) {
        return Some(sel);
    }
    l.cells.iter().position(|&r| inside(r)).map(|k| l.first + k)
}

/// Prix d'une couleur pas encore achetee (rubis rouges) ; None : deja a soi (ou gratuite).
pub fn skin_price(meta: &crate::meta::Meta, profile: &Profile, sprite: &str) -> Option<u64> {
    meta.skin_locked(profile, sprite).then(|| meta.wardrobe.iter().find(|w| w.sprite == sprite).map_or(0, |w| w.cost))
}

/// Couleur montree : celle qu'on regarde (`browse`, meme pas achetee) ou celle portee.
pub fn shown_skin(def: &CharacterDef, p: &Profile, id: &str, meta: &crate::meta::Meta, browse: Option<usize>) -> usize {
    browse.filter(|&k| k < def.skins.len()).unwrap_or_else(|| skin(def, p, id, meta))
}

/// Bouton des couleurs (personnages qui en proposent plusieurs, achetees ou non), sous le portrait.
pub fn skin_button(ctx: &Ctx, content: &Content, profile: &Profile, ids: &[String], sel: usize) -> Option<(Vec2, Vec2)> {
    let id = ids.get(sel)?;
    let def = &content.characters[id];
    if def.skins.len() < 2 || !unlocked(content, def, profile) {
        return None;
    }
    // le portrait ne depend pas du defilement de la grille
    let l = grid_layout(ctx.view, ids.len(), 0);
    let (bp, bs, _) = portrait_box(&l);
    Some((Vec2::new(bp.x, bp.y + bs.y + 4.0), Vec2::new(l.panel.1.x - 24.0, 18.0)))
}

/// Ce que le joueur a fait avec le personnage, a droite de son portrait : parties, victoires, meilleur score.
fn draw_stats(list: &mut DrawList, main: &assetkit::meta::Font, lang: &Lang, m: crate::charstats::CharStats, (p, s): (Vec2, Vec2)) {
    let rows = [("ui.char_runs", m.runs as u64, WHITE), ("ui.st.wins", m.wins as u64, WHITE), ("ui.best_score", m.best, GOLD)];
    let step = crate::hud::LINE;
    let mut y = p.y + ((s.y - 4.0 * step) * 0.5).floor();
    for (key, n, c) in rows {
        let (label, v) = (lang.get(key), crate::scores::fmt_score(n));
        text(list, main, label, Vec2::new(p.x, crate::hud::mid_y(main, y, step, 1.0)), 1.0, DIMMED, Align::Left);
        // ecran etroit : le score sous son nom
        if main.measure(label) as f32 + main.measure(&v) as f32 + 6.0 > s.x {
            y += step;
        }
        text(list, main, &v, Vec2::new(p.x + s.x, crate::hud::mid_y(main, y, step, 1.0)), 1.0, if n > 0 { c } else { DIMMED }, Align::Right);
        y += step;
    }
}

/// 1.5.0 : petit rubis rouge de 5 x 9 px (personnage recherche) : sa pointe et son bord gauche sont a la meme distance du cadre.
fn small_rupee(list: &mut DrawList, white: &assetkit::meta::Frame, at: Vec2, a: f32) {
    for (r, w) in [1.0f32, 3.0, 5.0, 5.0, 5.0, 5.0, 5.0, 3.0, 1.0].into_iter().enumerate() {
        let p = at + Vec2::new((5.0 - w) * 0.5, r as f32);
        list.rect(white, p, Vec2::new(w, 1.0), with_alpha(rgb(226, 44, 48), a));
        if w > 1.0 {
            // facettes : claire a gauche, sombre a droite
            list.rect(white, p, Vec2::new(1.0, 1.0), with_alpha(rgb(255, 150, 140), a));
            list.rect(white, p + Vec2::new(w - 1.0, 0.0), Vec2::new(1.0, 1.0), with_alpha(rgb(140, 16, 32), a));
        }
    }
}

/// Petit triangle plein (fleche du bouton des couleurs), pointe vers `dir` (-1 gauche, 1 droite).
fn arrow(list: &mut DrawList, white: &assetkit::meta::Frame, tip: Vec2, dir: f32, c: Color) {
    for k in 0..4 {
        let h = 1.0 + 2.0 * k as f32;
        list.rect(white, Vec2::new(tip.x - dir * k as f32 - if dir > 0.0 { 1.0 } else { 0.0 }, tip.y - k as f32), Vec2::new(1.0, h), c);
    }
}

/// 1.4.1 : onglets des univers : nom et personnages debloques ; l'onglet ouvert en dore, les touches
/// pour changer d'univers aux deux bouts de la ligne du titre.
#[allow(clippy::too_many_arguments)]
fn draw_tabs(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, profile: &Profile, page: usize, focus: bool, keys: Option<(String, String)>) {
    let atlas = &ctx.atlas;
    let (white, main) = (&atlas.white, atlas.font("main"));
    let mouse = (ctx.input.last_device == engine::input::Device::Mouse && ctx.input.mouse_inside).then(|| ctx.mouse_ui());
    let names = page_names(lang);
    let rects = tab_rects(main, lang, ctx.view);
    for (k, (&(p, s), name)) in rects.iter().zip(&names).enumerate() {
        let on = k == page;
        let hot = !on && mouse.is_some_and(|m| m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y);
        list.rect(white, p, s, with_alpha(BACK, if on || hot { 0.95 } else { 0.7 }));
        if on && focus {
            crate::hub::focus_frame(list, ctx, p, s);
        } else if on {
            frame_rect(list, white, p, s, with_alpha(GOLD, 0.9));
        } else if hot {
            list.rect(white, p, s, [1.0, 1.0, 1.0, 0.08]);
            frame_rect(list, white, p, s, with_alpha(SOFT, 0.7));
        }
        list.probe_panel(p, s, "univers");
        let ids = page_of(content, profile, k).0;
        let open = ids.iter().filter(|id| unlocked(content, &content.characters[*id], profile)).count();
        // coupe a la lettre (le japonais n'a pas d'espaces ou couper)
        let shown = crate::worldboard::clip(main, name, s.x - 6.0);
        let cx = p.x + s.x * 0.5;
        text(
            list,
            main,
            &shown,
            Vec2::new(cx, p.y + 1.0),
            1.0,
            if on {
                GOLD
            } else if hot {
                WHITE
            } else {
                SOFT
            },
            Align::Center,
        );
        text(
            list,
            main,
            &if k == PICK_PAGE { ids.len().to_string() } else { format!("{open}/{}", ids.len()) },
            Vec2::new(cx, p.y + 1.0 + crate::hud::LINE - 2.0),
            1.0,
            if on { WHITE } else { DIMMED },
            Align::Center,
        );
    }
    if let (Some((prev, next)), Some(&(p0, _)), Some(&(pl, sl))) = (keys, rects.first(), rects.last()) {
        // fleche dessinee puis la touche, au milieu de la hauteur du titre
        let y = 17.0;
        let mid = crate::hud::mid_y(main, y, 0.0, 1.0);
        arrow(list, white, Vec2::new(p0.x + 2.0, y), -1.0, SOFT);
        text(list, main, &prev, Vec2::new(p0.x + 9.0, mid), 1.0, SOFT, Align::Left);
        let x1 = pl.x + sl.x;
        arrow(list, white, Vec2::new(x1 - 2.0, y), 1.0, SOFT);
        text(list, main, &next, Vec2::new(x1 - 9.0, mid), 1.0, SOFT, Align::Right);
    }
}

/// `browse` : couleur regardee du personnage selectionne (pas encore achetee : grisee, avec son prix).
/// `top` : premiere ligne visible de la grille ; `lock` : personnage valide, choix de sa couleur.
/// `keys` : touches univers precedent / suivant de l'appareil utilise (rien au tactile).
/// `fit` : la grille sert a choisir a qui le donner (`crate::custom`) ; ceux qui le portent sont encadres en vert.
/// `custom_label` : bouton du menu Personnalisation (raccourci, absent quand on en vient avec `fit`).
#[allow(clippy::too_many_arguments)]
pub fn draw_select(
    list: &mut DrawList,
    ctx: &Ctx,
    lang: &Lang,
    content: &Content,
    meta: &crate::meta::Meta,
    profile: &Profile,
    (page, sel, top, lock): (usize, usize, usize, bool),
    (t, since): (f32, f32),
    browse: Option<usize>,
    query: &Filter,
    keys: Option<(String, String)>,
    fit: Option<&custom::Fit>,
    custom_label: &str,
) {
    let ids = &visible(content, meta, lang, profile, page, query);
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.55]);
    let form = &shape(content, profile, page, query, ids.len());
    let l = grid_layout(view, form, follow(view, form, sel, top));
    let title = fit.map_or_else(|| lang.get("ui.characters").to_string(), |f| lang.get("ui.custom.who").replace("{s}", &custom::fit_name(lang, f)));
    let big = main.measure(&title) as f32 * 2.0 <= view.x - 28.0;
    text(list, main, &title, Vec2::new(view.x * 0.5, if big { 3.0 } else { 9.0 }), if big { 2.0 } else { 1.0 }, WHITE, Align::Center);
    // 1.2.1 : barre de defilement entre la grille et le panneau
    if let Some((x, top, h)) = grid_bar(&l) {
        crate::hub::scrollbar(list, white, x, top, h, l.top, l.fit, l.rows.len());
    }
    let rt = ctx.real_time as f32;
    let on = sel == ids.len() + 1;
    if query.is_empty() {
        draw_tabs(list, ctx, lang, content, profile, page, on, keys);
    } else {
        // recherche : une seule barre (nom cherche, personnages debloques parmi les trouves)
        let (tp, ts) = l.tabs;
        list.rect(white, tp, ts, with_alpha(BACK, if on { 0.95 } else { 0.8 }));
        frame_rect(list, white, tp, ts, with_alpha(GOLD, if on { 0.0 } else { 0.35 }));
        if on {
            crate::hub::focus_frame(list, ctx, tp, ts);
        }
        list.probe_panel(tp, ts, "univers");
        let open_n = ids.iter().filter(|id| unlocked(content, &content.characters[*id], profile)).count();
        let count = format!(" ({open_n}/{})", ids.len());
        let all = format!("{} : {}", lang.get("ui.search"), query.summary(lang));
        let label = format!("{}{count}", crate::worldboard::clip(main, &all, ts.x - 16.0 - main.measure(&count) as f32));
        text(list, main, &label, Vec2::new(tp.x + ts.x * 0.5, crate::hud::mid_y(main, tp.y, ts.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    }
    // titres des series, suivis d'un filet
    let heads = if l.heads.is_empty() { Vec::new() } else { page_of(content, profile, page).1 };
    for &(p, h) in &l.heads {
        let title = lang.get(&heads[h].1).replace("{m}", &format!("{WANTED_BANK}"));
        let title = crate::worldboard::clip(main, &title, l.end.x - p.x);
        text(list, main, &title, Vec2::new(p.x, crate::hud::mid_y(main, p.y, HEAD - 2.0, 1.0)), 1.0, GOLD, Align::Left);
        let x = p.x + main.measure(&title) as f32 + 6.0;
        list.rect(white, Vec2::new(x, p.y + 8.0), Vec2::new((l.end.x - x).max(0.0), 1.0), with_alpha(GOLD, 0.25));
    }
    // grille : chaque personnage de face ; celui sous le curseur marche
    for (j, &(p, s)) in l.cells.iter().enumerate() {
        let k = l.first + j;
        let id = &ids[k];
        let def = &content.characters[id];
        let open = unlocked(content, def, profile);
        let on = k == sel;
        list.rect(white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
        let wears = open && fit.is_some_and(|f| custom::wears(content, profile, f, id));
        if wears {
            list.rect(white, p, s, with_alpha(crate::hub::GREEN, 0.14));
            frame_rect(list, white, p + Vec2::ONE, s - Vec2::splat(2.0), with_alpha(crate::hub::GREEN, 0.9));
        } else if open {
            frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.0 } else { 0.25 }));
        }
        if on {
            list.set(Space::Ui, Blend::Add);
            list.rect(white, p + Vec2::ONE, s - Vec2::splat(2.0), [1.0, 0.85, 0.4, 0.08 + 0.05 * (rt * 4.0).sin()]);
            list.set(Space::Ui, Blend::Alpha);
            crate::hub::focus_frame(list, ctx, p, s);
        }
        if let Some(a) = atlas.find(&def.sprite, "walk_down") {
            let f = atlas.frame(a, if on && open { t } else { 0.0 });
            let sc = list_scale(tallest(atlas.anim(a)), s.y - 4.0, l.scale);
            let mut prm = Params::default().scale(Vec2::splat(sc));
            if !open {
                // silhouette grisee, lisible sur le fond sombre de la case
                prm = prm.flash([0.24, 0.22, 0.32], 1.0);
            }
            let bob = if on && open { ((t * 6.0).sin() * 1.0).round() } else { 0.0 };
            list.frame(f, Vec2::new(p.x + s.x * 0.5, p.y + s.y - 4.0 + bob).round(), &prm);
        }
        if !open {
            crate::stages::padlock(list, white, p + Vec2::new(s.x - 10.0, 3.0), with_alpha(DIMMED, 0.9));
        }
        if profile.fav_chars.contains(id) {
            crate::charfind::star(list, white, p + Vec2::new(4.0, s.y - 13.0), true);
        }
        if open && def.wanted {
            // recherche : rubis rouge qui pulse dans le coin oppose
            small_rupee(list, white, p + Vec2::splat(4.0), 0.75 + 0.25 * (rt * 3.0 + k as f32).sin());
        }
        if open && profile.new_chars.contains(id) {
            // pas encore joue : etincelle verte dans le coin
            let a = 0.6 + 0.4 * (rt * 5.0 + k as f32).sin();
            let c = p + Vec2::new(s.x - 6.0, 5.0);
            list.set(Space::Ui, Blend::Add);
            list.rect(white, c - Vec2::new(2.0, 0.0), Vec2::new(5.0, 1.0), [0.4, 1.0, 0.5, a]);
            list.rect(white, c - Vec2::new(0.0, 2.0), Vec2::new(1.0, 5.0), [0.4, 1.0, 0.5, a]);
            list.set(Space::Ui, Blend::Alpha);
        }
    }
    // Retour
    let (bp, bs) = l.back;
    let on = sel == ids.len();
    list.rect(white, bp, bs, with_alpha(BACK, if on { 0.95 } else { 0.8 }));
    if on {
        crate::hub::focus_frame(list, ctx, bp, bs);
    }
    list.probe_panel(bp, bs, "retour");
    let ty = crate::hud::mid_y(main, bp.y, bs.y, 1.0);
    text(list, main, lang.get("ui.back"), Vec2::new(bp.x + bs.x * 0.5, ty), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    crate::hub::draw_search(list, ctx, lang.get("ui.search"), l.search, sel == crate::hub::SEARCH_ROW);
    let side_on = sel == crate::hub::AURA_ROW;
    match fit {
        Some(f) if f.tab == custom::AURA => {
            let all = profile.auras.is_empty() && profile.aura == f.id;
            crate::aura::draw_button(list, ctx, lang.get("ui.custom.all"), l.aura, side_on, all);
        }
        Some(_) => {}
        None => crate::aura::draw_button(list, ctx, custom_label, l.aura, side_on, false),
    }
    if page == PICK_PAGE && query.is_empty() {
        // la regle des recherches sous les boutons, et l'affiche du personnage choisi a cote ; chacune si elle tient
        let (x0, x1) = (12.0, l.panel.0.x - 12.0);
        let top = (bp.y + bs.y + 8.0).round();
        let room = view.y - 8.0 - top;
        let shown = ids.get(sel).filter(|id| content.characters[*id].wanted).or(ids.first());
        let poster = room >= POSTER.y && shown.is_some_and(|id| content.characters[id].wanted);
        let x1 = if poster { x1 - POSTER.x - 12.0 } else { x1 };
        let rule = lang.get("ui.wanted_help").replace("{m}", &format!("{WANTED_BANK}")).replace("{n}", &WANTED_COUNT.to_string());
        let lines = wrap(main, &rule, x1 - x0, 1.0);
        let high = lines.len() as f32 * crate::hud::LINE;
        if high <= room {
            let mut y = if poster { (top + (room.min(POSTER.y) - high) * 0.5).round() } else { top };
            for line in lines {
                text(list, main, &line, Vec2::new(((x0 + x1) * 0.5).round(), y), 1.0, SOFT, Align::Center);
                y += crate::hud::LINE;
            }
        }
        if poster {
            let c = Vec2::new(x1 + 12.0 + POSTER.x * 0.5, top + POSTER.y * 0.5).round();
            // controle des ecrans : l'affiche est un bloc ; ses textes, ecrits dessus, n'y sont pas compares
            let probe = list.probe.take();
            draw_poster(list, ctx, lang, content, shown.map(String::as_str), c, 1.0, 0.02 * (rt * 1.3).sin(), None);
            list.probe = probe;
            list.probe_block(c - POSTER * 0.5, POSTER, "affiche wanted");
        }
    }

    // fiche du personnage
    let (pp, ps) = l.panel;
    list.rect(white, pp, ps, with_alpha(BACK, 0.92));
    frame_rect(list, white, pp + Vec2::splat(2.0), ps - Vec2::splat(4.0), with_alpha(GOLD, 0.7));
    list.probe_panel(pp, ps, "panneau du personnage");
    let k = sel.min(ids.len().saturating_sub(1));
    let Some(id) = ids.get(k) else { return };
    let open = unlocked(content, &content.characters[id], profile);
    // tel que le joueur l'a modifie ; menu Personnalisation : avec ce qu'il s'apprete a lui donner
    let def = &*custom::worn(content, meta, profile, id, fit);
    let x = pp.x + 12.0;
    let w = ps.x - 24.0;
    let title = if open { name(lang, id) } else { lang.get("ui.locked").to_string() };
    let big = main.measure(&title) as f32 * 2.0 <= w;
    let title = if open && profile.new_chars.contains(id) { crate::hud::hl_new(&title) } else { title };
    let tsc = if big { 2.0 } else { 1.0 };
    text(list, main, &title, Vec2::new(pp.x + ps.x * 0.5, pp.y + 2.0 + if big { 0.0 } else { 6.0 }), tsc, if open { GOLD } else { DIMMED }, Align::Center);
    let (bp, bsize, sc) = portrait_box(&l);
    let (bw, bh) = (bsize.x, bsize.y);
    list.rect(white, bp, bsize, [0.0, 0.0, 0.0, 0.35]);
    frame_rect(list, white, bp, bsize, with_alpha(GOLD, 0.35));
    // personnage recherche : la pastille du bonus occupe le coin gauche du cadre
    let side = if open && def.wanted { 24.0 } else { 0.0 };
    list.probe_block(bp + Vec2::new(side, 0.0), bsize - Vec2::new(34.0 + side, 0.0), "portrait");
    let mx = bp.x + bw + 8.0;
    draw_stats(list, main, lang, profile.char_log.get(id).copied().unwrap_or_default(), (Vec2::new(mx, bp.y + 2.0), Vec2::new(x + w - mx, bh)));
    // 1.5.1 : favori : etoile dans le coin du portrait, sa touche a cote
    let (fp, fs) = fav_button(&l);
    let mouse = (ctx.input.last_device == engine::input::Device::Mouse && ctx.input.mouse_inside).then(|| ctx.mouse_ui());
    if mouse.is_some_and(|m| m.x >= fp.x && m.y >= fp.y && m.x < fp.x + fs.x && m.y < fp.y + fs.y) {
        list.rect(white, fp, fs, [1.0, 1.0, 1.0, 0.12]);
    }
    crate::charfind::star(list, white, fp + Vec2::splat(5.0), profile.fav_chars.contains(id));
    let key = match ctx.input.last_device {
        engine::input::Device::Touch => "",
        engine::input::Device::Gamepad => "L2",
        _ => "N",
    };
    text(list, main, key, Vec2::new(fp.x - 1.0, crate::hud::mid_y(main, fp.y, fs.y, 1.0)), 1.0, DIMMED, Align::Right);
    // 1.2.3 : de face au repos ; en arrivant sur un personnage (`since`), un tour (profil, dos, profil), puis de face
    let turn = if since < 1.4 * 4.0 { (since / 1.4) as usize } else { 0 };
    let (anim, side) = match turn {
        0 => ("walk_down", 0),
        1 => ("walk_side", 1),
        2 => ("walk_up", 0),
        _ => ("walk_side", -1),
    };
    let shown = shown_skin(def, profile, id, meta, browse);
    let sprite = def.skins.get(shown).map_or(def.sprite.as_str(), |s| s.0.as_str());
    let price = skin_price(meta, profile, sprite);
    // le profil d'origine regarde a gauche ou a droite selon la planche
    let flip = match side {
        1 => def.side_faces_left,
        -1 => !def.side_faces_left,
        _ => false,
    };
    // profil retourne : son dessin vu de l'autre cote s'il existe (chapeau de Shaco)
    let found = if flip { atlas.find(sprite, "walk_side_flip").or_else(|| atlas.find(sprite, anim)) } else { atlas.find(sprite, anim) };
    if let Some(a) = found {
        let f = atlas.frame(a, t);
        // un geant est reduit : il touchait le nom au-dessus (1.3.0)
        let h = tallest(atlas.anim(a));
        let mut sc = list_scale(h, bh - 5.0, sc);
        // son aura autour de lui (menu Personnalisation : celle qu'on lui donne)
        let aura = match fit.filter(|f| f.tab == custom::AURA) {
            Some(f) => crate::aura::find(&f.id),
            None => custom::aura(profile, id),
        };
        let aura = aura.filter(|_| open && price.is_none());
        // ses flammes montent de 8 px au-dessus de lui
        if aura.is_some() {
            sc = list_scale(h + 8.0, bh + 2.0, sc);
        }
        let mut prm = Params::default().scale(Vec2::splat(sc)).flip(flip);
        if !open {
            prm = prm.flash([0.08, 0.06, 0.14], 1.0);
        } else if price.is_some() {
            // couleur pas encore achetee : grisee (on voit la tenue, sans la porter)
            prm = prm.flash([0.42, 0.42, 0.48], 0.55).color([1.0, 1.0, 1.0, 0.75]);
        }
        let at = Vec2::new(bp.x + bw * 0.5, bp.y + bh - 4.0).round();
        if let Some(a) = aura {
            crate::aura::draw_hero(list, Space::Ui, white, f, at, flip, a, rt, None, sc, false);
        }
        list.frame(f, at, &prm);
        if let Some(a) = aura {
            crate::aura::draw_hero(list, Space::Ui, white, f, at, flip, a, rt, None, sc, true);
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    let mut y = bp.y + bh + 8.0;
    // bouton des couleurs : fleches dessinees aux deux bouts, nom centre (verifie par --uicheck)
    if let Some(f) = fit.filter(|_| open) {
        // ce que fait la validation
        let (key, c) = match custom::wears(content, profile, f, id) {
            true if custom::fixed(content, profile, f, id) => ("ui.custom.already", DIMMED),
            true => ("ui.custom.take", crate::hub::GREEN),
            false => ("ui.custom.put", GOLD),
        };
        text(list, main, lang.get(key), Vec2::new(pp.x + ps.x * 0.5, y - 2.0), 1.0, c, Align::Center);
        y += crate::hud::LINE + 2.0;
    } else if let Some((cp, cs)) = skin_button(ctx, content, profile, ids, sel) {
        let all: Vec<usize> = (0..def.skins.len()).collect();
        let n = all.len();
        let cur = shown;
        let phase = rt / 1.6;
        // couleur pas achetee : le bouton reste sur elle (sinon il passe d'une couleur a l'autre)
        let (a, b) = if price.is_some() { (cur, cur) } else { (all[(phase as usize) % n], all[(phase as usize + 1) % n]) };
        let u = ((phase.fract() - 0.5) * 2.0).clamp(0.0, 1.0);
        let u = u * u * (3.0 - 2.0 * u);
        let ca = skin_rgb(&def.skins[a].1);
        let cb = skin_rgb(&def.skins[b].1);
        let breath = 0.75 + 0.25 * (rt * 2.4).sin();
        let fill = [
            (ca[0] + (cb[0] - ca[0]) * u) * breath,
            (ca[1] + (cb[1] - ca[1]) * u) * breath,
            (ca[2] + (cb[2] - ca[2]) * u) * breath,
            0.9,
        ];
        list.rect(white, cp, cs, fill);
        list.rect(white, cp + Vec2::ONE, cs - Vec2::splat(2.0), [0.0, 0.0, 0.0, 0.35]);
        frame_rect(list, white, cp, cs, with_alpha(WHITE, 0.6 + 0.3 * breath));
        if lock {
            // choix de la couleur en cours : cadre dore qui pulse autour du bouton
            frame_rect(list, white, cp - Vec2::splat(2.0), cs + Vec2::splat(4.0), with_alpha(GOLD, 0.55 + 0.45 * (rt * 5.0).sin().abs()));
        }
        list.probe_panel(cp, cs, "couleur");
        let mid = (cp.y + cs.y * 0.5).floor();
        arrow(list, white, Vec2::new(cp.x + 5.0, mid), -1.0, WHITE);
        arrow(list, white, Vec2::new(cp.x + cs.x - 5.0, mid), 1.0, WHITE);
        let c = lang.get(&format!("skin.{}", def.skins[cur].1));
        let ty = crate::hud::mid_y(main, cp.y, cs.y, 1.0);
        text(list, main, c, Vec2::new(cp.x + cs.x * 0.5, ty), 1.0, if price.is_some() { DIMMED } else { WHITE }, Align::Center);
        // pas achetee : prix (rouge s'il manque des rubis) et « A : acheter » sous le bouton
        let hint = match price {
            Some(p) => {
                let key = if p <= profile.rupees { "ui.skin_buy_hint" } else { "ui.skin_buy_short" };
                lang.get(key).replace("{n}", &p.to_string())
            }
            // personnage valide : couleur avec les fleches (ou le bouton), validation au clavier ou au clic
            None if lock && ctx.input.last_device == engine::input::Device::Mouse => lang.get("ui.skin_pick_mouse").to_string(),
            None if lock => lang.get("ui.skin_pick").to_string(),
            None => lang.get("ui.skin_keys").to_string(),
        };
        let hc = match price {
            Some(p) if p > profile.rupees => crate::hub::RED,
            Some(_) => rgb(248, 216, 88),
            None => DIMMED,
        };
        text(list, main, &hint, Vec2::new(cp.x + cs.x * 0.5, cp.y + cs.y + 3.0), 1.0, hc, Align::Center);
        y = cp.y + cs.y + 18.0;
    }
    let bottom = pp.y + ps.y - 10.0;
    if !open {
        for line in wrap(main, &hint(lang, def, profile), w, 1.0) {
            text(list, main, &line, Vec2::new(x, y), 1.0, SOFT, Align::Left);
            y += crate::hud::LINE;
        }
        if let Some((a, b)) = progress(content, def, profile).filter(|p| p.1 > 1) {
            let s = format!("{a} / {b}");
            text(list, main, &s, Vec2::new(x, y), 1.0, GOLD, Align::Left);
        }
        return;
    }
    if def.wanted {
        // pastille dans le coin du portrait (rubis + bonus) : la fiche garde sa place pour la description
        let (bx, _, _) = portrait_box(&l);
        if let Some(a) = atlas.find("icon_rupees", "0") {
            list.frame(atlas.frame(a, 0.0), bx + Vec2::new(12.0, 10.0), &Params::default());
        }
        // sous son rubis : un grand personnage remplit le portrait
        let s = format!("x{:.1}", WANTED_BANK);
        text(list, main, &s, bx + Vec2::new(12.0, 17.0), 1.0, rgb(255, 140, 90), Align::Center);
    }
    // bonus et malus compris (1.4.0 : meme base pour tous)
    let (hp, speed, _) = effective(def);
    let mut rows: Vec<(String, String)> = vec![
        // memes couleurs que les fiches de la Collection (coeurs, vitesse)
        (crate::hud::tag(crate::hud::C_HP, lang.get("ui.char_health")), crate::hud::tag(crate::hud::C_HP, &format!("{}", hp / 10.0))),
        (crate::hud::tag(crate::hud::C_MOVE, lang.get("ui.char_speed")), crate::hud::tag(crate::hud::C_MOVE, &format!("{}", speed.round() as u32))),
    ];
    let weapon = lang.get(&format!("weapon.{}.name", def.weapon)).to_string();
    rows.push((lang.get("ui.char_weapon").to_string(), weapon));
    let n = rows.len();
    for (r, (label, value)) in rows.into_iter().enumerate() {
        if y + 12.0 > bottom {
            return;
        }
        let lw = text(list, main, &label, Vec2::new(x, y), 1.0, DIMMED, Align::Left);
        // arme donnee par le joueur : en dore, comme le lot de statistiques
        let own = r + 1 == n && (custom::rearmed(content, profile, id) || fit.is_some_and(|f| f.tab == custom::WEAPON));
        let vw = text(list, main, &value, Vec2::new(x + w, y), 1.0, if own { GOLD } else { WHITE }, Align::Right);
        // arme de depart : son icone devant le nom, si elle tient entre le libelle et le nom
        if r + 1 == n && lw + vw + 22.0 <= w {
            let icon = content.weapon_index(&def.weapon).and_then(|i| atlas.find(&content.weapons[i as usize].icon, "0"));
            if let Some(a) = icon {
                let at = Vec2::new((x + w - vw - 12.0).round(), y + 6.0);
                list.frame(atlas.frame(a, 0.0), at, &Params::default());
                list.probe_block(at - Vec2::splat(8.0), Vec2::splat(16.0), "icone de l'arme");
            }
        }
        y += crate::hud::LINE;
    }
    // bonus sur deux colonnes quand ils y tiennent (la description garde sa place, 1.3.0)
    let stats: Vec<String> = def.stats.iter().map(|&(s, v)| menus::stat_fx(lang, s, v)).collect();
    // le lot que le joueur lui a donne (ou lui essaie)
    let set = match fit.filter(|f| f.tab == custom::STATS) {
        Some(f) => Some(custom::fit_name(lang, f)),
        None => custom::set_name(lang, meta, profile, id),
    };
    if let Some(s) = set.filter(|_| y + 12.0 + crate::hud::LINE <= bottom) {
        text(list, main, &s, Vec2::new(x, y), 1.0, GOLD, Align::Left);
        y += crate::hud::LINE;
    }
    let half = ((w - 8.0) * 0.5).floor();
    let cols = if stats.len() > 1 && stats.iter().all(|s| main.measure(s) as f32 <= half) { 2 } else { 1 };
    for row in stats.chunks(cols) {
        if y + 12.0 > bottom {
            return;
        }
        for (k, line) in row.iter().enumerate() {
            text(list, main, line, Vec2::new(x + k as f32 * (half + 8.0), y), 1.0, WHITE, Align::Left);
        }
        y += crate::hud::LINE;
    }
    y += 3.0;
    // 1.4.2 : la plus longue description qui tient en entier (avant : coupee au bas du cadre)
    let room = if y + 12.0 > bottom { 0 } else { ((bottom - 12.0 - y) / crate::hud::LINE) as usize + 1 };
    let variants = desc_variants(lang, def);
    let lines = variants.iter().map(|d| wrap(main, d, w, 1.0)).find(|l| l.len() <= room).unwrap_or_default();
    for line in lines {
        text(list, main, &line, Vec2::new(x, y), 1.0, SOFT, Align::Left);
        y += crate::hud::LINE;
    }
}

#[cfg(test)]
mod tests {
    use super::{follow, grid_layout, input_select};
    use crate::menus::NavIn;
    use crate::profile::Profile;
    use engine::Vec2;
    use sim::pickups::PickupKind;

    /// La souris choisit une case visible sans faire defiler la grille ; fleches et molette la font
    /// defiler d'une ligne a la fois.
    #[test]
    fn grid_scrolls_with_cursor_not_mouse() {
        let view = Vec2::new(480.0, 270.0);
        let n = 60;
        let l = grid_layout(view, n, 0);
        assert!(l.fit < n.div_ceil(l.cols), "la grille defile a cette taille");
        let low = (l.fit - 1) * l.cols;
        assert_eq!(follow(view, n, low, 0), 0);
        assert_eq!(follow(view, n, low + l.cols, 0), 1);
        assert_eq!(follow(view, n, n, 3), 3, "Retour ne fait pas defiler");
        // survol de la derniere ligne visible : choisie, grille immobile
        let (p, s) = l.cells[low];
        let (mut sel, mut top) = (0, 0);
        let nav = NavIn { hover: Some(p + s * 0.5), mouse: p + s * 0.5, ..Default::default() };
        input_select(&nav, view, n, &mut sel, &mut top, (0, &[]));
        assert_eq!((sel, top), (low, 0));
        // fleche bas : une ligne plus bas, la grille suit d'une ligne
        let nav = NavIn { down: true, ..Default::default() };
        input_select(&nav, view, n, &mut sel, &mut top, (0, &[]));
        assert_eq!((sel, top), (low + l.cols, 1));
        // 1.5.5 : bas et droite ensemble : une diagonale ; au bord, elle ne fait pas le tour de la rangee
        for (from, right, to) in [(low, true, low + l.cols + 1), (low, false, low + l.cols)] {
            let nav = NavIn { down: true, right, left: !right, ..Default::default() };
            let (mut sel, mut top) = (from, 0);
            input_select(&nav, view, n, &mut sel, &mut top, (0, &[]));
            assert_eq!(sel, to);
        }
        // molette : la grille et le choix descendent ensemble
        let nav = NavIn { wheel: 1, ..Default::default() };
        input_select(&nav, view, n, &mut sel, &mut top, (0, &[]));
        assert_eq!((sel, top), (low + 2 * l.cols, 2));
    }

    /// 1.5.5 : series titrees : chaque titre existe dans toutes les langues, fleches et defilement passent par toutes les cases.
    #[test]
    fn series_titles_and_moves() {
        let c = content();
        let p = Profile::default();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/lang");
        let langs: Vec<String> = ["fr", "en", "es", "de", "it", "pt", "ja"].iter().map(|l| std::fs::read_to_string(root.join(format!("{l}.ron"))).unwrap()).collect();
        for page in 1..super::PAGES {
            let (ids, heads) = super::page_of(&c, &p, page);
            for (_, key) in &heads {
                assert!(langs.iter().all(|t| t.contains(&format!("\"{key}\":"))), "{key}");
            }
            let shape = super::Shape { n: ids.len(), starts: heads.iter().map(|h| h.0).collect(), cols: None };
            for (x, y) in crate::uicheck::VIEWS {
                let view = Vec2::new(x, y);
                let (mut sel, mut top, mut seen) = (0, 0, 0);
                loop {
                    let l = grid_layout(view, &shape, top);
                    assert!(sel >= l.first && sel < l.first + l.cells.len(), "page {page} {x}x{y} : case {sel} visible");
                    assert!(l.cells.iter().all(|(p, s)| p.y + s.y <= l.back.0.y) && l.back.0.y + 20.0 <= y, "page {page} {x}x{y}");
                    seen += 1;
                    input_select(&NavIn { down: true, ..Default::default() }, view, &shape, &mut sel, &mut top, (0, &[]));
                    if sel >= shape.n {
                        break;
                    }
                }
                assert_eq!(seen, grid_layout(view, &shape, 0).rows.len(), "page {page} {x}x{y}");
            }
        }
    }
    use sim::{Event, World};
    use std::path::Path;

    fn content() -> sim::defs::Content {
        crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    /// 1.5.4 : images d'une animation prises sur deux lignes de la planche : le heros sautait d'une ligne, hors de sa case.
    #[test]
    fn every_character_has_a_look() {
        // 1.7.1 : la page du defi du jour s'ouvre aussi pour un personnage sans autre tenue (joueur qui a des auras)
        let c = content();
        assert!(c.characters.values().any(|d| d.skins.is_empty()));
        for (id, d) in &c.characters {
            let n = super::looks(d).len();
            assert!(super::skin(d, &Default::default(), id, &Default::default()) < n, "{id}");
            for view in crate::uicheck::VIEWS {
                let nav = crate::menus::NavIn { down: true, ..Default::default() };
                assert!(matches!(crate::present::dress_input(&nav, engine::Vec2::new(view.0, view.1), n, 0, true), crate::present::DressAct::Aura(true)), "{id}");
            }
        }
    }

    #[test]
    fn feet_stay_on_the_ground() {
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gen/atlas.ron")).unwrap();
        let atlas: assetkit::meta::AtlasMeta = ron::from_str(&text).unwrap();
        let mut bad = Vec::new();
        for (id, d) in &content().characters {
            for s in std::iter::once(&d.sprite).chain(d.skins.iter().map(|s| &s.0)) {
                for (name, a) in atlas.sprites.get(s).into_iter().flatten().filter(|a| a.0.starts_with("walk_") || a.0.starts_with("idle_")) {
                    let low = a.frames.iter().map(|f| f.h as i32 - f.py as i32);
                    let (min, max) = (low.clone().min().unwrap_or(0), low.max().unwrap_or(0));
                    if max - min > 14 {
                        bad.push(format!("{id} : {s} {name} {min}..{max}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn wanted_daily_and_after_win() {
        let mut c = content();
        let mut p = Profile::new();
        p.stages.entry("hyrule_field".into()).or_default().wins = 1;
        p.totals.kills = 100_000;
        let open: Vec<String> = super::roster(&c).into_iter().filter(|id| super::unlocked(&c, &c.characters[id], &p)).collect();
        assert!(open.len() > super::WANTED_COUNT, "{open:?}");
        // le moins joue passe en premier : tous les autres ont deja ete joues
        for id in &open[1..] {
            p.char_runs.insert(id.clone(), 3);
        }
        assert!(super::refresh_wanted(&c, &mut p, 100));
        assert_eq!(p.wanted.len(), super::WANTED_COUNT);
        assert!(p.wanted.contains(&open[0]));
        let first = p.wanted.clone();
        // meme jour ou horloge qui recule : rien ne change ; meme tirage pour ce profil et ce jour
        assert!(!super::refresh_wanted(&c, &mut p, 100) && !super::refresh_wanted(&c, &mut p, 99));
        let mut q = p.clone();
        q.wanted.clear();
        q.wanted_day = 0;
        super::refresh_wanted(&c, &mut q, 100);
        assert_eq!(q.wanted, first);
        // victoire avec un recherche : remplace a sa place par un autre
        let won = p.wanted[2].clone();
        super::wanted_won(&c, &mut p, &won);
        assert_eq!(p.wanted.len(), super::WANTED_COUNT);
        assert!(!p.wanted.contains(&won) && p.wanted[2] != won);
        super::apply_skins(&mut c, &p, &Default::default());
        // Selection : les recherches d'abord, puis les favoris et les plus joues, chacun une fois
        let (fav, most) = (p.wanted[0].clone(), open.iter().find(|id| !p.wanted.contains(id)).unwrap().clone());
        p.fav_chars.extend([fav, "mario".into()]);
        p.char_log.insert(most.clone(), crate::charstats::CharStats { runs: 9, wins: 1, best: 5 });
        let (ids, heads) = super::page_of(&c, &p, super::PICK_PAGE);
        assert_eq!((ids.len(), heads.iter().map(|h| h.0).collect::<Vec<_>>()), (super::WANTED_COUNT + 2, vec![0, 8, 9]));
        assert_eq!((ids[8].as_str(), &ids[9]), ("mario", &most));
        assert!(super::refresh_wanted(&c, &mut p, 101));
    }

    /// 1.5.1 : dans chaque liste (choix, portrait, recherche, podium), chaque personnage et chacune de ses couleurs ont l'echelle
    /// de la liste ; un geant reduit reste a peu pres aussi grand que les autres (26 px). Un nouveau personnage trop haut fait
    /// echouer ce test : rogner le vide au-dessus de lui, ou agrandir les cases.
    #[test]
    fn every_hero_has_the_size_of_its_list() {
        let c = content();
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gen/atlas.ron")).unwrap();
        let atlas: assetkit::meta::AtlasMeta = ron::from_str(&text).unwrap();
        for d in c.characters.values() {
            for s in std::iter::once(&d.sprite).chain(d.skins.iter().map(|x| &x.0)) {
                let h = super::tallest(&atlas.sprites[s]["walk_down"]);
                // les pieds restent au sol et la tete rebondit : des images de hauteurs differentes calees par le haut dans la
                // planche derivee donnent l'inverse
                for a in ["walk_down", "walk_side", "walk_up"] {
                    let f = &atlas.sprites[s][a].frames;
                    assert!(f.iter().all(|x| x.h == f[0].h) || f.iter().any(|x| x.py != f[0].py), "{s} {a} : tete fixe en marchant");
                }
                let check = |sc: f32, want: f32, place: &str| {
                    assert!(sc == want || h * sc >= 26.0 * want * 0.85, "{s} ({h} px) : x{sc} au lieu de x{want}, {place}");
                    // les flammes d'une aura demandent de la place : un grand personnage y perd une demi-echelle
                    assert!(sc == want || h > 32.0 || place.ends_with("aura"), "{s} ({h} px) : pas un geant, x{sc} au lieu de x{want}, {place}");
                };
                for (x, y) in crate::uicheck::VIEWS {
                    for n in 1..=60 {
                        let l = super::grid_layout(engine::Vec2::new(x, y), n, 0);
                        check(super::list_scale(h, l.cells[0].1.y - 4.0, l.scale), l.scale, "choix du personnage");
                        let (_, b, want) = super::portrait_box(&l);
                        check(super::list_scale(h, b.y - 5.0, want), want, "portrait");
                        check(super::list_scale(h + 8.0, b.y + 2.0, want), want, "portrait avec une aura");
                    }
                }
                check(super::list_scale(h, 33.0, 1.0), 1.0, "apercu de la recherche");
                check(crate::worldboard::podium_scale(h), 1.0, "podium");
            }
        }
    }

    #[test]
    fn characters_load_and_unlock() {
        // 1.5.2 : Link et Zelda gothiques : des la premiere victoire sur Ganon
        {
            let c = content();
            let mut p = Profile::default();
            for id in ["link_gothic", "zelda_gothic"] {
                assert!(!super::unlocked(&c, &c.characters[id], &p));
            }
            let before = p.clone();
            p.bestiary.insert("ganon".into(), 1);
            let new = super::newly_unlocked(&c, &before, &p);
            assert!(["link_gothic", "zelda_gothic"].iter().all(|id| new.iter().any(|n| n == id)), "{new:?}");
            // Koopa Bros. : Kammy ; armees d'Advance Wars : de 10 en 10 boss ; sans rien ajouter a la condition de Ganondorf (rang < 1000)
            let open = |p: &Profile, id: &str| super::unlocked(&c, &c.characters[id], p);
            assert!(!open(&p, "koopa_bros"));
            p.bestiary.insert("kammy".into(), 1);
            assert!(open(&p, "koopa_bros") && c.characters["koopa_bros"].order >= 1000);
            for (k, id) in ["aw_orange", "aw_blue", "aw_yellow", "aw_green", "aw_black"].iter().enumerate() {
                p.totals.bosses = 10 * k as u32 + 9;
                assert!(!open(&p, id) && c.characters[*id].order >= 1000);
                p.totals.bosses += 1;
                assert!(open(&p, id));
            }
            // Chrono Trigger : cinq stages, 26 boss, 22 000 ennemis
            let team = [("crono", "hyrule_castle"), ("marle", "ice_lake"), ("frog", "swamp"), ("ayla", "desert"), ("magus", "dark_palace")];
            let mut q = Profile::default();
            for (id, stage) in team {
                assert!(!open(&q, id) && c.characters[id].order >= 1000);
                q.stages.entry(stage.into()).or_default().wins = 1;
                assert!(open(&q, id));
            }
            assert!(!open(&q, "robo") && !open(&q, "lucca"));
            (q.totals.bosses, q.totals.kills) = (26, 22_000);
            assert!(open(&q, "robo") && open(&q, "lucca"));
            // 1.5.3 : Dragon Quest III (homme et femme ensemble), elfes, pirates, Nayru, Ralph ; marchands, soeur et Paper Mario en boutique
            let mut q = Profile::default();
            let new: Vec<&String> = c.characters.iter().filter(|(_, d)| (1820..1850).contains(&d.order)).map(|x| x.0).collect();
            assert!(new.len() == 28 && !new.iter().any(|id| open(&q, id)));
            for m in ["pyramid", "thieves_town", "lost_woods", "swamp"] {
                q.stages.entry(m.into()).or_default().wins = 1;
            }
            assert!(["dq_hero_m", "dq_hero_f", "dq_thief_m", "dq_thief_f", "dq_elf", "nayru"].iter().all(|id| open(&q, id)));
            (q.totals.bosses, q.totals.kills, q.totals.best_level) = (35, 18_000, 40);
            q.bestiary.insert("hinox".into(), 1);
            assert_eq!(new.iter().filter(|id| !open(&q, id)).count(), 6, "restent ceux de la boutique");
            // Gengar : un Gibdo ; Celebi et les Subrosiens : une victoire aux Bois perdus, a la Montagne de la Mort
            for id in ["gengar", "celebi", "subrosian"] {
                assert!(!open(&p, id) && c.characters[id].order >= 1000);
            }
            p.bestiary.insert("gibdo".into(), 1);
            for m in ["lost_woods", "death_mountain"] {
                p.stages.entry(m.into()).or_default().wins = 1;
            }
            assert!(["gengar", "celebi", "subrosian"].iter().all(|id| open(&p, id)));
        }
        let c = content();
        let ids = super::roster(&c);
        assert_eq!(ids.first().map(String::as_str), Some("link"));
        assert!(ids.len() >= 3, "{ids:?}");
        let mut p = Profile::new();
        let before = p.clone();
        assert!(super::unlocked(&c, &c.characters["link"], &p));
        assert!(!super::unlocked(&c, &c.characters["link_minish"], &p));
        p.stages.entry("hyrule_field".into()).or_default().wins = 1;
        p.totals.kills = 5000;
        let new = super::newly_unlocked(&c, &before, &p);
        assert!(new.contains(&"link_minish".to_string()) && new.contains(&"link_capless".to_string()), "{new:?}");
        // Shadow Link : il faut avoir vaincu Ganon
        assert!(!super::unlocked(&c, &c.characters["shadow_link"], &p));
        p.bestiary.insert("ganon".into(), 1);
        assert!(super::unlocked(&c, &c.characters["shadow_link"], &p));
        // Ganondorf : toujours le dernier, debloque seulement quand tous les autres le sont
        assert_eq!(super::roster(&c).into_iter().rfind(|id| c.characters[id].order < 1000).as_deref(), Some("ganondorf"));
        let mut all = Profile::new();
        assert!(!super::unlocked(&c, &c.characters["ganondorf"], &all));
        all.totals.kills = 1_000_000;
        all.totals.bosses = 1000;
        all.totals.best_level = 1000;
        for d in c.characters.values() {
            if let Some(sim::defs::UnlockDef::Win(s)) = &d.unlock {
                all.stages.entry(s.clone()).or_default().wins = 1;
            }
        }
        for e in c.enemy_ids.iter() {
            all.bestiary.insert(e.clone(), 1);
        }
        assert!(super::unlocked(&c, &c.characters["ganondorf"], &all));
        // couleurs : seule la premiere est offerte (0.7.1), les autres s'achetent a la garde-robe
        let mut meta = crate::meta::Meta::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").as_path());
        meta.complete_wardrobe(&c);
        let mut c2 = c.clone();
        p.skins.insert("link_fsa".into(), 1);
        super::apply_skins(&mut c2, &p, &meta);
        assert_eq!(c2.characters["link_fsa"].sprite, c.characters["link_fsa"].skins[0].0, "pas achetee : la couleur par defaut");
        assert_eq!(super::owned_skins(&c.characters["link_fsa"], &p, &meta), vec![0]);
        p.wardrobe.insert("link_fsa_blue".into());
        super::apply_skins(&mut c2, &p, &meta);
        assert_eq!(c2.characters["link_fsa"].sprite, "link_fsa_blue");
        assert!(meta.wardrobe.iter().all(|w| w.cost > 0), "chaque couleur a un prix");
        // 1.1.0 : personnage secret, cache tant que tous les trophees ne sont pas obtenus (pas de boucle :
        // le trophee des personnages ne le compte pas)
        assert!(c2.characters["triforce_trophy"].hidden && !super::roster(&c2).iter().any(|id| id == "triforce_trophy"));
        assert!(!super::unlocked(&c2, &c2.characters["triforce_trophy"], &all));
        assert!(!crate::trophies::all_done(&c2, &meta, &all));
        // 1.7.1 : un personnage par stage de The Minish Cap ; achete du temps de la boutique, il reste au joueur
        let of = |s: &str| c.characters.iter().filter(|(_, d)| matches!(&d.unlock, Some(sim::defs::UnlockDef::Win(w)) if w == s)).map(|(id, _)| id.clone()).collect::<Vec<_>>();
        for s in crate::stages::dlc_ids(&c) {
            let ids = of(&s);
            assert_eq!(ids.len(), 1, "{s}");
            let mut q = Profile::default();
            assert!(!super::unlocked(&c, &c.characters[&ids[0]], &q));
            q.chars_bought.insert(ids[0].clone());
            assert!(super::unlocked(&c, &c.characters[&ids[0]], &q));
            let mut q = Profile::default();
            q.stages.entry(s).or_default().wins = 1;
            assert!(super::unlocked(&c, &c.characters[&ids[0]], &q));
        }
        // 0.6.5 : personnages du Randomizer, chacun dans une page, un tiers en boutique
        let sale = super::for_sale(&c, true);
        assert!(super::for_sale(&c, false).len() < sale.len(), "personnages caches avant la fin du jeu");
        assert!(sale.len() > 50 && sale.windows(2).all(|w| w[0].1 <= w[1].1), "{}", sale.len());
        let paged: usize = (0..super::GROUPS.len()).map(|g| super::group_roster(&c, g).len()).sum();
        assert_eq!(paged, ids.len());
        assert_eq!(super::locate(&c, "mario").map(|l| l.0), Some(2));
        let atlas = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gen/atlas.ron")).unwrap();
        for d in c.characters.values() {
            for (s, _) in d.skins.iter().chain([(d.sprite.clone(), String::new())].iter()) {
                assert!(atlas.contains(&format!("\"{s}\": {{")), "sprite absent de l'atlas : {s}");
            }
        }
        // chaque personnage demarre une partie (sprites, arme de depart, bonus)
        for id in &ids {
            let w = World::new(c.clone(), id, "hyrule_field", 1);
            assert_eq!(w.weapons.len(), 1, "{id}");
            assert!(w.player.max_hp > 0.0);
        }
    }

    #[test]
    fn ultimate_fusion_goes_first() {
        use sim::upgrades::Offer;
        let c = content();
        let max = |w: &mut World, o: Offer| {
            for _ in 0..12 {
                w.apply_offer(o);
            }
        };
        let id = |s: &str| c.weapon_index(s).unwrap();
        let pid = |s: &str| c.passive_index(s).unwrap();
        // sans l'arme de depart (l'epee de Link garderait le bouclier pour la Master Sword)
        let fresh = || {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            w.locked_weapons.clear();
            w.weapons.clear();
            w
        };
        for bag in [false, true] {
            let mut w = fresh();
            w.add_weapon(id("bombs"));
            max(&mut w, Offer::UpgradeWeapon(id("bombs")));
            w.apply_offer(Offer::NewPassive(pid("mirror_shield")));
            max(&mut w, Offer::UpgradePassive(pid("mirror_shield")));
            if bag {
                w.apply_offer(Offer::NewPassive(pid("bomb_bag")));
            }
            let ready = w.evolution_ready().map(|e| e.1);
            if bag {
                // Sac de bombes en main : les bombes attendent le Baril, le bouclier reste libre
                assert_eq!(ready, None);
                assert!(w.ultimate_first(id("bombs")));
                max(&mut w, Offer::UpgradePassive(pid("bomb_bag")));
                assert_eq!(w.evolution_ready().map(|e| e.1), Some(id("powder_keg")));
            } else {
                assert_eq!(ready, Some(id("super_bomb")));
            }
        }
        // epee et Bouclier miroir en main : le bouclier est garde pour la Master Sword, meme sans Sac de bombes
        let mut w = fresh();
        w.add_weapon(id("bombs"));
        max(&mut w, Offer::UpgradeWeapon(id("bombs")));
        w.apply_offer(Offer::NewPassive(pid("mirror_shield")));
        max(&mut w, Offer::UpgradePassive(pid("mirror_shield")));
        assert_eq!(w.evolution_ready().map(|e| e.1), Some(id("super_bomb")), "sans epee : la Super bombe");
        w.add_weapon(id("sword"));
        assert_eq!(w.evolution_ready().map(|e| e.1), None, "epee en main : le bouclier attend la Master Sword");
        let slot = w.weapons.iter().position(|x| x.id == id("sword")).unwrap();
        max(&mut w, Offer::UpgradeWeapon(id("sword")));
        assert_eq!(w.evolution_ready(), Some((slot, id("master_sword"))));
        // 1.4.2 : le bouclier n'est plus montre pour les bombes, ni avant ni apres la Master Sword : leur
        // fusion ultime (Sac de bombes) reste possible
        assert!(w.normal_set_aside(id("bombs"), pid("mirror_shield")));
        assert!(!w.normal_set_aside(id("sword"), pid("mirror_shield")), "l'ultime de l'epee reste montree");
        // 1.6.1 : une fusion rapporte plus que la bourse de rubis qu'elle remplace
        let (gain, had) = (w.content.rules.fusion_rupees, w.player.rupees);
        assert!(gain > w.content.rules.fallback_rupees && gain as u64 == crate::profile::FUSION_RUPEES);
        let reward = w.open_chest(true);
        assert_eq!(reward.evolution, Some((id("sword"), id("master_sword"))));
        let cards = reward.upgrades.iter().filter(|o| **o == Offer::Rupees).count() as u32;
        assert_eq!((w.player.rupees - had, w.player.fused), (gain + cards * w.content.rules.fallback_rupees, gain));
        assert!(!w.partner_free(pid("mirror_shield")));
        assert!(w.normal_set_aside(id("bombs"), pid("mirror_shield")), "pas de « Deja pris » sur les bombes");
        // Baril pas encore debloque : la fusion normale reste la seule, le bouclier pris est bien montre
        let keg = id("powder_keg");
        w.locked_weapons.push(keg);
        assert!(!w.normal_set_aside(id("bombs"), pid("mirror_shield")));

        // 1.4.2, dans l'autre sens : epee, bombes, bouclier et Sac de bombes : chacune va a son ultime, sans dispute
        let mut w = fresh();
        for wid in ["sword", "bombs"] {
            w.add_weapon(id(wid));
            max(&mut w, Offer::UpgradeWeapon(id(wid)));
        }
        for p in ["mirror_shield", "bomb_bag"] {
            w.apply_offer(Offer::NewPassive(pid(p)));
            max(&mut w, Offer::UpgradePassive(pid(p)));
        }
        assert!(w.fusion_waits(id("bombs"), pid("mirror_shield")), "le bouclier n'est pas dispute par les bombes");
        // l'ultime de l'epee montree ; sa fusion normale (Receptacle de coeur) attend derriere, comme celle des bombes
        assert!(!w.normal_set_aside(id("sword"), pid("mirror_shield")) && w.normal_set_aside(id("sword"), pid("heart_container")));
        let mut got: Vec<u16> = w.evolution_choices_all().into_iter().map(|e| e.1).collect();
        got.sort();
        let mut want = vec![id("master_sword"), id("powder_keg")];
        want.sort();
        assert_eq!(got, want);
        // bombes fusionnees en Super bombe avant l'arrivee de l'epee : l'epee voit bien son bouclier pris
        let mut w = fresh();
        w.add_weapon(id("bombs"));
        max(&mut w, Offer::UpgradeWeapon(id("bombs")));
        w.apply_offer(Offer::NewPassive(pid("mirror_shield")));
        max(&mut w, Offer::UpgradePassive(pid("mirror_shield")));
        assert_eq!(w.open_chest(true).evolution, Some((id("bombs"), id("super_bomb"))));
        w.add_weapon(id("sword"));
        assert!(!w.partner_free(pid("mirror_shield")) && !w.normal_set_aside(id("sword"), pid("heart_container")), "l'Epee de combat reste possible");
    }

    #[test]
    fn bobomb_blasts_every_enemy_whatever_the_screen() {
        // ennemis a 100, 400 (visible en 21:9 seulement) et 2000 px : tous souffles, quel que soit l'ecran
        let c = content();
        let soldier = c.enemy_index("soldier_green").unwrap();
        let kills = |half: Vec2| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            w.view_half = half;
            let p = w.player.pos;
            w.spawn_enemy(soldier, p + Vec2::new(100.0, 0.0));
            w.spawn_enemy(soldier, p + Vec2::new(400.0, 0.0));
            w.spawn_enemy(soldier, p + Vec2::new(2000.0, 0.0));
            w.screen_clear(p);
            w.horde.hp.iter().filter(|&&h| h <= 0.0).count()
        };
        let (std, wide) = (Vec2::new(320.0, 180.0), Vec2::new(426.5, 180.0));
        assert_eq!(kills(std), 3);
        assert_eq!(kills(wide), 3);
    }

    /// Un coffre ne donne jamais de fee : tout au maximum, ce sont des rubis.
    #[test]
    fn full_chest_gives_rupees_never_a_fairy() {
        use sim::upgrades::Offer;
        let mut w = World::new(content(), "link", "hyrule_field", 3);
        let last = (0..100)
            .map(|_| {
                let r = w.open_chest(true);
                assert!(!r.upgrades.contains(&Offer::Heal), "{r:?}");
                r
            })
            .last()
            .unwrap();
        assert!(last.upgrades.len() == 3 && last.upgrades.iter().all(|o| *o == Offer::Rupees), "{last:?}");
    }

    /// 1.5.2 : bourse de rubis : autant de verts que de rouges ; les rouges vont en banque sans les bonus de fin de partie.
    #[test]
    fn rupee_pouch_gives_green_and_red() {
        let mut w = World::new(content(), "link", "hyrule_field", 3);
        let n = w.content.rules.fallback_rupees;
        w.apply_offer(sim::upgrades::Offer::Rupees);
        w.apply_offer(sim::upgrades::Offer::Heal);
        assert_eq!((w.player.rupees, w.player.red), (n, n));
        w.player.rupees = 1000;
        let with = crate::game::bank_amount(&w.player, true, 2.0);
        w.player.red = 0;
        let bank = crate::game::bank_amount(&w.player, true, 2.0);
        assert_eq!(with - bank, n as u64);
        // 1.6.1 : les rubis d'une fusion n'y vont pas
        (w.player.rupees, w.player.fused) = (1500, 500);
        assert_eq!(crate::game::bank_amount(&w.player, true, 2.0), bank);
        assert!(crate::menus::only_fallback(&[sim::upgrades::Offer::Heal, sim::upgrades::Offer::Rupees]));
        assert!(!crate::menus::only_fallback(&[sim::upgrades::Offer::Heal, sim::upgrades::Offer::NewPassive(0)]));
    }

    #[test]
    fn last_rupees_collected_before_portal() {
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        let far = w.player.pos + engine::Vec2::new(300.0, 0.0);
        w.pickups.spawn(PickupKind::RupeeRed, 20, far, engine::Vec2::ZERO, 0.0);
        w.portal_pending = Some((far, World::PORTAL_DELAY));
        while w.portal.is_none() {
            w.tick(&sim::PlayerInput::default());
        }
        assert!(!(0..w.pickups.len()).any(|i| w.pickups.kind[i].is_rupee()), "rubis ramasses avant la porte");
        // 1.5.1 : porte ouverte, ceux des derniers ennemis viennent aussi ; et ceux encore au sol au moment de la franchir
        let got = w.player.rupees;
        w.pickups.spawn(PickupKind::RupeeRed, 20, w.player.pos + engine::Vec2::new(-250.0, 90.0), engine::Vec2::ZERO, 0.0);
        for _ in 0..180 {
            w.tick(&sim::PlayerInput::default());
        }
        assert_eq!(w.player.rupees, got + 20, "rubis tombe apres l'ouverture");
        w.pickups.spawn(PickupKind::RupeeBlue, 5, w.player.pos + engine::Vec2::new(0.0, -260.0), engine::Vec2::ZERO, 0.0);
        w.player.pos = far;
        w.tick(&sim::PlayerInput::default());
        assert!(w.won && w.player.rupees == got + 25, "porte franchie avec un rubis au sol : {} au lieu de {}", w.player.rupees, got + 25);
    }

    /// 1.5.1 : un rubis laisse tres loin reste a sa place (avant : supprime a 1280 px), se ramasse au retour, et vient en
    /// moins de 3 s avec le filet, a la fin du stage, au voleur vaincu et entre deux etapes du Boss Rush.
    #[test]
    fn far_rupees_stay_and_come_back() {
        use engine::Vec2;
        let c = content();
        let far = [(700.0, 0.0), (1500.0, 0.0), (-4000.0, 900.0), (0.0, 1200.0), (30000.0, -20000.0)].map(|(x, y)| Vec2::new(x, y));
        let still = sim::PlayerInput::default();
        let world = |map: &str| {
            let mut w = World::new(c.clone(), "link", map, 3);
            w.spawning = false;
            w.player.god = true;
            for p in far {
                w.pickups.spawn(PickupKind::RupeeRed, 20, p, Vec2::ZERO, 0.0);
            }
            w.pickups.spawn(PickupKind::Heart, 0, far[1], Vec2::ZERO, 0.0);
            w
        };
        let rupees = |w: &World| (0..w.pickups.len()).filter(|&i| w.pickups.kind[i].is_rupee()).count();
        // une minute plus tard : tous la, au pixel pres ; puis le joueur revient dessus
        let mut w = world("hyrule_field");
        for _ in 0..3600 {
            w.tick(&still);
        }
        assert_eq!(w.pickups.len(), 6, "objets oublies");
        assert!(far.iter().all(|f| w.pickups.pos.iter().any(|p| (*p - *f).length() < 1.0)), "objets deplaces : {:?}", w.pickups.pos);
        w.player.pos = far[1];
        for _ in 0..120 {
            w.tick(&still);
        }
        assert_eq!((rupees(&w), w.player.rupees), (4, 20), "rubis retrouve au retour");
        // filet : meme quand le joueur s'enfuit
        for flee in [false, true] {
            let mut w = world("hyrule_field");
            let at = w.player.pos;
            w.pickups.spawn(PickupKind::Magnet, 0, at, Vec2::ZERO, 0.0);
            let mut t = 0;
            while rupees(&w) > 0 {
                w.tick(&sim::PlayerInput { move_dir: if flee { -Vec2::X } else { Vec2::ZERO }, ..Default::default() });
                t += 1;
                assert!(t < 260, "filet (fuite {flee}) : il reste {} rubis", rupees(&w));
            }
            assert_eq!(w.player.rupees, 100);
        }
        // fin du stage : tout est la quand la porte s'ouvre
        let mut w = world("hyrule_field");
        w.portal_pending = Some((Vec2::new(60.0, 0.0), World::PORTAL_DELAY));
        while w.portal.is_none() {
            w.tick(&still);
        }
        assert_eq!((rupees(&w), w.player.rupees), (0, 100), "fin de partie");
        // Boss Rush : avant l'etape suivante
        let mut w = world("boss_rush");
        w.warp = Some(World::WARP_DELAY);
        while w.warp.is_some() {
            w.tick(&still);
        }
        assert_eq!((rupees(&w), w.player.rupees), (0, 100), "Boss Rush");
        // sol plein : la valeur totale ne change pas et le nouveau rubis tombe sur place
        let mut w = world("hyrule_field");
        let max = c.rules.max_pickups as usize;
        while w.pickups.len() < max {
            let k = w.pickups.len() as f32;
            w.pickups.spawn(PickupKind::RupeeGreen, 1, Vec2::from_angle(k) * (300.0 + k), Vec2::ZERO, 0.0);
        }
        let total = |w: &World| w.pickups.value.iter().sum::<u32>();
        let (before, at) = (total(&w), Vec2::new(150.0, 0.0));
        let i = w.spawn_enemy(c.enemy_index("soldier_green").unwrap(), at);
        w.damage_enemy(i, 1e9, false, Vec2::X, 0.0, 0);
        let xp = c.enemies[c.enemy_index("soldier_green").unwrap() as usize].xp;
        assert_eq!(total(&w), before + xp, "valeur perdue");
        assert!(w.pickups.pos.iter().any(|p| (*p - at).length() < 20.0), "le rubis du vaincu a disparu");
    }

    /// 1.4.1 : les fleches detruisent les tirs ennemis, mais plus ceux des boss.
    /// 1.5.0 : la jauge du dash (`dash_cd` sur `dash_cooldown`) est pleine quand un dash redevient possible, jamais avant,
    /// meme avec assez de bonus pour passer sous la seconde.
    #[test]
    fn dash_gauge_tells_the_truth() {
        let c = content();
        for bonus in [0.0, -0.4, -3.0, 0.3] {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            w.spawning = false;
            w.char_stats.push((sim::defs::Stat::DashCooldown, bonus));
            w.recompute_stats();
            let go = sim::PlayerInput { move_dir: engine::Vec2::X, dash: true, ..Default::default() };
            w.tick(&go);
            assert!(w.player.dash_t > 0.0);
            let (mut n, mut full) = (0, 0);
            loop {
                n += 1;
                full += (w.player.dash_cd <= 0.0) as u32;
                let before = w.player.dash_t;
                w.tick(&go);
                if w.player.dash_t > before {
                    break;
                }
            }
            assert!(n >= 59 && full <= 1, "bonus {bonus} : {n} pas entre deux dashs, pleine depuis {full}");
            assert!((n as f32 / 60.0 - w.player.dash_cooldown()).abs() < 0.04, "bonus {bonus} : {n} pas, affiche {}", w.player.dash_cooldown());
        }
    }

    #[test]
    fn arrows_spare_boss_shots() {
        let c = content();
        let bow = c.weapon_index("bow").unwrap();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        w.player.god = true;
        w.weapons.clear();
        w.add_weapon(bow);
        w.recompute_stats();
        w.spawn_enemy(0, w.player.pos + engine::Vec2::new(120.0, 0.0));
        // une fleche deja loin du heros (les tirs poses dessus ne doivent pas le toucher)
        let far = |w: &World| w.projectiles.iter().find(|p| p.weapon == bow && (p.pos - w.player.pos).length() > 50.0).copied();
        for _ in 0..600 {
            if far(&w).is_some() {
                break;
            }
            w.tick(&sim::PlayerInput::default());
        }
        let arrow = far(&w).expect("une fleche tiree");
        // deux tirs immobiles sur la fleche, reconnus a leurs degats
        for (boss, damage) in [(false, 1111.0), (true, 2222.0)] {
            let pos = arrow.pos + arrow.vel * sim::DT;
            w.shots.push(sim::arsenal::EnemyShot { pos, prev: pos, damage, radius: 4.0, life: 4.0, boss, ..Default::default() });
        }
        w.tick(&sim::PlayerInput::default());
        assert!(!w.shots.iter().any(|s| s.damage == 1111.0), "tir ordinaire detruit");
        assert!(w.shots.iter().any(|s| s.damage == 2222.0), "tir de boss epargne");
    }

    /// 1.4.1 : le souffle de la Bob-omb epargne le Boo (il faut le vaincre pour recuperer les rubis).
    #[test]
    fn bomb_spares_boo() {
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        let boo = w.thief_kind.expect("voleur");
        let at = w.player.pos;
        let b = w.spawn_enemy(boo, at + engine::Vec2::new(60.0, 0.0));
        let foe = w.spawn_enemy(c.enemy_index("popo").unwrap(), at + engine::Vec2::new(-60.0, 0.0));
        w.screen_clear(at);
        assert!(w.horde.hp[b] > 0.0, "le Boo survit");
        assert!(w.horde.hp[foe] <= 0.0, "les autres meurent");
    }

    /// La diseuse vient a la mort du boss final en solo ; en coop personne ne peut lui parler : ni elle, ni son annonce.
    #[test]
    fn fortune_teller_comes_in_solo_only() {
        let c = content();
        for coop in [false, true] {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            w.player.god = true;
            if coop {
                w.add_hero(1, "link", Default::default(), 5);
            }
            w.time = w.map.final_boss.as_ref().unwrap().at - 0.05;
            let still = [sim::PlayerInput::default(); 2];
            for _ in 0..30 {
                w.tick_all(&still[..1 + coop as usize]);
            }
            let uid = w.final_uid.expect("boss de fin apparu");
            let i = w.horde.uid.iter().position(|&u| u == uid).unwrap();
            w.events.clear();
            w.damage_enemy(i, 1.0e9, false, Vec2::X, 0.0, 0);
            for _ in 0..5 {
                w.tick_all(&still[..1 + coop as usize]);
            }
            assert!(w.final_down.is_some() && w.portal_pending.is_some(), "boss vaincu, porte prevue (coop {coop})");
            let told = w.events.iter().any(|e| matches!(e, sim::world::Event::NpcArrived { kind: sim::npc::NpcKind::Fortune, .. }));
            assert_eq!((w.npcs.len(), told), (!coop as usize, !coop), "coop {coop}");
        }
    }

    /// 1.4.1 : le boss de fin de stage avance plus vite (rules.ron final_boss_speed).
    #[test]
    fn final_boss_is_faster() {
        let c = content();
        let walk = |speed: f32| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            std::sync::Arc::make_mut(&mut w.content).rules.final_boss_speed = speed;
            w.player.god = true;
            w.weapons.clear();
            w.recompute_stats();
            w.time = w.map.final_boss.as_ref().unwrap().at - 0.05;
            for _ in 0..30 {
                if w.final_uid.is_some() {
                    break;
                }
                w.tick(&sim::PlayerInput::default());
            }
            let uid = w.final_uid.expect("boss de fin apparu");
            // seul face au joueur : la horde ne le gene pas
            w.spawning = false;
            for j in 0..w.horde.len() {
                if w.horde.uid[j] != uid {
                    w.horde.hp[j] = 0.0;
                }
            }
            let at = |w: &World| (0..w.horde.len()).find(|&j| w.horde.uid[j] == uid).map(|j| w.horde.pos[j]).unwrap();
            let p0 = at(&w);
            for _ in 0..30 {
                w.tick(&sim::PlayerInput::default());
            }
            (at(&w) - p0).length()
        };
        let (old, new) = (walk(1.0), walk(c.rules.final_boss_speed));
        assert!(old > 1.0, "le boss avance ({old})");
        let r = new / old;
        assert!((r - c.rules.final_boss_speed).abs() < 0.05, "rapport {r}");
    }

    #[test]
    fn star_makes_invincible_and_hurts_on_contact() {
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        w.weapons.clear();
        let hinox = c.enemy_index("hinox").unwrap();
        let i = w.spawn_enemy(hinox, w.player.pos);
        w.horde.hp[i] = 100_000.0;
        w.player.star = World::STAR_TIME;
        let hp = w.player.hp;
        for _ in 0..(1.0 / sim::DT).round() as usize {
            w.horde.pos[i] = w.player.pos;
            w.tick(&sim::PlayerInput::default());
        }
        assert_eq!(w.player.hp, hp, "invincible");
        let lost = 100_000.0 - w.horde.hp[i];
        assert!((300.0..=500.0).contains(&lost), "100 degats par quart de seconde : {lost}");
        // etoile finie : le contact fait de nouveau mal
        w.player.star = 0.0;
        for _ in 0..30 {
            w.horde.pos[i] = w.player.pos;
            w.tick(&sim::PlayerInput::default());
        }
        assert!(w.player.hp < hp);
    }

    #[test]
    fn bobomb_clears_every_enemy_but_not_bosses() {
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        let soldier = c.enemy_index("soldier_green").unwrap();
        let boss = c.enemy_index("hinox").unwrap();
        let bomb = w.bomb_kind.expect("bob-omb");
        for k in 0..20 {
            let at = w.player.pos + engine::Vec2::new(-150.0 + k as f32 * 15.0, 60.0);
            w.spawn_enemy(soldier, at);
        }
        let far = w.spawn_enemy(soldier, w.player.pos + engine::Vec2::new(2000.0, 0.0));
        let b = w.spawn_enemy(boss, w.player.pos + engine::Vec2::new(0.0, -80.0));
        let i = w.spawn_enemy(bomb, w.player.pos + engine::Vec2::new(40.0, 0.0));
        assert_eq!(c.enemies[bomb as usize].damage, 0.0);
        w.damage_enemy(i, 999.0, false, engine::Vec2::X, 0.0, 0);
        let cleared = w.events.iter().find_map(|e| match e {
            Event::ScreenClear { count, .. } => Some(*count),
            _ => None,
        });
        assert_eq!(cleared, Some(21));
        assert!(w.horde.hp[b] > 0.0, "le boss survit");
        assert!(w.horde.hp[far] <= 0.0, "hors de l'ecran : souffle aussi");
    }

    #[test]
    fn boss_cc_immunity_and_damage_windows() {
        // 1.4.1 : un boss controle ne peut plus l'etre avant la fin de son immunite ; il prend plus de
        // degats pendant le controle, moins en dehors .
        {
            let mut w = World::new(content(), "link", "hyrule_field", 7);
            w.player.god = true;
            w.spawning = false;
            let kind = (0..w.content.enemies.len()).find(|&k| w.content.enemies[k].boss).unwrap() as u16;
            let at = w.player.pos + engine::Vec2::new(150.0, 0.0);
            let i = w.spawn_enemy(kind, at);
            let hp = w.horde.hp[i];
            w.damage_enemy(i, 100.0, false, engine::Vec2::ZERO, 0.0, u16::MAX);
            let free = hp - w.horde.hp[i];
            w.apply_status(i, sim::defs::StatusDef::Stun { time: 2.0 });
            assert!(w.horde.held(i));
            let hp = w.horde.hp[i];
            w.damage_enemy(i, 100.0, false, engine::Vec2::ZERO, 0.0, u16::MAX);
            let held = hp - w.horde.hp[i];
            assert!((free - 100.0 * World::BOSS_FREE_DAMAGE).abs() < 0.01, "{free}");
            assert!((held - 100.0 * World::BOSS_HELD_DAMAGE).abs() < 0.01, "{held}");
            // le controle finit (0,5 s chez un boss) ; une seconde plus tard, un nouveau gel ne prend que sans immunite
            for _ in 0..90 {
                w.tick(&sim::PlayerInput::default());
            }
            assert!(!w.horde.held(i));
            w.apply_status(i, sim::defs::StatusDef::Freeze { time: 2.0 });
            assert!(!w.horde.held(i), "immunite apres un controle");
            for _ in 0..(60.0 * World::BOSS_CC_IMMUNE) as usize {
                w.tick(&sim::PlayerInput::default());
            }
            w.apply_status(i, sim::defs::StatusDef::Freeze { time: 2.0 });
            assert!(w.horde.held(i), "immunite finie : le gel reprend");
        }
    }

    #[test]
    fn star_gives_speed() {
        let walk = |star: bool| {
            let mut w = World::new(content(), "link", "hyrule_field", 7);
            w.player.god = true;
            w.spawning = false;
            w.player.star = if star { World::STAR_TIME } else { 0.0 };
            let from = w.player.pos;
            let input = sim::PlayerInput { move_dir: engine::Vec2::X, ..Default::default() };
            w.tick(&input);
            (w.player.pos - from).length()
        };
        let ratio = walk(true) / walk(false);
        assert!((ratio - World::STAR_SPEED).abs() < 0.01, "{ratio}");
    }

    #[test]
    fn fast_vacuumed_rupee_is_caught_not_orbiting() {
        // 1.3.2 : un rubis aspire depuis longtemps va plus vite que le rayon de ramassage par pas
        {
            let mut w = World::new(content(), "link", "hyrule_field", 7);
            w.player.god = true;
            w.spawning = false;
            let before = w.pickups.len();
            let at = w.player.pos + engine::Vec2::new(97.0, 31.0);
            w.pickups.spawn(sim::pickups::PickupKind::RupeeGreen, 1, at, engine::Vec2::ZERO, 0.0);
            let k = w.pickups.len() - 1;
            w.pickups.pull[k] = 2.5;
            let input = sim::PlayerInput::default();
            let mut caught = None;
            for t in 0..60 {
                w.tick(&input);
                if w.pickups.len() == before {
                    caught = Some(t);
                    break;
                }
            }
            assert!(caught.is_some_and(|t| t < 10), "{caught:?}");
        }
    }

    /// Un joueur file toujours tout droit et laisse ses rubis derriere lui : filet, porte de sortie ou `vacuum` (boss, Pikit),
    /// tous le rejoignent, d'aussi loin que ce soit et meme s'il court encore ; aucune valeur perdue.
    #[test]
    fn rupees_left_far_behind_all_come_back() {
        use sim::pickups::PickupKind;
        let c = content();
        let ground = |w: &World| (0..w.pickups.len()).filter(|&i| w.pickups.kind[i].is_rupee()).map(|i| w.pickups.value[i]).sum::<u32>();
        let run = |how: usize, speed: f32| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 7);
            let arms: Vec<u16> = ["master_sword", "silver_bow", "powder_keg"].iter().map(|k| c.weapon_index(k).unwrap()).collect();
            crate::balance::equip(&mut w, &arms, &[]);
            w.player.god = true;
            w.player.base_magnet = 0.0;
            w.recompute_stats();
            let input = sim::PlayerInput { move_dir: engine::Vec2::X, ..Default::default() };
            // en plus de sa marche : bottes, etoile, ruees
            let step = |w: &mut World| {
                w.tick(&input);
                w.player.pos.x += speed / 60.0;
                w.events.clear();
            };
            for _ in 0..60 * 150 {
                step(&mut w);
            }
            // et quelques-uns bien plus loin qu'une partie ne le permet
            for d in [5_000.0, 50_000.0, 200_000.0] {
                w.pickups.spawn(PickupKind::RupeeBlue, 5, w.player.pos + engine::Vec2::new(-d, d * 0.3), engine::Vec2::ZERO, 0.0);
            }
            w.spawning = false;
            while !w.horde.is_empty() {
                w.horde.remove(0);
            }
            let (left, had) = (ground(&w), w.player.rupees);
            let count = w.pickups.kind.iter().filter(|k| k.is_rupee()).count();
            let far = (0..w.pickups.len() - 3).map(|i| (w.pickups.pos[i] - w.player.pos).length()).fold(0.0, f32::max);
            match how {
                0 => w.pickups.spawn(PickupKind::Magnet, 0, w.player.pos + engine::Vec2::new(150.0, 0.0), engine::Vec2::ZERO, 0.0),
                1 => w.open_portal(w.player.pos + engine::Vec2::new(0.0, 200.0)),
                _ => w.vacuum(),
            }
            // le filet se ramasse au contact
            w.player.base_magnet = 40.0;
            w.recompute_stats();
            let mut t = 0;
            while ground(&w) > 0 && t < 60 * 20 {
                step(&mut w);
                t += 1;
            }
            println!("cas {how}, +{speed} px/s : {count} rubis au sol (valeur {left}), le plus loin a {far:.0} px, tous arrives en {:.1} s", t as f32 / 60.0);
            assert_eq!((ground(&w), w.player.rupees - had), (0, left), "cas {how}, +{speed} px/s");
        };
        std::thread::scope(|s| {
            for (how, speed) in [(0, 0.0), (1, 0.0), (2, 0.0), (0, 250.0)] {
                s.spawn(move || run(how, speed));
            }
        });
    }

    #[test]
    fn encounter_champion_waits_then_gives_a_reward() {
        use crate::reward::{self, Reward};
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = content();
        let meta = crate::meta::Meta::load(&root);
        let mut w = World::new(c, "link", "hyrule_field", 7);
        w.player.god = true;
        w.encounter_t = 0.0;
        let input = sim::PlayerInput::default();
        w.tick(&input);
        assert!(w.events.iter().any(|e| matches!(e, Event::EncounterSpawned { .. })));
        let anchor = w.encounter.expect("rencontre").anchor;
        // loin du joueur : le champion attend sur place
        for _ in 0..60 {
            w.tick(&input);
        }
        let at = w.champion_pos().expect("champion");
        assert!((at - anchor).length() < 0.01, "il attend : {at} {anchor}");
        let i = w.horde.uid.iter().position(|&u| u == w.encounter.unwrap().uid).unwrap();
        assert!(w.horde.elite[i]);
        w.damage_enemy(i, 1e6, false, engine::Vec2::X, 0.0, 0);
        assert!(w.events.iter().any(|e| matches!(e, Event::EncounterWon { .. })));
        assert_eq!(w.pending_rewards, 1);
        assert!(w.encounter.is_none());
        // recompenses : une amelioration d'arme, une relique de rencontre, une benediction
        let mut rng = sim::rng::Rng::new(3);
        let p = Profile::new();
        let offers = reward::roll(&w, &meta, &p, &[], true, &mut rng);
        assert_eq!(offers.len(), 3);
        assert!(matches!(offers[0], Reward::Boost { .. }));
        let Reward::Relic(k) = offers[1] else { panic!("{offers:?}") };
        // 1.7.1 : toutes, celles des stages et de la boutique aussi ; plus aucune quand il les a toutes
        let mut met = std::collections::BTreeSet::new();
        for _ in 0..2000 {
            met.extend(reward::roll(&w, &meta, &p, &[], true, &mut rng).into_iter().filter_map(|r| if let Reward::Relic(k) = r { Some(k) } else { None }));
        }
        assert_eq!(met.len(), meta.relics.len());
        assert!((0..meta.relics.len()).all(|k| reward::possible(&w, &meta, &[], Reward::Relic(k))));
        let full = Profile { relics: meta.relics.iter().map(|r| r.id.clone()).collect(), ..Profile::new() };
        assert!((0..50).all(|_| !reward::roll(&w, &meta, &full, &[], true, &mut rng).iter().any(|r| matches!(r, Reward::Relic(_)))));
        let before = w.weapons[0].stats.damage;
        reward::apply(&mut w, &meta, Reward::Boost { slot: 0, boost: sim::upgrades::WeaponBoost { damage: 0.3, ..Default::default() } });
        assert!((w.weapons[0].stats.damage - before * 1.3).abs() < 1e-3);
        let hp = w.player.max_hp;
        assert_eq!(reward::apply(&mut w, &meta, Reward::Blessing(sim::defs::Stat::MaxHp, 20.0)), None);
        assert!(w.player.max_hp > hp);
        assert_eq!(reward::apply(&mut w, &meta, Reward::Relic(k)), Some(meta.relics[k].id.clone()));
        // deja choisie pendant la partie : plus proposee
        let taken = vec![meta.relics[k].id.clone()];
        for _ in 0..30 {
            let o = reward::roll(&w, &meta, &p, &taken, true, &mut rng);
            assert!(!o.contains(&Reward::Relic(k)));
            // 1.4.2 : defi du jour : jamais de relique, toujours trois choix
            let o = reward::roll(&w, &meta, &p, &[], false, &mut rng);
            assert!(o.len() == 3 && !o.iter().any(|r| matches!(r, Reward::Relic(_))), "{o:?}");
        }
    }

    /// Les volants (vol en zigzag, au-dessus du sol) blessent au contact comme les autres.
    #[test]
    fn flying_enemies_hurt_on_contact() {
        let c = content();
        for id in ["keese", "vulture", "bari"] {
            let mut w = World::new(c.clone(), "link", "desert", 4);
            w.spawning = false;
            let k = c.enemy_index(id).unwrap();
            let pos = w.player.pos;
            let i = w.spawn_enemy(k, pos);
            w.horde.hp[i] = 1.0e9;
            let mut hurt = false;
            for _ in 0..240 {
                w.tick(&sim::PlayerInput::default());
                hurt |= w.events.iter().any(|e| matches!(e, Event::PlayerHurt { .. }));
            }
            assert!(hurt, "{id} ne blesse pas au contact");
        }
    }

    #[test]
    fn bushes_break_and_drop_items() {
        let c = content();
        let mut w = World::new(c, "link", "hyrule_field", 5);
        // beaucoup de chance : presque chaque buisson laisse un objet
        w.player.stats.luck = 50.0;
        for k in 0..40 {
            let at = engine::Vec2::new(-1000.0 + k as f32 * 50.0, 400.0);
            w.hit_props(at, 120.0);
        }
        let broken = w.events.iter().filter(|e| matches!(e, Event::PropBroken { .. })).count();
        assert!(broken > 3, "buissons casses : {broken}");
        assert_eq!(broken, w.broken.len());
        assert!(w.pickups.len() > broken / 2, "objets : {}", w.pickups.len());
        // une case cassee ne se recasse pas
        let n = w.events.len();
        w.hit_props(engine::Vec2::new(-1000.0, 400.0), 120.0);
        assert_eq!(w.events.len(), n);
        let _ = PickupKind::Fairy;
    }
    /// 1.5.1 : objets speciaux du decor : 3 % sans Chance, le double a +100 %, l'etoile la plus rare ; rubis et coeurs gardent
    /// leur taux.
    #[test]
    fn special_items_follow_luck() {
        let c = content();
        let rate = |luck: f32, time: f32| {
            let mut w = World::new(c.clone(), "link", "swamp", 5);
            w.player.stats.luck = luck;
            w.time = time;
            let (mut kinds, mut broken) = ([0u32; 14], 0);
            for k in 0..120_000u32 {
                w.hit_props(engine::Vec2::new((k % 300) as f32 * 240.0, (k / 300) as f32 * 240.0), 120.0);
                broken += w.events.drain(..).filter(|e| matches!(e, Event::PropBroken { .. })).count();
                for &p in &w.pickups.kind {
                    kinds[p as usize] += 1;
                }
                w.pickups = Default::default();
            }
            assert!(broken > 100_000, "{broken}");
            kinds.map(|n| n as f32 / broken as f32 * 100.0)
        };
        let special = |k: &[f32; 14]| k[PickupKind::Magnet as usize..].iter().sum::<f32>();
        let all = [0.7, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 50.0].map(|l| (l, rate(l, 400.0)));
        for (l, k) in &all {
            println!("chance {:+4.0} % : speciaux {:5.2} %  rubis {:4.1} %  coeur {:4.1} %  etoile {:4.2} %", (l - 1.0) * 100.0, special(k), k[..3].iter().sum::<f32>(), k[3], k[9]);
            assert!((special(k) - (3.0 * l).min(25.0)).abs() < 0.4, "chance {l} : {}", special(k));
        }
        let k = &all[1].1;
        assert!((k[..3].iter().sum::<f32>() - 40.0).abs() < 1.0 && (k[3] - 7.5).abs() < 0.6);
        assert!((PickupKind::Magnet as usize..14).all(|i| i == PickupKind::Star as usize || k[i] > k[PickupKind::Star as usize]));
        // rubis : verts seuls avant 3 min, bleus de 3 a 6 min, rouges ensuite, toujours aussi frequents (meme avec de la Chance)
        for (time, blue, red) in [(0.0, false, false), (179.0, false, false), (181.0, true, false), (359.0, true, false), (361.0, true, true)] {
            let k = rate(1.0, time);
            println!("{time:3.0} s : vert {:4.1} %  bleu {:4.1} %  rouge {:4.1} %", k[0], k[1], k[2]);
            assert!((k[1] > 0.0) == blue && (k[2] > 0.0) == red && (k[..3].iter().sum::<f32>() - 40.0).abs() < 1.0, "{time} s");
        }
    }

    /// Un objet partenaire ne sert qu'a une seule fusion par partie ; les armes de la 0.6.2 frappent.
    /// Fusion parmi les choix de niveau : jamais avant que l'arme ET son objet soient au maximum
    /// (la condition du coffre) ; ensuite proposee, et elle passe avant les soins / rubis.
    #[test]
    fn fusion_offered_only_when_chest_could_give_it() {
        use sim::upgrades::Offer;
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 9);
        w.spawning = false;
        let bow = c.weapon_index("bow").unwrap();
        let quiver = c.passive_index("quiver").unwrap();
        let silver = c.weapon_index("silver_bow").unwrap();
        let has_evo = |w: &mut World| (0..300).any(|_| w.roll_offers().contains(&Offer::Evolve(silver)));
        w.add_weapon(bow);
        while w.weapon_level(bow).unwrap() < c.weapons[bow as usize].max_level() {
            w.apply_offer(Offer::UpgradeWeapon(bow));
        }
        w.apply_offer(Offer::NewPassive(quiver));
        assert!(!has_evo(&mut w), "carquois pas encore au maximum : pas de fusion");
        while w.passive_level(quiver).unwrap() < c.passives[quiver as usize].max_level() {
            w.apply_offer(Offer::UpgradePassive(quiver));
        }
        assert!(w.evolution_ready().is_some());
        assert!(has_evo(&mut w), "pret comme pour un coffre : la fusion peut etre proposee");
        // tout le reste rempli au maximum : la fusion passe avant soins et rubis
        for _ in 0..2000 {
            let o = w.roll_offers().into_iter().find(|o| !matches!(o, Offer::Evolve(_) | Offer::Heal | Offer::Rupees));
            match o {
                Some(o) => w.apply_offer(o),
                None if w.roll_offers().iter().all(|o| matches!(o, Offer::Evolve(_))) => break,
                None => {}
            }
        }
        let offers = w.roll_offers();
        assert!(offers.contains(&Offer::Evolve(silver)), "{offers:?}");
        assert!(!offers.contains(&Offer::Heal) && !offers.contains(&Offer::Rupees));
        w.apply_offer(Offer::Evolve(silver));
        assert!(w.weapons.iter().any(|s| s.id == silver), "l'arc est devenu l'arc d'argent");
        assert!(!w.roll_offers().contains(&Offer::Evolve(silver)));
    }

    #[test]
    fn one_fusion_per_partner_and_new_weapons_hit() {
        use sim::upgrades::Offer;
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 5);
        w.spawning = false;
        let bow = c.weapon_index("bow").unwrap();
        let sling = c.weapon_index("slingshot").unwrap();
        let quiver = c.passive_index("quiver").unwrap();
        w.add_weapon(bow);
        w.add_weapon(sling);
        for wid in [bow, sling] {
            while w.weapon_level(wid).unwrap() < c.weapons[wid as usize].max_level() {
                w.apply_offer(Offer::UpgradeWeapon(wid));
            }
        }
        w.apply_offer(Offer::NewPassive(quiver));
        while w.passive_level(quiver).unwrap() < c.passives[quiver as usize].max_level() {
            w.apply_offer(Offer::UpgradePassive(quiver));
        }
        // les deux sont pretes : le joueur choisit (ici le lance-pierre, deuxieme emplacement)
        let choices = w.evolution_choices();
        assert_eq!(choices.len(), 2, "{choices:?}");
        let slot = w.weapons.iter().position(|s| s.id == sling).unwrap();
        let hyper = c.weapon_index("hyper_slingshot").unwrap();
        assert_eq!(w.open_chest_choice(false, Some(slot)).evolution, Some((sling, hyper)), "fusion choisie");
        assert_eq!(w.weapon_level(bow), Some(c.weapons[bow as usize].max_level()), "l'arc reste tel quel");
        assert!(w.evolution_ready().is_none(), "le carquois a deja servi");
        assert!(w.open_chest(true).evolution.is_none());
        assert!(!w.partner_free(quiver));

        let soldier = c.enemy_index("soldier_green").unwrap();
        for id in ["slingshot", "hyper_slingshot", "roc_feather", "roc_cape", "lantern", "blue_lantern", "gust_jar", "vaati_jar", "ocarina", "ocarina_of_time", "din_fire", "din_wrath"] {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 7);
            w.spawning = false;
            w.weapons.clear();
            w.add_weapon(c.weapon_index(id).unwrap_or_else(|| panic!("{id}")));
            w.player.invuln = 1e9;
            let mut ids = Vec::new();
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                ids.push(w.spawn_enemy(soldier, w.player.pos + engine::Vec2::from_angle(a) * 40.0));
            }
            let before: f32 = ids.iter().map(|&i| w.horde.hp[i]).sum();
            for _ in 0..360 {
                w.tick(&sim::PlayerInput::default());
            }
            let after: f32 = ids.iter().map(|&i| w.horde.hp.get(i).copied().unwrap_or(0.0)).sum();
            assert!(w.player.kills > 0 || after < before, "{id} ne touche rien");
        }
    }

    #[test]
    fn sword_and_bombs_share_the_mirror_shield() {
        use sim::upgrades::Offer;
        let c = content();
        let id = |s: &str| c.weapon_index(s).unwrap();
        let (sword, bombs, master) = (id("sword"), id("bombs"), id("master_sword"));
        let max_all = |w: &mut World, passives: &[&str]| {
            for wid in [sword, bombs] {
                if w.weapon_level(wid).is_none() {
                    w.add_weapon(wid);
                }
                while w.weapon_level(wid).unwrap() < c.weapons[wid as usize].max_level() {
                    w.apply_offer(Offer::UpgradeWeapon(wid));
                }
            }
            for p in passives {
                let pid = c.passive_index(p).unwrap();
                w.apply_offer(Offer::NewPassive(pid));
                while w.passive_level(pid).unwrap() < c.passives[pid as usize].max_level() {
                    w.apply_offer(Offer::UpgradePassive(pid));
                }
            }
        };
        // 1.1.4 : epee et bouclier en main, la fusion ultime passe toujours d'abord : pas de choix, la Master
        // Sword prend le bouclier (la Super bombe l'attendait)
        let mut w = World::new(c.clone(), "link", "hyrule_field", 5);
        w.spawning = false;
        max_all(&mut w, &["mirror_shield", "heart_container"]);
        let ch: Vec<u16> = w.evolution_choices().into_iter().map(|e| e.1).collect();
        assert_eq!(ch, [master], "le bouclier miroir est garde pour la Master Sword");
        let r = w.open_chest_choice(false, None).evolution;
        assert_eq!(r, Some((sword, master)));
        assert!(w.evolution_choices_all().is_empty(), "plus rien : bouclier pris, epee deja fusionnee");
    }

    #[test]
    fn finished_burn_does_not_keep_its_strength() {
        use sim::defs::StatusDef;
        let c = content();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
        w.spawning = false;
        w.weapons.clear();
        let soldier = c.enemy_index("soldier_green").unwrap();
        let i = w.spawn_enemy(soldier, w.player.pos + engine::Vec2::new(60.0, 0.0));
        w.horde.hp[i] = 1e9;
        w.horde.max_hp[i] = 1e9;
        let might = w.player.stats.might;
        let uid = w.horde.uid[i];
        // plusieurs durees : la fin de brulure ne tombe pas toujours sur un pas de degats (seul cas
        // ou l'ancien code remettait la force a zero)
        for time in [0.3, 0.4, 0.45, 0.55] {
            let j = w.horde.uid.iter().position(|&u| u == uid).unwrap();
            w.apply_status(j, StatusDef::Burn { dps: 20.0, time });
            // une brulure plus faible pendant la forte : la forte reste
            w.apply_status(j, StatusDef::Burn { dps: 2.0, time });
            assert_eq!(w.horde.burn_dps[j], 20.0 * might);
            for _ in 0..60 {
                w.tick(&sim::PlayerInput::default());
            }
            let j = w.horde.uid.iter().position(|&u| u == uid).unwrap();
            assert!(w.horde.burn[j] <= 0.0);
            // brulure terminee : une faible arrive, elle ne prend pas la force de l'ancienne
            w.apply_status(j, StatusDef::Burn { dps: 2.0, time: 0.1 });
            assert_eq!(w.horde.burn_dps[j], 2.0 * might, "duree {time} : la force de l'ancienne brulure est restee");
            for _ in 0..20 {
                w.tick(&sim::PlayerInput::default());
            }
        }
    }

    /// 1.7.0 : pas de Sac de bombes tant que le Baril de poudre, sa seule fusion, n'est pas debloque ; il revient avec lui.
    #[test]
    fn the_bomb_bag_waits_for_the_powder_keg() {
        use sim::upgrades::Offer;
        let c = content();
        let (keg, bag) = (c.weapon_index("powder_keg").unwrap(), Offer::NewPassive(c.passive_index("bomb_bag").unwrap()));
        assert_eq!(c.passives.iter().filter(|p| p.needs.is_some()).count(), 1);
        for (id, p) in c.passive_ids.iter().zip(&c.passives) {
            // seul un objet dont toutes les fusions attendent un deblocage attend aussi
            let fusions: Vec<&str> = c.weapons.iter().flat_map(|w| w.recipes()).filter(|e| &e.passive == id).map(|e| e.into.as_str()).collect();
            let waits = !fusions.is_empty() && fusions.iter().all(|i| c.weapons[c.weapon_index(i).unwrap() as usize].unlock.is_some());
            assert_eq!(p.needs.is_some(), waits, "{id}");
            assert!(p.needs.as_ref().is_none_or(|n| c.weapon_index(n).is_some()), "{id}");
        }
        let mut found = false;
        for seed in 0..40 {
            let mut w = World::new(c.clone(), "link", "hyrule_field", seed);
            w.locked_weapons = vec![keg];
            assert!(!w.can_take(bag) && (0..20).all(|_| !w.roll_offers().contains(&bag)));
            w.locked_weapons.clear();
            found |= w.can_take(bag) && (0..20).any(|_| w.roll_offers().contains(&bag));
        }
        assert!(found);
    }

    #[test]
    fn locked_weapons_wait_for_their_mini_boss() {
        use sim::upgrades::Offer;
        let c = content();
        let locked: Vec<u16> = (0..c.weapons.len() as u16).filter(|&k| c.weapons[k as usize].unlock.is_some()).collect();
        // six armes de mini-boss, plus la Master Sword (Ganon vaincu) et le Baril de poudre (Arrghus vaincu)
        assert_eq!(locked.iter().filter(|&&k| !c.weapons[k as usize].evolved).count(), 6, "une arme par mini-boss");
        let ultimate: Vec<&str> = locked.iter().filter(|&&k| c.weapons[k as usize].evolved).map(|&k| c.weapon_ids[k as usize].as_str()).collect();
        let mut ultimate = ultimate;
        ultimate.sort();
        assert_eq!(ultimate, ["master_sword", "powder_keg"]);
        assert_eq!(c.weapons[c.weapon_index("powder_keg").unwrap() as usize].unlock.as_deref(), Some("arrghus"));
        assert_eq!(c.weapons[c.weapon_index("master_sword").unwrap() as usize].unlock.as_deref(), Some("ganon"));
        for &k in &locked {
            let boss = c.weapons[k as usize].unlock.as_ref().unwrap();
            let e = c.enemy_index(boss).unwrap_or_else(|| panic!("ennemi inconnu : {boss}"));
            assert!(c.enemies[e as usize].boss, "{boss} n'est pas un boss");
        }
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..40 {
            let mut w = World::new(c.clone(), "link", "hyrule_field", seed);
            w.locked_weapons = locked.clone();
            for _ in 0..30 {
                for o in w.roll_offers() {
                    if let Offer::NewWeapon(k) = o {
                        assert!(!locked.contains(&k), "arme verrouillee proposee : {}", c.weapon_ids[k as usize]);
                        seen.insert(k);
                    }
                }
            }
        }
        assert!(!seen.is_empty());
        // une fois debloquee, l'arme peut sortir
        let sling = c.weapon_index("slingshot").unwrap();
        let mut found = false;
        for seed in 0..80 {
            let mut w = World::new(c.clone(), "link", "hyrule_field", seed);
            w.locked_weapons = locked.iter().copied().filter(|&k| k != sling).collect();
            found |= (0..30).any(|_| w.roll_offers().contains(&Offer::NewWeapon(sling)));
        }
        assert!(found, "le lance-pierre debloque n'est jamais propose");
    }

    /// 1.0.3 : l'oiseau de la Flute part hors de l'ecran sur la ligne d'un ennemi ; le Grand Envol lache
    /// au plus une petite fee toutes les 25 s, seulement si le joueur est blesse, et elle rend un coeur.
    #[test]
    fn flute_bird_and_capped_fairy() {
        use sim::arsenal::{ProjKind, FAIRY_EVERY, FAIRY_HEAL};
        use sim::upgrades::Offer;
        let c = content();
        let input = sim::PlayerInput::default();
        let mut w = World::new(c.clone(), "link", "hyrule_field", 9);
        w.spawning = false;
        w.player.god = true;
        let soldier = c.enemy_index("soldier_green").unwrap();
        let target = w.player.pos + Vec2::new(120.0, -50.0);
        w.spawn_enemy(soldier, target);
        w.apply_offer(Offer::NewWeapon(c.weapon_index("flute").unwrap()));
        let mut bird = None;
        for _ in 0..120 {
            w.tick(&input);
            bird = bird.or(w.projectiles.iter().find(|p| p.kind == ProjKind::Bird).copied());
        }
        let b = bird.expect("l'oiseau part");
        assert!((b.start.x - w.player.pos.x).abs() > w.view_half.x, "hors de l'ecran : {}", b.start.x);
        assert!((b.start.y + 6.0 - target.y).abs() < 30.0, "sur la ligne de l'ennemi : {}", b.start.y);
        assert_eq!(b.blast, 0.0, "la Flute seule ne lache pas de fee");

        // Grand Envol, joueur blesse : 60 s -> au plus 3 fees ; en pleine forme : aucune
        let fairies = |hurt: bool| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 9);
            w.player.god = true;
            w.apply_offer(Offer::NewWeapon(c.weapon_index("great_flight").unwrap()));
            let mut n = 0;
            for _ in 0..60 * 60 {
                if hurt {
                    w.player.hp = w.player.max_hp * 0.5;
                }
                let before = w.pickups.kind.iter().zip(&w.pickups.value).filter(|(k, v)| **k == PickupKind::Fairy && **v > 0).count();
                w.tick(&input);
                let after = w.pickups.kind.iter().zip(&w.pickups.value).filter(|(k, v)| **k == PickupKind::Fairy && **v > 0).count();
                let taken = w.events.iter().filter(|e| matches!(e, Event::Pickup { kind: PickupKind::Fairy, value, .. } if *value > 0)).count();
                n += (after + taken).saturating_sub(before);
                w.events.clear();
            }
            n
        };
        let hurt = fairies(true);
        assert!((1..=(60.0 / FAIRY_EVERY) as usize + 1).contains(&hurt), "fees en 60 s : {hurt}");
        assert_eq!(fairies(false), 0);

        // eventail tres large (bonus +1 en pagaille) : les oiseaux partent tous pres de l'ecran
        let mut w = World::new(c.clone(), "link", "hyrule_field", 9);
        w.spawning = false;
        w.player.god = true;
        w.spawn_enemy(soldier, w.player.pos + Vec2::new(60.0, 30.0));
        w.weapons.clear();
        w.apply_offer(Offer::NewWeapon(c.weapon_index("great_flight").unwrap()));
        w.boost_weapon(0, sim::upgrades::WeaponBoost { amount: 9, ..Default::default() });
        for _ in 0..60 {
            w.tick(&input);
        }
        let birds: Vec<_> = w.projectiles.iter().filter(|p| p.kind == ProjKind::Bird).collect();
        assert_eq!(birds.len(), 12);
        for b in birds {
            assert!((b.start - w.player.pos).length() < w.view_half.x * 2.0, "oiseau trop loin : {}", b.start);
        }

        // une petite fee rend un coeur, pas toute la vie
        let mut w = World::new(c.clone(), "link", "hyrule_field", 9);
        w.spawning = false;
        w.player.hp = 10.0;
        let at = w.player.pos;
        w.pickups.spawn(PickupKind::Fairy, FAIRY_HEAL as u32, at, Vec2::ZERO, 0.0);
        for _ in 0..30 {
            w.tick(&input);
        }
        assert!((w.player.hp - 10.0 - FAIRY_HEAL).abs() < 1.0, "pv : {}", w.player.hp);
    }

    /// Boomerang lance dans la direction de marche (le bonus de quantite du carquois garde sa cible, le
    /// grappin aussi) ; l'epee vise le boss avant la horde, l'arc le plus proche (1.5.0) ; une fleche detruit un tir ennemi croise.
    #[test]
    fn boomerang_forward_boss_first_and_parry() {
        use sim::arsenal::{EnemyShot, ProjKind};
        use sim::upgrades::Offer;
        let c = content();
        let right = sim::PlayerInput { move_dir: Vec2::X, ..Default::default() };
        let soldier = c.enemy_index("soldier_green").unwrap();
        let world = |weapon: &str, passive: Option<&str>| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            w.spawning = false;
            w.player.god = true;
            w.weapons.clear();
            w.apply_offer(Offer::NewWeapon(c.weapon_index(weapon).unwrap()));
            if let Some(p) = passive {
                w.apply_offer(Offer::NewPassive(c.passive_index(p).unwrap()));
            }
            w
        };
        // premiers projectiles d'une arme (vitesses), ennemi a gauche, joueur qui marche a droite
        let thrown = |weapon: &str, passive: Option<&str>| -> Vec<Vec2> {
            let mut w = world(weapon, passive);
            w.spawn_enemy(soldier, w.player.pos - Vec2::new(60.0, 0.0));
            for _ in 0..120 {
                w.tick(&right);
                if !w.projectiles.is_empty() {
                    return w.projectiles.iter().filter(|p| p.kind == ProjKind::Boomerang).map(|p| p.vel).collect();
                }
            }
            panic!("{weapon} : aucun tir");
        };
        let v = thrown("boomerang", None);
        assert!(v.len() == 1 && v[0].x > 0.0, "boomerang devant le joueur : {v:?}");
        let v = thrown("boomerang", Some("quiver"));
        assert!(v.len() == 2 && v.iter().any(|v| v.x > 0.0) && v.iter().any(|v| v.x < 0.0), "plus le carquois : {v:?}");
        let v = thrown("hookshot", None);
        assert!(v.len() == 1 && v[0].x < 0.0, "le grappin vise toujours l'ennemi : {v:?}");

        // boss a gauche, soldat plus pres a droite : le coup d'epee va au boss, la fleche au soldat
        let boss = c.enemy_index("hinox").unwrap();
        for weapon in ["bow", "sword"] {
            let mut w = world(weapon, None);
            let pp = w.player.pos;
            let (near, far) = if weapon == "bow" { (40.0, 120.0) } else { (12.0, 22.0) };
            w.spawn_enemy(soldier, pp + Vec2::new(near, 0.0));
            w.spawn_enemy(boss, pp - Vec2::new(far, 0.0));
            let input = sim::PlayerInput::default();
            let mut dir = None;
            for _ in 0..120 {
                w.tick(&input);
                dir = dir.or(w.projectiles.first().map(|p| p.vel.x)).or(w.player.swing.map(|s| s.dir.cos()));
                if dir.is_some() {
                    break;
                }
            }
            assert_eq!(dir.expect("aucune attaque") < 0.0, weapon == "sword", "{weapon} : mauvaise cible");
        }

        // tir ennemi entre le joueur et sa cible : la fleche le detruit
        let mut w = world("bow", None);
        let pp = w.player.pos;
        w.spawn_enemy(soldier, pp + Vec2::new(150.0, 0.0));
        let at = pp + Vec2::new(70.0, -6.0);
        w.shots.push(EnemyShot {
            pos: at, prev: at, vel: Vec2::new(-20.0, 0.0), damage: 10.0, radius: 4.0, life: 4.0, age: 0.0, sprite: 0,
            lob: false, z: 0.0, flight: 0.0, start: at, target: at, dead: false, ..Default::default()
        });
        let mut parried = false;
        for _ in 0..90 {
            w.tick(&sim::PlayerInput::default());
            parried |= w.events.drain(..).any(|e| matches!(e, Event::ShotParried { .. }));
        }
        assert!(parried && w.shots.is_empty(), "tir detruit par la fleche");
    }

    /// 1.5.0 : arcs et lance-pierre tirent toute la volee d'un seul cote, vers le plus proche, meme avec beaucoup de
    /// projectiles ; l'arc est plus large. La graine eclate sur le premier touche et blesse ses voisins.
    #[test]
    fn volleys_stay_grouped_and_seeds_burst() {
        use sim::defs::Stat;
        let c = content();
        let soldier = c.enemy_index("soldier_green").unwrap();
        let world = |weapon: &str| {
            let mut w = World::new(c.clone(), "link", "hyrule_field", 3);
            // une volee tres fournie, au-dela du cap de Quantite (des cartes de champion y menent encore)
            std::sync::Arc::make_mut(&mut w.content).rules.caps.clear();
            w.spawning = false;
            w.player.god = true;
            w.weapons.clear();
            w.char_stats.push((Stat::Amount, 6.0));
            w.add_weapon(c.weapon_index(weapon).unwrap());
            w.recompute_stats();
            w
        };
        let mut open = Vec::new();
        for weapon in ["slingshot", "hyper_slingshot", "bow", "silver_bow"] {
            let mut w = world(weapon);
            let pp = w.player.pos;
            w.spawn_enemy(soldier, pp + Vec2::new(80.0, 0.0));
            w.spawn_enemy(soldier, pp - Vec2::new(110.0, 0.0));
            while w.projectiles.is_empty() {
                w.tick(&sim::PlayerInput::default());
            }
            assert!(w.projectiles.len() >= 7, "{weapon} : {}", w.projectiles.len());
            let widest = w.projectiles.iter().map(|p| p.vel.y.atan2(p.vel.x).abs()).fold(0.0, f32::max);
            assert!(widest.to_degrees() < 30.0, "{weapon} : tire de tous les cotes ({} degres)", widest.to_degrees());
            open.push(widest);
        }
        assert!(open[0] < open[2] && open[1] < open[3], "l'arc est plus large que le lance-pierre : {open:?}");

        // trois ennemis cote a cote : une graine blesse les voisins et s'arrete la, le soldat loin derriere est epargne
        let mut w = world("slingshot");
        let pp = w.player.pos;
        // serres (l'eclat est petit) et tenus en place : la horde les ecarterait
        let spots = [Vec2::new(60.0, 0.0), Vec2::new(60.0, 6.0), Vec2::new(60.0, -6.0), Vec2::new(125.0, 0.0)].map(|at| pp + at);
        for at in spots {
            let i = w.spawn_enemy(soldier, at);
            (w.horde.hp[i], w.horde.max_hp[i]) = (1e6, 1e6);
        }
        while w.projectiles.is_empty() {
            w.horde.pos.copy_from_slice(&spots);
            w.tick(&sim::PlayerInput::default());
        }
        w.projectiles.truncate(1);
        let mut pops = 0;
        while !w.projectiles.is_empty() {
            w.horde.pos.copy_from_slice(&spots);
            w.tick(&sim::PlayerInput::default());
            pops += w.events.drain(..).filter(|e| matches!(e, Event::Pop { .. })).count();
        }
        let hurt: Vec<bool> = w.horde.hp.iter().map(|&h| h < 1e6).collect();
        // 1.5.5 : un eclat, puis un seul rebond, vers les deux voisins plutot que vers le soldat isole
        assert_eq!((pops, hurt), (2, vec![true, true, true, false]));

        // rebond : au-dessus des autres, vers l'ennemi a barre de vie s'il y en a un ; sinon vers le plus gros groupe ; seul : rien
        for weapon in ["slingshot", "hyper_slingshot"] {
            let hurt = |spots: &[(f32, f32)], champion: Option<usize>| {
                let mut w = world(weapon);
                let spots: Vec<Vec2> = spots.iter().map(|&(x, y)| w.player.pos + Vec2::new(x, y)).collect();
                for &at in &spots {
                    let i = w.spawn_enemy(soldier, at);
                    (w.horde.hp[i], w.horde.max_hp[i]) = (1e6, 1e6);
                }
                if let Some(k) = champion {
                    w.horde.elite[k] = true;
                }
                while w.projectiles.is_empty() {
                    w.horde.pos.copy_from_slice(&spots);
                    w.tick(&sim::PlayerInput::default());
                }
                w.projectiles.truncate(1);
                let mut pops = 0;
                while !w.projectiles.is_empty() {
                    w.horde.pos.copy_from_slice(&spots);
                    w.tick(&sim::PlayerInput::default());
                    pops += w.events.drain(..).filter(|e| matches!(e, Event::Pop { .. })).count();
                }
                (pops, w.horde.hp.iter().map(|&h| h < 1e6).collect::<Vec<_>>())
            };
            let group = [(50.0, 0.0), (90.0, 0.0), (50.0, 100.0), (56.0, 100.0), (50.0, 106.0), (150.0, 0.0)];
            let (pops, h) = hurt(&group, Some(5));
            assert_eq!((pops, h), (2, vec![true, false, false, false, false, true]), "{weapon} : le champion, au-dela du soldat");
            let (pops, h) = hurt(&group, None);
            assert!(pops == 2 && h[0] && !h[1] && !h[5] && (h[2] || h[3] || h[4]), "{weapon} : le groupe {h:?}");
            assert_eq!(hurt(&[(50.0, 0.0)], None).0, 1, "{weapon} : seul");
            assert_eq!(hurt(&[(50.0, 0.0)], Some(0)).0, 1, "{weapon} : un champion seul");
        }

        // abeilles : le boss au loin d'abord, sans une piqure pour les soldats sur leur chemin ; puis la horde quand il n'est plus la
        let mut w = world("bees");
        let pp = w.player.pos;
        let boss = w.content.enemies.iter().position(|e| e.boss).unwrap() as u16;
        let spots = [170.0, 40.0, 70.0].map(|x| pp + Vec2::new(x, 0.0));
        for (kind, at) in [boss, soldier, soldier].into_iter().zip(spots) {
            let i = w.spawn_enemy(kind, at);
            (w.horde.hp[i], w.horde.max_hp[i]) = (1e6, 1e6);
        }
        let stung = |w: &mut sim::World, secs: u32| {
            let mut n = [0, 0];
            for _ in 0..secs * 60 {
                // tenus en place
                for i in 0..w.horde.len() {
                    w.horde.pos[i] = if w.horde.kind[i] == boss { spots[0] } else { spots[1 + i % 2] };
                }
                w.tick(&sim::PlayerInput::default());
                for e in w.events.drain(..) {
                    if let Event::EnemyHit { kind, .. } = e {
                        n[(kind != boss) as usize] += 1;
                    }
                }
            }
            n
        };
        let [on_boss, on_horde] = stung(&mut w, 3);
        assert!(on_boss > 0 && on_horde == 0, "{on_boss} au boss, {on_horde} a la horde");
        let i = (0..w.horde.len()).find(|&i| w.horde.kind[i] == boss).unwrap();
        w.horde.hp[i] = 0.0;
        assert!(stung(&mut w, 4)[1] > 0);

        // Baguette de glace : un eclat lent touche chaque ennemi une fois, a moitie apres le premier
        let mut w = world("ice_rod");
        let pp = w.player.pos;
        for x in [60.0, 90.0] {
            let i = w.spawn_enemy(soldier, pp + Vec2::new(x, 0.0));
            (w.horde.hp[i], w.horde.max_hp[i], w.horde.stun[i]) = (1e6, 1e6, 60.0);
        }
        while w.projectiles.is_empty() {
            w.tick(&sim::PlayerInput::default());
        }
        w.projectiles.truncate(1);
        let mut hits = Vec::new();
        while !w.projectiles.is_empty() {
            // un seul eclat : l'arme ne tire plus
            w.weapons.iter_mut().for_each(|s| s.cd = 9.0);
            w.tick(&sim::PlayerInput::default());
            hits.extend(w.events.drain(..).filter_map(|e| if let Event::EnemyHit { damage, .. } = e { Some(damage) } else { None }));
        }
        assert!(hits.len() == 2 && (hits[1] / hits[0] - 0.5).abs() < 0.01, "{hits:?}");

        // Baguette du blizzard : l'eclat explose et gele la cible et ses voisins, pas tout l'ecran ; un boss s'en defait
        let mut w = world("ether");
        let pp = w.player.pos;
        for at in [Vec2::new(60.0, 0.0), Vec2::new(62.0, 25.0), Vec2::new(62.0, -25.0), Vec2::new(-150.0, 0.0)] {
            let i = w.spawn_enemy(soldier, pp + at);
            (w.horde.hp[i], w.horde.max_hp[i]) = (1e6, 1e6);
        }
        while w.projectiles.is_empty() {
            w.tick(&sim::PlayerInput::default());
        }
        w.projectiles.truncate(1);
        while !w.projectiles.is_empty() {
            w.tick(&sim::PlayerInput::default());
        }
        let frozen: Vec<bool> = w.horde.freeze.iter().map(|&f| f > 0.0).collect();
        assert_eq!(frozen, [true, true, true, false]);
    }
    #[cfg(feature = "test_unlock")]
    #[test]
    fn test_copy_unlocks_everything() {
        let c = content();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let meta = crate::meta::Meta::load(&root);
        let mut p = Profile::default();
        crate::game::unlock_everything(&mut p, &c, &meta);
        let locked: Vec<&String> = c.characters.iter().filter(|(_, d)| d.unlock != Some(sim::defs::UnlockDef::AllTrophies) && !super::unlocked(&c, d, &p)).map(|(id, _)| id).collect();
        assert!(locked.is_empty(), "encore verrouilles : {locked:?}");
        assert!(crate::stages::stage_ids(&c).iter().all(|s| p.won(s)));
        assert!(p.weapons.contains("powder_keg") && p.weapons.contains("master_sword"));
    }
}
