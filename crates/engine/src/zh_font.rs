//! Pack the Chinese bitmap font into unused atlas cells, including on 4096px devices.
use assetkit::meta::{AtlasMeta, Glyph};
use image::{GenericImage, GenericImageView, RgbaImage};
use std::path::Path;

const CELL: u32 = 13;
const LIMIT: u32 = 4096;

pub fn append(root: &Path, meta: &mut AtlasMeta, src: RgbaImage) -> RgbaImage {
    let dir = root.join("data/lang");
    let Some(chars) = crate::vfs::read_string(&dir.join("zh.glyphs")) else { return src };
    let png = crate::vfs::read(&dir.join("zh.png")).expect("data/lang/zh.png");
    let sheet = image::load_from_memory(&png).expect("zh.png").to_rgba8();
    let cols = src.width() / CELL;
    let rows = LIMIT / CELL;
    let mut used = vec![false; (cols * rows) as usize];
    // Transparent pixels inside a sprite or a tile still belong to that frame.
    let mut reserve = |x: u16, y: u16, w: u16, h: u16| {
        let (x, y) = (u32::from(x), u32::from(y));
        for j in y / CELL..(y + u32::from(h)).div_ceil(CELL).min(rows) {
            for i in x / CELL..(x + u32::from(w)).div_ceil(CELL).min(cols) {
                used[(j * cols + i) as usize] = true;
            }
        }
    };
    for frame in meta.sprites.values().flat_map(|s| s.values()).flat_map(|a| &a.frames).chain(meta.tilesets.values().flatten()) {
        reserve(frame.x, frame.y, frame.w, frame.h);
    }
    for glyph in meta.fonts.values().flat_map(|f| f.glyphs.values()) {
        reserve(glyph.x, glyph.y, glyph.w, glyph.h);
    }
    let mut free = (0..cols * rows).filter(|&k| !used[k as usize]);
    let mut img = RgbaImage::new(src.width(), src.height().max((src.height() + sheet.height()).min(LIMIT)));
    img.copy_from(&src, 0, 0).unwrap();
    let mut i = 0;
    let stride = sheet.width() / CELL;
    for (name, line) in ["main", "ink"].into_iter().zip(chars.lines()) {
        let font = meta.fonts.get_mut(name).unwrap();
        for c in line.chars() {
            let k = free.next().expect("not enough unused atlas cells for zh");
            let (x, y) = (k % cols * CELL, k / cols * CELL);
            let cell = sheet.view(i % stride * CELL, i / stride * CELL, CELL, CELL);
            img.copy_from(&*cell, x, y).unwrap();
            font.glyphs.entry(c).or_insert(Glyph { x: x as u16, y: y as u16, w: 13, h: 13, oy: -1 });
            i += 1;
        }
    }
    meta.height = img.height();
    log::info!("zh: {i} glyphs from {}", dir.display());
    img
}
