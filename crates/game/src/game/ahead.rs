//! 1.5.3 : sauts immediats dans un replay. Pendant qu'on regarde, la meme partie se joue en avance, sans image ni son,
//! quelques millisecondes par image, et laisse un point de reprise toutes les `KEY_EVERY` pas. Un saut repart du point le
//! plus proche et ne rejoue que les quelques secondes qui manquent. Pas encore calcule jusque-la : l'image reste, le
//! calcul prend tout le temps de l'image.
use super::*;
use std::time::Duration;
use web_time::Instant;

/// Pas entre deux points de reprise (5 s de partie).
const KEY_EVERY: u64 = 300;
/// Calcul par image : pendant qu'on regarde, et quand un saut l'attend.
const SHARE: Duration = Duration::from_millis(3);
const HURRY: Duration = Duration::from_millis(28);

/// Tout ce qui appartient a la partie en cours : echange d'un bloc entre celle qu'on regarde et celle calculee en avance.
/// Un nouveau champ de `Game` que la partie change va ici (et dans `Key` s'il compte au-dela de l'image).
macro_rules! run_state {
    ($($f:ident: $t:ty),* $(,)?) => {
        pub(super) struct RunState { $($f: $t,)* scene: engine::audio::Scene }

        impl Game {
            fn swap_run(&mut self, ctx: &mut Ctx, o: &mut RunState) {
                $(std::mem::swap(&mut self.$f, &mut o.$f);)*
                std::mem::swap(&mut ctx.audio.scene, &mut o.scene);
            }
        }
    };
}

run_state! {
    world: World,
    state: State,
    watch: Option<replay::Player>,
    profile: Profile,
    juice: Juice,
    hud: Hud,
    director: Director,
    run_relics: Vec<String>,
    run_new_weapons: Vec<u16>,
    run_kills: Vec<u32>,
    run_bosses: u32,
    run_elites: u32,
    run_chests: u32,
    run_marks: Vec<f32>,
    run_bank_mult: f32,
    run_rng: Rng,
    witch_offer: Vec<crate::witch::Potion>,
    merchant_offer: Vec<u16>,
    witch_visits: u64,
    fortune_played: [u32; 2],
    fallback: Option<Offer>,
    boss_music: bool,
    ending_run: bool,
    npc_met: Option<sim::npc::NpcKind>,
    drink: Option<(usize, f64)>,
    reward_fx: Option<(Vec2, f32, u64)>,
    revive_fx: Option<(f32, bool, String)>,
    hammer_fx: Option<(Vec2, f32, f32)>,
    land_squash: f32,
    mass_fx_cd: f32,
    rupee_chain: u32,
    rupee_chain_t: f32,
    pending_unlocks: Vec<menus::Unlock>,
}

/// Point de reprise : la partie entre deux pas, sans menu ouvert ni animation en attente.
struct Key {
    world: World,
    watch: replay::Player,
    run_relics: Vec<String>,
    run_new_weapons: Vec<u16>,
    run_kills: Vec<u32>,
    counts: [u32; 3],
    run_marks: Vec<f32>,
    run_bank_mult: f32,
    run_rng: Rng,
    witch_offer: Vec<crate::witch::Potion>,
    merchant_offer: Vec<u16>,
    witch_visits: u64,
    fortune_played: [u32; 2],
    fallback: Option<Offer>,
    boss_music: bool,
    ending_run: bool,
    scene: engine::audio::Scene,
}

pub(super) struct Ahead {
    run: RunState,
    keys: Vec<Key>,
    done: bool,
    /// Profil (copie du spectateur) au depart de la partie.
    profile: Profile,
}

impl Game {
    fn key(&self, ctx: &Ctx) -> Option<Key> {
        let calm = matches!(self.state, State::Playing) && self.reward_fx.is_none() && self.npc_met.is_none();
        let watch = self.watch.clone().filter(|_| calm)?;
        Some(Key {
            world: self.world.clone(),
            watch,
            run_relics: self.run_relics.clone(),
            run_new_weapons: self.run_new_weapons.clone(),
            run_kills: self.run_kills.clone(),
            counts: [self.run_bosses, self.run_elites, self.run_chests],
            run_marks: self.run_marks.clone(),
            run_bank_mult: self.run_bank_mult,
            run_rng: self.run_rng.clone(),
            witch_offer: self.witch_offer.clone(),
            merchant_offer: self.merchant_offer.clone(),
            witch_visits: self.witch_visits,
            fortune_played: self.fortune_played,
            fallback: self.fallback,
            boss_music: self.boss_music,
            ending_run: self.ending_run,
            scene: ctx.audio.scene.clone(),
        })
    }

    fn run_of(&self, ctx: &Ctx, k: &Key, profile: &Profile) -> RunState {
        let mut hud = Hud::new();
        hud.relics = self.relic_icons(&ctx.atlas);
        hud.settle(&k.world);
        let [run_bosses, run_elites, run_chests] = k.counts;
        RunState {
            world: k.world.clone(),
            state: State::Playing,
            watch: Some(k.watch.clone()),
            profile: profile.clone(),
            juice: Juice::new(),
            hud,
            director: Director::new(),
            run_relics: k.run_relics.clone(),
            run_new_weapons: k.run_new_weapons.clone(),
            run_kills: k.run_kills.clone(),
            run_bosses,
            run_elites,
            run_chests,
            run_marks: k.run_marks.clone(),
            run_bank_mult: k.run_bank_mult,
            run_rng: k.run_rng.clone(),
            witch_offer: k.witch_offer.clone(),
            merchant_offer: k.merchant_offer.clone(),
            witch_visits: k.witch_visits,
            fortune_played: k.fortune_played,
            fallback: k.fallback,
            boss_music: k.boss_music,
            ending_run: k.ending_run,
            npc_met: None,
            drink: None,
            reward_fx: None,
            revive_fx: None,
            hammer_fx: None,
            land_squash: 0.0,
            mass_fx_cd: 0.0,
            rupee_chain: 0,
            rupee_chain_t: 0.0,
            pending_unlocks: Vec::new(),
            scene: k.scene.clone(),
        }
    }

    /// Replay lance (premier pas pas encore joue). `--verify` ne saute jamais : rien a preparer.
    pub(super) fn ahead_start(&mut self, ctx: &Ctx) {
        self.ahead = None;
        if self.opts.verify {
            return;
        }
        let Some(k) = self.key(ctx) else { return };
        let run = self.run_of(ctx, &k, &self.profile);
        self.ahead = Some(Box::new(Ahead { run, keys: vec![k], done: false, profile: self.profile.clone() }));
    }

    /// Joue la partie jusqu'au pas `until` ou jusqu'au bout du temps donne, menus compris, en laissant des points de
    /// reprise dans `keys`. Faux : le temps a manque.
    fn race(&mut self, ctx: &mut Ctx, until: u64, time: Option<Duration>, mut keys: Option<&mut Vec<Key>>) -> bool {
        (self.racing, ctx.audio.hush) = (true, true);
        let t0 = Instant::now();
        let (mut n, mut stuck) = (0u32, 0);
        let reached = loop {
            if self.watch.as_ref().is_none_or(|w| w.tick >= until || w.ended) {
                break true;
            }
            if n.is_multiple_of(8) && time.is_some_and(|d| t0.elapsed() >= d) {
                break false;
            }
            n += 1;
            match self.state {
                State::Playing | State::Dying(_) => {
                    stuck = 0;
                    if !self.step(ctx) {
                        break true;
                    }
                    self.revive_fx = None;
                    if self.reward_fx.is_some_and(|f| self.world.ticks >= f.2) {
                        self.reward_fx = None;
                    }
                    if n.is_multiple_of(64) {
                        self.juice.clear();
                        self.hud.toasts.clear();
                    }
                    if let Some(keys) = keys.as_mut() {
                        let at = keys.last().map_or(0, |k| k.watch.tick) + KEY_EVERY;
                        if self.watch.as_ref().is_some_and(|w| w.tick >= at) {
                            keys.extend(self.key(ctx));
                        }
                    }
                }
                // choix et scenes au milieu de la partie : finis dans l'image, l'affichage seul attendait
                State::LevelUp { .. } | State::Reward { .. } | State::Chest { .. } | State::EvoChoice { .. } | State::Witch { .. } | State::Morshu { .. } | State::Fortune { .. } | State::Merchant { .. } | State::GanonDeath { .. } if stuck < 1000 => {
                    stuck += 1;
                    self.menu_state(ctx, &NavIn::default(), false, SEEK_DT);
                }
                _ => break true,
            }
        };
        self.juice.clear();
        self.hud.toasts.clear();
        (self.racing, ctx.audio.hush) = (false, false);
        reached
    }

    /// Chaque image d'un replay : un peu d'avance, ou le saut demande.
    pub(super) fn replay_ahead(&mut self, ctx: &mut Ctx) {
        let Some(seek) = self.watch.as_ref().map(|w| w.seek) else { return };
        let Some(mut a) = self.ahead.take() else {
            if let Some(w) = self.watch.as_mut() {
                w.seek = None;
            }
            return;
        };
        let at = |a: &Ahead| a.run.watch.as_ref().map_or(0, |w| w.tick);
        if !a.done && seek.is_none_or(|t| at(&a) < t) {
            self.swap_run(ctx, &mut a.run);
            let end = self.race(ctx, seek.unwrap_or(u64::MAX), Some(if seek.is_some() { HURRY } else { SHARE }), Some(&mut a.keys));
            self.swap_run(ctx, &mut a.run);
            a.done = end && (seek.is_none() || a.run.watch.as_ref().is_none_or(|w| w.ended) || seek.is_some_and(|t| at(&a) < t));
        }
        let ready = if a.done { u64::MAX } else { at(&a) };
        if let Some(t) = seek.filter(|&t| t <= ready) {
            self.land(ctx, &a, t);
        }
        if let Some(w) = self.watch.as_mut() {
            w.ready = ready;
        }
        self.ahead = Some(a);
    }

    /// Arrivee d'un saut : le point de reprise juste avant `target`, puis les pas qui manquent.
    fn land(&mut self, ctx: &mut Ctx, a: &Ahead, target: u64) {
        let Some(w) = self.watch.as_ref() else { return };
        let t0 = Instant::now();
        let (tick, speed, paused) = (w.tick, w.speed, w.paused && !w.ended);
        let best = a.keys.partition_point(|k| k.watch.tick <= target).checked_sub(1).map(|k| &a.keys[k]);
        if let Some(k) = best.filter(|k| target < tick || k.watch.tick > tick) {
            let mut run = self.run_of(ctx, k, &a.profile);
            self.swap_run(ctx, &mut run);
        }
        self.race(ctx, target, None, None);
        if let Some(w) = self.watch.as_mut() {
            (w.speed, w.seek) = (speed, None);
            w.paused = paused || w.ended;
        }
        self.hud.settle(&self.world);
        (self.cam, self.guest_veil) = (None, 0.0);
        if !self.world.map.rush.is_empty() {
            self.step_vis(ctx);
        }
        let root = ctx.root.clone();
        ctx.audio.sync(&root);
        ctx.audio.duck_music(if self.state.frozen() { 0.45 } else { 1.0 }, 0.2);
        log::info!("replay : saut du pas {tick} au pas {target} : {:.1} ms, {} points de reprise", t0.elapsed().as_secs_f32() * 1000.0, a.keys.len());
    }
}
