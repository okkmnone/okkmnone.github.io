//! Things on the table: a brass desk lamp on the left and a stack of books on the right.
//!
//! Built from plain triangles. Macroquad has no lighting, so each face's
//! brightness is baked into its vertex colour from its direction.

#![allow(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "Small, fixed mesh tessellation indices are converted to floating-point angles; short names denote conventional geometric coordinates."
)]

use std::f32::consts::TAU;

use macroquad::prelude::*;

use crate::ui::theme::shade;

/// Lamp base position on the table (world units).
const LAMP_X: f32 = -1.85;
const LAMP_Z: f32 = -0.55;
/// Book stack position on the table (world units).
const BOOK_X: f32 = 1.85;
const BOOK_Z: f32 = 0.25;
/// Segments around a round object.
const SIDES: usize = 24;

const BRASS: Color = Color {
    r: 0.78,
    g: 0.62,
    b: 0.32,
    a: 1.0,
};
const BRASS_DARK: Color = Color {
    r: 0.46,
    g: 0.36,
    b: 0.18,
    a: 1.0,
};
const SHADE_CREAM: Color = Color {
    r: 0.90,
    g: 0.85,
    b: 0.68,
    a: 1.0,
};
const GLOW: Color = Color {
    r: 1.0,
    g: 0.90,
    b: 0.60,
    a: 1.0,
};
const WARM_HALO: Color = Color {
    r: 1.0,
    g: 0.85,
    b: 0.50,
    a: 0.10,
};
const PAGE_EDGE: Color = Color {
    r: 0.93,
    g: 0.90,
    b: 0.82,
    a: 1.0,
};

/// Covers of the stacked books, bottom to top: offset from the stack, yaw, thickness, cover.
const STACK: [(f32, f32, f32, f32, Color); 4] = [
    (
        0.00,
        0.00,
        0.25,
        0.10,
        Color {
            r: 0.42,
            g: 0.22,
            b: 0.16,
            a: 1.0,
        },
    ),
    (
        -0.06,
        0.05,
        -0.30,
        0.07,
        Color {
            r: 0.25,
            g: 0.34,
            b: 0.28,
            a: 1.0,
        },
    ),
    (
        0.04,
        -0.03,
        0.55,
        0.12,
        Color {
            r: 0.20,
            g: 0.24,
            b: 0.36,
            a: 1.0,
        },
    ),
    (
        -0.02,
        0.02,
        0.10,
        0.06,
        Color {
            r: 0.70,
            g: 0.52,
            b: 0.22,
            a: 1.0,
        },
    ),
];

/// Accumulates triangles into one mesh.
struct Builder {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Builder {
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn push(&mut self, p: Vec3, colour: Color) -> u16 {
        let i = u16::try_from(self.vertices.len()).unwrap_or(u16::MAX);
        self.vertices
            .push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, colour));
        i
    }

    fn tri(&mut self, p: [Vec3; 3], colour: Color) {
        let a = self.push(p[0], colour);
        let b = self.push(p[1], colour);
        let c = self.push(p[2], colour);
        self.indices.extend_from_slice(&[a, b, c]);
    }

    fn quad(&mut self, p: [Vec3; 4], colour: Color) {
        self.tri([p[0], p[1], p[2]], colour);
        self.tri([p[0], p[2], p[3]], colour);
    }

    fn finish(self) -> Mesh {
        Mesh {
            vertices: self.vertices,
            indices: self.indices,
            texture: None,
        }
    }
}

/// A flat disc on the table at `centre`'s height.
fn disc(b: &mut Builder, centre: Vec3, radius: f32, colour: Color) {
    for i in 0..SIDES {
        let a0 = i as f32 / SIDES as f32 * TAU;
        let a1 = (i + 1) as f32 / SIDES as f32 * TAU;
        let p0 = centre + vec3(a0.cos() * radius, 0.0, a0.sin() * radius);
        let p1 = centre + vec3(a1.cos() * radius, 0.0, a1.sin() * radius);
        b.tri([centre, p0, p1], colour);
    }
}

/// A round frustum standing on `base`, wide at the bottom: `rb` at the base,
/// `rt` at the top, `h` tall. Sides are shaded by direction; the top is capped.
fn frustum(b: &mut Builder, base: Vec3, rb: f32, rt: f32, h: f32, colour: Color, cap: Color) {
    let top = base + vec3(0.0, h, 0.0);
    for i in 0..SIDES {
        let a0 = i as f32 / SIDES as f32 * TAU;
        let a1 = (i + 1) as f32 / SIDES as f32 * TAU;
        let mid = f32::midpoint(a0, a1);
        // Light from above and to the left: faces turned that way are brighter.
        let k = 0.78 + 0.22 * (mid + 2.0).cos().max(-1.0) * 0.5 + 0.1;
        let side = shade(colour, k);
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let p0 = base + vec3(c0 * rb, 0.0, s0 * rb);
        let p1 = base + vec3(c1 * rb, 0.0, s1 * rb);
        let t0 = top + vec3(c0 * rt, 0.0, s0 * rt);
        let t1 = top + vec3(c1 * rt, 0.0, s1 * rt);
        b.quad([p0, t0, t1, p1], side);
    }
    for i in 0..SIDES {
        let a0 = i as f32 / SIDES as f32 * TAU;
        let a1 = (i + 1) as f32 / SIDES as f32 * TAU;
        b.tri(
            [
                top,
                top + vec3(a0.cos() * rt, 0.0, a0.sin() * rt),
                top + vec3(a1.cos() * rt, 0.0, a1.sin() * rt),
            ],
            cap,
        );
    }
}

/// A square rod between two points, with a square cross-section of half-width `r`.
fn rod(b: &mut Builder, a: Vec3, c: Vec3, r: f32, colour: Color) {
    let d = (c - a).normalize();
    let helper = if d.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = d.cross(helper).normalize() * r;
    let w = d.cross(u).normalize() * r;
    let offsets = [u, w, -u, -w];
    for i in 0..4 {
        let j = (i + 1) % 4;
        b.quad(
            [
                a + offsets[i],
                c + offsets[i],
                c + offsets[j],
                a + offsets[j],
            ],
            colour,
        );
    }
}

/// A box rotated by `yaw` about the vertical axis, centred on `centre`.
/// Its top takes `top`, its front (+z) `front`, and its other sides `side`.
fn block(
    b: &mut Builder,
    centre: Vec3,
    half: Vec3,
    yaw: f32,
    top: Color,
    front: Color,
    side: Color,
) {
    let (s, c) = yaw.sin_cos();
    let at = |x: f32, y: f32, z: f32| {
        let (px, pz) = (x * half.x, z * half.z);
        centre + vec3(px * c + pz * s, y * half.y, -px * s + pz * c)
    };
    b.quad(
        [
            at(-1.0, 1.0, -1.0),
            at(-1.0, 1.0, 1.0),
            at(1.0, 1.0, 1.0),
            at(1.0, 1.0, -1.0),
        ],
        top,
    );
    b.quad(
        [
            at(-1.0, 1.0, 1.0),
            at(-1.0, -1.0, 1.0),
            at(1.0, -1.0, 1.0),
            at(1.0, 1.0, 1.0),
        ],
        front,
    );
    b.quad(
        [
            at(1.0, 1.0, -1.0),
            at(1.0, -1.0, -1.0),
            at(-1.0, -1.0, -1.0),
            at(-1.0, 1.0, -1.0),
        ],
        side,
    );
    b.quad(
        [
            at(-1.0, 1.0, -1.0),
            at(-1.0, -1.0, -1.0),
            at(-1.0, -1.0, 1.0),
            at(-1.0, 1.0, 1.0),
        ],
        side,
    );
    b.quad(
        [
            at(1.0, 1.0, 1.0),
            at(1.0, -1.0, 1.0),
            at(1.0, -1.0, -1.0),
            at(1.0, 1.0, -1.0),
        ],
        side,
    );
}

/// The brass desk lamp: a weighted base, a stem, an arm, and a cream shade.
fn lamp(b: &mut Builder, shadows: &mut Builder) {
    let base = vec3(LAMP_X, 0.0, LAMP_Z);
    disc(
        shadows,
        base + vec3(0.04, 0.001, 0.05),
        0.24,
        Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.28,
        },
    );

    frustum(b, base, 0.20, 0.19, 0.04, BRASS_DARK, BRASS);
    let stem_top = vec3(LAMP_X, 0.95, LAMP_Z);
    rod(b, base + vec3(0.0, 0.04, 0.0), stem_top, 0.025, BRASS);
    let arm_end = vec3(LAMP_X + 0.24, 1.12, LAMP_Z);
    rod(b, stem_top, arm_end, 0.02, BRASS);

    // Shade: wide at the bottom, opening downwards over the table.
    let shade_base = arm_end - vec3(0.0, 0.12, 0.0);
    frustum(b, shade_base, 0.24, 0.12, 0.22, SHADE_CREAM, GLOW);
}

/// The stack of books: each one a little askew, with its page edge facing the viewer.
fn book_stack(b: &mut Builder, shadows: &mut Builder) {
    // Shadow under the stack, slightly larger than its footprint.
    let c = vec3(BOOK_X + 0.03, 0.001, BOOK_Z + 0.04);
    let (x, z) = (0.48, 0.36);
    let shadow = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.30,
    };
    shadows.quad(
        [
            c + vec3(-x, 0.0, -z),
            c + vec3(-x, 0.0, z),
            c + vec3(x, 0.0, z),
            c + vec3(x, 0.0, -z),
        ],
        shadow,
    );

    let mut y = 0.0;
    for (dx, dz, yaw, thickness, cover) in STACK {
        let centre = vec3(BOOK_X + dx, y + thickness / 2.0, BOOK_Z + dz);
        block(
            b,
            centre,
            vec3(0.42, thickness / 2.0, 0.30),
            yaw,
            cover,
            PAGE_EDGE,
            shade(cover, 0.78),
        );
        y += thickness;
    }
}

/// Draws the lamp and books. Call after the table and before the book.
pub fn draw() {
    let mut shadows = Builder::new();
    let mut objects = Builder::new();
    // A warm pool of light from the lamp, lying just above the table.
    disc(
        &mut shadows,
        vec3(LAMP_X + 0.3, 0.0015, LAMP_Z),
        0.85,
        WARM_HALO,
    );
    lamp(&mut objects, &mut shadows);
    book_stack(&mut objects, &mut shadows);

    draw_mesh(&shadows.finish());
    draw_mesh(&objects.finish());
}
