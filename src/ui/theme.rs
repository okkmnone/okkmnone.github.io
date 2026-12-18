//! Palette: a wooden table, a leather-bound diary, and cream paper with ink.

use macroquad::prelude::Color;

/// Lighter wood of the table planks.
pub const BOARD_LIGHT: Color = Color {
    r: 0.60,
    g: 0.43,
    b: 0.28,
    a: 1.0,
};
/// Darker wood, for the grain and the seams between planks.
pub const BOARD_DARK: Color = Color {
    r: 0.38,
    g: 0.25,
    b: 0.16,
    a: 1.0,
};
/// Leather of the cover.
pub const COVER: Color = Color {
    r: 0.33,
    g: 0.15,
    b: 0.11,
    a: 1.0,
};
/// Stitched edge of the cover.
pub const COVER_EDGE: Color = Color {
    r: 0.22,
    g: 0.10,
    b: 0.07,
    a: 1.0,
};
/// Sheet colour: a slightly warm, aged cream.
pub const PAPER: Color = Color {
    r: 0.98,
    g: 0.96,
    b: 0.90,
    a: 1.0,
};
/// Sepia ink for headings.
pub const INK: Color = Color {
    r: 0.20,
    g: 0.15,
    b: 0.11,
    a: 1.0,
};
/// Secondary text.
pub const MUTED: Color = Color {
    r: 0.42,
    g: 0.36,
    b: 0.30,
    a: 1.0,
};
/// Metadata text.
pub const FAINT: Color = Color {
    r: 0.58,
    g: 0.52,
    b: 0.46,
    a: 1.0,
};
/// Blue ruled lines between entries.
pub const RULE_BLUE: Color = Color {
    r: 0.70,
    g: 0.80,
    b: 0.88,
    a: 1.0,
};
/// Horizontal inset of the notebook's red margin line, in page pixels.
pub const MARGIN_X: f32 = 22.0;
/// The notebook's margin line.
pub const MARGIN_RED: Color = Color {
    r: 0.82,
    g: 0.40,
    b: 0.36,
    a: 1.0,
};
/// Hover highlight on a row.
pub const HOVER: Color = Color {
    r: 1.0,
    g: 0.98,
    b: 0.88,
    a: 0.8,
};
/// Fold of a dog-eared corner.
pub const FOLD: Color = Color {
    r: 0.84,
    g: 0.80,
    b: 0.70,
    a: 1.0,
};

/// `c` with its alpha multiplied by `f`.
pub fn faded(c: Color, f: f32) -> Color {
    Color { a: c.a * f, ..c }
}

/// `c` darkened (or lightened) by multiplying its RGB by `k`.
pub fn shade(c: Color, k: f32) -> Color {
    Color {
        r: c.r * k,
        g: c.g * k,
        b: c.b * k,
        a: c.a,
    }
}

/// Linear blend from `a` to `b`.
pub fn lerp(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
