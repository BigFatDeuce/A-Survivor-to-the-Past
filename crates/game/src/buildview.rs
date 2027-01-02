//! Fenetre d'une partie des classements (1.2.1) : le personnage du joueur, ses Sceaux, ses armes (fusions
//! en evidence), ses objets et ses reliques en fin de partie. Ouverte par Valider ou un clic sur une ligne ;
//! « Mes parties » y ajoute le bouton Publier.
use crate::hud::{frame_rect, mid_y, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::profile::Build;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;

const SOFT: Color = rgb(228, 228, 244);
const FUSION: Color = rgb(255, 150, 240);
/// Case d'icone : icone, niveau, fusion.
type Slot = (String, Option<u32>, bool);

/// Partie montree.
#[derive(Clone, Debug, Default)]
pub struct BuildView {
    /// Nom deja mis en forme (titre de la Grande Fee) et score.
    pub name: String,
    pub score: String,
    pub points: u64,
    /// Personnage(s) (coop : separes par des virgules) et detail deja ecrit (temps, ennemis, difficulte...).
    pub character: String,
    pub detail: String,
    /// Texte des Sceaux (vide : inconnus).
    pub seals: String,
    /// 1.2.3 : detail du score (None : inconnu, parties precedentes). 1.3.3 : montre en tableau
    /// (`scores::parts_rows`) quand la fenetre est assez large, sinon en une ligne.
    pub parts: Option<crate::profile::ScoreParts>,
    /// 1.5.1, Boss Rush : instant de la mort de chaque boss, a la place du detail du score.
    pub marks: Vec<f32>,
    /// Master Quest : lignes du tableau, a la place du detail du score.
    pub rows: Vec<(String, String, String)>,
    /// Temps de la partie (s) et ennemis vaincus : en tout, et avant le boss final (colonne du detail du tableau).
    pub time: f32,
    pub kills: (u32, Option<u32>),
    pub build: Option<Build>,
    /// « Mes parties » : la partie peut etre publiee (bouton Publier).
    pub publish: bool,
    /// Partie enregistree (bouton Revoir).
    pub replay: Option<crate::replay::Source>,
    /// Bouton choisi : Revoir et Publier (s'ils existent), puis Fermer.
    pub sel: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    None,
    Moved,
    Close,
    Publish,
    Replay,
}

/// Boutons de la fenetre, dans l'ordre : Revoir, Publier, Fermer.
fn buttons(v: &BuildView) -> Vec<Action> {
    let mut b = Vec::new();
    if v.replay.is_some() {
        b.push(Action::Replay);
    }
    if v.publish {
        b.push(Action::Publish);
    }
    b.push(Action::Close);
    b
}

/// Largeur de la fenetre (si l'ecran la tient) ; a partir de `TABLE_W`, le score est detaille en tableau.
const WIDE: f32 = 600.0;
const TABLE_W: f32 = 560.0;
/// Bord gauche du tableau dans la fenetre (les rangees d'armes s'arretent avant).
const TABLE_X: f32 = 330.0;

pub struct Layout {
    pub panel: (Vec2, Vec2),
    pub buttons: Vec<(Vec2, Vec2)>,
}

pub fn layout(view: Vec2, n: usize) -> Layout {
    // 1.3.3 : plus large pour le tableau du score a cote des armes
    let w = (view.x - 24.0).min(WIDE).round();
    // 1.6.1 : assez haute pour les quatorze lignes d'un score complet au-dessus des boutons
    let h = (view.y - 24.0).min(288.0).round();
    let pos = ((view - Vec2::new(w, h)) * 0.5).round();
    let bw = if n > 2 { 100.0 } else { 110.0 };
    let gap = 10.0;
    let x0 = (pos.x + (w - bw * n as f32 - gap * (n - 1) as f32) * 0.5).round();
    let buttons = (0..n).map(|k| (Vec2::new(x0 + k as f32 * (bw + gap), pos.y + h - 26.0), Vec2::new(bw, 18.0))).collect();
    Layout { panel: (pos, Vec2::new(w, h)), buttons }
}

fn inside(m: Vec2, (p, s): (Vec2, Vec2)) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

/// Gauche / droite entre les boutons ; Valider ou clic : le bouton ; Retour ou clic hors de la fenetre : fermer.
pub fn input(nav: &NavIn, view: Vec2, v: &mut BuildView) -> Action {
    let kinds = buttons(v);
    let l = layout(view, kinds.len());
    let n = l.buttons.len();
    let before = v.sel;
    v.sel = v.sel.min(n - 1);
    if nav.back {
        return Action::Close;
    }
    if nav.left || nav.up {
        v.sel = (v.sel + n - 1) % n;
    } else if nav.right || nav.down {
        v.sel = (v.sel + 1) % n;
    }
    if let Some(m) = nav.hover {
        if let Some(k) = l.buttons.iter().position(|&r| inside(m, r)) {
            v.sel = k;
        }
    }
    let pick = if nav.click {
        match l.buttons.iter().position(|&r| inside(nav.mouse, r)) {
            Some(k) => Some(k),
            None if !inside(nav.mouse, l.panel) => return Action::Close,
            None => None,
        }
    } else {
        nav.confirm.then_some(v.sel)
    };
    match pick {
        Some(k) => kinds[k],
        None if v.sel != before => Action::Moved,
        None => Action::None,
    }
}

/// Icone d'atlas centree en `c`, avec son niveau en bas a droite (fusion : cadre rose).
#[allow(clippy::too_many_arguments)]
fn slot(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, icon: &str, level: Option<u32>, fusion: bool, c: Vec2, t: f32) {
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let box_ = (c - Vec2::splat(12.0), Vec2::splat(24.0));
    list.rect(white, box_.0, box_.1, [0.0, 0.0, 0.0, 0.35]);
    // (hors du controle automatique : le niveau mord expres sur le coin du cadre)
    let probe = list.probe.take();
    frame_rect(list, white, box_.0, box_.1, if fusion { with_alpha(FUSION, 0.5 + 0.4 * (t * 3.0).sin().abs()) } else { with_alpha(GOLD, 0.35) });
    list.probe = probe;
    if let Some(a) = atlas.find(icon, "0") {
        crate::daily_intro::icon_at(list, atlas, a, c, 1.0, 1.0);
    }
    if let Some(lv) = level {
        text(list, main, &lv.to_string(), Vec2::new(c.x + 13.0, c.y + 2.0), 1.0, WHITE, Align::Right);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &sim::defs::Content, meta: &crate::meta::Meta, white: &assetkit::meta::Frame, v: &BuildView, t: f32) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let main = atlas.font("main");
    let l = layout(view, buttons(v).len());
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.05, 0.55]);
    let (pp, ps) = l.panel;
    // fond plein : la liste des classements ne transparait pas sous le texte
    list.rect(white, pp, ps, [0.05, 0.035, 0.09, 1.0]);
    frame_rect(list, white, pp + Vec2::splat(2.0), ps - Vec2::splat(4.0), with_alpha(GOLD, 0.8));
    list.probe_panel(pp, ps, "fenetre du joueur");
    // en-tete : nom (avec son cadre) et score
    text(list, main, &v.name, Vec2::new(pp.x + 14.0, pp.y + 10.0), 1.0, WHITE, Align::Left);
    text(list, main, &v.score, Vec2::new(pp.x + ps.x - 14.0, pp.y + 10.0), 1.0, GOLD, Align::Right);
    // personnage (coop : le premier), dans sa couleur, qui marche sur place
    let card = (Vec2::new(pp.x + 12.0, pp.y + 30.0), Vec2::new(76.0, 80.0));
    list.rect(white, card.0, card.1, [0.0, 0.0, 0.0, 0.3]);
    frame_rect(list, white, card.0, card.1, with_alpha(GOLD, 0.35));
    let first = v.character.split(',').next().unwrap_or_default();
    if let Some(def) = content.characters.get(first) {
        let skin = v.build.as_ref().map(|b| b.skin.as_str()).filter(|s| !s.is_empty() && atlas.find(s, "idle_down").is_some()).unwrap_or(&def.sprite);
        if let Some(a) = atlas.find(skin, "walk_down").or_else(|| atlas.find(skin, "idle_down")) {
            list.frame(atlas.frame(a, t), Vec2::new(card.0.x + card.1.x * 0.5, card.0.y + card.1.y - 14.0), &Params::default().scale(Vec2::splat(2.0)));
        }
        let name = crate::chars::name(lang, first);
        for (i, line) in wrap(main, &name, card.1.x - 4.0, 1.0).iter().take(1).enumerate() {
            text(list, main, line, Vec2::new(card.0.x + card.1.x * 0.5, card.0.y + card.1.y + 3.0 + i as f32 * 12.0), 1.0, SOFT, Align::Center);
        }
    }
    // detail et Sceaux a droite du personnage ; 1.3.3 : fenetre large, le tableau du score a leur droite
    let table = ps.x >= TABLE_W;
    let tx = pp.x + TABLE_X;
    let x = card.0.x + card.1.x + 10.0;
    let w = if table { tx - 14.0 - x } else { pp.x + ps.x - 12.0 - x };
    let mut y = card.0.y;
    for line in wrap(main, &v.detail, w, 1.0) {
        text(list, main, &line, Vec2::new(x, y), 1.0, SOFT, Align::Left);
        y += crate::hud::LINE;
    }
    if !v.seals.is_empty() {
        text(list, main, &v.seals, Vec2::new(x, y), 1.0, rgb(255, 214, 160), Align::Left);
        y += crate::hud::LINE;
    }
    if !table {
        if let Some(p) = &v.parts {
            for line in wrap(main, &crate::scores::parts_line(lang, p), w, 1.0) {
                text(list, main, &line, Vec2::new(x, y), 1.0, GOLD, Align::Left);
                y += crate::hud::LINE;
            }
        }
        // Boss Rush : les douze instants, quatre par ligne
        let step = main.line_height as f32 + 1.0;
        for (k, m) in v.marks.iter().enumerate().take(12) {
            let at = Vec2::new(x + ((k % 4) as f32 * w / 4.0).round(), y + (k / 4) as f32 * step);
            text(list, main, &format!("{}. {}", k + 1, crate::stages::fmt_time(*m)), at, 1.0, if k == 11 { GOLD } else { SOFT }, Align::Left);
        }
        y += v.marks.len().min(12).div_ceil(4) as f32 * step;
    }
    y += 6.0;
    let y0 = (card.0.y + card.1.y + 18.0).max(y);
    let rows = match &v.parts {
        _ if !v.rows.is_empty() => v.rows.clone(),
        _ if !v.marks.is_empty() => crate::scores::rush_rows(lang, content, &v.marks),
        Some(p) => crate::scores::window_rows(lang, p, v.kills, v.points, v.time),
        None => Vec::new(),
    };
    if table && !rows.is_empty() {
        draw_table(list, main, white, &rows, tx, pp.x + ps.x - 14.0, card.0.y + 4.0, l.buttons[0].0.y - 6.0);
    }
    // fenetre etroite, partie gagnee : ses deux temps (dans le tableau de la fenetre large)
    let times: Vec<(&str, &str)> = match &v.parts {
        Some(p) if !table && p.won > 0 => ["ui.time_survived", "ui.parts_speed"].iter().filter_map(|k| rows.iter().find(|r| r.0 == lang.get(k))).map(|r| (r.0.as_str(), r.1.as_str())).collect(),
        _ => Vec::new(),
    };
    let Some(b) = &v.build else {
        // les parties en coop n'ont jamais d'equipement (pas une question de version)
        let none = if v.character.contains(',') { "ui.build_none_coop" } else { "ui.build_none" };
        for line in wrap(main, lang.get(none), w, 1.0) {
            text(list, main, &line, Vec2::new(x, y), 1.0, rgb(150, 150, 175), Align::Left);
            y += crate::hud::LINE;
        }
        for (label, time) in times {
            text(list, main, label, Vec2::new(x, y), 1.0, SOFT, Align::Left);
            text(list, main, time, Vec2::new(pp.x + ps.x - 14.0, y), 1.0, GOLD, Align::Right);
            y += crate::hud::LINE;
        }
        draw_buttons(list, ctx, lang, white, &l, v, t);
        return;
    };
    // armes (fusions en rose), objets, reliques : une rangee d'icones chacune
    let rows: [(&str, Vec<Slot>); 3] = [
        (
            "ui.build_weapons",
            b.weapons
                .iter()
                .filter_map(|(id, lv)| content.weapon_index(id).map(|i| &content.weapons[i as usize]).map(|d| (d.icon.clone(), Some(*lv), d.evolved)))
                .collect(),
        ),
        ("ui.build_items", b.items.iter().filter_map(|(id, lv)| content.passive_index(id).map(|i| (content.passives[i as usize].icon.clone(), Some(*lv), false))).collect()),
        ("ui.tab.relics", b.relics.iter().filter_map(|id| meta.relics.iter().find(|r| r.id == *id)).map(|r| (r.icon.clone(), None, false)).collect()),
    ];
    // sous le nom du personnage ; derniere rangee a 30 px au moins des boutons
    for (k, (label, icons)) in rows.iter().enumerate() {
        let ry = y0 + k as f32 * 30.0;
        text(list, main, lang.get(label), Vec2::new(pp.x + 14.0, mid_y(main, ry, 24.0, 1.0)), 1.0, SOFT, Align::Left);
        if icons.is_empty() {
            text(list, main, "-", Vec2::new(pp.x + 100.0, mid_y(main, ry, 24.0, 1.0)), 1.0, rgb(150, 150, 175), Align::Left);
        }
        for (i, (icon, lv, fusion)) in icons.iter().enumerate() {
            slot(list, ctx, white, icon, *lv, *fusion, Vec2::new(pp.x + 112.0 + i as f32 * 28.0, ry + 12.0), t);
        }
    }
    // a droite des armes et des objets
    for (k, (label, time)) in times.into_iter().enumerate() {
        let at = Vec2::new(pp.x + ps.x - 14.0, y0 + k as f32 * 30.0 - 1.0);
        text(list, main, label, at, 1.0, SOFT, Align::Right);
        text(list, main, time, at + Vec2::new(0.0, main.line_height as f32 + 1.0), 1.0, GOLD, Align::Right);
    }
    draw_buttons(list, ctx, lang, white, &l, v, t);
}

/// 1.3.3 : tableau du score : libelle, detail (aligne a droite au milieu) et points ; la derniere ligne
/// (le score) en or sous un trait.
#[allow(clippy::too_many_arguments)]
fn draw_table(list: &mut DrawList, main: &assetkit::meta::Font, white: &assetkit::meta::Frame, rows: &[(String, String, String)], x0: f32, x1: f32, y: f32, bottom: f32) {
    // ecran bas : lignes un peu plus serrees, jamais sur les boutons
    let step = (main.line_height as f32 + 1.0).min(((bottom - y - 9.0) / rows.len() as f32).floor());
    let mid = (x0 + (x1 - x0) * 0.68).round();
    list.rect(white, Vec2::new(x0 - 6.0, y - 4.0), Vec2::new(x1 - x0 + 12.0, rows.len() as f32 * step + 9.0), [0.0, 0.0, 0.0, 0.3]);
    for (k, (l, d, n)) in rows.iter().enumerate() {
        let ry = y + k as f32 * step + if k + 1 == rows.len() { 4.0 } else { 0.0 };
        let last = k + 1 == rows.len();
        if last {
            list.rect(white, Vec2::new(x0, ry - 3.0), Vec2::new(x1 - x0, 1.0), with_alpha(GOLD, 0.6));
        }
        // sans points : simple information, en retrait
        let (lc, dc) = if last { (GOLD, SOFT) } else if n.is_empty() { (rgb(135, 135, 160), rgb(135, 135, 160)) } else { (SOFT, rgb(170, 170, 195)) };
        text(list, main, l, Vec2::new(x0, ry), 1.0, lc, Align::Left);
        text(list, main, d, Vec2::new(mid, ry), 1.0, dc, Align::Right);
        text(list, main, n, Vec2::new(x1, ry), 1.0, if last { GOLD } else { WHITE }, Align::Right);
    }
}

/// Message du jeu (replay en chargement, introuvable) : sous la fenetre, qui cache le panneau du bas.
pub fn draw_note(list: &mut DrawList, ctx: &Ctx, white: &assetkit::meta::Frame, v: &BuildView, note: &str) {
    let main = ctx.atlas.font("main");
    let (pp, ps) = layout(ctx.view, buttons(v).len()).panel;
    let w = main.measure(note) as f32 + 12.0;
    let p = Vec2::new((pp.x + ps.x * 0.5 - w * 0.5).round(), pp.y + ps.y + 1.0);
    list.rect(white, p, Vec2::new(w, 11.0), with_alpha(BACK, 0.95));
    text(list, main, note, Vec2::new(pp.x + ps.x * 0.5, p.y), 1.0, GOLD, Align::Center);
}

fn draw_buttons(list: &mut DrawList, ctx: &Ctx, lang: &Lang, white: &assetkit::meta::Frame, l: &Layout, v: &BuildView, t: f32) {
    let main = ctx.atlas.font("main");
    let labels = buttons(v).into_iter().map(|b| match b {
        Action::Replay => lang.get("ui.replay_watch"),
        Action::Publish => lang.get("ui.publish"),
        _ => lang.get("ui.close"),
    });
    for (k, (&(p, s), label)) in l.buttons.iter().zip(labels).enumerate() {
        let on = k == v.sel;
        list.rect(white, p, s, with_alpha(BACK, if on { 0.95 } else { 0.75 }));
        frame_rect(list, white, p, s, with_alpha(GOLD, if on { 0.0 } else { 0.5 }));
        if on {
            crate::hub::focus_frame(list, ctx, p, s);
            let blink = (t * 3.0).fract() < 0.75;
            text(list, main, "▶", Vec2::new(p.x + 4.0, mid_y(main, p.y, s.y, 1.0)), 1.0, with_alpha(GOLD, if blink { 1.0 } else { 0.6 }), Align::Left);
        }
        list.probe_panel(p, s, "bouton de la fenetre du joueur");
        text(list, main, label, Vec2::new(p.x + s.x * 0.5, mid_y(main, p.y, s.y, 1.0)), 1.0, if on { GOLD } else { SOFT }, Align::Center);
    }
}

/// Sceaux d'une partie en clair : « 5 Sceaux + hasard », « 2 Sceaux », « Aucun Sceau »... Le Sceau du
/// hasard (sans effet sur le score) est compte a part. Vide : Sceaux inconnus (avant la 1.2.1).
pub fn seals_text(lang: &Lang, seals: Option<&[String]>) -> String {
    let Some(seals) = seals else { return String::new() };
    let chance = seals.iter().any(|s| s == "luck");
    let n = seals.len() - chance as usize;
    let key = match (n, chance) {
        (0, false) => "ui.seals_none",
        (0, true) => "ui.seals_chance_only",
        (1, false) => "ui.seals_one",
        (1, true) => "ui.seals_one_chance",
        (_, false) => "ui.seals_n",
        (_, true) => "ui.seals_n_chance",
    };
    lang.get(key).replace("{n}", &n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seals_counted_with_chance_apart() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let l = Lang::load(&root, "fr");
        let s = |v: &[&str]| seals_text(&l, Some(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>()));
        assert_eq!(seals_text(&l, None), "");
        assert_eq!(s(&[]), "Aucun Sceau");
        assert_eq!(s(&["luck"]), "Chance tentée");
        assert_eq!(s(&["seal_might"]), "1 Sceau");
        assert_eq!(s(&["seal_might", "luck"]), "1 Sceau + chance");
        assert_eq!(s(&["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine"]), "5 Sceaux");
        assert_eq!(s(&["seal_might", "seal_swarm", "seal_fury", "seal_haste", "seal_famine", "luck"]), "5 Sceaux + chance");
        assert_eq!(s(&["seal_fury", "seal_haste", "luck"]), "2 Sceaux + chance");
    }

    #[test]
    fn buttons_navigate_both_ways() {
        let view = Vec2::new(640.0, 360.0);
        let mut v = BuildView { publish: true, ..Default::default() };
        let nav = |f: fn(&mut NavIn)| {
            let mut n = NavIn::default();
            f(&mut n);
            n
        };
        assert!(matches!(input(&nav(|n| n.right = true), view, &mut v), Action::Moved) && v.sel == 1);
        assert!(matches!(input(&nav(|n| n.left = true), view, &mut v), Action::Moved) && v.sel == 0);
        assert!(matches!(input(&nav(|n| n.confirm = true), view, &mut v), Action::Publish));
        v.sel = 1;
        assert!(matches!(input(&nav(|n| n.confirm = true), view, &mut v), Action::Close));
        assert!(matches!(input(&nav(|n| n.back = true), view, &mut v), Action::Close));
        // clic hors de la fenetre : fermer
        let out = NavIn { click: true, mouse: Vec2::new(1.0, 1.0), ..NavIn::default() };
        assert!(matches!(input(&out, view, &mut v), Action::Close));
        let b = layout(view, 2).buttons[0];
        let on = NavIn { click: true, mouse: b.0 + Vec2::ONE, ..NavIn::default() };
        assert!(matches!(input(&on, view, &mut v), Action::Publish));
        // partie enregistree : Revoir en premier, trois boutons qui tiennent dans la fenetre (4:3 compris)
        v.replay = Some(crate::replay::Source::Local("k".into()));
        v.sel = 0;
        assert_eq!(input(&nav(|n| n.confirm = true), view, &mut v), Action::Replay);
        assert!(matches!(input(&nav(|n| n.left = true), view, &mut v), Action::Moved) && v.sel == 2);
        for w in [Vec2::new(480.0, 360.0), view] {
            let l = layout(w, 3);
            let (p, s) = l.panel;
            assert!(l.buttons.iter().all(|b| b.0.x >= p.x && b.0.x + b.1.x <= p.x + s.x));
        }
    }
}
