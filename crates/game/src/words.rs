//! 1.5.1 : code permanent d'une sauvegarde en ligne : cinq mots, toujours les memes pour un joueur, a noter dans un carnet. Les
//! mots (ceux du serveur), leur saisie (le debut de chaque mot suffit) et la fenetre ou ils se lisent.
use crate::figbuy::{self, Buy};
use crate::hud::{frame_rect, mid_y, text, wrap, GOLD, LINE};
use crate::lang::Lang;
use assetkit::meta::Font;
use engine::app::Ctx;
use engine::draw::{rgb, with_alpha, Align};
use engine::gfx::DrawList;
use engine::Vec2;
use std::sync::LazyLock;

/// Une seule liste, celle du serveur : 512 mots entre les accents graves de `worker/words.js`.
static LIST: LazyLock<Vec<&'static str>> = LazyLock::new(|| include_str!("../../../worker/words.js").split('`').nth(1).unwrap_or_default().split_whitespace().collect());

/// Mots d'un code.
pub const COUNT: usize = 5;
/// Lettres d'un mot au plus, et d'un code tape en entier.
const LONGEST: usize = 8;
pub const TYPED: usize = COUNT * LONGEST + COUNT - 1;
/// Lettres d'un code de liaison (l'autre code de la meme saisie).
pub const LINK_LEN: usize = 6;

/// Mot reconnu : ses quatre premieres lettres suffisent (tous les mots y different), ou moins si un seul mot commence ainsi.
pub fn find(typed: &str) -> Option<&'static str> {
    let head = typed.get(..4).unwrap_or(typed);
    if head.len() == 4 {
        return LIST.iter().copied().find(|w| w.starts_with(head));
    }
    if let Some(w) = LIST.iter().copied().find(|w| *w == head) {
        return Some(w);
    }
    let mut it = LIST.iter().copied().filter(|w| !head.is_empty() && w.starts_with(head));
    it.next().filter(|_| it.next().is_none())
}

/// Saisie remise en forme : majuscules, une espace entre les mots, cinq mots au plus ; un mot suivi d'une espace est complete
/// des que son debut le designe. Six lettres sans espace restent ce qu'elles sont : un code de liaison.
pub fn tidy(typed: &str) -> String {
    let up: String = typed.chars().map(|c| if c.is_ascii_alphabetic() { c.to_ascii_uppercase() } else { ' ' }).collect();
    let open = !up.ends_with(' ');
    let mut words: Vec<String> = up.split_whitespace().take(COUNT).map(|w| w.chars().take(LONGEST).collect()).collect();
    let n = words.len();
    for (k, w) in words.iter_mut().enumerate() {
        if k + 1 < n || !open {
            if let Some(full) = find(w) {
                *w = full.to_string();
            }
        }
    }
    let mut out = words.join(" ");
    if !open && n > 0 && n < COUNT {
        out.push(' ');
    }
    out
}

/// Code complet : cinq mots reconnus.
pub fn read(typed: &str) -> Option<String> {
    let words: Vec<&str> = typed.split_whitespace().map(find).collect::<Option<_>>()?;
    (words.len() == COUNT).then(|| words.join(" "))
}

/// Saisie complete : cinq mots, ou les six lettres d'un code de liaison.
pub fn valid(typed: &str) -> bool {
    read(typed).is_some() || (typed.len() == LINK_LEN && typed.chars().all(|c| crate::coop::CODE_CHARS.contains(c)))
}

/// La saisie est une suite de mots (sinon : un code de liaison en cours).
pub fn is_words(typed: &str) -> bool {
    typed.contains(' ') || typed.len() > LINK_LEN
}

/// Largeur du champ de saisie : les cinq mots les plus longs et leur compte.
pub const FIELD_W: f32 = 372.0;

/// Mots tapes a partir de `pos` : reconnus en or, inconnus en rouge ; la suite du mot en cours, deja devinee, en gris. Rend la
/// largeur du texte tape.
pub fn draw_typed(list: &mut DrawList, font: &Font, typed: &str, pos: Vec2) -> f32 {
    if !is_words(typed) {
        return text(list, font, typed, pos, 1.0, rgb(255, 255, 255), Align::Left);
    }
    let gap = font.measure(" ") as f32;
    let mut x = pos.x;
    let n = typed.split(' ').count();
    for (k, w) in typed.split(' ').enumerate() {
        let (found, last) = (find(w), k + 1 == n);
        let c = match found {
            Some(f) if f == w || (last && w.len() >= 4) => GOLD,
            None if !last || w.len() >= 4 => rgb(255, 96, 84),
            _ => rgb(255, 255, 255),
        };
        x += text(list, font, w, Vec2::new(x, pos.y), 1.0, c, Align::Left);
        if let Some(rest) = found.filter(|_| last && !w.is_empty()).and_then(|f| f.strip_prefix(w)) {
            // colle au debut du mot : hors du controle des ecrans, qui verrait deux textes se toucher
            let probe = list.probe.take();
            text(list, font, rest, Vec2::new(x, pos.y), 1.0, rgb(110, 110, 140), Align::Left);
            list.probe = probe;
        }
        if !last {
            x += gap;
        }
    }
    x - pos.x
}

/// « 3/5 » mots reconnus, ou « 4/6 » lettres.
pub fn count(typed: &str) -> String {
    if is_words(typed) {
        format!("{}/{COUNT}", typed.split_whitespace().filter(|w| find(w).is_some()).count())
    } else {
        format!("{}/{LINK_LEN}", typed.len())
    }
}

// ---------------------------------------------------------------------------------------------
// Fenetre

/// Case d'un mot : trois, puis deux.
const CHIP: Vec2 = Vec2::new(132.0, 26.0);
const GAP: f32 = 5.0;
const WIDTH: f32 = 430.0;

fn notes(ctx: &Ctx, lang: &Lang) -> Vec<String> {
    let w = (ctx.view.x - 24.0).min(WIDTH) - 36.0;
    ["ui.words.keep", "ui.words.how"].iter().flat_map(|k| wrap(ctx.atlas.font("main"), lang.get(k), w, 1.0)).collect()
}

pub fn layout(ctx: &Ctx, lang: &Lang) -> Buy {
    figbuy::sized(ctx.view, WIDTH, 30.0 + 2.0 * (CHIP.y + GAP) + 6.0 + LINE * notes(ctx, lang).len() as f32 + 48.0)
}

/// `words` : le code, cache tant que `shown` est faux ; `sel` : bouton choisi (0 Copier ou Afficher, 1 Fermer) ; `copied` : ce que
/// dit le premier juste apres une copie.
#[allow(clippy::too_many_arguments)]
pub fn draw(list: &mut DrawList, ctx: &Ctx, lang: &Lang, words: &str, shown: bool, name: &str, sel: usize, copied: Option<&str>) {
    let b = layout(ctx, lang);
    let white = &ctx.atlas.white;
    let main = ctx.atlas.font("main");
    b.panel(list, ctx, &lang.get("ui.words.title").replace("{s}", name));
    let top = b.pos.y + 28.0;
    let mid = b.pos.x + b.size.x * 0.5;
    // en grand si le plus long y tient
    let big = words.split(' ').all(|w| main.measure(w) as f32 * 2.0 <= CHIP.x - 22.0);
    for (k, w) in words.split(' ').enumerate() {
        let (row, col, n) = if k < 3 { (0, k, 3) } else { (1, k - 3, 2) };
        let x = mid - (CHIP.x * n as f32 + GAP * (n - 1) as f32) * 0.5 + col as f32 * (CHIP.x + GAP);
        let p = Vec2::new(x, top + row as f32 * (CHIP.y + GAP)).round();
        list.rect(white, p, CHIP, [0.02, 0.012, 0.045, 1.0]);
        frame_rect(list, white, p, CHIP, with_alpha(GOLD, 0.45));
        text(list, main, &(k + 1).to_string(), Vec2::new(p.x + 5.0, mid_y(main, p.y, CHIP.y, 1.0)), 1.0, rgb(140, 140, 170), Align::Left);
        let s = if big { 2.0 } else { 1.0 };
        let (w, c) = if shown { (w, GOLD) } else { ("? ? ?", rgb(120, 112, 140)) };
        text(list, main, w, Vec2::new(p.x + 7.0 + CHIP.x * 0.5, mid_y(main, p.y, CHIP.y, s)), s, c, Align::Center);
    }
    let y = top + 2.0 * (CHIP.y + GAP) + 6.0;
    for (k, l) in notes(ctx, lang).iter().enumerate() {
        text(list, main, l, Vec2::new(b.pos.x + 18.0, y + LINE * k as f32), 1.0, rgb(214, 214, 236), Align::Left);
    }
    let first = if shown { copied.unwrap_or(lang.get("ui.words.copy")) } else { lang.get("ui.words.show") };
    b.buttons(list, ctx, [first, lang.get(if shown { "ui.words.close" } else { "ui.words.later" })], sel);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_words_are_recognised() {
        assert_eq!(LIST.len(), 512);
        assert!(LIST.iter().all(|w| (3..=LONGEST).contains(&w.len()) && find(w) == Some(*w) && find(&w[..w.len().min(4)]) == Some(*w)));
        // une espace complete le mot, pas la lettre d'avant ; effacer l'espace ne rajoute rien
        assert_eq!(tidy("zeld"), "ZELD");
        assert_eq!(tidy("zeld "), "ZELDA ");
        assert_eq!(tidy("ZELDA"), "ZELDA");
        assert_eq!(tidy("zelda  moon-oce kin"), "ZELDA MOON OCEAN KIN");
        assert_eq!(tidy("xxxx "), "XXXX ");
        // cinq mots : pas de sixieme
        let five = tidy("zeld moon ocea hero king ");
        assert_eq!(five, "ZELDA MOON OCEAN HERO KING");
        assert_eq!(tidy(&format!("{five} link")), five);
        assert!(five.len() <= TYPED);
        assert_eq!(read("ZELD MOON OCEA HERO KING").as_deref(), Some(five.as_str()));
        assert_eq!(read("ZELD MOON OCEA HERO"), None);
        assert_eq!(read("ZELD MOON OCEA HERO XXXX"), None);
        // code de liaison : laisse tel quel
        assert_eq!(tidy("kxqzab"), "KXQZAB");
        assert!(valid("KXQZAB") && valid(&five) && !valid("KXQZA") && !valid("KXQZAO") && !valid("ZELDA "));
        assert!(!is_words("KXQZAB") && is_words("ZELDA ") && is_words("TRIFORC"));
        assert_eq!((count("KXQ"), count("ZELDA MOON XXXX")), ("3/6".to_string(), "2/5".to_string()));
    }
}
