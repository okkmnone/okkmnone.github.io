//! What is printed on the two index spreads: the masthead and article list.

#![allow(
    clippy::cast_precision_loss,
    reason = "Visible article rows and text lines are bounded by the page layout before conversion to pixel coordinates."
)]

use macroquad::prelude::*;

use super::{nav, rows, text};
use crate::model::entry::Entry;
use crate::ui::layout::{self, RIGHT_TOP_H};
use crate::ui::sketch;
use crate::ui::theme::{FAINT, INK, MUTED, faded};

const PAD: f32 = 32.0;

/// Everything needed to paint an index page on the right.
pub struct IndexView<'a> {
    pub font: Option<&'a Font>,
    pub rect: Rect,
    pub entries: &'a [Entry],
    pub page_no: usize,
    pub page_count: usize,
    pub row_h: f32,
    pub elapsed: f64,
}

/// Where the entry rows of an index page sit.
pub fn rows_rect(page: Rect, row_h: f32) -> Rect {
    Rect::new(page.x, page.y + RIGHT_TOP_H, page.w, row_h)
}

/// The masthead on the left: title, a rolling epigraph and the entry count.
pub fn masthead(rect: Rect, font: Option<&Font>, epigraph: &str, total: usize, year: i64) {
    let x = rect.x + PAD;
    let w = rect.w - PAD * 2.0;

    text::draw("A BLOG · ONGOING", font, x, rect.y + 56.0, 12.0, FAINT);
    text::draw("Notes", font, x, rect.y + 140.0, 60.0, INK);
    for (i, line) in text::wrap(epigraph, font, 17.0, w)
        .iter()
        .take(4)
        .enumerate()
    {
        text::draw(line, font, x, rect.y + 190.0 + i as f32 * 26.0, 17.0, MUTED);
    }

    let rule_y = rect.y + rect.h - 96.0;
    sketch::line(vec2(x, rule_y), vec2(x + w, rule_y), faded(INK, 0.6), 31);
    text::draw(
        &format!("{total} ENTRIES"),
        font,
        x,
        rule_y + 26.0,
        12.0,
        FAINT,
    );
    text::draw(
        &format!("© {year}"),
        font,
        x,
        rect.y + rect.h - 26.0,
        12.0,
        FAINT,
    );
}

/// The index of entries on the right, with the navigation in its foot.
/// `mouse` (book pixels) lights up whatever it is over.
pub fn index(v: &IndexView<'_>, mouse: Vec2) {
    let r = v.rect;
    text::draw_right(
        &format!("p. {} / {}", v.page_no, v.page_count),
        v.font,
        r.x + r.w - PAD,
        r.y + 30.0,
        12.0,
        FAINT,
    );

    rows::draw(
        v.font,
        rows_rect(r, v.row_h),
        v.row_h,
        v.entries,
        v.elapsed,
        mouse,
    );

    // Counter rule, as in the original.
    let top = r.y + RIGHT_TOP_H;
    let end = top + v.entries.len() as f32 * v.row_h + 12.0;
    sketch::line(vec2(r.x, end), vec2(r.x + r.w, end), faded(INK, 0.6), 23);

    nav::paint(
        layout::nav_bar(r),
        v.page_no.saturating_sub(1),
        v.page_count,
        v.font,
        mouse,
    );
}
