//! Text measuring and drawing, with an optional custom font.
//!
//! Pages are rendered into textures at [`SUPERSAMPLE`] times their size, so
//! text is rasterised at that higher resolution. Glyphs are rasterised at
//! `size * SUPERSAMPLE` and drawn scaled down by `1 / SUPERSAMPLE`, so the
//! layout still speaks in page pixels.

#![allow(
    clippy::cast_sign_loss,
    reason = "Glyph raster sizes are derived from positive, bounded layout font sizes before conversion to the rasterizer's unsigned size type."
)]

use macroquad::prelude::*;

/// How much finer than page pixels the page textures are rendered.
pub const SUPERSAMPLE: f32 = 2.5;

/// Font size and scale that rasterise `size` at `SUPERSAMPLE` resolution.
fn sharp(size: f32) -> (u16, f32) {
    #[allow(clippy::cast_possible_truncation, reason = "font sizes are small")]
    ((size * SUPERSAMPLE).round() as u16, 1.0 / SUPERSAMPLE)
}

/// Width in page pixels of `s` at `size`.
pub fn measure(s: &str, font: Option<&Font>, size: f32) -> f32 {
    let (font_size, font_scale) = sharp(size);
    measure_text(s, font, font_size, font_scale).width
}

/// Draws `s` with its baseline at `y`.
pub fn draw(s: &str, font: Option<&Font>, x: f32, y: f32, size: f32, color: Color) {
    let (font_size, font_scale) = sharp(size);
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font,
            font_size,
            font_scale,
            color,
            ..Default::default()
        },
    );
}

/// Draws `s` so that it ends at `right`.
pub fn draw_right(s: &str, font: Option<&Font>, right: f32, y: f32, size: f32, color: Color) {
    let w = measure(s, font, size);
    draw(s, font, right - w, y, size, color);
}

/// `s`, truncated with `...` so that it fits in `max` pixels.
pub fn fit(s: &str, font: Option<&Font>, size: f32, max: f32) -> String {
    if measure(s, font, size) <= max {
        return s.to_owned();
    }
    let mut kept: Vec<char> = s.chars().collect();
    while kept.pop().is_some() {
        let candidate: String = kept.iter().collect::<String>() + "...";
        if measure(&candidate, font, size) <= max {
            return candidate;
        }
    }
    String::new()
}

/// Greedy word-wrap of `s` into lines no wider than `max`.
pub fn wrap(s: &str, font: Option<&Font>, size: f32, max: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in s.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || measure(&candidate, font, size) <= max {
            current = candidate;
        } else {
            lines.push(std::mem::take(&mut current));
            word.clone_into(&mut current);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
