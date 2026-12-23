//! Verification automatique des placements de l'interface (`--uicheck`).
//! Chaque ecran est dessine dans toutes les langues et plusieurs formats de vue ; les textes et
//! cadres releves par le moteur sont controles : hors ecran, chevauchements, debordements de cadre,
//! caracteres absents de la police.
use assetkit::meta::Font;
use engine::gfx::Probe;
use engine::Vec2;
use std::collections::{BTreeMap, BTreeSet};

/// Vues controlees (pixels logiques) : 16:9, 4:3, fenetre 1024x768, 16:10, 1366x768, 21:9.
pub const VIEWS: [(f32, f32); 6] = [(640.0, 360.0), (480.0, 360.0), (512.0, 384.0), (640.0, 400.0), (683.0, 384.0), (853.0, 360.0)];

#[derive(Default)]
pub struct Report {
    /// (ecran, langue, nature, detail) -> vues concernees
    issues: BTreeMap<(String, String, &'static str, String), BTreeSet<String>>,
    missing: BTreeMap<String, BTreeSet<char>>,
    approx: BTreeMap<String, BTreeSet<char>>,
    pub screens: usize,
    /// Atlas (pixels des lettres et images) : sans lui, pas de controle des chevauchements d'encre.
    pub img: Option<engine::image::RgbaImage>,
}

/// Image ou lettre posee a l'ecran : rectangle d'ecran, case de l'atlas, retournement.
struct Spr {
    pos: Vec2,
    size: Vec2,
    uv: [f32; 4],
    flip: (bool, bool),
}

impl Spr {
    /// Pixel d'ecran (centre `q`) couvert par un pixel visible de l'image ?
    fn on(&self, q: Vec2, img: &engine::image::RgbaImage) -> bool {
        let f = (q - self.pos) / self.size;
        if f.x < 0.0 || f.y < 0.0 || f.x >= 1.0 || f.y >= 1.0 {
            return false;
        }
        let fx = if self.flip.0 { 1.0 - f.x } else { f.x };
        let fy = if self.flip.1 { 1.0 - f.y } else { f.y };
        let (x, y) = ((self.uv[0] + fx * self.uv[2]) as u32, (self.uv[1] + fy * self.uv[3]) as u32);
        x < img.width() && y < img.height() && img.get_pixel(x, y)[3] > 0
    }

    /// Un pixel d'ecran couvert par les deux ?
    fn meets(&self, o: &Spr, img: &engine::image::RgbaImage) -> bool {
        let lo = self.pos.max(o.pos);
        let hi = (self.pos + self.size).min(o.pos + o.size);
        let (x0, y0, x1, y1) = (lo.x.floor() as i32, lo.y.floor() as i32, hi.x.ceil() as i32, hi.y.ceil() as i32);
        (y0..y1).any(|y| (x0..x1).any(|x| {
            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            self.on(q, img) && o.on(q, img)
        }))
    }
}

impl Report {
    pub fn with_atlas(img: engine::image::RgbaImage) -> Self {
        Report { img: Some(img), ..Default::default() }
    }
}

fn overlap(a: (Vec2, Vec2), b: (Vec2, Vec2)) -> bool {
    // rectangles reduits d'un pixel : deux lignes qui se touchent ne comptent pas
    let (a0, a1) = (a.0 + Vec2::ONE, a.0 + a.1 - Vec2::ONE);
    let (b0, b1) = (b.0 + Vec2::ONE, b.0 + b.1 - Vec2::ONE);
    a0.x < b1.x && b0.x < a1.x && a0.y < b1.y && b0.y < a1.y
}

fn short(s: &str) -> String {
    let t: String = s.chars().take(28).collect();
    if s.chars().count() > 28 {
        format!("« {t}… »")
    } else {
        format!("« {t} »")
    }
}

impl Report {
    pub fn analyze(&mut self, probes: &[Probe], view: Vec2, font: &Font, screen: &str, lang: &str) {
        self.screens += 1;
        let vname = format!("{}x{}", view.x, view.y);
        let mut add = |kind: &'static str, detail: String| {
            self.issues.entry((screen.to_string(), lang.to_string(), kind, detail)).or_default().insert(vname.clone());
        };
        // (position, taille, texte, calque)
        let mut layer = 0;
        let mut texts: Vec<(Vec2, Vec2, &str, u32)> = Vec::new();
        let mut inks: Vec<(f32, f32)> = Vec::new();
        for p in probes {
            match p {
                Probe::Layer => layer += 1,
                Probe::Text { pos, size, text, ink } if !text.trim().is_empty() => {
                    texts.push((*pos, *size, text.as_str(), layer));
                    inks.push(*ink);
                }
                _ => {}
            }
        }
        let mut layer = 0;
        let mut panels: Vec<(Vec2, Vec2, &str, u32)> = Vec::new();
        let mut boxes: Vec<(Vec2, Vec2, &str, u32)> = Vec::new();
        let mut covers: Vec<(Vec2, Vec2, u32)> = Vec::new();
        for p in probes {
            match p {
                Probe::Layer => layer += 1,
                Probe::Panel { pos, size, name } => panels.push((*pos, *size, *name, layer)),
                Probe::Box { pos, size, opaque } => {
                    boxes.push((*pos, *size, "fond", layer));
                    if *opaque {
                        covers.push((*pos, *size, layer));
                    }
                }
                _ => {}
            }
        }
        for (i, &(pos, size, t, tl)) in texts.iter().enumerate() {
            if pos.x < -0.5 || pos.y < -0.5 || pos.x + size.x > view.x + 0.5 || pos.y + size.y > view.y + 0.5 {
                add("hors ecran", short(t));
            }
            // grand titre seul sur sa ligne, pose vers le milieu de l'ecran : il est au milieu, au pixel pres
            let off = pos.x + size.x * 0.5 - view.x * 0.5;
            let big = size.y >= font.line_height as f32 * 2.0;
            let alone = || texts.iter().filter(|o| o.3 == tl && o.0.y < pos.y + size.y && pos.y < o.0.y + o.1.y).count() == 1;
            if big && off.abs() > 1.0 && off.abs() < 60.0 && !t.starts_with('<') && alone() {
                add("titre decentre", format!("{} ({off:+.1} px)", short(t)));
            }
            // le plus petit cadre qui contient le debut du texte doit le contenir en entier
            let start = pos + Vec2::new(1.0, 2.0);
            let host = panels
                .iter()
                .filter(|(p, s, _, pl)| *pl == tl && start.x >= p.x && start.y >= p.y && start.x < p.x + s.x && start.y < p.y + s.y)
                .min_by(|a, b| (a.1.x * a.1.y).total_cmp(&(b.1.x * b.1.y)));
            if let Some(&(p, s, name, _)) = host {
                let end = pos + size - Vec2::new(0.0, 3.0);
                if end.x > p.x + s.x + 0.5 || end.y > p.y + s.y + 0.5 {
                    add("deborde du cadre", format!("{} ({name})", short(t)));
                }
            }
            // cadre ou fond d'une seule ligne (nom + prix compris) : l'encre de chaque texte (ombre comprise) doit y etre
            // centree verticalement, au demi-pixel pres (hauteur paire / impaire). Le plus petit cadre ou fond visible qui
            // contient toute l'encre ; s'il contient d'autres textes sur d'autres lignes, c'est un bloc : pas de controle.
            let (it, ih) = inks[i];
            let (top, bot) = (pos.y + it, pos.y + it + ih);
            let holder = panels
                .iter()
                .chain(boxes.iter())
                .filter(|(p, s, _, pl)| *pl == tl && pos.x >= p.x - 0.5 && pos.x + size.x <= p.x + s.x + 0.5 && top >= p.y && bot <= p.y + s.y)
                .min_by(|a, b| (a.1.x * a.1.y).total_cmp(&(b.1.x * b.1.y)));
            if let (Some(&(p, s, name, _)), false) = (holder, t.starts_with('<')) {
                let inside = |q: Vec2| q.x >= p.x && q.y >= p.y && q.x < p.x + s.x && q.y < p.y + s.y;
                let one_line = texts.iter().filter(|o| o.3 == tl && inside(o.0 + Vec2::new(1.0, 2.0))).all(|o| o.0.y < pos.y + size.y && pos.y < o.0.y + o.1.y);
                if one_line && s.y < size.y * 2.0 {
                    let off = (top + bot) * 0.5 - (p.y + s.y * 0.5);
                    if off.abs() > 0.5 {
                        add("mal centre", format!("{} ({name}, {off:+.1} px)", short(t)));
                    }
                }
            }
            for c in t.chars() {
                if c != ' ' && !t.starts_with('<') && !font.glyphs.contains_key(&c) {
                    match font.glyph(c) {
                        Some(_) => self.approx.entry(lang.to_string()).or_default().insert(c),
                        None => self.missing.entry(lang.to_string()).or_default().insert(c),
                    };
                }
            }
        }
        for i in 0..texts.len() {
            for j in i + 1..texts.len() {
                let (a, b) = (texts[i], texts[j]);
                if (a.2 == b.2 && a.0 == b.0) || (a.3 != b.3 && (a.2.starts_with('<') || b.2.starts_with('<'))) {
                    continue;
                }
                // calques differents : le texte du dessous cache par un fond opaque du calque du dessus ne compte pas
                let (lo, hi) = if a.3 < b.3 { (a, b) } else { (b, a) };
                let hidden = lo.3 != hi.3
                    && covers.iter().any(|&(p, s, l)| l > lo.3 && l <= hi.3 && lo.0.x >= p.x && lo.0.y >= p.y && lo.0.x + lo.1.x <= p.x + s.x && lo.0.y + lo.1.y <= p.y + s.y);
                if hidden {
                    continue;
                }
                if overlap((a.0, a.1), (b.0, b.1)) {
                    add("chevauchement", format!("{} / {}", short(a.2), short(b.2)));
                }
            }
        }
        // 1.3.0 : encre reelle (accents, jambages, ombre) : elle ne touche ni une autre encre ni une image du meme
        // calque. Une image qui contient tout le texte est son fond ; les lumieres additives (etincelles) passent.
        // Pixel a pixel, avec l'atlas : l'encre d'un texte (ombre comprise) ne touche ni l'encre d'un autre texte ni
        // une image du meme calque. Une image qui contient tout le texte est son fond ; les lumieres additives
        // (etincelles) passent ; une image cachee ensuite par un fond opaque sous le texte ne compte pas.
        let Some(img) = self.img.as_ref() else { return };
        let mut layer = 0;
        // (lettres, boite, texte, calque, ordre, (gauche, haut de ligne, echelle))
        #[allow(clippy::type_complexity)]
        let mut inks: Vec<(Vec<Spr>, (Vec2, Vec2), &str, u32, usize, (f32, f32, f32))> = Vec::new();
        let mut images: Vec<(Spr, u32, usize)> = Vec::new();
        let mut opaque: Vec<(Vec2, Vec2, usize)> = Vec::new();
        let mut veils: Vec<(Vec2, Vec2, usize)> = Vec::new();
        for (k, p) in probes.iter().enumerate() {
            match p {
                Probe::Layer => layer += 1,
                // autre police (titre) : pas de releve
                Probe::Ink { glyphs, scale, shadow, lh, text } if !text.trim().is_empty() && *lh == font.line_height => {
                    let sh = if *shadow { scale.max(1.0) } else { 0.0 };
                    let mut sprs = Vec::new();
                    let mut line = None;
                    for &(c, at) in glyphs {
                        let Some(g) = font.glyph(c) else { continue };
                        line.get_or_insert((at.x, at.y - g.oy as f32 * scale, *scale));
                        let uv = [g.x as f32, g.y as f32, g.w as f32, g.h as f32];
                        let size = Vec2::new(g.w as f32, g.h as f32) * *scale;
                        sprs.push(Spr { pos: at, size, uv, flip: (false, false) });
                        if sh > 0.0 {
                            sprs.push(Spr { pos: at + Vec2::splat(sh), size, uv, flip: (false, false) });
                        }
                    }
                    if sprs.is_empty() {
                        continue;
                    }
                    let lo = sprs.iter().fold(Vec2::splat(f32::MAX), |a, g| a.min(g.pos));
                    let hi = sprs.iter().fold(Vec2::splat(f32::MIN), |a, g| a.max(g.pos + g.size));
                    inks.push((sprs, (lo, hi - lo), text.as_str(), layer, k, line.unwrap_or_default()));
                }
                Probe::Image { pos, size, add: false, uv, flip } if size.x >= 3.0 && size.y >= 3.0 => images.push((Spr { pos: *pos, size: *size, uv: *uv, flip: *flip }, layer, k)),
                // fond opaque, ou panneau (meme translucide : le decor vu au travers n'est pas sur le texte)
                Probe::Box { pos, size, opaque: true } | Probe::Panel { pos, size, .. } => opaque.push((*pos, *size, k)),
                Probe::Box { pos, size, opaque: false } => veils.push((*pos, *size, k)),
                _ => {}
            }
        }
        let cut = |a: (Vec2, Vec2), b: (Vec2, Vec2)| a.0.x < b.0.x + b.1.x && b.0.x < a.0.x + a.1.x && a.0.y < b.0.y + b.1.y && b.0.y < a.0.y + a.1.y;
        let holds = |o: (Vec2, Vec2), i: (Vec2, Vec2)| i.0.x >= o.0.x && i.0.y >= o.0.y && i.0.x + i.1.x <= o.0.x + o.1.x && i.0.y + i.1.y <= o.0.y + o.1.y;
        let meet = |a: &[Spr], b: &[Spr]| a.iter().any(|x| b.iter().any(|y| x.meets(y, img)));
        for (i, (gl, bb, t, l, tk, la)) in inks.iter().enumerate() {
            // chiffre pose sur une icone (niveau, nombre) : voulu
            let badge = t.chars().count() <= 3 && t.chars().all(|c| c.is_ascii_digit() || "x+%".contains(c));
            for (m, ml, mk) in &images {
                let mr = (m.pos, m.size);
                if ml != l || !cut(*bb, mr) || holds(mr, *bb) || (badge && m.size.x <= 32.0 && m.size.y <= 32.0) {
                    continue;
                }
                if opaque.iter().any(|&(op, os, ok)| ok > *mk && ok < *tk && holds((op, os), *bb)) {
                    continue;
                }
                // decor sous un voile (translucide) qui couvre et l'image et le texte : c'est le fond de l'ecran
                if veils.iter().any(|&(op, os, ok)| ok > *mk && ok < *tk && holds((op, os), *bb) && cut((op, os), mr)) {
                    continue;
                }
                if meet(gl, std::slice::from_ref(m)) {
                    add("texte sur une image", format!("{} (image {}x{} en {},{})", short(t), m.size.x, m.size.y, m.pos.x, m.pos.y));
                }
            }
            for (gj, bj, u, mlay, _, lb) in &inks[i + 1..] {
                if mlay == l && !(u == t && bj.0 == bb.0) && cut(*bb, *bj) && meet(gl, gj) {
                    // deux lignes l'une sous l'autre (meme taille, 12 a 20 px d'ecart a l'echelle) : seuls un jambage
                    // (g, y, p) et un accent ou une hampe (Ü, b, l) peuvent se toucher : c'est l'interligne. Plus pres :
                    // deux elements poses l'un sur l'autre.
                    let dy = (la.1 - lb.1).abs();
                    let stacked = la.2 == lb.2 && dy >= 12.0 * la.2 && dy < 20.0 * la.2;
                    let kind = if stacked { "lignes serrees" } else { "encres qui se touchent" };
                    add(kind, format!("{} / {}", short(t), short(u)));
                }
            }
        }
        for p in probes {
            if let Probe::MissingGlyph { ch, .. } = p {
                self.missing.entry(lang.to_string()).or_default().insert(*ch);
            }
        }
    }

    pub fn print(&self) -> String {
        let mut out = format!("VERIFICATION UI : {} ecrans controles, {} probleme(s)\n", self.screens, self.issues.len());
        for ((screen, lang, kind, detail), views) in &self.issues {
            let v: Vec<&str> = views.iter().map(|s| s.as_str()).collect();
            out += &format!("  [{screen} | {lang}] {kind} : {detail}  ({})\n", v.join(", "));
        }
        for (lang, cs) in &self.missing {
            out += &format!("  caracteres absents ({lang}) : {}\n", cs.iter().collect::<String>());
        }
        for (lang, cs) in &self.approx {
            out += &format!("  caracteres remplaces par leur lettre de base ({lang}) : {}\n", cs.iter().collect::<String>());
        }
        out
    }
}
