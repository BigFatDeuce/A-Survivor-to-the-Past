//! Vibrations de la manette : gilrs sous Windows et Linux, l'actionneur du navigateur sur le web. Sans effet sous Android, sur les
//! consoles PortMaster et avec une manette qui ne vibre pas.
#[cfg(not(target_arch = "wasm32"))]
use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks};
use gilrs::{GamepadId, Gilrs};
use web_time::{Duration, Instant};

#[derive(Default)]
pub struct Rumble {
    /// Vibration en cours : la lacher l'arrete.
    #[cfg(not(target_arch = "wasm32"))]
    effect: Option<Effect>,
    /// Force et fin de la derniere.
    last: Option<(f32, Instant)>,
}

impl Rumble {
    /// Faux : une plus forte est en cours, elle passe avant.
    fn takes(&mut self, power: f32, secs: f32, now: Instant) -> bool {
        if self.last.is_some_and(|(p, end)| p > power && now < end) {
            return false;
        }
        self.last = Some((power, now + Duration::from_secs_f32(secs)));
        true
    }

    /// `power` : 0 a 1.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn play(&mut self, g: &mut Gilrs, pad: GamepadId, power: f32, secs: f32) {
        if !g.connected_gamepad(pad).is_some_and(|p| p.is_ff_supported()) || !self.takes(power, secs, Instant::now()) {
            return;
        }
        let ms = (secs * 1000.0) as u32;
        let hit = |kind| BaseEffect { kind, scheduling: Replay { play_for: Ticks::from_ms(ms), ..Default::default() }, ..Default::default() };
        let m = (power.clamp(0.0, 1.0) * u16::MAX as f32) as u16;
        let made = EffectBuilder::new()
            .add_effect(hit(BaseEffectType::Strong { magnitude: m }))
            .add_effect(hit(BaseEffectType::Weak { magnitude: m / 2 }))
            .repeat(Repeat::For(Ticks::from_ms(ms)))
            .gamepads(&[pad])
            .finish(g);
        match made.and_then(|e| e.play().map(|_| e)) {
            Ok(e) => self.effect = Some(e),
            Err(e) => log::debug!("vibration : {e}"),
        }
    }

    /// Navigateur : `Gamepad.vibrationActuator` (Chrome, Edge, Safari ; absent de Firefox) de la manette touchee en dernier.
    #[cfg(target_arch = "wasm32")]
    pub fn play(&mut self, _: &mut Gilrs, _: GamepadId, power: f32, secs: f32) {
        if self.takes(power, secs, Instant::now()) {
            let _ = web(power, secs);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn web(power: f32, secs: f32) -> Option<()> {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::js_sys::{Array, Function, Object, Promise, Reflect};
    let get = |o: &JsValue, k: &str| Reflect::get(o, &k.into()).ok().filter(|v| !v.is_undefined() && !v.is_null());
    let nav = get(web_sys::window()?.as_ref(), "navigator")?;
    let pads = get(&nav, "getGamepads")?.dyn_into::<Function>().ok()?.call0(&nav).ok()?;
    let when = |p: &JsValue| get(p, "timestamp").and_then(|t| t.as_f64()).unwrap_or(0.0);
    let pad = Array::from(&pads).iter().filter(|p| p.is_object()).max_by(|a, b| when(a).total_cmp(&when(b)))?;
    let act = get(&pad, "vibrationActuator")?;
    let o = Object::new();
    for (k, v) in [("duration", secs * 1000.0), ("strongMagnitude", power), ("weakMagnitude", power * 0.5)] {
        Reflect::set(&o, &k.into(), &JsValue::from_f64(v as f64)).ok()?;
    }
    let p = get(&act, "playEffect")?.dyn_into::<Function>().ok()?.call2(&act, &"dual-rumble".into(), &o).ok()?;
    // un refus (page cachee, manette sans moteur) ne doit pas remplir la console
    if let Ok(p) = p.dyn_into::<Promise>() {
        let quiet = wasm_bindgen::closure::Closure::once_into_js(|_: JsValue| {});
        let _ = get(&p, "catch")?.dyn_into::<Function>().ok()?.call1(&p, &quiet);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weak_one_never_cuts_a_strong_one() {
        let (mut r, t) = (Rumble::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert!(r.takes(1.0, 0.5, t));
        assert!(!r.takes(0.4, 0.2, at(100)), "la forte continue");
        assert!(r.takes(1.0, 0.5, at(200)), "aussi forte : elle repart");
        assert!(r.takes(0.4, 0.2, at(800)), "finie");
    }
}
