//! Entry rows: date, title and model tag, with hover and fade-in, drawn in ink.
//!
//! [`draw`] paints the rows, with `mouse` (in book pixels) lighting up the one
//! under it. [`hit`] reports which row was clicked.

#![allow(
    clippy::cast_precision_loss,
    reason = "Row indices are bounded by the visible page and converted to pixel offsets."
)]

use macroquad::prelude::*;

use super::text;
use crate::model::entry::Entry;
use crate::ui::sketch;
use crate::ui::theme::{FAINT, HOVER, INK, MARGIN_X, RULE_BLUE, faded};
use crate::util::anim;

/// Clear space between the red margin line and the row content.
const CONTENT_GAP: f32 = 14.0;
/// Row content starts to the right of the red margin line.
const PAD: f32 = MARGIN_X + CONTENT_GAP;
const DATE_W: f32 = 104.0;
/// How far a hovered row slides to the right.
const SLIDE: f32 = 4.0;
/// The model tag is hidden on narrow pages.
const TAG_MIN_W: f32 = 560.0;

/// Rectangle of row `i` in a list that starts at `rect.y`.
fn row_rect(rect: Rect, row_h: f32, i: usize) -> Rect {
    Rect::new(rect.x, rect.y + i as f32 * row_h, rect.w, row_h)
}

/// Paints `entries` top to bottom, starting at `rect.y`, each `row_h` tall.
/// `elapsed` is the time since the rows began to fade in.
pub fn draw(
    font: Option<&Font>,
    rect: Rect,
    row_h: f32,
    entries: &[Entry],
    elapsed: f64,
    mouse: Vec2,
) {
    let last = entries.len().saturating_sub(1);
    for (i, entry) in entries.iter().enumerate() {
        let fade = anim::fade_in(elapsed, i);
        draw_row(
            font,
            row_rect(rect, row_h, i),
            entry,
            fade,
            mouse,
            i == last,
        );
    }
}

/// The row under the pointer, if any. Mouse is in book pixels.
pub fn row_at(rect: Rect, row_h: f32, count: usize, mouse: Vec2) -> Option<usize> {
    (0..count).find(|&i| row_rect(rect, row_h, i).contains(mouse))
}

fn draw_row(font: Option<&Font>, row: Rect, entry: &Entry, fade: f32, mouse: Vec2, last: bool) {
    let hovered = row.contains(mouse);
    let x = row.x + if hovered { SLIDE } else { 0.0 };
    // Rows rise 6px into place while fading in.
    let y = row.y + 6.0 * (1.0 - fade);
    if hovered {
        draw_rectangle(x, y + 3.0, row.w, row.h - 6.0, faded(HOVER, fade));
    }

    let base = y + row.h / 2.0 + 6.0;
    let tag = (!entry.tag.is_empty() && row.w > TAG_MIN_W).then(|| entry.tag.to_uppercase());
    let tag_w = tag
        .as_deref()
        .map_or(0.0, |t| text::measure(t, font, 10.0) + PAD);
    let title_max = (row.w - PAD * 2.0 - DATE_W - tag_w).max(80.0);
    let title = text::fit(&entry.title, font, 20.0, title_max);
    let title_x = x + PAD + DATE_W;

    text::draw(&entry.date, font, x + PAD, base, 13.0, faded(FAINT, fade));
    text::draw(&title, font, title_x, base, 20.0, faded(INK, fade));
    if hovered {
        // Hand-drawn underline, seeded by the row position so it stays put.
        let underline = text::measure(&title, font, 20.0);
        sketch::line(
            vec2(title_x, base + 5.0),
            vec2(title_x + underline, base + 5.0),
            faded(INK, fade),
            row.y.to_bits(),
        );
    }
    if let Some(tag) = &tag {
        text::draw_right(tag, font, x + row.w - PAD, base, 10.0, faded(FAINT, fade));
    }
    if !last {
        let y = row.y + row.h - 1.0;
        sketch::line(
            vec2(row.x, y),
            vec2(row.x + row.w, y),
            faded(RULE_BLUE, fade),
            row.y.to_bits(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(PAD > MARGIN_X);

    #[test]
    fn row_content_starts_after_the_red_margin_and_padding_gap() {
        assert_eq!(PAD - MARGIN_X, CONTENT_GAP);
    }
}
