//! Geometry of the open book: two facing pages, the cover around them, and the
//! navigation in the right page's foot. Sized for a canvas of at least 1280x720.

#![allow(
    clippy::cast_precision_loss,
    reason = "Page counts are bounded by the fixed layout and converted to floating-point pixel geometry."
)]

use macroquad::prelude::Rect;

use crate::model::paging::PER_PAGE;

/// Space above the right page's entries (page number line).
pub const RIGHT_TOP_H: f32 = 48.0;
/// Foot of the right page, which holds the navigation.
pub const FOOTER_H: f32 = 52.0;

/// Room kept between the last entry and the counter rule.
const COUNTER_GAP: f32 = 40.0;
/// Smallest entry row height at which titles still read clearly.
const ROW_MIN: f32 = 32.0;
/// Rows never grow taller than this, even when there is spare room.
const ROW_MAX: f32 = 60.0;

const PAGE_MARGIN_Y: f32 = 24.0;
const SIDE_MARGIN: f32 = 48.0;
/// Width of the leather cover visible around the pages.
const COVER_PAD: f32 = 14.0;
const MAX_PAGE_W: f32 = 560.0;
const MIN_PAGE_W: f32 = 260.0;
const MIN_PAGE_H: f32 = RIGHT_TOP_H + FOOTER_H + COUNTER_GAP + PER_PAGE as f32 * ROW_MIN;

/// Where everything sits on screen.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    /// The left-hand page.
    pub left: Rect,
    /// The right-hand page.
    pub right: Rect,
    /// The foot of the right page, where the navigation is drawn.
    pub nav: Rect,
    /// The leather cover behind both pages.
    pub cover: Rect,
}

/// Lays out an open book centred on a canvas of the given size.
pub fn compute(screen_w: f32, screen_h: f32) -> Layout {
    let page_h = (screen_h - 2.0 * PAGE_MARGIN_Y).max(MIN_PAGE_H);
    let page_w = ((screen_w - 2.0 * SIDE_MARGIN) / 2.0).clamp(MIN_PAGE_W, MAX_PAGE_W);
    let spine = screen_w / 2.0;
    let top = PAGE_MARGIN_Y;

    let left = Rect::new(spine - page_w, top, page_w, page_h);
    let right = Rect::new(spine, top, page_w, page_h);
    let nav = nav_bar(right);
    let cover = Rect::new(
        left.x - COVER_PAD,
        top - COVER_PAD,
        2.0 * page_w + 2.0 * COVER_PAD,
        page_h + 2.0 * COVER_PAD,
    );
    Layout {
        left,
        right,
        nav,
        cover,
    }
}

/// The navigation strip across the foot of a right-hand page.
pub fn nav_bar(right: Rect) -> Rect {
    Rect::new(right.x, right.y + right.h - FOOTER_H, right.w, FOOTER_H)
}

/// Height of one of the `PER_PAGE` entry rows on a right page of height `page_h`.
pub fn row_height(page_h: f32) -> f32 {
    let rows_area = page_h - RIGHT_TOP_H - FOOTER_H - COUNTER_GAP;
    (rows_area / PER_PAGE as f32).clamp(ROW_MIN, ROW_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_face_each_other_across_the_spine() {
        let lay = compute(1280.0, 720.0);
        assert!((lay.left.x + lay.left.w - lay.right.x).abs() < 1e-3);
        assert!((lay.left.y - lay.right.y).abs() < 1e-3);
        assert!((lay.left.w - lay.right.w).abs() < 1e-3);
    }

    #[test]
    fn book_fits_on_a_720p_canvas() {
        let lay = compute(1280.0, 720.0);
        assert!(lay.cover.x >= 0.0 && lay.cover.x + lay.cover.w <= 1280.0);
        assert!(lay.cover.y >= 0.0 && lay.cover.y + lay.cover.h <= 720.0);
    }

    #[test]
    fn ten_entries_fit_on_the_right_page_at_720p() {
        let lay = compute(1280.0, 720.0);
        let used = RIGHT_TOP_H + PER_PAGE as f32 * row_height(lay.right.h) + COUNTER_GAP + FOOTER_H;
        assert!(
            used <= lay.right.h + 1e-3,
            "entries overflow: {used} > {}",
            lay.right.h
        );
        assert!(row_height(lay.right.h) >= ROW_MIN);
    }

    #[test]
    fn navigation_sits_in_the_right_page_foot() {
        let lay = compute(1280.0, 720.0);
        assert!((lay.nav.x - lay.right.x).abs() < 1e-3);
        assert!(lay.nav.y + lay.nav.h <= lay.right.y + lay.right.h + 1e-3);
    }
}
