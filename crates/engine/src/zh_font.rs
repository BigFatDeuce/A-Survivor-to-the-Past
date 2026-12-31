//! Chinese bitmap cells occupy only the unused space below the original sheet.
use assetkit::meta::{AtlasMeta, Glyph};
use image::RgbaImage;
use std::path::Path;

pub fn append(root: &Path, meta: &mut AtlasMeta, src: RgbaImage) -> RgbaImage {
    let dir = root.join("data/lang");
    let Some(chars) = crate::vfs::read_string(&dir.join("zh.glyphs")) else { return src };
    let png = crate::vfs::read(&dir.join("zh.png")).expect("data/lang/zh.png");
    let sheet = image::load_from_memory(&png).expect("zh.png").to_rgba8();
    let top = src.height();
    assert_eq!(sheet.width(), src.width());
    let mut img = RgbaImage::new(src.width(), top + sheet.height());
    image::imageops::replace(&mut img, &src, 0, 0);
    image::imageops::replace(&mut img, &sheet, 0, top.into());
    meta.height = img.height();
    let mut i = 0;
    for (name, line) in ["main", "ink"].into_iter().zip(chars.lines()) {
        let font = meta.fonts.get_mut(name).unwrap();
        let cols = img.width() / 13;
        for c in line.chars() {
            let x = i % cols * 13;
            let y = top + i / cols * 13;
            assert!(y + 13 <= img.height());
            // Keep the original font's punctuation and glyphs for other languages.
            font.glyphs.entry(c).or_insert(Glyph { x: x as u16, y: y as u16, w: 13, h: 13, oy: -1 });
            i += 1;
        }
    }
    log::info!("zh: {i} glyphs from {}", dir.display());
    img
}
