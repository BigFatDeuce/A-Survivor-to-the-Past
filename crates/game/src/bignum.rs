//! Grands chiffres : ceux du compteur de rubis d'A Link to the Past, agrandis et teintes (data/sprites/v161_digits.ron) : mises et gains de la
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

/// Hauteur d'un chiffre a l'echelle 1, contour compris (un pixel du compteur en fait deux).
pub const HIGH: f32 = 16.0;
/// Place d'un espace entre les milliers ; les contours de deux chiffres voisins se recouvrent.
const SPACE: f32 = 5.0;
const OVERLAP: f32 = 2.0;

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
    /// Les chiffres qui defilent sautillent.
    pub roll: bool,
    /// Secondes depuis le compte rond : une vague de bonds passe sur le nombre (negatif : pas encore).
    pub boom: f32,
    /// Hauteur de ces bonds (pixels a l'echelle 1) : la place libre au-dessus.
    pub leap: f32,
    /// Secondes depuis la perte : les chiffres s'affaissent l'un apres l'autre, de travers (negatif : pas de perte).
    pub fall: f32,
}

impl Move {
    pub const STILL: Move = Move { t: 9.0, wave: 0.0, shake: 0.0, shine: 0.0, alpha: 1.0, roll: false, boom: -1.0, leap: 1.0, fall: -1.0 };
}

/// Ressort d'un chiffre qui touche le sol il y a `t` secondes : s'ecrase, s'etire, se calme.
fn spring(t: f32) -> f32 {
    if t < 0.0 { 0.0 } else { 0.26 * (t * 26.0).cos() * (-t * 11.0).exp() }
}

fn name(c: char) -> Option<String> {
    match c {
        '0'..='9' | 'x' => Some(c.to_string()),
        '+' => Some("plus".into()),
        '-' => Some("minus".into()),
        '/' => Some("slash".into()),
        _ => None,
    }
}

pub fn width(ctx: &Ctx, gem: Gem, s: &str) -> f32 {
    s.chars().map(|c| name(c).and_then(|n| ctx.atlas.find(gem.sprite(), &n)).map_or(SPACE, |a| ctx.atlas.frame(a, 0.0).w as f32 - OVERLAP)).sum::<f32>() + OVERLAP
}

/// La plus grande echelle (par quart, de 0,75 a `most`) qui tient dans `room`.
pub fn fit(ctx: &Ctx, gem: Gem, s: &str, room: Vec2, most: f32) -> f32 {
    ((room.x / width(ctx, gem, s)).min(room.y / HIGH) * 4.0).floor().mul_add(0.25, 0.0).clamp(0.75, most)
}

/// Le nombre centre en `c` ; un signe en tete se pose devant, sans compter dans le centrage.
pub fn draw(list: &mut DrawList, ctx: &Ctx, gem: Gem, s: &str, c: Vec2, sc: f32, m: Move) {
    let rt = ctx.real_time as f32;
    let digits = s.trim_start_matches(['+', '-']);
    let w = width(ctx, gem, s) * sc;
    let mut x = (c.x + width(ctx, gem, digits) * sc * 0.5 - w).round();
    // tous les contours d'abord : ils ne mordent pas sur le chiffre voisin
    let mut faces = Vec::new();
    let mut star = None;
    list.probe_block(Vec2::new(x, (c.y - HIGH * sc * 0.5).round()), Vec2::new(w, HIGH * sc), "grand nombre");
    for (n, ch) in s.chars().enumerate() {
        let Some(a) = name(ch).and_then(|n| ctx.atlas.find(gem.sprite(), &n)) else {
            x += SPACE * sc;
            continue;
        };
        let f = ctx.atlas.frame(a, 0.0);
        let k = n as f32;
        // il tombe en grand, puis s'ecrase et rebondit
        let u = ((m.t - 0.05 * k) / 0.18).clamp(0.0, 1.0);
        let land = m.t - 0.05 * k - 0.18;
        let grow = 1.0 + (1.0 - u) * (1.0 - u) * 1.2;
        let mut squash = spring(land);
        let mut lift = (rt * 5.0 - k * 0.7).sin().max(0.0) * m.wave;
        if m.roll {
            lift += (rt * 23.0 + k * 1.9).sin().abs() * 1.4;
        }
        // compte rond : chaque chiffre bondit a son tour et retombe
        let b = m.boom - 0.045 * k;
        if (0.0..0.3).contains(&b) {
            let up = (b / 0.3 * std::f32::consts::PI).sin();
            lift += m.leap * up;
            squash -= 0.06 * up;
        } else if b >= 0.3 {
            squash += spring(b - 0.3);
        }
        // perte : il s'affaisse de travers
        let b = m.fall - 0.07 * k;
        let mut rot = 0.0;
        if b > 0.0 {
            let lean = [-0.10, 0.07, -0.05, 0.11, -0.08, 0.06][n % 6];
            rot = lean * (1.0 - (b * 20.0).cos() * (-b * 7.0).exp());
            lift -= [1.5, 2.5, 1.0, 2.0, 1.0, 2.5][n % 6] * (b / 0.12).min(1.0);
            squash += spring(b - 0.12);
        }
        let jit = Vec2::new((rt * 61.0 + k * 2.1).sin(), (rt * 47.0 + k * 3.7).cos()) * m.shake;
        let size = Vec2::new(f.w as f32, f.h as f32) * sc;
        // ecrase sur ses pieds
        let shape = Vec2::new(1.0 + 0.7 * squash, 1.0 - squash) * grow;
        let foot = Vec2::new(0.0, size.y * 0.5 * squash);
        let mid = Vec2::new(x + size.x * 0.5, c.y) + (jit - Vec2::new(0.0, lift)) * sc + foot;
        // le reflet eclaircit a peine la gemme ; le contour noir ne bouge pas, le chiffre reste lisible
        let mut light = 1.0;
        if m.shine > 0.0 {
            let d = ((rt % m.shine) / 0.09 - k).abs();
            if d < 1.5 {
                light += 0.12 * (1.0 - d / 1.5);
            }
        }
        if (-0.18..0.06).contains(&land) {
            light = 1.1;
        }
        let prm = Params::default().scale(shape * sc).rot(rot).color([light, light, light, u * m.alpha]);
        // par son milieu : le pivot de l'image est compense
        let arm = (Vec2::new(f.px as f32, f.py as f32) * sc - size * 0.5) * shape;
        let arm = Vec2::new(arm.x * rot.cos() - arm.y * rot.sin(), arm.x * rot.sin() + arm.y * rot.cos());
        if let Some(edge) = name(ch).and_then(|n| ctx.atlas.find(gem.sprite(), &(n + "_edge"))) {
            list.frame(ctx.atlas.frame(edge, 0.0), (mid + arm).round(), &prm);
        }
        faces.push((f, (mid + arm).round(), prm));
        let white = &ctx.atlas.white;
        // un peu de poussiere sous ses pieds quand il se pose, des miettes de pierre quand il s'affaisse
        for (age, stone) in [(land, false), (m.boom - 0.045 * k - 0.3, false), (m.fall - 0.07 * k - 0.1, true)] {
            if (0.0..0.4).contains(&age) {
                let q = age / 0.4;
                for j in 0..4 {
                    let side = [-1.0, -0.5, 0.5, 1.0][j];
                    let drop = if stone { 26.0 * q * q } else { -5.0 * (q * std::f32::consts::PI).sin() };
                    let at = Vec2::new(x + size.x * (0.5 + 0.3 * side) + side * 9.0 * q, c.y + size.y * 0.42 + drop);
                    let col = if stone { [0.58, 0.56, 0.68] } else { [0.85, 0.78, 0.9] };
                    list.rect(white, at.round(), Vec2::splat(if stone { 2.0 } else { 1.0 }), [col[0], col[1], col[2], 0.6 * (1.0 - q) * m.alpha]);
                }
            }
        }
        // une etincelle au coin d'un chiffre, un autre a chaque passage du reflet
        if m.shine > 0.0 && n == (rt / m.shine) as usize % s.len() {
            let q = ((rt % m.shine) - 0.09 * k) / 0.35;
            if (0.0..1.0).contains(&q) {
                let r = (3.0 * (q * std::f32::consts::PI).sin()).round();
                let at = (mid + Vec2::new(size.x * 0.28, -size.y * 0.3)).round();
                star = Some((at, r,  [1.0, 0.97, 0.88, 0.4 * m.alpha]));
            }
        }
        x += size.x - OVERLAP * sc;
    }
    for (f, at, prm) in faces {
        list.frame(f, at, &prm);
    }
    if let Some((at, r, col)) = star {
        let white = &ctx.atlas.white;
        list.rect(white, at - Vec2::new(r, 0.0), Vec2::new(2.0 * r + 1.0, 1.0), col);
        list.rect(white, at - Vec2::new(0.0, r), Vec2::new(1.0, 2.0 * r + 1.0), col);
    }
}
