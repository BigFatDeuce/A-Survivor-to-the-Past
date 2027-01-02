//! 1.5.3 : petite fenetre de la Grande Fee pour choisir l'effet du pseudo en ligne : nom simple, couleurs et cadres deja achetes
//! (`Profile::title`), le pseudo du joueur dessine avec chacun. Ouverte en choisissant une offrande deja achetee.
use crate::figbuy::sized;
use crate::hud::{frame_rect, mid_y, text, GOLD};
use crate::lang::Lang;
use crate::menus::NavIn;
use crate::meta::Meta;
use crate::profile::Profile;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align};
use engine::gfx::DrawList;
use engine::Vec2;

/// Hauteur d'une ligne : le plus grand cadre depasse le texte de 4 pixels de chaque cote (`hud::frame_room`).
const ROW: f32 = 26.0;
const HEAD: f32 = 27.0;
const FOOT: f32 = 22.0;

pub enum Pick {
    None,
    Moved,
    /// Effet choisi : 0, nom simple ; 1 a 8, les offrandes.
    Wear(usize),
    Close,
}

/// Fenetre (coin, taille) et ses `n` lignes.
fn layout(view: Vec2, n: usize) -> (Vec2, Vec2, Vec<(Vec2, Vec2)>) {
    let b = sized(view, 340.0, HEAD + ROW * n as f32 + FOOT);
    let rows = (0..n).map(|k| (b.pos + Vec2::new(8.0, HEAD + ROW * k as f32), Vec2::new(b.size.x - 16.0, ROW - 2.0))).collect();
    (b.pos, b.size, rows)
}

fn inside(m: Vec2, p: Vec2, s: Vec2) -> bool {
    m.x >= p.x && m.y >= p.y && m.x < p.x + s.x && m.y < p.y + s.y
}

pub fn input(nav: &NavIn, view: Vec2, n: usize, sel: &mut usize) -> Pick {
    let (pos, size, rows) = layout(view, n);
    let at = |m: Vec2| rows.iter().position(|&(p, s)| inside(m, p, s));
    let before = *sel;
    if let Some(k) = nav.hover.and_then(at) {
        *sel = k;
    }
    if nav.up || nav.left {
        *sel = (*sel + n - 1) % n;
    } else if nav.down || nav.right {
        *sel = (*sel + 1) % n;
    }
    if nav.back {
        return Pick::Close;
    }
    if nav.click {
        // hors de la fenetre : elle se ferme (tactile)
        return match at(nav.mouse) {
            Some(k) => Pick::Wear(k),
            None if !inside(nav.mouse, pos, size) => Pick::Close,
            None => Pick::None,
        };
    }
    if nav.confirm {
        return Pick::Wear(*sel);
    }
    if *sel != before { Pick::Moved } else { Pick::None }
}

pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, meta: &Meta, p: &Profile, sel: usize) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let n = p.title as usize + 1;
    let (pos, size, rows) = layout(ctx.view, n);
    sized(ctx.view, size.x, size.y).panel(list, ctx, lang.get("ui.name_fx.title"));
    for (k, &(rp, rs)) in rows.iter().enumerate() {
        let (on, worn) = (k == sel, k as u32 == p.worn_title());
        list.rect(white, rp, rs, if on { [0.14, 0.1, 0.02, 1.0] } else { [0.03, 0.03, 0.06, 1.0] });
        if on {
            frame_rect(list, white, rp, rs, GOLD);
        }
        list.probe_panel(rp, rs, "effet du nom");
        if worn {
            crate::hub::check(list, white, rp + Vec2::new(5.0, 5.0), crate::hub::GREEN);
        }
        let y = mid_y(main, rp.y, rs.y, 1.0);
        let name = crate::shop::titled_name(k as u32 | p.prestige << 4, &p.name);
        text(list, main, &name, Vec2::new(rp.x + 24.0, y), 1.0, rgb(255, 255, 255), Align::Left);
        let what = match k.checked_sub(1).and_then(|j| meta.titles.get(j)) {
            Some(t) => lang.get(&format!("title.{}", t.id)),
            None => lang.get("ui.name_fx.none"),
        };
        text(list, main, what, Vec2::new(rp.x + rs.x - 10.0, y), 1.0, if worn { crate::hub::GREEN } else { rgb(170, 170, 195) }, Align::Right);
    }
    let y = mid_y(main, pos.y + size.y - FOOT, FOOT - 4.0, 1.0);
    text(list, main, lang.get("ui.name_fx.hint"), Vec2::new(pos.x + size.x * 0.5, y), 1.0, with_alpha(rgb(200, 200, 225), 0.8), Align::Center);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout tient a l'ecran le plus bas ; clavier en boucle ; un clic choisit, a cote de la fenetre il ferme.
    #[test]
    fn choose_a_name_effect() {
        let view = Vec2::new(480.0, 360.0);
        let (pos, size, rows) = layout(view, 9);
        assert!(rows[8].0.y + ROW <= pos.y + size.y - FOOT + 2.0 && size.y <= view.y - 16.0);
        let mut sel = 0;
        assert!(matches!(input(&NavIn { up: true, ..Default::default() }, view, 9, &mut sel), Pick::Moved) && sel == 8);
        assert!(matches!(input(&NavIn { confirm: true, ..Default::default() }, view, 9, &mut sel), Pick::Wear(8)));
        let click = |m: Vec2| NavIn { click: true, mouse: m, ..Default::default() };
        assert!(matches!(input(&click(rows[2].0 + Vec2::splat(3.0)), view, 9, &mut sel), Pick::Wear(2)));
        assert!(matches!(input(&click(Vec2::splat(1.0)), view, 9, &mut sel), Pick::Close));
        assert!(matches!(input(&NavIn { back: true, ..Default::default() }, view, 9, &mut sel), Pick::Close));
    }
}
