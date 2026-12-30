//! Defi du jour (1.1.1) : resume des regles avant le depart, sur la partie prete et figee. 1.3.0 : il suit
//! l'arrivee du heros et s'ouvre comme un rideau (un trait d'or s'etire au centre puis s'ecarte). Le titre
//! descend, le personnage du jour marche au centre de son halo, puis les regles et les reliques
//! apparaissent l'une apres l'autre ; « Partir ! » pulse quand tout est affiche. Le detail des reliques
//! (nom et bonus) passe ensuite de l'une a l'autre, ou au choix avec gauche / droite.
//! Aussi le tirage du Sceau du hasard au depart d'une partie : deux rouleaux, avantage puis defaut.
use crate::hud::{frame_rect, text, wrap, BACK, GOLD};
use crate::lang::Lang;
use crate::meta::{Meta, Seal};
use crate::profile::Profile;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::defs::{Content, Stat};

const SOFT: Color = rgb(210, 210, 236);
const HERO: Color = rgb(255, 120, 110);
/// Apparition des lignes (stage, difficulte, Sceaux), puis des Sceaux et des reliques un a un.
const LINE_AT: [f32; 3] = [0.5, 0.75, 1.0];
const SEAL_STEP: f32 = 0.15;
const RELIC_STEP: f32 = 0.18;
/// Debut des reliques apres `n` Sceaux.
fn relic_at(n: usize) -> f32 {
    LINE_AT[2] + SEAL_STEP * n as f32 + 0.25
}
/// Ouverture en rideau, avant le reste.
const OPEN: f32 = 0.55;
/// Tout est affiche, au plus tard (cinq Sceaux, cinq reliques) ; un appui avant saute l'animation.
pub const SHOWN: f32 = OPEN + LINE_AT[2] + SEAL_STEP * 5.0 + 0.25 + RELIC_STEP * 5.0 + 0.25;
/// Duree du detail d'une relique avant la suivante.
pub const RELIC_HOLD: f32 = 2.5;

/// Dessine une icone centree sur `c` (les images sont calees sur leur pivot, pas sur leur centre).
pub(crate) fn icon_at(list: &mut DrawList, atlas: &engine::assets::Atlas, a: engine::assets::AnimId, c: Vec2, sc: f32, alpha: f32) {
    let f = atlas.frame(a, 0.0);
    let off = Vec2::new(f.px as f32 - f.w as f32 * 0.5, f.py as f32 - f.h as f32 * 0.5) * sc;
    list.frame(f, (c + off).round(), &Params::default().scale(Vec2::splat(sc)).color([1.0, 1.0, 1.0, alpha]));
}

/// 0 avant `at`, puis monte jusqu'a 1 en `len` secondes.
fn ramp(t: f32, at: f32, len: f32) -> f32 {
    ((t - at) / len).clamp(0.0, 1.0)
}

#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, content: &Content, meta: &Meta, rules: &Profile, character: &str, map: &str, t: f32, sel: usize) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let rt = ctx.real_time as f32;
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    // rideau : un trait d'or s'etire depuis le centre, puis le voile s'ouvre vers le haut et le bas
    let stretch = 1.0 - (1.0 - ramp(t, 0.0, 0.18)).powi(2);
    let open = 1.0 - (1.0 - ramp(t, 0.18, OPEN - 0.18)).powi(3);
    let h = (view.y * open).max(2.0).round();
    let top = ((view.y - h) * 0.5).round();
    list.rect(white, Vec2::new(0.0, top), Vec2::new(view.x, h), [0.01, 0.01, 0.05, 0.78 * stretch]);
    let edge = 1.0 - ramp(t, OPEN, 0.35);
    if edge > 0.0 {
        let w = (view.x * stretch).round();
        let x = ((view.x - w) * 0.5).round();
        for y in [top, top + h - 1.0] {
            list.rect(white, Vec2::new(x, y), Vec2::new(w, 1.0), with_alpha(GOLD, edge));
        }
    }
    let t = t - OPEN;
    let cx = (view.x * 0.5).round();

    // titre qui descend
    let title = lang.get("ui.daily");
    let u = ramp(t, 0.0, 0.35);
    let drop = (1.0 - u) * (1.0 - u) * -40.0;
    let ts = crate::hud::title_scale(main, title, view.x, 3.0);
    text(list, main, &crate::hud::hl(title), Vec2::new(cx, (10.0 + drop).round()), ts, with_alpha(WHITE, u), Align::Center);

    // personnage du jour : halo tournant, il marche sur place
    let (px, py) = ((cx - view.x * 0.22).round(), (view.y * 0.5 + 10.0).round());
    let u = ramp(t, 0.15, 0.35);
    if u > 0.0 {
        list.set(Space::Ui, Blend::Add);
        for k in 0..12 {
            let a = rt * 0.6 + k as f32 * std::f32::consts::TAU / 12.0;
            let d = Vec2::new(a.cos(), a.sin());
            for s in 0..6 {
                let p = Vec2::new(px, py - 20.0) + d * (18.0 + s as f32 * 7.0);
                list.rect(white, p.round(), Vec2::splat(2.0), [1.0, 0.85, 0.4, 0.10 * u * (1.0 - s as f32 / 6.0)]);
            }
        }
        list.set(Space::Ui, Blend::Alpha);
        if let Some(a) = content.characters.get(character).and_then(|c| atlas.find(&c.sprite, "walk_down")) {
            let pop = 3.0 + (1.0 - u) * 1.5;
            list.frame(atlas.frame(a, t.max(0.0)), Vec2::new(px, py), &Params::default().scale(Vec2::splat(pop)).color([1.0, 1.0, 1.0, u]));
        }
        text(list, main, &crate::chars::name(lang, character), Vec2::new(px, py + 8.0), 1.0, with_alpha(GOLD, u), Align::Center);
    }

    let x0 = (cx - view.x * 0.04).round();
    // 1.5.2 : tous les bonus de la boutique pour tous, sous le personnage
    let u = ramp(t, LINE_AT[2], 0.3);
    let half = (x0 - 12.0 - px).min(px - 12.0);
    for (k, line) in wrap(main, lang.get("ui.daily_bonus"), half * 2.0, 1.0).iter().enumerate() {
        text(list, main, line, Vec2::new(px, py + 28.0 + k as f32 * crate::hud::LINE), 1.0, with_alpha(SOFT, u), Align::Center);
    }

    // regles, une ligne apres l'autre
    let x1 = (view.x - 16.0).round();
    let seals: Vec<_> = meta.seals.iter().filter(|s| rules.seals.contains(&s.id)).collect();
    let diff = meta.difficulties.get(rules.difficulty).map_or(String::new(), |d| lang.get(&format!("difficulty.{}.name", d.id)).to_string());
    let rows: [(&str, String, Color); 3] = [
        (lang.get("ui.stage"), crate::stages::stage_name(lang, map), WHITE),
        (lang.get("ui.difficulty"), diff, HERO),
        (lang.get("ui.daily_seal"), seals.len().to_string(), GOLD),
    ];
    let mut y = (view.y * 0.22).round();
    for (k, (label, value, c)) in rows.iter().enumerate() {
        let u = ramp(t, LINE_AT[k], 0.2);
        let slide = ((1.0 - u) * 24.0).round();
        text(list, main, label, Vec2::new(x0 + slide, y), 1.0, with_alpha(SOFT, u), Align::Left);
        text(list, main, value, Vec2::new(x1 + slide, y), 1.0, with_alpha(*c, u), Align::Right);
        y += 18.0;
    }
    // Sceaux du jour : icone et effet, l'un apres l'autre
    let mut fx: Vec<Vec<String>> = seals.iter().map(|s| wrap(main, lang.get(&format!("seal.{}.desc", s.id)), x1 - x0 - 20.0, 1.0)).collect();
    // petit ecran et beaucoup de Sceaux : leur nom seulement, pour garder les reliques au-dessus de « Partir ! »
    let h: f32 = fx.iter().map(|l| l.len() as f32 * crate::hud::LINE + 3.0).sum();
    if y + h + 72.0 + main.line_height as f32 > view.y - 34.0 {
        fx = seals.iter().map(|s| vec![lang.get(&format!("seal.{}.name", s.id)).to_string()]).collect();
    }
    for (i, s) in seals.iter().enumerate() {
        let u = ramp(t, LINE_AT[2] + SEAL_STEP * (i as f32 + 1.0), 0.2);
        let slide = ((1.0 - u) * 24.0).round();
        if let Some(a) = atlas.find(&s.icon, "0") {
            icon_at(list, atlas, a, Vec2::new(x0 + 8.0 + slide, (y + main.line_height as f32 * 0.5).round()), 1.0, u);
        }
        for line in &fx[i] {
            text(list, main, line, Vec2::new(x0 + 20.0 + slide, y), 1.0, with_alpha(GOLD, u), Align::Left);
            y += crate::hud::LINE;
        }
        y += 3.0;
    }

    // reliques : chacune surgit avec un eclat
    let relic_at = relic_at(seals.len());
    y += 8.0;
    let u = ramp(t, relic_at - 0.1, 0.2);
    text(list, main, lang.get("ui.tab.relics"), Vec2::new(x0, y), 1.0, with_alpha(SOFT, u), Align::Left);
    let relics: Vec<_> = rules.equipped.iter().filter_map(|id| meta.relics.iter().find(|r| r.id == *id)).filter(|r| atlas.find(&r.icon, "0").is_some()).collect();
    let icons: Vec<_> = relics.iter().filter_map(|r| atlas.find(&r.icon, "0")).collect();
    // relique detaillee sous la rangee, une fois toutes arrivees
    let pick = (t >= SHOWN - OPEN && !icons.is_empty()).then(|| sel % icons.len());
    // case de 40 px : une icone de 16 px a l'echelle 2 (32 px) y tient avec sa marge
    let (cell, half) = (44.0, 20.0);
    let iy = y + 38.0;
    let ix0 = x0 + ((x1 - x0) - cell * icons.len() as f32) * 0.5 + cell * 0.5;
    for (i, &a) in icons.iter().enumerate() {
        let at = relic_at + RELIC_STEP * i as f32;
        let u = ramp(t, at, 0.15);
        if u <= 0.0 {
            continue;
        }
        let c = Vec2::new((ix0 + cell * i as f32).round(), iy);
        list.rect(white, c - Vec2::splat(half), Vec2::splat(half * 2.0), with_alpha(BACK, 0.9 * u));
        let on = pick == Some(i);
        frame_rect(list, white, c - Vec2::splat(half), Vec2::splat(half * 2.0), with_alpha(GOLD, if on { 0.75 + 0.25 * (rt * 5.0).sin() } else { 0.45 * u }));
        if on {
            frame_rect(list, white, c - Vec2::splat(half + 2.0), Vec2::splat(half * 2.0 + 4.0), with_alpha(GOLD, 0.35));
        }
        list.probe_block(c - Vec2::splat(half), Vec2::splat(half * 2.0), "relique du jour");
        let flash = 1.0 - ramp(t, at, 0.3);
        if flash > 0.0 {
            list.set(Space::Ui, Blend::Add);
            let r = half + (1.0 - flash) * 10.0;
            list.rect(white, c - Vec2::splat(r), Vec2::splat(r * 2.0), [1.0, 0.9, 0.5, 0.35 * flash]);
            list.set(Space::Ui, Blend::Alpha);
        }
        // petit rebond a l'apparition, toujours dans la case
        let sc = 2.0 + (1.0 - u) * 0.4;
        icon_at(list, atlas, a, c, sc, u);
    }
    if let Some(r) = pick.and_then(|k| relics.get(k)) {
        let mut y = iy + half + 6.0;
        let cx = ((x0 + x1) * 0.5).round();
        let name = lang.get(&format!("relic.{}.name", r.id));
        let fx = crate::meta::relic_fx(lang, r).join(", ");
        let lines = wrap(main, &fx, x1 - x0, 1.0);
        // 1.3.3 : haut du bouton Partir ; nom et effets sur une meme ligne s'ils n'y tiennent pas l'un sous l'autre
        let bottom = (ctx.view.y - 30.0).round() - 4.0;
        let ink = main.line_height as f32;
        if y + lines.len() as f32 * crate::hud::LINE + ink <= bottom {
            text(list, main, name, Vec2::new(cx, y), 1.0, GOLD, Align::Center);
            for line in lines {
                y += crate::hud::LINE;
                text(list, main, &line, Vec2::new(cx, y), 1.0, SOFT, Align::Center);
            }
        } else {
            for line in wrap(main, &format!("{name} : {fx}"), x1 - x0, 1.0) {
                if y + ink > bottom {
                    break;
                }
                text(list, main, &line, Vec2::new(cx, y), 1.0, GOLD, Align::Center);
                y += crate::hud::LINE;
            }
        }
    }

    go_button(list, ctx, lang, ramp(t, SHOWN - OPEN - 0.1, 0.2));
}

/// « Partir ! » qui pulse en bas de l'ecran (`u` : apparition).
fn go_button(list: &mut DrawList, ctx: &Ctx, lang: &Lang, u: f32) {
    button(list, ctx, lang.get("ui.prep_go"), u);
}

/// Bouton qui pulse en bas de l'ecran ; rend sa place.
pub(crate) fn button(list: &mut DrawList, ctx: &Ctx, go: &str, u: f32) -> (Vec2, Vec2) {
    let (view, white, main, rt) = (ctx.view, &ctx.atlas.white, ctx.atlas.font("main"), ctx.real_time as f32);
    let cx = (view.x * 0.5).round();
    let w = (main.measure(go) as f32 + 28.0).round();
    let (bp, bs) = (Vec2::new((cx - w * 0.5).round(), (view.y - 30.0).round()), Vec2::new(w, 20.0));
    if u > 0.0 {
        list.rect(white, bp, bs, with_alpha(BACK, 0.95 * u));
        let pulse = 0.55 + 0.45 * (rt * 4.0).sin();
        frame_rect(list, white, bp, bs, with_alpha(GOLD, pulse * u));
        list.probe_panel(bp, bs, "partir");
        text(list, main, go, Vec2::new(cx, crate::hud::mid_y(main, bp.y, bs.y, 1.0)), 1.0, with_alpha(GOLD, u), Align::Center);
    }
    (bp, bs)
}

/// Arret du rouleau de l'avantage, puis de celui du defaut ; « Partir ! » ensuite.
pub const GOOD_LAND: f32 = 1.3;
pub const BAD_LAND: f32 = 2.1;
pub const CHANCE_SHOWN: f32 = 2.5;

/// Case montree par un rouleau de `len` cases qui tourne vite puis ralentit et s'arrete sur `target` a `land`.
pub fn reel(t: f32, land: f32, len: usize, target: usize) -> usize {
    let turns = 3 * len + target;
    let u = (t / land).clamp(0.0, 1.0);
    ((turns as f32 * (1.0 - (1.0 - u).powi(3))) as usize).min(turns) % len.max(1)
}

/// Les deux rouleaux du Sceau du hasard (avantages, defauts possibles) et la case tiree de chacun.
pub fn chance_reels(s: &Seal, got: [(Stat, f32); 2]) -> [(Vec<(Stat, f32)>, usize); 2] {
    let bad: Vec<(Stat, f32)> = s.bad.iter().copied().filter(|b| b.0 != got[0].0).collect();
    let at = |v: &[(Stat, f32)], g: (Stat, f32)| v.iter().position(|&x| x == g).unwrap_or(0);
    [(s.good.clone(), at(&s.good, got[0])), (bad.clone(), at(&bad, got[1]))]
}

/// Tirage du Sceau du hasard (1.1.1), sur la partie prete et figee : le sceau, puis deux rouleaux.
pub fn draw_chance(list: &mut DrawList, ctx: &Ctx, lang: &Lang, s: &Seal, got: [(Stat, f32); 2], t: f32) {
    let view = ctx.view;
    let atlas = &ctx.atlas;
    let white = &atlas.white;
    let main = atlas.font("main");
    let rt = ctx.real_time as f32;
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.01, 0.01, 0.05, 0.72 * ramp(t, 0.0, 0.3)]);
    let cx = (view.x * 0.5).round();

    // nom du sceau qui descend, son icone qui palpite
    let u = ramp(t, 0.0, 0.35);
    let drop = (1.0 - u) * (1.0 - u) * -30.0;
    let name = lang.get(&format!("seal.{}.name", s.id));
    let ts = crate::hud::title_scale(main, name, view.x, 2.0);
    text(list, main, &crate::hud::hl(name), Vec2::new(cx, ((view.y * 0.14) + drop).round()), ts, with_alpha(WHITE, u), Align::Center);
    let iy = (view.y * 0.34).round();
    if let Some(a) = atlas.find(&s.icon, "0") {
        list.set(Space::Ui, Blend::Add);
        for k in 0..10 {
            let a = rt * 0.8 + k as f32 * std::f32::consts::TAU / 10.0;
            let p = Vec2::new(cx, iy) + Vec2::new(a.cos(), a.sin()) * (26.0 + 3.0 * (rt * 3.0 + k as f32).sin());
            list.rect(white, p.round(), Vec2::splat(2.0), [1.0, 0.85, 0.4, 0.3 * u]);
        }
        list.set(Space::Ui, Blend::Alpha);
        icon_at(list, atlas, a, Vec2::new(cx, iy), 3.0, u);
    }

    // rouleaux : l'avantage a gauche, le defaut a droite
    let w = ((view.x - 48.0) * 0.5).min(180.0).round();
    let (h, y) = (30.0, (view.y * 0.5).round());
    let reels = chance_reels(s, got);
    for (k, (vals, target)) in reels.iter().enumerate() {
        let (label, land, mark): (&str, f32, fn(&str) -> String) = if k == 0 { ("ui.chance_good", GOOD_LAND, crate::hud::hl_good) } else { ("ui.chance_bad", BAD_LAND, crate::hud::hl_bad) };
        let p = Vec2::new(if k == 0 { cx - 6.0 - w } else { cx + 6.0 }, y);
        let bc = p.x + w * 0.5;
        text(list, main, &mark(lang.get(label)), Vec2::new(bc.round(), y - 14.0), 1.0, with_alpha(WHITE, u), Align::Center);
        list.rect(white, p, Vec2::new(w, h), with_alpha(BACK, 0.92 * u));
        let landed = t >= land;
        frame_rect(list, white, p, Vec2::new(w, h), with_alpha(GOLD, if landed { 0.9 } else { 0.45 * u }));
        list.probe_panel(p, Vec2::new(w, h), "rouleau du hasard");
        let Some(&(st, v)) = vals.get(reel(t, land, vals.len(), *target)) else { continue };
        let val = crate::menus::stat_text(lang, st, v);
        let ty = crate::hud::mid_y(main, p.y, h, 1.0);
        if landed {
            // 1.4.1 : l'avantage dans la couleur de sa caracteristique, le defaut en rouge
            text(list, main, &crate::meta::stat_fx(lang, st, v), Vec2::new(bc.round(), ty), 1.0, WHITE, Align::Center);
            let flash = 1.0 - ramp(t, land, 0.35);
            if flash > 0.0 {
                list.set(Space::Ui, Blend::Add);
                let r = (1.0 - flash) * 8.0;
                list.rect(white, p - Vec2::splat(r), Vec2::new(w, h) + Vec2::splat(r * 2.0), [1.0, 0.9, 0.5, 0.4 * flash]);
                list.set(Space::Ui, Blend::Alpha);
            }
        } else {
            // en train de tourner : la case glisse vers le bas
            let slide = ((t * 37.0).fract() * 4.0).round();
            text(list, main, &val, Vec2::new(bc.round(), ty - 2.0 + slide), 1.0, with_alpha(SOFT, 0.85 * u), Align::Center);
        }
    }

    // nouveau tirage plus tard : rappel de la regle
    let u = ramp(t, BAD_LAND, 0.3);
    let renew = lang.get("ui.chance_renew").replace("{n}", &crate::stages::fmt_time(crate::meta::CHANCE_RUN_TIME));
    let mut ry = y + h + 12.0;
    for line in wrap(main, &renew, view.x - 48.0, 1.0) {
        text(list, main, &line, Vec2::new(cx, ry), 1.0, with_alpha(SOFT, u), Align::Center);
        ry += crate::hud::LINE;
    }
    go_button(list, ctx, lang, ramp(t, CHANCE_SHOWN - 0.1, 0.2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reel_stops_on_the_draw() {
        for len in 1..13 {
            for target in 0..len {
                assert_eq!(reel(GOOD_LAND, GOOD_LAND, len, target), target);
                assert_eq!(reel(9.0, BAD_LAND, len, target), target);
            }
        }
    }
}
