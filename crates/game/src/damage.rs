//! Degats de chaque arme, sur les ecrans de fin : a droite du bilan, ou a gauche du menu au Boss Rush (`World::damage_by_weapon`).
use crate::hud::{frame_rect, text, GOLD};
use crate::lang::Lang;
use crate::visuals::Vis;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align, Color, Params, WHITE};
use engine::gfx::DrawList;
use engine::Vec2;
use sim::World;

const SOFT: Color = rgb(210, 210, 236);
const FUSION: Color = rgb(255, 150, 240);
/// Lignes montrees (les armes echangees en route passent apres les six places).
const ROWS: usize = 6;
const HEAD: f32 = 19.0;
const ROW: f32 = 17.0;

/// Part d'une arme en clair : « 34 % », « <1 % ».
fn share(d: f64, all: f64) -> String {
    let p = d / all.max(1.0) * 100.0;
    if p < 1.0 { "<1 %".into() } else { format!("{p:.0} %") }
}

/// Cadre a droite du bilan (300 px au milieu de l'ecran), qui commence en `y`.
pub fn side(view: Vec2, y: f32, n: usize) -> (Vec2, Vec2) {
    let x = ((view.x + 300.0f32.min(view.x - 40.0)) * 0.5).round() + 10.0;
    (Vec2::new(x, y), Vec2::new((view.x - 8.0 - x).min(156.0), HEAD + n as f32 * ROW + 3.0))
}

/// Boss Rush : sous les boss, a gauche du menu, sur deux colonnes.
pub fn corner(view: Vec2, y: f32, n: usize) -> (Vec2, Vec2) {
    let w = ((view.x - 240.0) * 0.5 - 16.0).min(180.0);
    (Vec2::new(8.0, y), Vec2::new(w, HEAD + n.div_ceil(2) as f32 * ROW + 3.0))
}

/// `cols` : colonnes d'armes ; `a` : opacite.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, world: &World, vis: &Vis, lang: &Lang, place: fn(Vec2, f32, usize) -> (Vec2, Vec2), y: f32, cols: usize, a: f32) {
    let all = world.damage_by_weapon();
    let total: f64 = all.iter().map(|d| d.1).sum();
    let n = all.len().min(ROWS);
    if n == 0 {
        return;
    }
    let atlas = &ctx.atlas;
    let (main, white) = (atlas.font("main"), &atlas.white);
    let (p, s) = place(ctx.view, y, n);
    list.rect(white, p, s, [0.0, 0.0, 0.0, 0.35 * a]);
    frame_rect(list, white, p, s, with_alpha(GOLD, 0.35 * a));
    // le total, quand il tient a cote du titre
    let sum = crate::scores::fmt_score(total as u64);
    let title = lang.get("ui.damage_dealt");
    text(list, main, title, p + Vec2::new(5.0, 2.0), 1.0, with_alpha(GOLD, a), Align::Left);
    if main.measure(title) as f32 + main.measure(&sum) as f32 + 18.0 <= s.x {
        text(list, main, &sum, p + Vec2::new(s.x - 5.0, 2.0), 1.0, with_alpha(WHITE, a), Align::Right);
    }
    let cw = ((s.x - 6.0) / cols as f32).floor();
    let per = n.div_ceil(cols);
    // les nombres : tous ou aucun
    let wide = main.measure(&crate::scores::fmt_score(all[0].1 as u64)) as f32 + main.measure("100 %") as f32 + 8.0 <= cw - 23.0;
    for (k, &(id, d)) in all.iter().take(n).enumerate() {
        let at = p + Vec2::new(3.0 + (k / per) as f32 * cw, HEAD + (k % per) as f32 * ROW);
        list.frame(atlas.frame(vis.weapons[id as usize].icon, 0.0), at + Vec2::new(9.0, 8.0), &Params { color: with_alpha(WHITE, a), ..Params::default() });
        // barre sous les chiffres, a l'echelle de la meilleure arme
        let (x0, x1) = (at.x + 20.0, at.x + cw - 3.0);
        let bar = ((x1 - x0) * (d / all[0].1) as f32).round().max(1.0);
        list.rect(white, Vec2::new(x0, at.y + 14.0), Vec2::new(x1 - x0, 2.0), [1.0, 1.0, 1.0, 0.12 * a]);
        let fused = world.content.weapons[id as usize].evolved;
        list.rect(white, Vec2::new(x0, at.y + 14.0), Vec2::new(bar, 2.0), with_alpha(if fused { FUSION } else { GOLD }, 0.9 * a));
        let pct = share(d, total);
        text(list, main, &pct, Vec2::new(x1, at.y), 1.0, with_alpha(WHITE, a), Align::Right);
        if wide {
            text(list, main, &crate::scores::fmt_score(d as u64), Vec2::new(x0, at.y), 1.0, with_alpha(SOFT, a), Align::Left);
        }
    }
}

/// Captures et controle des textes : les degats de six armes, sans avoir joue ; `hold` : il les porte aussi.
pub fn sample(w: &mut World, hold: bool) {
    if hold {
        w.weapons.clear();
    }
    w.dealt.fill(0.0);
    for (k, id) in ["master_sword", "ether", "silver_bow", "golden_bees", "bombs", "hookshot"].iter().enumerate() {
        let Some(i) = w.content.weapon_index(id) else { continue };
        if hold {
            w.add_weapon(i);
        }
        w.dealt[i as usize] = 11_284_310.0 / (1.0 + k as f64 * k as f64 * 0.9 + k as f64 * 0.3);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{PlayerInput, World};

    fn world(map: &str) -> World {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        World::new(crate::content::load_content(&root), "link", map, 7)
    }

    #[test]
    fn shares_read_well() {
        assert_eq!(share(34.4, 100.0), "34 %");
        assert_eq!(share(0.4, 100.0), "<1 %");
        assert_eq!(share(5.0, 5.0), "100 %");
    }

    /// Ce que perdent les ennemis va a l'arme qui frappe, brulure comprise, jamais au-dela de leur vie.
    #[test]
    fn every_hit_is_credited() {
        for id in ["bow", "fire_rod", "sword"] {
            let mut w = world("hyrule_field");
            w.spawning = false;
            w.player.god = true;
            w.weapons.clear();
            let k = w.content.weapon_index(id).unwrap();
            w.add_weapon(k);
            let e = w.content.enemy_index("soldier_blue").unwrap();
            for j in 0..6 {
                w.spawn_enemy(e, w.player.pos + Vec2::from_angle(j as f32) * 30.0);
            }
            let start: f32 = w.horde.hp.iter().sum();
            for _ in 0..600 {
                w.tick(&PlayerInput::default());
                w.events.clear();
            }
            let left: f32 = w.horde.hp.iter().map(|h| h.max(0.0)).sum();
            let d = w.damage_by_weapon();
            assert!(d.len() == 1 && d[0].0 == k, "{id} : {d:?}");
            assert!(d[0].1 > 0.0 && (d[0].1 - (start - left) as f64).abs() < 0.5, "{id} : {d:?}, perdu {}", start - left);
        }
    }

    /// Fusion : l'arme nouvelle reprend les degats de l'ancienne ; echange : chacune les siens.
    #[test]
    fn fusion_keeps_the_count() {
        let mut w = world("hyrule_field");
        let id = |w: &World, s: &str| w.content.weapon_index(s).unwrap();
        let (bow, silver, bees) = (id(&w, "bow"), id(&w, "silver_bow"), id(&w, "bees"));
        w.weapons.clear();
        w.add_weapon(silver);
        (w.dealt[bow as usize], w.dealt[silver as usize], w.dealt[bees as usize]) = (100.0, 50.0, 200.0);
        assert_eq!(w.damage_by_weapon(), vec![(bees, 200.0), (silver, 150.0)]);
    }

    /// Le cadre tient dans l'ecran, a cote du bilan et du menu.
    #[test]
    fn panel_fits() {
        for v in [Vec2::new(640.0, 360.0), Vec2::new(480.0, 360.0), Vec2::new(853.0, 360.0), Vec2::new(568.0, 320.0)] {
            let (p, s) = side(v, 120.0, ROWS);
            assert!(s.x >= 56.0 && p.x + s.x <= v.x && p.x >= (v.x + 300.0) * 0.5, "{v} : {p} {s}");
            let (p, s) = corner(v, crate::stages::victory_y(v, 4, 0) - 2.0, ROWS);
            assert!(p.x + s.x <= (v.x - 240.0) * 0.5 && p.y + s.y <= v.y, "{v} : {p} {s}");
        }
    }
}
