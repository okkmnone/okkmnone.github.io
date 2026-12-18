//! Page navigation in the right page's foot: numbered page selectors only.
//!
//! Paint draws the numbered selectors. Hit reports a click on a number.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "The selector count is bounded by the article index; integer page indices are converted to pixel positions and deterministic sketch seeds."
)]

use macroquad::prelude::*;

use super::text;
use crate::ui::sketch;
use crate::ui::theme::{INK, PAPER, faded};

const DOT_R: f32 = 13.0;
const DOT_GAP: f32 = 10.0;
const SIZE: f32 = 13.0;

/// Centres of the numbered page selectors.
fn dots(bar: Rect, count: usize) -> impl Iterator<Item = Vec2> {
    let mid = bar.y + bar.h / 2.0;
    let dots_w = count as f32 * DOT_R * 2.0 + count.saturating_sub(1) as f32 * DOT_GAP;
    let mut cx = bar.x + (bar.w - dots_w) / 2.0 + DOT_R;
    let mut remaining = count;
    std::iter::from_fn(move || {
        if remaining == 0 {
            return None;
        }
        remaining -= 1;
        let centre = vec2(cx, mid);
        cx += DOT_R * 2.0 + DOT_GAP;
        Some(centre)
    })
}

/// Draws only the numbered page selectors for the current page.
pub fn paint(bar: Rect, current: usize, count: usize, font: Option<&Font>, mouse: Vec2) {
    let mid = bar.y + bar.h / 2.0;
    for (page, centre) in dots(bar, count).enumerate() {
        let active = page == current;
        let hot = centre.distance(mouse) <= DOT_R;
        if active {
            draw_circle(centre.x, mid, DOT_R, INK);
        } else {
            draw_circle(
                centre.x,
                mid,
                DOT_R,
                faded(INK, if hot { 0.12 } else { 0.0 }),
            );
            sketch::circle(centre.x, mid, DOT_R, faded(INK, 0.45), page as u32 + 40);
        }
        let label = (page + 1).to_string();
        let label_w = text::measure(&label, font, SIZE);
        let colour = if active { PAPER } else { INK };
        text::draw(
            &label,
            font,
            centre.x - label_w / 2.0,
            mid + 5.0,
            SIZE,
            colour,
        );
    }
}

/// The numbered page under the pointer, if any. Mouse is in book pixels.
pub fn page_at(bar: Rect, current: usize, count: usize, mouse: Vec2) -> Option<usize> {
    dots(bar, count)
        .position(|centre| centre.distance(mouse) <= DOT_R)
        .filter(|&page| page != current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numbered_selectors_change_pages() {
        let bar = Rect::new(0.0, 0.0, 300.0, 40.0);
        let centres: Vec<_> = dots(bar, 3).collect();
        assert_eq!(page_at(bar, 0, 3, centres[1]), Some(1));
        assert_eq!(page_at(bar, 0, 3, vec2(10.0, 20.0)), None);
        assert_eq!(page_at(bar, 0, 3, centres[0]), None);
    }
}
