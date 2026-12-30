//! « Juice » : tout ce qui rend l'action satisfaisante sans changer les regles.
//! Particules, chiffres de degats, tremblement, arrets sur image, flashs, anneaux, images remanentes.
use assetkit::meta::Frame;
use engine::assets::{AnimId, Atlas};
use engine::draw::{with_alpha, Align, Color, Params, WHITE};
use engine::gfx::{Blend, DrawList, Space};
use engine::Vec2;
use sim::rng::Rng;

pub enum PKind {
    Anim(AnimId),
    /// Carre de couleur (debris, etincelles).
    Pixel(f32),
    /// Image fixe (corps d'un ennemi projete), avec miroir.
    Frame(Frame, bool),
}

pub struct Particle {
    pub rot: f32,
    /// Vitesse de rotation (radians/s).
    pub spin: f32,
    pub scale: f32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub z: f32,
    pub vz: f32,
    pub gravity: f32,
    pub drag: f32,
    pub t: f32,
    pub life: f32,
    pub kind: PKind,
    pub color: Color,
    pub additive: bool,
    /// Au second plan d'un sort de zone (derriere le lanceur) : dessinee sous les personnages.
    pub back: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumKind {
    Normal,
    Crit,
    /// Brulure, flammes au sol : petits chiffres orange, discrets.
    Dot,
    /// Degats subis par le boss.
    Boss,
}

pub struct Number {
    pub pos: Vec2,
    pub vy: f32,
    pub t: f32,
    pub value: u32,
    pub kind: NumKind,
}

/// Un mot qui monte (« Rate ! »).
struct Word {
    /// Suit le heros : `pos` part de ses pieds.
    hero: bool,
    text: String,
    pos: Vec2,
    t: f32,
    life: f32,
    color: Color,
}

pub struct Ring {
    pub pos: Vec2,
    pub t: f32,
    pub life: f32,
    pub r0: f32,
    pub r1: f32,
    pub color: Color,
}

pub struct Ghost {
    pub frame: Frame,
    pub pos: Vec2,
    pub flip: bool,
    pub t: f32,
    pub life: f32,
    pub color: Color,
}

pub struct Juice {
    pub particles: Vec<Particle>,
    pub numbers: Vec<Number>,
    words: Vec<Word>,
    /// 1.6.1 : rubis des fusions qui viennent d'avoir lieu, annonces a la reprise de la partie.
    pub fused: u32,
    pub rings: Vec<Ring>,
    pub ghosts: Vec<Ghost>,
    /// Intensite du tremblement (0..1), decroit avec le temps.
    pub trauma: f32,
    /// Arret sur image restant (s, temps reel).
    pub hitstop: f32,
    /// Flash plein ecran : couleur, temps restant, duree.
    pub flash: (Color, f32, f32),
    pub shake: Vec2,
    rng: Rng,
    time: f32,
    /// Animations en cours (nuages de mort, etincelles) : plafonnees a part.
    n_anims: usize,
    /// Effets reduits : ni images remanentes ni petits mots, bien moins de debris,
    /// de corps projetes et d'animations.
    pub lite: bool,
    /// Aucun chiffre de degats (tous les modes performances, y compris « sans chiffres » seul).
    pub no_numbers: bool,
}

const NUM_LIFE: f32 = 0.55;
const WORD_LIFE: f32 = 0.7;
/// Plafonds : au-dela, l'ecran devient illisible (et rien n'est gagne en satisfaction).
const MAX_PARTICLES: usize = 900;
const MAX_NUMBERS: usize = 90;
const MAX_ANIMS: usize = 70;
/// Corps projetes a l'ecran en meme temps.
const MAX_CORPSES: usize = 40;

impl Juice {
    pub fn new() -> Juice {
        Juice {
            particles: Vec::with_capacity(4096),
            numbers: Vec::with_capacity(512),
            words: Vec::new(),
            fused: 0,
            rings: Vec::new(),
            ghosts: Vec::new(),
            trauma: 0.0,
            hitstop: 0.0,
            flash: (WHITE, 0.0, 1.0),
            shake: Vec2::ZERO,
            rng: Rng::new(7),
            time: 0.0,
            n_anims: 0,
            lite: false,
            no_numbers: false,
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.n_anims = 0;
        self.numbers.clear();
        self.words.clear();
        self.fused = 0;
        self.rings.clear();
        self.ghosts.clear();
        self.trauma = 0.0;
        self.hitstop = 0.0;
        self.flash.1 = 0.0;
    }

    /// Plafond d'effets (mode performances : le tiers).
    fn cap(&self, n: usize) -> usize {
        if self.lite {
            n / 3
        } else {
            n
        }
    }

    pub fn add_trauma(&mut self, t: f32, max: f32) {
        if self.trauma < max {
            self.trauma = (self.trauma + t).min(max);
        }
    }

    pub fn hitstop(&mut self, secs: f32) {
        self.hitstop = self.hitstop.max(secs);
    }

    pub fn flash(&mut self, c: Color, dur: f32) {
        self.flash = (c, dur, dur);
    }

    pub fn anim(&mut self, a: AnimId, pos: Vec2, life: f32) {
        self.anim_rot(a, pos, life, 0.0);
    }

    pub fn anim_rot(&mut self, a: AnimId, pos: Vec2, life: f32, rot: f32) {
        self.anim_ex(a, pos, life, rot, 1.0, WHITE, false);
    }

    /// Flamme ou poussiere d'un sort de zone autour de `center` : celles du haut (au second plan) passent
    /// derriere les personnages.
    pub fn anim_zone(&mut self, a: AnimId, pos: Vec2, center: Vec2, life: f32, additive: bool) {
        if self.anim_ex(a, pos, life, 0.0, 1.0, WHITE, additive) {
            if let Some(p) = self.particles.last_mut() {
                p.back = pos.y < center.y;
            }
        }
    }

    /// Animation ponctuelle avec rotation, echelle, teinte et mode additif.
    #[allow(clippy::too_many_arguments)]
    pub fn anim_ex(&mut self, a: AnimId, pos: Vec2, life: f32, rot: f32, scale: f32, color: Color, additive: bool) -> bool {
        if self.particles.len() >= self.cap(MAX_PARTICLES) || self.n_anims >= self.cap(MAX_ANIMS) {
            return false;
        }
        self.n_anims += 1;
        self.particles.push(Particle {
            rot,
            spin: 0.0,
            scale,
            pos,
            vel: Vec2::ZERO,
            z: 0.0,
            vz: 0.0,
            gravity: 0.0,
            drag: 0.0,
            t: 0.0,
            life,
            kind: PKind::Anim(a),
            color,
            additive,
            back: false,
        });
        true
    }

    /// 1.6.0 : `n` bouffees de poussiere qui partent au ras du sol dans tous les sens (boss qui se teleporte ou s'enfouit).
    pub fn scatter(&mut self, a: AnimId, pos: Vec2, r: f32, n: usize, speed: f32, color: Color) {
        let n = if self.lite { n.div_ceil(2) } else { n };
        for k in 0..n {
            let d = Vec2::from_angle((k as f32 + self.rng.range(-0.35, 0.35)) / n as f32 * std::f32::consts::TAU) * Vec2::new(1.0, 0.6);
            let life = self.rng.range(0.35, 0.6);
            let v = speed * self.rng.range(0.6, 1.25);
            if self.anim_ex(a, pos + d * r, life, 0.0, if k % 3 == 0 { 2.0 } else { 1.5 }, color, false) {
                if let Some(p) = self.particles.last_mut() {
                    (p.vel, p.drag) = (d * v, 3.0);
                }
            }
        }
    }

    /// La derniere animation ajoutee ne part que dans `delay` secondes (onde qui s'etend).
    pub fn delay_last(&mut self, delay: f32) {
        if let Some(p) = self.particles.last_mut() {
            p.t = -delay;
        }
    }

    /// Gerbe de debris colores (mort, impact).
    pub fn debris(&mut self, pos: Vec2, dir: Vec2, n: u32, color: Color, speed: f32, additive: bool) {
        if self.particles.len() >= self.cap(MAX_PARTICLES * 3 / 4) {
            return;
        }
        let n = if self.lite { n.div_ceil(3) } else { n };
        for _ in 0..n {
            let d = (dir * 0.8 + self.rng.dir()).normalize_or_zero();
            let sp = speed * self.rng.range(0.4, 1.0);
            self.particles.push(Particle {
                rot: 0.0,
                spin: 0.0,
                scale: 1.0,
                pos,
                vel: d * sp,
                z: self.rng.range(2.0, 8.0),
                vz: self.rng.range(40.0, 110.0),
                gravity: 380.0,
                drag: 3.0,
                t: 0.0,
                life: self.rng.range(0.25, 0.5),
                kind: PKind::Pixel(if self.rng.chance(0.3) { 2.0 } else { 1.0 }),
                color,
                additive,
                back: false,
            });
        }
    }

    /// Ennemi vaincu projete en tournoyant (le corps s'envole puis s'efface).
    pub fn corpse(&mut self, frame: Frame, pos: Vec2, dir: Vec2, flip: bool, scale: f32, power: f32) {
        let n = self.particles.iter().filter(|p| matches!(p.kind, PKind::Frame(..))).count();
        if n >= self.cap(MAX_CORPSES) || self.particles.len() >= self.cap(MAX_PARTICLES) {
            return;
        }
        // pivot au centre : le corps tourne sur lui-meme
        let mut frame = frame;
        frame.px = (frame.w / 2) as i16;
        frame.py = (frame.h / 2) as i16;
        let pos = pos - Vec2::new(0.0, frame.h as f32 * 0.5 * scale);
        let d = (dir.normalize_or_zero() + self.rng.dir() * 0.35).normalize_or_zero();
        let side = if d.x < 0.0 { -1.0 } else { 1.0 };
        self.particles.push(Particle {
            rot: 0.0,
            spin: side * self.rng.range(9.0, 16.0),
            scale,
            pos,
            vel: d * self.rng.range(90.0, 150.0) * power,
            z: 2.0,
            vz: self.rng.range(90.0, 150.0) * power,
            gravity: 420.0,
            drag: 1.5,
            t: 0.0,
            life: 0.42,
            kind: PKind::Frame(frame, flip),
            color: WHITE,
            additive: false,
            back: false,
        });
    }

    pub fn number(&mut self, pos: Vec2, value: f32, kind: NumKind) {
        if self.no_numbers {
            return;
        }
        if self.numbers.len() >= MAX_NUMBERS {
            // les petits chiffres de brulure cedent leur place en premier
            if kind == NumKind::Dot {
                return;
            }
            let k = self.numbers.iter().position(|n| n.kind == NumKind::Dot).unwrap_or(0);
            self.numbers.remove(k);
        }
        let jitter = Vec2::new(self.rng.range(-4.0, 4.0), self.rng.range(-3.0, 1.0));
        let vy = if kind == NumKind::Dot { -30.0 } else { -50.0 };
        self.numbers.push(Number { pos: pos + jitter, vy, t: 0.0, value: value.round().max(1.0) as u32, kind });
    }

    pub fn word(&mut self, pos: Vec2, text: String, color: Color) {
        if !self.lite {
            self.words.push(Word { hero: false, text, pos, t: 0.0, life: WORD_LIFE, color });
        }
    }

    /// 1.5.2 : petite annonce breve sur place (ce qu'un ennemi vaincu rapporte), meme sans les nombres de degats.
    pub fn say(&mut self, pos: Vec2, text: String, color: Color) {
        self.words.push(Word { hero: false, text, pos, t: 0.0, life: 1.2, color });
    }

    /// Annonce au-dessus de la tete du heros, qu'elle suit.
    pub fn say_hero(&mut self, text: String, color: Color) {
        self.words.push(Word { hero: true, text, pos: Vec2::new(0.0, -38.0), t: 0.0, life: 1.6, color });
    }

    pub fn ring(&mut self, pos: Vec2, r0: f32, r1: f32, life: f32, color: Color) {
        self.ring_late(pos, r0, r1, life, color, 0.0);
    }

    /// Anneau qui ne part que dans `delay` secondes.
    pub fn ring_late(&mut self, pos: Vec2, r0: f32, r1: f32, life: f32, color: Color, delay: f32) {
        self.rings.push(Ring { pos, t: -delay, life, r0, r1, color });
    }

    pub fn ghost(&mut self, frame: Frame, pos: Vec2, flip: bool, life: f32, color: Color) {
        if self.lite {
            return;
        }
        self.ghosts.push(Ghost { frame, pos, flip, t: 0.0, life, color });
    }

    /// Avance les effets. `dt` = temps de jeu (fige pendant les arrets sur image), `real` = temps reel.
    pub fn update(&mut self, dt: f32, real: f32) {
        self.time += real;
        self.trauma = (self.trauma - real * 1.6).max(0.0);
        let s = self.trauma * self.trauma;
        let t = self.time * 38.0;
        self.shake = Vec2::new((t * 1.13).sin() + (t * 2.71).sin() * 0.5, (t * 1.37).cos() + (t * 3.07).sin() * 0.5) * s * 6.0;
        self.flash.1 = (self.flash.1 - real).max(0.0);
        if dt <= 0.0 {
            return;
        }
        let mut n_anims = 0;
        self.particles.retain_mut(|p| {
            p.t += dt;
            p.rot += p.spin * dt;
            p.vel *= (-p.drag * dt).exp();
            p.pos += p.vel * dt;
            if p.gravity > 0.0 {
                p.vz -= p.gravity * dt;
                p.z += p.vz * dt;
                if p.z < 0.0 {
                    p.z = 0.0;
                    p.vz = -p.vz * 0.3;
                    p.vel *= 0.5;
                }
            }
            let keep = p.t < p.life;
            if keep && matches!(p.kind, PKind::Anim(_)) {
                n_anims += 1;
            }
            keep
        });
        self.n_anims = n_anims;
        self.numbers.retain_mut(|n| {
            n.t += dt;
            n.pos.y += n.vy * dt;
            n.vy *= (-6.0 * dt).exp();
            n.t < NUM_LIFE
        });
        self.words.retain_mut(|w| {
            w.t += dt;
            w.pos.y -= if w.hero { 8.0 } else { 22.0 } * dt;
            w.t < w.life
        });
        self.rings.retain_mut(|r| {
            r.t += dt;
            r.t < r.life
        });
        self.ghosts.retain_mut(|g| {
            g.t += dt;
            g.t < g.life
        });
    }

    /// Effets dessines sous les personnages (images remanentes).
    pub fn draw_under(&self, list: &mut DrawList, atlas: &Atlas, white: &Frame) {
        list.set(Space::World, Blend::Add);
        for g in &self.ghosts {
            let a = 1.0 - g.t / g.life;
            let p = Params::default().flip(g.flip).color(with_alpha(g.color, a * 0.7));
            list.frame(&g.frame, g.pos, &p);
        }
        // sorts de zone : flammes et moitie arriere des anneaux au second plan, sous les personnages
        for p in self.particles.iter().filter(|p| p.back) {
            list.set(Space::World, if p.additive { Blend::Add } else { Blend::Alpha });
            self.draw_particle(list, atlas, white, p);
        }
        list.set(Space::World, Blend::Add);
        self.draw_rings(list, white, true);
    }

    /// Effets dessines au-dessus du monde.
    pub fn draw_over(&self, list: &mut DrawList, atlas: &Atlas, white: &Frame) {
        // particules normales
        list.set(Space::World, Blend::Alpha);
        for p in self.particles.iter().filter(|p| !p.additive && !p.back) {
            self.draw_particle(list, atlas, white, p);
        }
        list.set(Space::World, Blend::Add);
        for p in self.particles.iter().filter(|p| p.additive && !p.back) {
            self.draw_particle(list, atlas, white, p);
        }
        self.draw_rings(list, white, false);
    }

    /// Anneaux (ondes de choc) : la moitie du haut est au second plan (`back`), celle du bas devant.
    fn draw_rings(&self, list: &mut DrawList, white: &Frame, back: bool) {
        for r in self.rings.iter().filter(|r| r.t >= 0.0) {
            let u = r.t / r.life;
            let e = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
            let rad = r.r0 + (r.r1 - r.r0) * e;
            let a = (1.0 - u) * r.color[3];
            let segs = ((rad * 0.55) as usize).clamp(12, 96);
            let thick = 3.0 * (1.0 - u) + 1.0;
            for k in 0..segs {
                let ang = k as f32 / segs as f32 * std::f32::consts::TAU;
                let d = Vec2::from_angle(ang);
                if (d.y < 0.0) != back {
                    continue;
                }
                let pos = r.pos + d * rad - Vec2::splat(thick * 0.5);
                list.rect(white, pos, Vec2::splat(thick), with_alpha(r.color, a));
            }
        }
    }

    fn draw_particle(&self, list: &mut DrawList, atlas: &Atlas, white: &Frame, p: &Particle) {
        if p.t < 0.0 {
            return;
        }
        let pos = p.pos - Vec2::new(0.0, p.z);
        match p.kind {
            PKind::Anim(a) => {
                let f = atlas.frame(a, p.t);
                let prm = Params::default().color(p.color).rot(p.rot).scale(Vec2::splat(p.scale));
                list.frame(f, pos, &prm);
            }
            PKind::Pixel(sz) => {
                let a = (1.0 - p.t / p.life).clamp(0.0, 1.0);
                list.rect(white, pos.round(), Vec2::splat(sz), with_alpha(p.color, a));
            }
            PKind::Frame(ref f, flip) => {
                // blanc au depart, puis s'efface
                let u = (p.t / p.life).clamp(0.0, 1.0);
                let a = if u > 0.6 { 1.0 - (u - 0.6) / 0.4 } else { 1.0 };
                let prm = Params::default()
                    .flip(flip)
                    .rot(p.rot)
                    .scale(Vec2::splat(p.scale))
                    .flash([1.0, 1.0, 1.0], (1.0 - u * 3.0).max(0.0))
                    .color([1.0, 1.0, 1.0, a]);
                list.frame(f, pos, &prm);
            }
        }
    }

    /// Chiffres de degats (police HUD), au-dessus de tout le monde.
    /// `hero` : pieds du heros.
    pub fn draw_numbers(&self, list: &mut DrawList, atlas: &Atlas, hero: Vec2) {
        let font = atlas.font("hud");
        list.set(Space::World, Blend::Alpha);
        for w in &self.words {
            let a = ((w.life - w.t) / 0.2).min(1.0);
            list.text_shadow(atlas.font("main"), &w.text, (if w.hero { hero + w.pos } else { w.pos }).round(), with_alpha(w.color, a), Align::Center);
        }
        for n in &self.numbers {
            let u = n.t / NUM_LIFE;
            // les critiques sautent aux yeux (x3 un instant puis x2), les autres restent discrets
            let sc: f32 = match n.kind {
                NumKind::Crit | NumKind::Boss if n.t < 0.06 => 3.0,
                NumKind::Crit | NumKind::Boss => 2.0,
                _ => 1.0,
            };
            let a = if u > 0.7 { 1.0 - (u - 0.7) / 0.3 } else { 1.0 };
            let col = match n.kind {
                NumKind::Crit => [1.0, 0.85, 0.2, a],
                NumKind::Dot => [1.0, 0.6, 0.25, a * 0.85],
                NumKind::Boss => [1.0, 0.55, 0.5, a],
                NumKind::Normal => [1.0, 1.0, 1.0, a],
            };
            let txt = n.value.to_string();
            let w = font.measure(&txt) as f32 * sc;
            let mut x = n.pos.x - w * 0.5;
            let y = n.pos.y - 7.0 * sc;
            for ch in txt.chars() {
                if let Some(g) = font.glyph(ch) {
                    let f = Frame { x: g.x, y: g.y, w: g.w, h: g.h, px: 0, py: 0 };
                    let gy = y + g.oy as f32 * sc;
                    // contour sombre puis chiffre
                    let shadow = Params::default().scale(Vec2::splat(sc)).color([0.1, 0.05, 0.1, a * 0.9]);
                    list.frame(&f, Vec2::new(x + sc, gy + sc), &shadow);
                    list.frame(&f, Vec2::new(x, gy), &Params::default().scale(Vec2::splat(sc)).color(col));
                    x += (g.w as f32 + font.spacing as f32 + 1.0) * sc;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// « Sans chiffres de degats » ne retire que les chiffres.
    #[test]
    fn no_numbers_hides_only_numbers() {
        let mut j = Juice::new();
        j.no_numbers = true;
        j.number(Vec2::ZERO, 5.0, NumKind::Normal);
        j.word(Vec2::ZERO, "Miss".into(), [1.0; 4]);
        assert_eq!((j.numbers.len(), j.words.len()), (0, 1));
    }
}
