//! 1.6.1 : jauge de combo a l'ecran, sous les compteurs du coin droit (la regle : `sim::defs::ComboDef`). Verte et sage jusqu'au premier
//! gain, doree ensuite : elle s'echauffe jusqu'a la fin, puis eclate. Un coup recu la fait tomber en morceaux.
use crate::bignum::{self, Gem, Move};
use crate::hud::text;
use engine::app::Ctx;
use engine::draw::{Align, Color};
use engine::gfx::{Blend, DrawList, Space};
use engine::input::Device;
use engine::Vec2;
use sim::rng::Rng;
use sim::World;

const W: f32 = 84.0;
const H: f32 = 5.0;
/// Haut de la jauge.
const Y: f32 = 101.0;
/// Duree d'un gain affiche.
const GAIN: f32 = 1.8;
const MAX_BITS: usize = 140;

/// Couleur telle qu'on la voit : les rectangles se melangent en lumiere lineaire, `rgb` seul les palit.
pub const fn tone(r: u8, g: u8, b: u8) -> Color {
    const fn f(v: u8) -> f32 {
        let v = v as f32 / 255.0;
        v * v
    }
    [f(r), f(g), f(b), 1.0]
}

pub const PALE: Color = tone(240, 228, 190);
pub const GREEN: [Color; 2] = [tone(104, 156, 88), tone(150, 196, 130)];
pub const GOLD: [Color; 2] = [tone(204, 156, 68), tone(232, 196, 112)];
const EMBER: Color = tone(214, 112, 52);
const ASH: [Color; 2] = [tone(128, 122, 140), tone(92, 88, 106)];

/// Grain de lumiere (ou morceau de jauge) ; position depuis le coin haut gauche de la jauge.
struct Bit {
    pos: Vec2,
    vel: Vec2,
    fall: f32,
    t: f32,
    life: f32,
    size: f32,
    color: Color,
}

pub struct Combo {
    /// Multiplicateur du score (None : replay d'avant, pas de jauge).
    pub mult: Option<f32>,
    pub lite: bool,
    /// Note a jouer : sa hauteur.
    pub note: Option<f32>,
    /// Dernier gain : points, jauge pleine, temps ecoule.
    last: Option<(u64, bool, f32)>,
    lost: f32,
    bits: Vec<Bit>,
    /// Coup de fouet d'un ennemi vaincu (1 a 0).
    kick: f32,
    kills: u32,
    /// Remplissage affiche, et la derniere note jouee.
    fill: f32,
    step: u32,
    ember: f32,
    t: f32,
    rng: Rng,
}

impl Default for Combo {
    fn default() -> Combo {
        Combo {
            mult: None,
            lite: false,
            note: None,
            last: None,
            lost: 0.0,
            bits: Vec::new(),
            kick: 0.0,
            kills: 0,
            fill: 0.0,
            step: 0,
            ember: 0.0,
            t: 0.0,
            rng: Rng::new(161),
        }
    }
}

fn fade(c: Color, a: f32) -> Color {
    [c[0], c[1], c[2], c[3] * a]
}

impl Combo {
    /// Arrivee d'un saut dans un replay : rien ne vient de se passer.
    pub fn settle(&mut self, world: &World) {
        self.kills = world.player.kills;
        (self.last, self.lost) = (None, 0.0);
        self.bits.clear();
    }

    fn burst(&mut self, n: u32, at: Vec2, spread: Vec2, up: f32, colors: &[Color]) {
        let n = if self.lite { n.div_ceil(3) } else { n };
        for _ in 0..n {
            if self.bits.len() >= MAX_BITS {
                return;
            }
            let k = self.rng.below(colors.len() as u32) as usize;
            self.bits.push(Bit {
                pos: at,
                vel: Vec2::new(self.rng.range(-spread.x, spread.x), self.rng.range(-spread.y, spread.y) - up),
                fall: 160.0,
                t: 0.0,
                life: self.rng.range(0.35, 0.8),
                size: if self.rng.chance(0.6) { 2.0 } else { 1.0 },
                color: colors[k],
            });
        }
    }

    /// La jauge rapporte (1 : premier gain, 2 : pleine). Faux : pas de jauge dans cette partie.
    pub fn gain(&mut self, gain: u32) -> bool {
        let Some(m) = self.mult else { return false };
        let full = gain > 1;
        self.last = Some(((gain as f64 * crate::profile::COMBO_POINTS as f64 * m as f64).round() as u64, full, 0.0));
        if full {
            // toute la jauge eclate
            for k in 0..14 {
                self.burst(5, Vec2::new(W * (k as f32 + 0.5) / 14.0, 2.0), Vec2::new(85.0, 70.0), 35.0, &[GOLD[1], PALE, EMBER]);
            }
        } else {
            self.burst(18, Vec2::new(W * 0.5, 2.0), Vec2::new(60.0, 40.0), 25.0, &[GREEN[1], GOLD[1], PALE]);
        }
        true
    }

    /// Un coup recu : ce qui etait rempli tombe en morceaux.
    pub fn lose(&mut self) {
        if self.mult.is_none() {
            return;
        }
        self.lost = 1.0;
        let n = (self.fill * 14.0).ceil() as u32;
        for k in 0..n {
            self.burst(2, Vec2::new(W * (k as f32 + 0.5) / 14.0, 3.0), Vec2::new(18.0, 14.0), 6.0, &ASH);
        }
    }

    pub fn update(&mut self, dt: f32, world: &World) {
        self.t += dt;
        self.lost = (self.lost - dt * 1.4).max(0.0);
        self.kick = (self.kick - dt * 7.0).max(0.0);
        self.last = self.last.map(|(n, full, t)| (n, full, t + dt)).filter(|g| g.2 < GAIN);
        for b in &mut self.bits {
            b.t += dt;
            b.vel.y += b.fall * dt;
            b.pos += b.vel * dt;
        }
        self.bits.retain(|b| b.t < b.life);
        let (p, c) = (&world.player, &world.content.rules.combo);
        self.fill = (p.combo_t / c.full).clamp(0.0, 1.0);
        let new = p.kills.saturating_sub(self.kills);
        self.kills = p.kills;
        if self.mult.is_none() || !world.combo_open() || !p.alive {
            return;
        }
        // un ennemi vaincu : la pointe de la jauge crepite, bien plus apres le premier gain
        let tip = Vec2::new(W * self.fill, 2.0);
        let heat = self.heat(world);
        if new > 0 {
            if p.combo_half {
                self.kick = 1.0;
                self.burst(new.min(3) + 1 + (heat * 3.0) as u32, tip, Vec2::new(30.0 + 25.0 * heat, 22.0), 18.0 + 20.0 * heat, &[GOLD[1], PALE, EMBER]);
            } else {
                self.kick = self.kick.max(0.5);
                self.burst(1, tip, Vec2::new(16.0, 10.0), 14.0, &[GREEN[1], PALE]);
            }
        }
        // doree : des braises montent de toute la jauge, de plus en plus
        if p.combo_half && !self.lite {
            self.ember += dt * (12.0 + 60.0 * heat);
            while self.ember >= 1.0 {
                self.ember -= 1.0;
                if self.bits.len() < MAX_BITS {
                    let c = [GOLD[1], EMBER][self.rng.below(2) as usize];
                    let vel = Vec2::new(self.rng.range(-5.0, 5.0), self.rng.range(-26.0, -12.0));
                    self.bits.push(Bit { pos: Vec2::new(self.rng.range(0.0, tip.x), 0.0), vel, fall: 0.0, t: 0.0, life: self.rng.range(0.35, 0.7), size: if self.rng.chance(0.3 * heat) { 2.0 } else { 1.0 }, color: c });
                }
            }
        }
        // une note toutes les 2,5 s apres le premier gain, chaque seconde dans les cinq dernieres
        let s = p.combo_t;
        let step = if !p.combo_half { 0 } else if s >= c.full - 5.0 { 10 + (s - c.full + 5.0) as u32 } else { ((s - c.half).max(0.0) / 2.5) as u32 };
        if step > self.step {
            self.note = Some(0.8 + 0.6 * heat);
            self.kick = 1.0;
        }
        self.step = step;
    }

    /// Chaleur de la jauge : 0 au premier gain, 1 quand elle est pleine.
    fn heat(&self, world: &World) -> f32 {
        let (p, c) = (&world.player, &world.content.rules.combo);
        if p.combo_half { ((p.combo_t - c.half) / (c.full - c.half)).clamp(0.0, 1.0) } else { 0.0 }
    }

    pub fn draw(&self, list: &mut DrawList, ctx: &Ctx, world: &World, lang: &crate::lang::Lang) {
        if self.mult.is_none() || !world.combo_open() || !world.player.alive {
            return;
        }
        let (p, c, white) = (&world.player, &world.content.rules.combo, &ctx.atlas.white);
        let heat = self.heat(world);
        // tactile : a gauche des boutons Pause et Zoom
        let right = ctx.view.x - if ctx.input.last_device == Device::Touch { 46.0 } else { 8.0 };
        let lost = self.lost > 0.0;
        // elle fremit a l'approche de la fin
        let shiver = if self.lite || heat < 0.5 { 0.0 } else { (self.t * 47.0).sin() * (heat - 0.5) * 2.0 };
        let o = Vec2::new(right - W, Y + shiver).round();
        let boom = self.last.map_or(-1.0, |g| g.2);
        let gem = if lost { Gem::Stone } else if p.combo_half { Gem::Gold } else { Gem::Emerald };
        let s = if p.combo_half { "x2" } else { "x1" };
        let m = Move { boom, leap: 4.0, wave: if p.combo_half { 1.0 + heat } else { 0.0 }, shake: 0.6 * self.kick * heat, shine: if p.combo_half { 1.6 } else { 0.0 }, ..Move::STILL };
        bignum::draw(list, ctx, gem, s, Vec2::new(right - bignum::width(ctx, gem, s) * 0.5, 89.0), 1.0, m);
        let label = if lost { ASH[0] } else if p.combo_half { GOLD[1] } else { PALE };
        text(list, ctx.atlas.font("main"), lang.get("ui.parts_combo"), Vec2::new(right - W, 87.0), 1.0, label, Align::Left);
        // lueur autour de la jauge doree, plus vive a chaque ennemi vaincu
        if p.combo_half && !self.lite {
            list.set(Space::Ui, Blend::Add);
            for g in 1..4 {
                let g = g as f32;
                let a = (0.08 + 0.2 * heat) * (0.6 + 0.4 * self.kick) / g;
                list.rect(white, o - Vec2::splat(1.0 + g), Vec2::new(W, H) + Vec2::splat(2.0 + 2.0 * g), fade(EMBER, a));
            }
            list.set(Space::Ui, Blend::Alpha);
        }
        list.rect(white, o - Vec2::ONE, Vec2::new(W + 2.0, H + 2.0), fade(tone(20, 16, 26), 0.95));
        list.probe_block(o - Vec2::new(1.0, 2.0), Vec2::new(W + 2.0, H + 4.0), "jauge de combo");
        list.rect(white, o, Vec2::new(W, H), if lost { tone(96, 62, 68) } else { tone(56, 52, 68) });
        // elle palit quand elle redescend, faute d'ennemi vaincu
        let idle = p.kill_t > c.every_at(world.time);
        let a = if idle { 0.5 + 0.15 * (self.t * 9.0).sin() } else { 1.0 };
        let [low, top] = if p.combo_half { GOLD } else { GREEN };
        let fill = (W * self.fill).round();
        list.rect(white, o, Vec2::new(fill, H), fade(low, a));
        list.rect(white, o, Vec2::new(fill, 1.0), fade(top, a));
        // la pointe s'allume a chaque ennemi vaincu
        if fill >= 2.0 && !idle {
            list.rect(white, o + Vec2::new(fill - 2.0, 0.0), Vec2::new(2.0, H), fade(PALE, 0.25 + 0.65 * self.kick));
        }
        list.rect(white, o + Vec2::new((W * c.half / c.full).round(), -2.0), Vec2::new(1.0, H + 3.0), fade(PALE, 0.9));
        if let Some((_, true, t)) = self.last.filter(|g| g.2 < 0.5) {
            // pleine : un eclair, puis un cadre qui s'ouvre
            let q = 1.0 - t * 2.0;
            list.rect(white, o, Vec2::new(W, H), fade(PALE, q));
            if !self.lite {
                let g = (10.0 * (1.0 - q * q)).round();
                let (a, b) = (o - Vec2::splat(g), Vec2::new(W, H) + Vec2::splat(2.0 * g));
                for (at, size) in [
                    (a, Vec2::new(b.x, 1.0)),
                    (a + Vec2::new(0.0, b.y - 1.0), Vec2::new(b.x, 1.0)),
                    (a, Vec2::new(1.0, b.y)),
                    (a + Vec2::new(b.x - 1.0, 0.0), Vec2::new(1.0, b.y)),
                ] {
                    list.rect(white, at, size, fade(GOLD[1], 0.8 * q));
                }
            }
        }
        for b in &self.bits {
            list.rect(white, (o + b.pos).round(), Vec2::splat(b.size), fade(b.color, (1.0 - b.t / b.life).min(0.7) / 0.7));
        }
        if let Some((n, full, t)) = self.last {
            let s = format!("+{}", crate::scores::fmt_score(n));
            let gem = if full { Gem::Gold } else { Gem::Emerald };
            let mid = right - bignum::width(ctx, gem, s.trim_start_matches('+')) * 0.5;
            let alpha = ((GAIN - t) / 0.4).clamp(0.0, 1.0);
            let m = Move { t, alpha, boom: if full { t - 0.35 } else { -1.0 }, leap: 3.0, ..Move::STILL };
            bignum::draw(list, ctx, gem, &s, Vec2::new(mid, 120.0), 1.0, m);
        }
    }
}
