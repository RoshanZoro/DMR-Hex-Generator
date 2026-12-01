use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Context, Id};

static ENABLED: AtomicBool = AtomicBool::new(true);

/// Follows the OS "show animations" setting.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, Default)]
struct State {
    x: f32,
    v: f32,
    t: f64,
    live: bool,
}

/// Damped spring in the style of SwiftUI's `spring(response:dampingFraction:)`.
pub fn spring(ctx: &Context, id: Id, target: f32, response: f32, damping: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let mut s = ctx.data_mut(|d| *d.get_temp_mut_or_default::<State>(id));
    if !s.live || !enabled() {
        s = State { x: target, v: 0.0, t: now, live: true };
    } else {
        let omega = std::f32::consts::TAU / response.max(0.01);
        let (k, c) = (omega * omega, 2.0 * damping * omega);
        let mut dt = ((now - s.t) as f32).min(0.1);
        while dt > 0.0 {
            let h = dt.min(1.0 / 240.0);
            s.v += (-k * (s.x - target) - c * s.v) * h;
            s.x += s.v * h;
            dt -= h;
        }
        s.t = now;
        if (s.x - target).abs() < 0.0005 && s.v.abs() < 0.005 {
            s.x = target;
            s.v = 0.0;
        } else {
            ctx.request_repaint();
        }
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
    s.x
}

/// Seconds since `key` last changed for this id; tracks the value itself.
pub fn since_change(ctx: &Context, id: Id, key: u64) -> f32 {
    let now = ctx.input(|i| i.time);
    let (prev, at) = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with::<(u64, f64)>(id, || (key, f64::NEG_INFINITY)));
    if prev != key {
        ctx.data_mut(|d| d.insert_temp(id, (key, now)));
        ctx.request_repaint();
        return 0.0;
    }
    let dt = (now - at) as f32;
    if dt < 1.0 {
        ctx.request_repaint();
    }
    if enabled() { dt } else { f32::INFINITY }
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn progress(elapsed: f32, duration: f32) -> f32 {
    if enabled() { ease_out_cubic(elapsed / duration) } else { 1.0 }
}

pub fn hash(v: impl std::hash::Hash) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(v)
}
