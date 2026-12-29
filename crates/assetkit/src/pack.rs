//! Rangement d'images dans un atlas, par rangees. Le bord vide d'une image peut recouvrir celui de sa voisine : seul son dessin
//! prend de la place, et sa case garde sa taille (points d'ancrage, hauteurs et largeurs lues par le jeu).
use image::RgbaImage;

/// Une image a ranger : sa taille, et la largeur de ses bords vides.
#[derive(Clone, Copy)]
pub struct Cell {
    pub w: u32,
    pub h: u32,
    pub left: u32,
    pub right: u32,
    pub top: u32,
    pub bottom: u32,
}

impl Cell {
    pub fn of(img: &RgbaImage) -> Self {
        let (w, h) = img.dimensions();
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (x, y, p) in img.enumerate_pixels() {
            if p[3] > 0 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        if x1 == 0 {
            return Cell { w, h, left: 0, right: 0, top: 0, bottom: 0 };
        }
        Cell { w, h, left: x0, right: w - x1, top: y0, bottom: h - y1 }
    }

    /// Ordre de rangement : les plus hautes d'abord, celles aux memes bords cote a cote (puis l'ordre des planches : le fichier se compresse mieux).
    pub fn key(&self) -> impl Ord {
        std::cmp::Reverse((self.h, self.top))
    }
}

/// Places des images, dans l'ordre donne, sur `width` de large ; et la hauteur prise. Le dessin d'une image ne tombe jamais dans
/// la case d'une autre.
pub fn pack(cells: &[Cell], width: u32) -> (Vec<(u32, u32)>, u32) {
    let mut out = Vec::with_capacity(cells.len());
    // bas des cases et bas des dessins deja poses
    let (mut full, mut drawn) = (0u32, 0u32);
    let mut k = 0;
    while k < cells.len() {
        let (from, mut right, mut ink) = (k, 0u32, 0u32);
        let mut xs = vec![];
        while let Some(c) = cells.get(k) {
            let x = ink.max(right.saturating_sub(c.left));
            if x + c.w > width {
                break;
            }
            xs.push(x);
            (right, ink) = (right.max(x + c.w), ink.max(x + c.w - c.right));
            k += 1;
        }
        let row = &cells[from..k];
        assert!(!row.is_empty(), "image plus large que l'atlas");
        let top = row.iter().map(|c| c.top).min().unwrap_or(0);
        let y = drawn.max(full.saturating_sub(top));
        full = full.max(y + row.iter().map(|c| c.h).max().unwrap_or(0));
        drawn = drawn.max(y + row.iter().map(|c| c.h - c.bottom).max().unwrap_or(0));
        out.extend(xs.into_iter().map(|x| (x, y)));
    }
    (out, full)
}

/// Pose le dessin (les points vides de `src` ne touchent pas l'image).
pub fn blit(dst: &mut RgbaImage, src: &RgbaImage, x: u32, y: u32) {
    for (sx, sy, p) in src.enumerate_pixels() {
        if p[3] > 0 {
            dst.put_pixel(x + sx, y + sy, *p);
        }
    }
}

/// La case de l'atlas montre-t-elle exactement cette image ?
pub fn shows(atlas: &RgbaImage, img: &RgbaImage, x: u32, y: u32) -> bool {
    img.enumerate_pixels().all(|(sx, sy, p)| {
        let q = atlas.get_pixel(x + sx, y + sy);
        p == q || (p[3] == 0 && q[3] == 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn empty_edges_overlap_but_drawings_do_not() {
        let mut imgs: Vec<RgbaImage> = (0..600u32)
            .map(|i| {
                let (w, h) = (8 + i * 7 % 13, 8 + i * 5 % 11);
                let (l, t) = (i % 4, i % 3);
                RgbaImage::from_fn(w, h, |x, y| if x >= l && y >= t && x + i % 3 < w && y + i % 2 < h { Rgba([i as u8, 1, 2, 255]) } else { Rgba([9, 9, 9, 0]) })
            })
            .collect();
        imgs.sort_by_key(|i| Cell::of(i).key());
        let cells: Vec<Cell> = imgs.iter().map(Cell::of).collect();
        let (at, h) = pack(&cells, 64);
        let mut a = RgbaImage::new(64, h);
        for (i, &(x, y)) in imgs.iter().zip(&at) {
            blit(&mut a, i, x, y);
        }
        assert!(imgs.iter().zip(&at).all(|(i, &(x, y))| shows(&a, i, x, y)));
        let plain: Vec<Cell> = cells.iter().map(|c| Cell { left: 0, right: 0, top: 0, bottom: 0, ..*c }).collect();
        assert!(h < pack(&plain, 64).1, "les bords vides ne servent pas");
    }
}
