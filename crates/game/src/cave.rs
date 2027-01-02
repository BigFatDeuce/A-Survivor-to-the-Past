//! Caverne du Mad Batter (1.5.0) : l'entree sur le stage, la chute, la salle et le retour. Les regles sont dans
//! `sim::cave` ; ici, seulement le dessin. La salle couvre l'ecran, sous l'interface de la partie.
use crate::fortune::{disc, h, ring};
use crate::hud::{text, wrap, GOLD};
use crate::lang::Lang;
use crate::visuals::Vis;
use engine::app::Ctx;
use engine::draw::{with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::cave::{Cave, CaveStep, FADE_IN};
use sim::defs::Den;
use std::f32::consts::TAU;

/// Violet du Mad Batter.
const BATTER: Color = [0.75, 0.42, 1.0, 1.0];
/// Turquoise de la crypte (stages du DLC).
const CRYPT: Color = [0.3, 0.95, 0.85, 1.0];

/// Vert mousse du repaire du Like Like (arbre Mojo).
const NEST: Color = [0.62, 1.0, 0.4, 1.0];

/// Couleur de l'entree : lueur, fleche, annonce.
pub fn tint(den: Den) -> Color {
    match den {
        Den::Batter => BATTER,
        Den::Crypt => CRYPT,
        Den::Nest => NEST,
    }
}

/// Texte de la visite, selon la salle.
pub fn line(lang: &Lang, den: Den, key: &str) -> String {
    let room = match den {
        Den::Batter => "cave",
        Den::Crypt => "crypt",
        Den::Nest => "nest",
    };
    lang.get(&format!("ui.{room}.{key}")).to_string()
}
/// Bleu acier du Chain Chomp.
pub const CHOMP: Color = [0.45, 0.65, 1.0, 1.0];
/// Lumiere du halo.
const LIGHT: Color = [1.0, 0.95, 0.65, 1.0];

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Heros sur le stage pendant la visite : position, echelle, rotation, hauteur ; rien quand il est dans la salle.
pub fn hero_fx(c: &Cave, at: Vec2) -> Option<(Vec2, Vec2, f32, f32)> {
    let t = c.t;
    match c.step {
        CaveStep::Open => Some((at, Vec2::ONE, 0.0, 0.0)),
        // petit bond de surprise au-dessus du trou, puis il tombe en tournant
        CaveStep::Fall if t < 0.25 => Some((at.lerp(c.pos + Vec2::new(0.0, 6.0), t / 0.25), Vec2::ONE, 0.0, (t / 0.25 * std::f32::consts::PI).sin() * 12.0)),
        CaveStep::Fall => {
            let u = ramp(t, 0.25, 0.7);
            (u < 1.0).then_some((c.pos + Vec2::new(0.0, 6.0 - 4.0 * u), Vec2::splat(1.0 - u), u * TAU, 0.0))
        }
        // il retombe du ciel, etire par la vitesse
        CaveStep::Land => {
            let u = ramp(t, 0.0, CaveStep::Land.time());
            Some((at, Vec2::new(0.8, 1.25), 0.0, (1.0 - u * u) * 230.0))
        }
        _ => None,
    }
}

/// Entree au sol : elle s'ouvre, luit, puis clignote avant de se refermer (`left` : secondes restantes).
pub fn draw_hole(list: &mut DrawList, ctx: &Ctx, vis: &Vis, c: &Cave, left: f32) {
    if !matches!(c.step, CaveStep::Open | CaveStep::Fall) {
        return;
    }
    let rt = ctx.real_time as f32;
    let hue = tint(c.place.den);
    let u = if c.step == CaveStep::Open { ramp(c.t, 0.0, 0.45) } else { 1.0 };
    let pop = u * (1.0 + 0.35 * (u * std::f32::consts::PI).sin());
    list.set(Space::World, Blend::Add);
    let pulse = 0.5 + 0.5 * (rt * 4.0).sin();
    for (r, a) in [(34.0, 0.10), (26.0, 0.14)] {
        disc(list, vis, c.pos, (r + 3.0 * pulse) * u, with_alpha(hue, a + 0.05 * pulse));
    }
    list.set(Space::World, Blend::Alpha);
    // dernieres secondes : elle tremble et clignote
    let shake = if left < 5.0 && c.step == CaveStep::Open { (rt * 45.0).sin().round() } else { 0.0 };
    let dim = if left < 5.0 && c.step == CaveStep::Open && (rt * 8.0).fract() < 0.35 { 0.45 } else { 1.0 };
    // la trappe se pose fermee, puis s'ouvre ; elle est calee par le bas
    let open = c.step != CaveStep::Open || c.t > 0.5;
    let foot = if c.place.den == Den::Batter { 0.0 } else { 17.0 * pop };
    list.frame(ctx.atlas.frame(vis.cave_hole[open as usize], 0.0), c.pos + Vec2::new(shake, foot), &Params::default().scale(Vec2::splat(pop)).color([1.0, 1.0, 1.0, dim]));
    list.set(Space::World, Blend::Add);
    // etincelles violettes aspirees par le trou
    for i in 0..10u32 {
        let k = (rt * 0.7 + h(i)).fract();
        let q = c.pos + Vec2::from_angle(h(i + 40) * TAU + k * 2.5) * (1.0 - k) * 30.0;
        list.rect(&vis.white, q.round(), Vec2::splat(if k < 0.5 { 2.0 } else { 1.0 }), with_alpha(hue, 0.9 * k * u));
    }
    list.set(Space::World, Blend::Alpha);
}

/// Noir sauf un cercle de rayon `r` autour de `at` (fermeture et ouverture facon A Link to the Past).
pub(crate) fn iris(list: &mut DrawList, vis: &Vis, view: Vec2, at: Vec2, r: f32) {
    const H: f32 = 2.0;
    let mut y = 0.0;
    while y < view.y {
        let d = y + H * 0.5 - at.y;
        let w = (r * r - d * d).max(0.0).sqrt().round();
        let (a, b) = ((at.x - w).clamp(0.0, view.x), (at.x + w).clamp(0.0, view.x));
        if w <= 0.0 {
            list.rect(&vis.white, Vec2::new(0.0, y), Vec2::new(view.x, H), [0.0, 0.0, 0.0, 1.0]);
        } else {
            list.rect(&vis.white, Vec2::new(0.0, y), Vec2::new(a, H), [0.0, 0.0, 0.0, 1.0]);
            list.rect(&vis.white, Vec2::new(b, y), Vec2::new(view.x - b, H), [0.0, 0.0, 0.0, 1.0]);
        }
        y += H;
    }
}

/// Transitions et salle. `hero_ui` : pieds du heros sur le stage, en pixels d'interface.
pub fn draw(list: &mut DrawList, ctx: &Ctx, vis: &Vis, lang: &Lang, c: &Cave, alpha: f32, hero_ui: Vec2) {
    let view = ctx.view;
    let far = view.length();
    list.set(Space::Ui, Blend::Alpha);
    match c.step {
        CaveStep::Open => return,
        CaveStep::Fall => {
            let u = ramp(c.t, 0.45, 0.85);
            if u > 0.0 {
                iris(list, vis, view, hero_ui, (1.0 - u) * (1.0 - u) * far * 0.6);
            }
            return;
        }
        CaveStep::Land => {
            let u = ramp(c.t, 0.0, 0.35);
            if u < 1.0 {
                iris(list, vis, view, hero_ui - Vec2::new(0.0, 40.0 * (1.0 - u)), u * u * far * 0.7);
            }
            return;
        }
        _ => {}
    }
    let t = c.t;
    let rt = ctx.real_time as f32;
    let room = c.place;
    let k = (view.x / room.size.x).min(view.y / 130.0).floor().max(1.0);
    let org = (view * 0.5 - Vec2::new(room.size.x * 0.5, room.mid) * k).round();
    let at = |p: Vec2| (org + p * k).round();
    // le fond de chaque planche, en couleur lineaire : (40, 32, 32), et le noir bleute de la crypte
    list.rect(&vis.white, Vec2::ZERO, view, match room.den {
        Den::Batter => [0.0212, 0.0144, 0.0144, 1.0],
        Den::Crypt => [0.0024, 0.0, 0.0144, 1.0],
        Den::Nest => [0.0075, 0.004, 0.002, 1.0],
    });
    let corner = if room.den != Den::Batter { org + Vec2::new(room.size.x * 0.5, room.size.y - 1.0) * k } else { org };
    list.frame(ctx.atlas.frame(vis.cave_room, 0.0), corner, &Params::default().scale(Vec2::splat(k)));
    // la coupe de sang luit ; dans la crypte, deux braseros
    let fires = [Vec2::new(72.0, 47.0), Vec2::new(168.0, 47.0)];
    if let Some(fire) = vis.brazier {
        for (j, p) in fires.into_iter().enumerate() {
            list.frame(ctx.atlas.frame(fire, rt + j as f32 * 0.21), at(p), &Params::default().scale(Vec2::splat(k)));
        }
    }
    list.set(Space::Ui, Blend::Add);
    let beat = 0.5 + 0.5 * (rt * 2.4).sin();
    let (lamps, hue): (&[Vec2], _) = match room.den {
        Den::Batter => (&[Vec2::new(80.0, 55.0)], [1.0, 0.18, 0.15]),
        Den::Crypt => (&fires, [1.0, 0.5, 0.12]),
        // le socle ou arrive le heros
        Den::Nest => (&[Vec2::new(120.0, 199.0)], [0.4, 0.85, 1.0]),
    };
    for p in lamps {
        for (r, a) in [(26.0, 0.05), (16.0, 0.09), (8.0, 0.16)] {
            let q = at(*p - Vec2::new(0.0, if room.den == Den::Crypt { 9.0 } else { 0.0 }));
            disc(list, vis, q, r * k * (0.92 + 0.08 * beat), [hue[0], hue[1], hue[2], a * (0.6 + 0.4 * beat)]);
        }
    }
    list.set(Space::Ui, Blend::Alpha);
    let shadow = ctx.atlas.frame(vis.shadow, 0.0);
    let slab = at(room.slab);

    // Chain Chomp : il s'agite au bout de sa chaine, prend peur, tournoie et disparait. L'Eyegore ou le Like Like dort, immobile : il
    // se reveille, puis en fait autant
    if matches!(c.step, CaveStep::Room | CaveStep::Scare) {
        let scared = c.step == CaveStep::Scare;
        let u = if scared { ramp(t, 0.55, 0.95) } else { 0.0 };
        if u < 1.0 {
            let hop = if vis.asleep.is_some() && !scared {
                0.0
            } else if scared { (ramp(t, 0.0, 0.3) * std::f32::consts::PI).sin() * if room.den == Den::Nest { 4.0 } else { 14.0 } } else { ((rt * 3.1).sin() * (rt * 1.3).sin()).max(0.0) * 4.0 };
            let sway = if vis.asleep.is_some() && !scared {
                0.0
            } else if scared { (rt * 60.0).sin() * 1.5 } else { (rt * 1.7).sin() * 3.0 };
            let feet = slab + Vec2::new(sway * k, 0.0).round();
            let sc = if vis.asleep.is_some() { k } else { (k * 1.5).round() } * (1.0 - u);
            list.frame(shadow, feet, &Params::default().scale(Vec2::new(1.5, 1.2) * k * (1.0 - u)).color([1.0, 1.0, 1.0, 0.6]));
            // sa chaine : le bout fixe au sol devant lui, le premier maillon tenu par son corps (il suit ses bonds)
            for (j, (x, y)) in [(12.0, -5.0), (13.5, 4.0), (6.0, 9.5), (-3.0, 10.5), (-12.0, 9.0)].into_iter().enumerate().filter(|_| vis.chained) {
                let hold = 1.0 - j as f32 / 4.0;
                let q = slab + Vec2::new(x + sway * hold, y - hop * hold * hold) * k;
                list.frame(ctx.atlas.frame(vis.chain_link, 0.0), q.round(), &Params::default().scale(Vec2::splat(k)).color([1.0, 1.0, 1.0, 1.0 - u]));
            }
            let anim = match vis.asleep {
                Some(asleep) if !scared => asleep,
                _ => vis.chomp[(scared && t > 0.25) as usize],
            };
            let pos = feet - Vec2::new(0.0, (hop + 10.0 * u) * k).round();
            list.frame(ctx.atlas.frame(anim, rt), pos, &Params::default().scale(Vec2::splat(sc)).flash([1.0, 1.0, 1.0], u));
            if scared && t < 0.55 {
                // le Like Like, tout en hauteur : a cote de sa tete
                let up = match room.den {
                    Den::Batter => Vec2::new(0.0, 16.0 * sc + 12.0 * k),
                    Den::Crypt => Vec2::new(0.0, 32.0 * k),
                    Den::Nest => Vec2::new(-25.0, 26.0) * k,
                };
                crate::hud::bubble(list, &vis.white, (pos - up).round(), k, 1.0);
            }
        }
        if scared && t > 0.7 {
            // eclat magique du Mad Batter
            list.frame(ctx.atlas.frame(vis.fx_appear, t - 0.7), slab - Vec2::new(0.0, 10.0 * k), &Params::default().scale(Vec2::splat(k)));
        }
    }

    // halo : une colonne de lumiere monte de la dalle ; elle s'elargit pour aspirer le heros
    let glow = match c.step {
        CaveStep::Light => ramp(t, 0.0, 0.5),
        CaveStep::Gift | CaveStep::Rise => 1.0,
        _ => 0.0,
    };
    if glow > 0.0 {
        let wide = if c.step == CaveStep::Rise { 1.0 + 1.2 * ramp(t, 0.0, 0.4) } else { 1.0 };
        let pulse = 0.5 + 0.5 * (rt * 5.0).sin();
        list.set(Space::Ui, Blend::Add);
        for (r, a) in [(15.0, 0.12), (10.0, 0.18), (6.0, 0.25)] {
            let r = r * k * wide * (0.94 + 0.06 * pulse);
            let n = (r * 0.45).ceil() as i32;
            for dy in -n..=n {
                let hw = (r * (1.0 - (dy as f32 / (r * 0.45)).powi(2)).max(0.0).sqrt()).round();
                list.rect(&vis.white, Vec2::new(slab.x - hw, slab.y + dy as f32), Vec2::new(hw * 2.0, 1.0), with_alpha(LIGHT, a * glow));
            }
        }
        for (w, a) in [(22.0, 0.05), (15.0, 0.07), (8.0, 0.10)] {
            let w = (w * k * wide).round();
            list.rect(&vis.white, Vec2::new((slab.x - w * 0.5).round(), 0.0), Vec2::new(w, slab.y), with_alpha(LIGHT, (a + 0.03 * pulse) * glow));
        }
        for i in 0..18u32 {
            let q = (rt * (0.5 + 0.5 * h(i)) + h(i + 20)).fract();
            let p = slab + Vec2::new((h(i + 60) - 0.5) * 20.0 * k * wide, -q * 80.0 * k);
            list.rect(&vis.white, p.round(), Vec2::splat(2.0), with_alpha(LIGHT, 0.9 * (1.0 - q) * glow));
        }
        list.set(Space::Ui, Blend::Alpha);
    }

    // heros
    let feet = at(c.prev.lerp(c.hero, alpha));
    let mut fa = 1.0;
    let (mut face, mut scale, mut lift) = (c.face, Vec2::ONE, 0.0);
    match c.step {
        CaveStep::Room => fa = ramp(t, 0.1, FADE_IN),
        CaveStep::Gift => face = sim::horde::FACE_DOWN,
        CaveStep::Rise => {
            // il tourne sur lui-meme de plus en plus vite, s'etire, puis file vers le haut
            const TURN: [u8; 4] = [sim::horde::FACE_DOWN, sim::horde::FACE_LEFT, sim::horde::FACE_UP, sim::horde::FACE_RIGHT];
            face = TURN[(t * (6.0 + 16.0 * t)) as usize % 4];
            let u = ramp(t, 0.45, 1.05);
            lift = (4.0 * ramp(t, 0.0, 0.45) + 190.0 * u * u * u) * k;
            scale = Vec2::new(1.0 - 0.45 * u, 1.0 + 1.1 * u);
        }
        _ => {}
    }
    let (anim, flip) = vis.player.pick(face, c.moving);
    let f = ctx.atlas.frame(anim, c.walk_t);
    list.frame(shadow, feet, &Params::default().scale(Vec2::splat(k)).color([1.0, 1.0, 1.0, 0.55 * fa * (1.0 - lift / (60.0 * k)).clamp(0.0, 1.0)]));
    if c.step == CaveStep::Gift {
        list.set(Space::Ui, Blend::Add);
        let a = ramp(t, 0.0, 0.3) * (1.0 - ramp(t, 2.7, 3.2));
        let mid = feet - Vec2::new(0.0, 9.0 * k);
        // le bonus vient a lui de tous les coins de la grotte
        crate::flourish::comets(list, ctx, mid, 74.0 * k, t, 54, a, |j| if j % 3 == 0 { GOLD } else { LIGHT });
        crate::flourish::motes(list, ctx, mid - Vec2::new(34.0, 14.0) * k, Vec2::new(68.0, 30.0) * k, t, 24, 12.0 * k, a, |_| LIGHT);
        list.set(Space::Ui, Blend::Add);
        for j in 0..3 {
            let q = ramp(t, j as f32 * 0.18, j as f32 * 0.18 + 0.7);
            if q > 0.0 && q < 1.0 {
                ring(list, vis, mid, (6.0 + 60.0 * q) * k, with_alpha(GOLD, 0.8 * (1.0 - q)));
            }
        }
        list.set(Space::Ui, Blend::Alpha);
    }
    let prm = Params::default().scale(scale * k).flip(flip).color([1.0, 1.0, 1.0, fa]);
    if lift > 12.0 * k {
        // trainee
        for j in 1..4 {
            list.frame(f, feet - Vec2::new(0.0, lift - j as f32 * 12.0 * k), &prm.flash([1.0, 0.95, 0.65], 0.8).color([1.0, 1.0, 1.0, 0.32 - 0.08 * j as f32]));
        }
    }
    list.frame(f, feet - Vec2::new(0.0, lift.round()), &prm);

    // message : le Chain Chomp a laisse tomber quelque chose, et le bonus
    if let (CaveStep::Gift, Some((s, v))) = (c.step, c.gift) {
        let a = ramp(t, 0.1, 0.4) * (1.0 - ramp(t, 2.8, 3.2));
        let font = ctx.atlas.font("main");
        let lh = font.line_height as f32;
        let lines = wrap(font, &line(lang, room.den, "gift"), view.x - 48.0, 1.0);
        let y0 = (feet.y + 14.0 * k).round();
        let height = lines.len() as f32 * (lh + 3.0) + 6.0 + lh * 2.0;
        list.rect(&vis.white, Vec2::new(0.0, y0 - 8.0), Vec2::new(view.x, height + 14.0), [0.05, 0.02, 0.06, 0.78 * a]);
        for (j, l) in lines.iter().enumerate() {
            text(list, font, l, Vec2::new(view.x * 0.5, y0 + j as f32 * (lh + 3.0)), 1.0, with_alpha(WHITE, a), Align::Center);
        }
        let y = y0 + lines.len() as f32 * (lh + 3.0) + 4.0;
        text(list, font, &crate::meta::stat_fx(lang, s, v), Vec2::new(view.x * 0.5, y), 2.0, with_alpha(WHITE, a), Align::Center);
    }

    // la salle sort du noir, puis s'y referme
    if c.step == CaveStep::Room && t < FADE_IN {
        list.rect(&vis.white, Vec2::ZERO, view, [0.0, 0.0, 0.0, 1.0 - ramp(t, 0.0, FADE_IN)]);
    }
    if c.step == CaveStep::Rise {
        let u = ramp(t, 0.95, 1.28);
        if u > 0.0 {
            iris(list, vis, view, slab - Vec2::new(0.0, 60.0 * k), (1.0 - u) * far * 0.6);
        }
    }
}

/// 1.5.5 : chaine que le Chain Chomp traine derriere lui une fois sorti de la caverne. Seulement dessinee : elle ne touche personne.
#[derive(Default)]
pub struct Leash {
    /// Maillons, du corps vers le bout (au sol, coordonnees du monde).
    links: [Vec2; LINKS],
    /// Naissance de celui qui la porte : un autre repart d'une chaine ramassee sous lui.
    born: u64,
}

const LINKS: usize = 5;
/// Distance du corps au premier maillon, puis entre deux maillons (pixels du dessin).
const FIRST: f32 = 10.0;
const NEXT: f32 = 9.0;

impl Leash {
    /// Chaque maillon suit celui de devant, tire seulement quand la chaine est tendue ; `sc` : taille du porteur.
    pub fn pull(&mut self, body: Vec2, born: u64, sc: f32) -> &[Vec2] {
        if self.born != born {
            *self = Leash { links: [body; LINKS], born };
        }
        let mut front = body;
        for (j, l) in self.links.iter_mut().enumerate() {
            let most = if j == 0 { FIRST } else { NEXT } * sc;
            let d = *l - front;
            if d.length() > most {
                *l = front + d.normalize() * most;
            }
            front = *l;
        }
        &self.links
    }
}

/// La meme, immobile (fiche et figurine) : elle pend derriere lui, a l'oppose de son regard.
pub fn leash_still(feet: Vec2, face: u8, sc: f32) -> [Vec2; LINKS] {
    use sim::horde::{FACE_LEFT, FACE_RIGHT, FACE_UP};
    let back = match face {
        FACE_RIGHT => Vec2::new(-1.0, 0.0),
        FACE_LEFT => Vec2::new(1.0, 0.0),
        FACE_UP => Vec2::new(0.75, 0.3),
        // de face : de biais, sinon son corps la cache
        _ => Vec2::new(0.9, -0.3),
    };
    std::array::from_fn(|j| feet + back * (FIRST + j as f32 * NEXT) * sc)
}

/// Figurine : la chaine enroulee au sol a cote de lui, pour tenir dans le cadre de la fenetre d'achat.
pub fn leash_coiled(feet: Vec2, sc: f32) -> [Vec2; LINKS] {
    [(9.0, -2.0), (17.0, -1.0), (23.0, 5.0), (17.0, 12.0), (8.0, 14.0)].map(|(x, y)| feet + Vec2::new(x, y) * sc)
}

/// Maillons devant (`front` : ceux plus bas que `feet`, quand il tourne le dos) ou derriere le corps ; `feet` : ses pieds et ou il regarde ; le premier a mi-hauteur du corps, les autres au sol.
pub fn draw_leash(list: &mut DrawList, link: &assetkit::meta::Frame, links: &[Vec2], feet: (Vec2, u8), front: bool, sc: f32, prm: &Params) {
    let before = |l: Vec2| feet.1 == sim::horde::FACE_UP && l.y > feet.0.y + 0.5;
    for (j, &l) in links.iter().enumerate().rev().filter(|(_, l)| before(**l) == front) {
        let up = [6.0, 4.0, 3.0][j.min(2)] * sc;
        list.frame(link, (l - Vec2::new(0.0, up)).round(), &Params { scale: Vec2::splat(sc), ..*prm });
    }
}

#[cfg(test)]
mod tests {
    /// La chaine suit sans s'etirer, attend quand il s'arrete, et se ramasse sous un nouveau venu.
    #[test]
    fn leash_follows_without_stretching() {
        let mut l = Leash::default();
        for k in 0..400 {
            let body = Vec2::new(k as f32 * 3.0, (k as f32 * 0.05).sin() * 60.0);
            let mut front = body;
            for (j, &q) in l.pull(body, 7, 2.0).iter().enumerate() {
                assert!((q - front).length() <= if j == 0 { FIRST } else { NEXT } * 2.0 + 0.01);
                front = q;
            }
        }
        let body = Vec2::new(399.0 * 3.0, (399.0f32 * 0.05).sin() * 60.0);
        let at = l.links;
        assert!(l.pull(body, 7, 2.0).iter().zip(at).all(|(q, p)| (*q - p).length() < 0.01), "immobile quand il s'arrete");
        assert!(at[4].x < body.x - 60.0, "tendue derriere lui");
        assert_eq!(l.pull(Vec2::ZERO, 8, 2.0), [Vec2::ZERO; LINKS]);
    }


    use super::*;
    use sim::pickups::PickupKind;
    use sim::{Event, PlayerInput, World, DT};
    use std::path::Path;

    /// Partie a quelques instants de l'ouverture, sans horde.
    fn world(seed: u64, cave: bool) -> World {
        world_on("hyrule_field", seed, cave)
    }

    fn world_on(map: &str, seed: u64, cave: bool) -> World {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut w = World::new(crate::content::load_content(&root), "link", map, seed);
        w.set_mods(sim::mods::RunMods { cave, ..Default::default() });
        w.player.god = true;
        w.encounter_t = f32::INFINITY;
        w.thief_t = f32::INFINITY;
        w.skip_to(w.content.rules.cave.open - 0.1);
        w
    }

    fn step(w: &mut World, dir: Vec2) {
        w.events.clear();
        w.tick(&PlayerInput { move_dir: dir, ..Default::default() });
    }

    /// Entrer : la partie est figee, un seul bonus de la liste, retour au meme endroit, monstres etourdis, plus de caverne.
    #[test]
    fn visiting_the_cave_gives_one_gift() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let mut w = world(seed, true);
            for _ in 0..60 * 20 {
                let Some(c) = w.cave else {
                    step(&mut w, Vec2::ZERO);
                    continue;
                };
                if w.in_cave() {
                    break;
                }
                let to = c.pos - w.player.pos;
                step(&mut w, to.normalize_or_zero());
            }
            assert!(w.in_cave(), "graine {seed} : jamais entre");
            // un voisin costaud, pour lire le choc du retour
            let near = w.spawn_enemy(w.content.enemy_index("eyegore").unwrap(), w.player.pos + Vec2::new(300.0, 0.0));
            w.horde.hp[near] = 10_000.0;
            let (at, time, hp, kills, mobs) = (w.player.pos, w.time, w.player.hp, w.player.kills, w.horde.pos.clone());
            // la porte du bas ne ramene pas dehors
            for _ in 0..180 {
                step(&mut w, Vec2::Y);
                assert!(w.in_cave());
            }
            assert_eq!(w.cave.unwrap().step, CaveStep::Room);
            let n = w.mods.stats.len();
            let mut landed = false;
            for _ in 0..60 * 20 {
                let Some(c) = w.cave else { break };
                step(&mut w, (c.place.slab - c.hero).normalize_or_zero());
                landed |= w.events.iter().any(|e| matches!(e, Event::CaveLanded { .. }));
                if w.in_cave() {
                    assert_eq!((w.player.pos, w.time, w.player.kills), (at, time, kills));
                    // un coeur recu est plein
                    let heart = w.mods.stats.get(n).map_or(0.0, |g| if g.0 == sim::defs::Stat::MaxHp { g.1 } else { 0.0 });
                    assert_eq!(w.player.hp, hp + heart);
                    assert_eq!(w.horde.pos, mobs, "la horde attend");
                }
            }
            assert!(landed && w.cave.is_none());
            assert_eq!(w.player.pos, at);
            assert_eq!(w.mods.stats.len(), n + 1, "un seul bonus");
            let g = w.mods.stats[n];
            assert!(w.content.rules.cave.gifts.contains(&g));
            assert_eq!(Some(g), world(seed, true).cave_gift(), "le bonus vient de la graine seule");
            seen.insert(format!("{:?}", g.0));
            for i in 0..w.horde.len() {
                if (w.horde.pos[i] - at).length() < 320.0 && w.horde.hp[i] > 0.0 {
                    assert!(w.horde.stun[i] > 1.4, "ennemi pas etourdi");
                }
            }
            let i = (0..w.horde.len()).find(|&i| w.horde.hp[i] > 5_000.0).expect("le voisin tient");
            assert_eq!(w.horde.hp[i], 10_000.0 - w.content.rules.cave.land.1, "choc du retour");
            // une seule fois par partie, et pas de Chain Chomp
            for _ in 0..60 * 40 {
                step(&mut w, Vec2::ZERO);
                assert!(w.cave.is_none() && w.chomp_pos().is_none());
            }
        }
        assert_eq!(seen.len(), 9, "tous les bonus sortent : {seen:?}");
    }

    /// Stages du DLC : la meme visite, dans la crypte. Aucun texte n'y parle du Mad Batter, du Chain Chomp ou de sa caverne.
    #[test]
    fn dlc_stages_open_a_crypt_instead() {
        let content = crate::content::load_content(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let maps: Vec<String> = content.maps.iter().filter(|m| m.1.dlc > 0).map(|m| m.0.clone()).collect();
        assert_eq!(maps.len(), 7);
        for m in &maps {
            let mut w = world_on(m, 4, true);
            while w.cave.is_none() {
                step(&mut w, Vec2::ZERO);
            }
            assert!(w.cave.unwrap().place.den == Den::Crypt, "{m}");
            w.player.pos = w.cave.unwrap().pos;
            while !w.in_cave() {
                step(&mut w, Vec2::ZERO);
            }
            // en allant tout droit de l'escalier a la statue : elle a peur, puis le halo donne le bonus
            let (n, mut steps, mut t) = (w.mods.stats.len(), Vec::new(), 0.0);
            while w.cave.is_some() {
                let dir = w.cave_guide().unwrap();
                step(&mut w, dir);
                steps.extend(w.events.iter().filter_map(|e| if let Event::CaveStep { step, .. } = e { Some(*step) } else { None }));
                t += DT;
                assert!(t < 15.0, "{m} : bloque dans la crypte");
            }
            assert_eq!(steps, [CaveStep::Room, CaveStep::Scare, CaveStep::Light, CaveStep::Gift, CaveStep::Rise, CaveStep::Land]);
            assert_eq!(w.mods.stats.len(), n + 1);
            assert_eq!(world_on(m, 4, true).cave_gift(), world(4, true).cave_gift());
        }
        for l in ["fr", "en", "de", "es", "it", "ja", "pt"] {
            let lang = crate::lang::Lang::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), l);
            let foe = lang.get("enemy.mc_eyegore").to_string();
            for key in ["opened", "chomp", "gift"] {
                assert!(line(&lang, Den::Crypt, key).contains(&foe), "{l} {key}");
                assert!(!line(&lang, Den::Batter, key).contains(&foe), "{l} {key}");
            }
        }
    }

    /// Arbre Mojo : l'entree mene au repaire du Like Like ; tout droit du socle au monstre, puis le halo donne le meme bonus qu'ailleurs.
    #[test]
    fn the_deku_tree_hides_a_nest() {
        let mut w = world_on(crate::quest::FIRST, 4, true);
        while w.cave.is_none() {
            step(&mut w, Vec2::ZERO);
        }
        assert_eq!((w.cave.unwrap().place.den, w.content.enemies[w.chomp_kind.unwrap() as usize].sprite.as_str()), (Den::Nest, "like_like"));
        w.player.pos = w.cave.unwrap().pos;
        let (n, mut t) = (w.mods.stats.len(), 0.0);
        while w.cave.is_some() {
            let dir = w.cave_guide().unwrap();
            step(&mut w, dir);
            t += DT;
            assert!(t < 15.0, "bloque dans le repaire");
        }
        assert_eq!((w.mods.stats.len(), w.cave_gift()), (n + 1, world(4, true).cave_gift()));
        for l in ["fr", "en", "de", "es", "it", "ja", "pt"] {
            let lang = crate::lang::Lang::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), l);
            assert!(["opened", "chomp", "gift"].iter().all(|k| line(&lang, Den::Nest, k).contains(lang.get("enemy.like_like"))), "{l}");
        }
    }

    /// Marcher sur le bord de l'entree suffit, sur toutes les cartes ; passer a cote, non.
    #[test]
    fn the_edge_of_the_hole_is_enough() {
        for m in ["desert", "mc_hyrule_field", crate::quest::FIRST] {
            for (off, falls) in [(Vec2::new(16.0, 0.0), true), (Vec2::new(-11.0, 12.0), true), (Vec2::new(0.0, 24.0), false)] {
                let mut w = world_on(m, 4, true);
                while w.cave.is_none() {
                    step(&mut w, Vec2::ZERO);
                }
                let hole = w.cave.unwrap().pos;
                assert!((w.player.pos - hole).length() > 30.0, "{m} : ouverte sous le heros");
                w.player.pos = hole + off;
                (0..60).for_each(|_| step(&mut w, Vec2::ZERO));
                assert_eq!(w.in_cave(), falls, "{m} {off}");
            }
        }
    }

    /// Joueur immobile dans la salle : la visite se termine toute seule.
    #[test]
    fn an_idle_visitor_still_leaves() {
        let mut w = world(3, true);
        while w.cave.is_none() {
            step(&mut w, Vec2::ZERO);
        }
        w.player.pos = w.cave.unwrap().pos;
        let mut t = 0.0;
        while w.cave.is_some() {
            step(&mut w, Vec2::ZERO);
            t += DT;
            assert!(t < 45.0, "bloque dans la caverne");
        }
    }

    /// Ignoree : le Chain Chomp sort a 3:45 avec deux fois la vie d'une Bob-omb ; vaincu : le bonus de la caverne, un filet, deux
    /// coeurs, 250 de degats autour, et rien d'autre.
    #[test]
    fn the_ignored_cave_releases_a_chain_chomp() {
        for seed in 0..60 {
            let mut w = world(seed, true);
            w.spawning = true;
            let mut out = false;
            for _ in 0..60 * 32 {
                // sans marcher sur l'entree
                step(&mut w, Vec2::ZERO);
                out |= w.events.iter().any(|e| matches!(e, Event::CaveClosed { .. }));
                if out {
                    break;
                }
            }
            assert!(out && w.cave.is_none());
            assert!((w.time - w.content.rules.cave.close).abs() < 0.1);
            let kind = w.chomp_kind.unwrap();
            let i = (0..w.horde.len()).find(|&i| w.horde.kind[i] == kind).expect("Chain Chomp sorti");
            let mobs: Vec<f32> = w.map.waves.iter().filter_map(|v| w.content.enemy_index(&v.enemy)).map(|k| w.content.enemies[k as usize].hp).collect();
            let grow = 1.0 + w.time / 60.0 * w.content.rules.hp_growth;
            let bomb = 3.0 * mobs.iter().sum::<f32>() / mobs.len() as f32 * w.map.enemy_hp * grow;
            assert!((w.horde.max_hp[i] / (2.0 * bomb) - 1.0).abs() < 0.05, "vie {} pour {}", w.horde.max_hp[i], 2.0 * bomb);
            // un voisin costaud perd 250 points de vie
            let at = w.horde.pos[i];
            let near = w.spawn_enemy(w.content.enemy_index("eyegore").unwrap(), at + Vec2::new(40.0, 0.0));
            // aucun ne meurt dans l'explosion : ce qui tombe vient du Chain Chomp
            w.horde.hp.iter_mut().for_each(|hp| *hp = 10_000.0);
            let count = |w: &World, special: bool| w.pickups.kind.iter().filter(|k| if special { k.is_special() } else { **k == PickupKind::Heart }).count();
            let (before, items, stats, all) = (count(&w, false), count(&w, true), w.mods.stats.len(), w.pickups.len());
            let i = (0..w.horde.len()).find(|&i| w.horde.kind[i] == kind).unwrap();
            w.events.clear();
            w.damage_enemy(i, 1e6, false, Vec2::X, 0.0, 0);
            assert_eq!(w.horde.hp[near], 9_750.0);
            assert_eq!((count(&w, false), w.pickups.len()), (before + 2, all + 3), "deux coeurs et le filet");
            assert_eq!((count(&w, true), w.pickups.kind.iter().rev().find(|k| k.is_special())), (items + 1, Some(&PickupKind::Magnet)), "un filet, rien d'autre");
            assert_eq!(w.mods.stats[stats..], [w.cave_gift().unwrap()], "le bonus de la caverne");
            assert!(w.events.iter().any(|e| matches!(e, Event::ChompBlast { gift, .. } if *gift == w.cave_gift())));
        }
    }

    /// Defi du jour : meme graine, meme bonus, quoi que le joueur ait fait avant.
    #[test]
    fn the_same_seed_gives_everyone_the_same_gift() {
        for seed in 0..12 {
            let (a, mut b) = (world(seed, true), world(seed, true));
            b.spawning = true;
            for k in 0..600 {
                step(&mut b, Vec2::from_angle(k as f32 * 0.02));
            }
            assert_eq!(a.cave_gift(), b.cave_gift());
        }
    }

    /// Sans la benediction, rien ne s'ouvre.
    #[test]
    fn no_blessing_no_cave() {
        let mut w = world(5, false);
        for _ in 0..60 * 35 {
            step(&mut w, Vec2::ZERO);
            assert!(w.cave.is_none() && w.chomp_pos().is_none());
        }
    }
}
