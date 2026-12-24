//! Labo a l'ecran (feature `banc`) : le jeu joue le banc d'essai avec ses vraies images, et montre par-dessus ce que la simulation
//! vient de tester : ses formes a elle (`sim::probe`), pas une copie.
use super::*;
use crate::lab::bench::{inside, Bench, Setup, Who, CELL, SIDE};
use crate::lab::live::{self, Cmd, Live, View};
use engine::draw::Align;
use sim::probe::Touch;

/// Cercles de distance (px) ; une couleur par arme portee (valeurs lineaires).
const RINGS: [f32; 5] = [50.0, 100.0, 150.0, 200.0, 250.0];
const HUES: [[f32; 3]; 6] = [[1.0, 0.16, 0.03], [0.05, 0.35, 1.0], [0.1, 0.8, 0.1], [0.95, 0.65, 0.02], [0.7, 0.1, 0.9], [0.02, 0.8, 0.75]];

impl Game {
    /// Charge une panoplie : meme graine, donc la meme scene d'un reglage a l'autre.
    pub(super) fn bench_load(&mut self, ctx: &mut Ctx, setup: Setup, view: View) -> Live {
        let (w, b) = Bench::new(&self.content, &self.shot_hit, &setup, true);
        self.world = w;
        // pluie et eclairs : decor seulement, ils genent la lecture
        self.world.map.weather = Default::default();
        (self.opts.map, self.opts.play) = (self.world.map_id.clone(), true);
        self.step_vis(ctx);
        self.juice = Juice::new();
        self.state = State::Playing;
        self.cam = None;
        self.cucco.clear();
        self.run_kills = vec![0; self.content.enemies.len()];
        Live::new(setup, b, view)
    }

    pub(super) fn bench_frame(&mut self, ctx: &mut Ctx, dt: f32) {
        let Some(mut l) = self.live.take() else { return };
        let mut steps = 0;
        for c in live::inbox() {
            match c {
                Cmd::Setup(s) => l = self.bench_load(ctx, *s, l.view.clone()),
                Cmd::View(v) => l.view = v,
                Cmd::Step(n) => steps += n,
            }
        }
        if ctx.audio.volumes.master != l.view.sound || ctx.audio.volumes.music != 0.0 {
            (ctx.audio.volumes.master, ctx.audio.volumes.music) = (l.view.sound, 0.0);
            ctx.audio.apply_volumes();
        }
        ctx.time_scale = if l.view.paused { 0.0 } else { l.view.speed.clamp(0.05, 4.0) };
        self.juice.no_numbers = !l.view.numbers;
        // comme en jeu : une case du sol fait un nombre entier de pixels de l'ecran
        let tile = 16.0 * ctx.scale as f32;
        self.view_zoom = (l.view.zoom.clamp(0.25, 4.0) * tile).round() / tile;
        self.zoom = self.view_zoom;
        self.live = Some(l);
        for _ in 0..steps.min(600) {
            self.bench_step(ctx);
        }
        let game_dt = dt * ctx.time_scale + steps as f32 * DT;
        // ni secousse ni arret sur image : seulement ce qui se mesure
        (self.juice.trauma, self.juice.hitstop, self.juice.flash.1) = (0.0, 0.0, 0.0);
        self.juice.update(game_dt, game_dt);
        self.hud.update(game_dt, &self.world);
        self.update_cucco(game_dt);
        if self.live_out <= ctx.real_time {
            self.live_out = ctx.real_time + 0.1;
            live::publish(self.live.as_ref().expect("banc").state(&self.world));
        }
    }

    pub(super) fn bench_step(&mut self, ctx: &mut Ctx) {
        let Some(mut l) = self.live.take() else { return };
        let input = (l.setup.who == Who::Me).then(|| self.read_input(ctx));
        let events = l.bench.tick(&mut self.world, input);
        l.note(self.world.ticks, &events);
        self.world.events = events;
        self.on_events(ctx);
        self.live = Some(l);
    }

    /// Images exactement au pas joue quand les zones se voient : le jeu, lui, glisse d'un pas a l'autre.
    pub(super) fn bench_alpha(&self, alpha: f32) -> f32 {
        if self.live.as_ref().is_some_and(|l| l.view.zones || l.view.bodies || l.view.paused) { 1.0 } else { alpha }
    }

    /// Sous les personnages : terrain couvert et distances.
    pub(super) fn draw_bench_under(&self, list: &mut DrawList, white: &assetkit::meta::Frame, pp: Vec2) {
        let Some(l) = &self.live else { return };
        if let (true, Some(f)) = (l.view.area, &l.bench.field) {
            // quatre paliers : plus c'est clair, plus l'arme y passe
            let step = f.steps();
            let o = pp - Vec2::splat(SIDE as f32 * CELL * 0.5);
            for (y, row) in f.cells.chunks(SIDE).enumerate() {
                let mut x = 0;
                while x < SIDE {
                    let k = step(row[x]);
                    let end = (x..SIDE).find(|&j| step(row[j]) != k).unwrap_or(SIDE);
                    if k > 0 {
                        let u = k as f32 / 4.0;
                        let c = [0.2 + 0.8 * u, 0.03 + 0.42 * u * u, 0.01 + 0.09 * u * u, 0.4 + 0.25 * u];
                        list.rect(white, o + Vec2::new(x as f32, y as f32) * CELL, Vec2::new((end - x) as f32 * CELL, CELL), c);
                    }
                    x = end;
                }
            }
        }
        if l.view.rings {
            for r in RINGS {
                let n = (r * 0.42) as usize;
                for j in 0..n {
                    let q = pp + Vec2::from_angle(j as f32 / n as f32 * TAU) * r;
                    list.rect(white, q.round(), Vec2::new(2.0, 1.0), [1.0, 1.0, 1.0, 0.5]);
                }
            }
        }
    }

    /// Par-dessus : les formes testees, le corps de chaque ennemi, et ceux qui viennent d'etre touches.
    pub(super) fn draw_bench_over(&self, ctx: &Ctx, list: &mut DrawList, white: &assetkit::meta::Frame, pp: Vec2) {
        let Some(l) = &self.live else { return };
        let w = &self.world;
        let now = w.ticks;
        if l.view.rings {
            for r in RINGS {
                list.text_shadow(ctx.atlas.font("main"), &format!("{r}"), (pp + Vec2::new(0.0, -r - 7.0)).round(), [1.0, 1.0, 1.0, 0.95], Align::Center);
            }
        }
        if l.view.zones {
            for &(s, t) in &l.shapes {
                let k = w.weapons.iter().position(|q| q.id == s.weapon).unwrap_or(0);
                let [r, g, b] = HUES[k % HUES.len()];
                let a = Live::fresh(&s, now.saturating_sub(t));
                let fill = if s.touch == Touch::Burn { 0.2 } else { 0.3 };
                shape(list, white, &s, [r, g, b, fill * a], [r, g, b, 0.95 * a.sqrt()]);
            }
        }
        if l.view.bodies {
            let h = &w.horde;
            for i in 0..h.len() {
                if h.z[i] >= 0.0 {
                    ring(list, white, h.pos[i], h.radius[i], [1.0, 1.0, 1.0, 0.55]);
                }
            }
            for &(at, t) in &l.hits {
                ring(list, white, at, 8.0, [1.0, 0.85, 0.05, 1.0 - now.saturating_sub(t) as f32 / 20.0]);
            }
        }
    }
}

/// Contour d'un cercle, un pixel d'epaisseur.
fn ring(list: &mut DrawList, white: &assetkit::meta::Frame, c: Vec2, r: f32, col: [f32; 4]) {
    let n = ((r * TAU) as usize).clamp(12, 240);
    for k in 0..n {
        list.rect(white, (c + Vec2::from_angle(k as f32 / n as f32 * TAU) * r).round(), Vec2::ONE, col);
    }
}

/// Forme pleine et son contour, ligne par ligne : un pixel est dedans exactement quand la simulation le dirait.
fn shape(list: &mut DrawList, white: &assetkit::meta::Frame, s: &sim::probe::Shape, fill: [f32; 4], edge: [f32; 4]) {
    let (x0, y0) = ((s.at.x - s.r).floor() as i32, (s.at.y - s.r).floor() as i32);
    let n = (s.r * 2.0).ceil() as i32 + 1;
    let on = |x: i32, y: i32| inside(s, Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
    for y in y0..=y0 + n {
        let mut x = x0;
        while x <= x0 + n {
            if !on(x, y) {
                x += 1;
                continue;
            }
            let from = x;
            while x <= x0 + n && on(x, y) {
                x += 1;
            }
            list.rect(white, Vec2::new(from as f32, y as f32), Vec2::new((x - from) as f32, 1.0), fill);
            // bord : les pixels de cette ligne dont le voisin du dessus ou du dessous est dehors, et les deux bouts
            let mut k = from;
            while k < x {
                let rim = |k: i32| k == from || k == x - 1 || !on(k, y - 1) || !on(k, y + 1);
                if !rim(k) {
                    k += 1;
                    continue;
                }
                let a = k;
                while k < x && rim(k) {
                    k += 1;
                }
                list.rect(white, Vec2::new(a as f32, y as f32), Vec2::new((k - a) as f32, 1.0), edge);
            }
        }
    }
}
