//! Hand-inked strokes: lines, rectangles and circles with a small, repeatable
//! wobble. The wobble comes from a seeded hash, so a shape looks the same
//! every frame instead of shimmering.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "The sketch tessellation clamps segment counts to 2..=200 and uses bounded integer hashes and indices for floating-point drawing coordinates."
)]

use std::f32::consts::TAU;

use macroquad::prelude::*;

/// Stroke width of one ink line, in pixels.
const INK_W: f32 = 1.2;
/// Maximum sideways drift of a stroke, in pixels.
const DRIFT: f32 = 0.9;

/// Stable pseudo-random value in `-1.0..=1.0` for `seed`.
fn jitter(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 32_768.0 - 1.0
}

/// An ink line from `a` to `b`. Its ends drift less than its middle, like a pen
/// that settles at the start and finish.
pub fn line(a: Vec2, b: Vec2, color: Color, seed: u32) {
    let d = b - a;
    let len = d.length();
    if len < 1.0 {
        return;
    }
    let steps = ((len / 24.0) as u32).clamp(2, 200);
    let normal = vec2(-d.y, d.x) / len;
    let point = |i: u32| {
        let t = i as f32 / steps as f32;
        let edge = if i == 0 || i == steps { 0.5 } else { 1.0 };
        a.lerp(b, t) + normal * jitter(seed.wrapping_add(i)) * DRIFT * edge
    };
    let mut prev = point(0);
    for i in 1..=steps {
        let next = point(i);
        draw_line(prev.x, prev.y, next.x, next.y, INK_W, color);
        prev = next;
    }
}

/// A hand-drawn rectangle outline. Each side is drawn separately and overshoots
/// its corners a little, as a quick sketch does.
pub fn rect(r: Rect, color: Color, seed: u32) {
    const OVERSHOOT: f32 = 2.5;
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    line(
        vec2(x0 - OVERSHOOT, y0),
        vec2(x1 + OVERSHOOT, y0),
        color,
        seed,
    );
    line(
        vec2(x1, y0 - OVERSHOOT),
        vec2(x1, y1 + OVERSHOOT),
        color,
        seed.wrapping_add(1000),
    );
    line(
        vec2(x1 + OVERSHOOT, y1),
        vec2(x0 - OVERSHOOT, y1),
        color,
        seed.wrapping_add(2000),
    );
    line(
        vec2(x0, y1 + OVERSHOOT),
        vec2(x0, y0 - OVERSHOOT),
        color,
        seed.wrapping_add(3000),
    );
}

/// A hand-drawn circle outline with a slightly uneven radius.
pub fn circle(cx: f32, cy: f32, radius: f32, color: Color, seed: u32) {
    const STEPS: u32 = 28;
    let point = |i: u32| {
        let angle = i as f32 / STEPS as f32 * TAU;
        let r = radius + jitter(seed.wrapping_add(i)) * 0.8;
        vec2(cx + r * angle.cos(), cy + r * angle.sin())
    };
    let mut prev = point(0);
    for i in 1..=STEPS {
        let next = point(i);
        draw_line(prev.x, prev.y, next.x, next.y, INK_W, color);
        prev = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_stays_in_range_and_is_stable() {
        for seed in 0..1000 {
            let v = jitter(seed);
            assert!((-1.0..=1.0).contains(&v));
            assert!((v - jitter(seed)).abs() < f32::EPSILON);
        }
    }
}
