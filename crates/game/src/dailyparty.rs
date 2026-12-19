//! 1.3.3 : recompenses du defi du jour, au centre de l'ecran titre (avant : une ligne en bas) : titre, rubis
//! gagnes en grand, place (podium) ou remerciement (participation), et une petite scene : le personnage du
//! defi court, trois ennemis volants le poursuivent en zigzag. A, Retour ou un clic ferment ; seule au bout de
//! `SHOW` secondes.
use crate::hud::{frame_rect, mid_y, text, GOLD};
use crate::scores::fmt_score;
use engine::app::Ctx;
use engine::assets::AnimId;
use engine::draw::{rgb, with_alpha, Align, Params};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;

/// Duree d'affichage sans rien toucher (s).
pub const SHOW: f32 = 12.0;

pub struct Party {
    pub rupees: u64,
    /// Meilleure place des jours payes ; None : participation seulement.
    pub podium: Option<u32>,
    /// Course du personnage du defi (de profil, vers la droite) et ses trois poursuivants (de profil).
    pub runner: Option<(AnimId, bool)>,
    pub chasers: Vec<(AnimId, bool)>,
    /// Graine des zigzags (une scene differente a chaque fois).
    pub seed: u32,
}

/// Textes : titre, ligne de la place ou du remerciement, aide.
pub fn draw(list: &mut DrawList, ctx: &Ctx, rupee: AnimId, shadow: AnimId, p: &Party, texts: [&str; 3], t: f32) {
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    let view = ctx.view;
    let fade = (t / 0.25).min(1.0) * ((SHOW - t) / 0.4).clamp(0.0, 1.0);
    // le cadre arrive en grossissant un peu (0,25 s)
    let pop = 1.0 - (1.0 - (t / 0.25).min(1.0)).powi(3);
    let size = Vec2::new((view.x - 24.0).min(340.0), 196.0_f32.min(view.y - 16.0)).round();
    let pos = ((view - size) * 0.5).round() + Vec2::new(0.0, ((1.0 - pop) * 10.0).round());
    list.set(Space::Ui, Blend::Alpha);
    list.probe_layer();
    list.rect(white, Vec2::ZERO, view, [0.0, 0.0, 0.03, 0.6 * fade]);
    // fond plein (comme la fenetre d'une partie) : le menu ne transparait pas
    list.rect(white, pos, size, [0.05, 0.035, 0.09, fade]);
    frame_rect(list, white, pos, size, with_alpha(GOLD, fade));
    frame_rect(list, white, pos + Vec2::splat(2.0), size - Vec2::splat(4.0), with_alpha(GOLD, 0.3 * fade));
    list.probe_panel(pos, size, "recompenses du defi");
    let cx = pos.x + size.x * 0.5;
    // titre dans un bandeau dore
    list.rect(white, pos + Vec2::splat(3.0), Vec2::new(size.x - 6.0, 18.0), with_alpha(GOLD, 0.18 * fade));
    text(list, main, texts[0], Vec2::new(cx, mid_y(main, pos.y + 3.0, 18.0, 1.0)), 1.0, with_alpha(GOLD, fade), Align::Center);
    // rubis gagnes, en grand, qui comptent de 0 au total en 0,8 s
    let k = ((t - 0.2) / 0.8).clamp(0.0, 1.0);
    let shown = (p.rupees as f32 * (1.0 - (1.0 - k).powi(2))).round() as u64;
    let amount = format!("+{}", fmt_score(shown));
    let w = main.measure(&amount) as f32 * 2.0;
    let ay = pos.y + 28.0;
    let x0 = (cx - (w + 14.0) * 0.5).round();
    list.frame(ctx.atlas.frame(rupee, 0.0), Vec2::new(x0 + 4.0, ay + 13.0), &Params::default().scale(Vec2::splat(1.5)).color([1.0, 1.0, 1.0, fade]));
    text(list, main, &amount, Vec2::new(x0 + 14.0, mid_y(main, ay, 26.0, 2.0)), 2.0, with_alpha(GOLD, fade), Align::Left);
    // place (podium : couleur de la medaille) ou remerciement
    let c = match p.podium {
        Some(1) => rgb(255, 215, 90),
        Some(2) => rgb(215, 220, 235),
        Some(_) => rgb(225, 150, 95),
        None => rgb(200, 200, 225),
    };
    text(list, main, texts[1], Vec2::new(cx, pos.y + 60.0), 1.0, with_alpha(c, fade), Align::Center);
    // scene : sol, le personnage qui court, trois ennemis volants qui le poursuivent
    let (sp, ss) = (Vec2::new(pos.x + 10.0, pos.y + 80.0), Vec2::new(size.x - 20.0, 80.0));
    list.rect(white, sp, ss, [0.03, 0.03, 0.08, 0.9 * fade]);
    let ground = sp.y + ss.y - 12.0;
    list.rect(white, Vec2::new(sp.x, ground), Vec2::new(ss.x, ss.y - (ground - sp.y)), [0.1, 0.08, 0.05, fade]);
    for k in 0..8 {
        // cailloux du sol qui defilent : la course avance
        let x = sp.x + ((k as f32 * 47.0 - t * 40.0).rem_euclid(ss.x)).round();
        list.rect(white, Vec2::new(x, ground + 4.0 + (k % 3) as f32 * 2.0), Vec2::new(2.0, 1.0), [0.3, 0.25, 0.15, fade]);
    }
    frame_rect(list, white, sp, ss, with_alpha(GOLD, 0.45 * fade));
    // le groupe traverse la scene en boucle (de gauche a droite), fondu sur les bords
    let span = ss.x + 220.0;
    let lead = (t * 70.0).rem_euclid(span) - 30.0;
    let edge = |x: f32| ((x - sp.x - 4.0) / 16.0).min((sp.x + ss.x - 4.0 - x) / 16.0).clamp(0.0, 1.0) * fade;
    let mut put = |anim: AnimId, x: f32, y: f32, flip: bool, shadow_too: bool| {
        let a = edge(x);
        if a <= 0.0 {
            return;
        }
        if shadow_too {
            list.frame(ctx.atlas.frame(shadow, 0.0), Vec2::new(x, ground).round(), &Params::default().scale(Vec2::splat(2.0)).color([1.0, 1.0, 1.0, 0.5 * a]));
        }
        list.frame(ctx.atlas.frame(anim, t), Vec2::new(x, y).round(), &Params::default().scale(Vec2::splat(2.0)).flip(flip).color([1.0, 1.0, 1.0, a]));
    };
    if let Some((r, flip)) = p.runner {
        put(r, sp.x + lead, ground, flip, true);
    }
    for (i, &(a, flip)) in p.chasers.iter().enumerate() {
        let f = (p.seed.wrapping_mul(2654435761).wrapping_add(i as u32 * 40503) % 1000) as f32 / 1000.0;
        let x = sp.x + lead - 50.0 - i as f32 * 40.0 + (t * (2.0 + f * 2.0) + f * 6.0).sin() * 8.0;
        let y = ground - 26.0 - f * 14.0 + (t * (3.0 + f * 3.0) + i as f32).sin() * 8.0;
        put(a, x, y, flip, false);
    }
    let blink = 0.55 + 0.45 * (t * 3.0).sin().abs();
    text(list, main, texts[2], Vec2::new(cx, pos.y + size.y - 22.0), 1.0, with_alpha(rgb(175, 175, 200), fade * blink), Align::Center);
}
