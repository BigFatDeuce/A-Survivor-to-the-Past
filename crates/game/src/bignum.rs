//! Grands chiffres de gemme et d'or, dans l'esprit du logo d'A Link to the Past (data/sprites/v161_digits.ron) : mises et gains de la
//! diseuse.
use engine::app::Ctx;
use engine::draw::Params;
use engine::gfx::DrawList;
use engine::Vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gem {
    Emerald,
    Sapphire,
    Ruby,
    Gold,
    Stone,
}

impl Gem {
    fn sprite(self) -> &'static str {
        ["digits_emerald", "digits_sapphire", "digits_ruby", "digits_gold", "digits_stone"][self as usize]
    }
}

/// Hauteur d'un chiffre a l'echelle 1, contour et ombre compris.
pub const HIGH: f32 = 17.0;
/// Place d'un espace entre les milliers ; les contours de deux chiffres voisins se recouvrent.
const SPACE: f32 = 5.0;
const OVERLAP: f32 = 1.0;

/// Comment le nombre bouge.
#[derive(Clone, Copy)]
pub struct Move {
    /// Secondes depuis son arrivee : les chiffres se posent un a un.
    pub t: f32,
    /// Hauteur de la vague qui passe de chiffre en chiffre (pixels a l'echelle 1).
    pub wave: f32,
    /// Tremblement.
    pub shake: f32,
    /// Un reflet passe toutes les `shine` secondes (0 : aucun).
    pub shine: f32,
    pub alpha: f32,
}

impl Move {
    pub const STILL: Move = Move { t: 9.0, wave: 0.0, shake: 0.0, shine: 0.0, alpha: 1.0 };
}

fn name(c: char) -> Option<String> {
    match c {
        '0'..='9' | 'x' => Some(c.to_string()),
        '+' => Some("plus".into()),
        '-' => Some("minus".into()),
        _ => None,
    }
}

pub fn width(ctx: &Ctx, gem: Gem, s: &str) -> f32 {
    s.chars().map(|c| name(c).and_then(|n| ctx.atlas.find(gem.sprite(), &n)).map_or(SPACE, |a| ctx.atlas.frame(a, 0.0).w as f32 - OVERLAP)).sum::<f32>() + OVERLAP
}

/// La plus grande echelle (par demi, de 1 a `most`) qui tient dans `room`.
pub fn fit(ctx: &Ctx, gem: Gem, s: &str, room: Vec2, most: f32) -> f32 {
    ((room.x / width(ctx, gem, s)).min(room.y / HIGH) * 2.0).floor().mul_add(0.5, 0.0).clamp(1.0, most)
}

/// Le nombre centre en `c` ; un signe en tete se pose devant, sans compter dans le centrage.
pub fn draw(list: &mut DrawList, ctx: &Ctx, gem: Gem, s: &str, c: Vec2, sc: f32, m: Move) {
    let rt = ctx.real_time as f32;
    let digits = s.trim_start_matches(['+', '-']);
    let w = width(ctx, gem, s) * sc;
    // l'ombre portee, a droite, ne compte pas non plus
    let mut x = (c.x + (width(ctx, gem, digits) + 1.0) * sc * 0.5 - w).round();
    list.probe_block(Vec2::new(x, (c.y - HIGH * sc * 0.5).round()), Vec2::new(w, HIGH * sc), "grand nombre");
    for (k, ch) in s.chars().enumerate() {
        let Some(a) = name(ch).and_then(|n| ctx.atlas.find(gem.sprite(), &n)) else {
            x += SPACE * sc;
            continue;
        };
        let f = ctx.atlas.frame(a, 0.0);
        let k = k as f32;
        // il tombe en grand, puis se pose avec un petit rebond
        let u = ((m.t - 0.05 * k) / 0.18).clamp(0.0, 1.0);
        let land = m.t - 0.05 * k - 0.18;
        let grow = 1.0 + (1.0 - u) * (1.0 - u) * 1.2 + if (0.0..0.14).contains(&land) { 0.12 * (1.0 - land / 0.14) } else { 0.0 };
        let hop = (rt * 5.0 - k * 0.7).sin().max(0.0) * m.wave;
        let jit = Vec2::new((rt * 61.0 + k * 2.1).sin(), (rt * 47.0 + k * 3.7).cos()) * m.shake;
        let size = Vec2::new(f.w as f32, f.h as f32) * sc;
        let mid = Vec2::new(x + size.x * 0.5, c.y) + (jit - Vec2::new(0.0, hop)) * sc;
        // le reflet eclaircit la gemme ; le contour noir ne bouge pas, le chiffre reste lisible
        let mut light = 1.0;
        if m.shine > 0.0 {
            let d = ((rt % m.shine) / 0.09 - k).abs();
            if d < 1.5 {
                light += 0.7 * (1.0 - d / 1.5);
            }
        }
        if land < 0.06 {
            light = 1.8;
        }
        let prm = Params::default().scale(Vec2::splat(sc * grow)).color([light, light, light, u * m.alpha]);
        // par son milieu : le pivot de l'image est compense
        let pivot = Vec2::new(f.px as f32, f.py as f32) * sc;
        list.frame(f, (mid + (pivot - size * 0.5) * grow).round(), &prm);
        x += size.x - OVERLAP * sc;
    }
}
