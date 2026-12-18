//! The table, cover, pages, spine and leaf, placed in 3D. Each page's printed
//! face is drawn flat into a texture first (see `ui`); this module puts those
//! textures on the table and bends the leaf.

#![allow(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::trivially_copy_pass_by_ref,
    clippy::unused_self,
    reason = "The mesh uses bounded tessellation indices and conventional x/y/z geometry names; Paper methods form one renderer facade, including stateless drawing operations."
)]

use std::f32::consts::{PI, TAU};

use macroquad::prelude::*;

use crate::scene::camera::Stage;
use crate::ui::sketch;
use crate::ui::theme::{
    BOARD_DARK, BOARD_LIGHT, COVER, COVER_EDGE, FOLD, INK, MARGIN_RED, MARGIN_X, PAPER, faded,
    lerp, shade,
};

/// Side length of the generated grain texture, in texels.
const GRAIN: u16 = 256;
/// Side length of the table's wood texture, in texels.
const WOOD: u16 = 2048;
/// Planks across the table.
const PLANKS: u32 = 7;
/// Half the table's width and depth, in world units.
const TABLE_HALF: f32 = 8.0;
/// Width of the shadow the spine casts on either page (book pixels).
const GUTTER_PX: u32 = 22;
/// Size of the dog-ear's fold on the right page (page pixels).
const DOG_EAR: f32 = 18.0;
/// Segments across the leaf; more gives a smoother curl.
const LEAF_SEGMENTS: u32 = 28;
/// How high the middle of the leaf lifts as it turns, in world units.
const CURL: f32 = 0.12;

// Heights stacked a hair apart, so layers do not flicker against each other.
const Y_SHADOW: f32 = 0.001;
const Y_COVER: f32 = 0.002;
const Y_PAGE: f32 = 0.004;
const Y_GUTTER: f32 = 0.006;
const Y_LEAF: f32 = 0.008;

/// Owns the textures the paper needs.
pub struct Paper {
    grain: Texture2D,
    wood: Texture2D,
}

impl Paper {
    /// Generates the fibre texture. Requires a running macroquad context.
    pub fn new() -> Self {
        let texels = usize::from(GRAIN) * usize::from(GRAIN);
        let mut pixels = Vec::with_capacity(texels * 4);
        // xorshift32: deterministic, so every load has the same paper.
        let mut s: u32 = 0x2545_F491;
        for _ in 0..texels {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let alpha = u8::try_from(s % 18).unwrap_or(0);
            pixels.extend_from_slice(&[110, 85, 50, alpha]);
        }
        let wood = Texture2D::from_rgba8(WOOD, WOOD, &wood_pixels());
        wood.set_filter(FilterMode::Linear);
        Self {
            grain: Texture2D::from_rgba8(GRAIN, GRAIN, &pixels),
            wood,
        }
    }

    // ---- Flat drawing, into a page texture (page pixels) -------------------

    /// One page's paper, grain, margin, and (on the right page) a dog-ear.
    pub fn draw_face(&self, r: Rect, is_right: bool) {
        draw_rectangle(r.x, r.y, r.w, r.h, PAPER);
        draw_texture_ex(
            &self.grain,
            r.x,
            r.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(r.w, r.h)),
                ..Default::default()
            },
        );
        draw_rectangle(r.x + MARGIN_X, r.y, 1.0, r.h, faded(MARGIN_RED, 0.7));

        if is_right {
            let (x, y) = (r.x + r.w, r.y + r.h);
            draw_triangle(
                vec2(x - DOG_EAR, y),
                vec2(x, y - DOG_EAR),
                vec2(x - DOG_EAR, y - DOG_EAR),
                shade(PAPER, 0.93),
            );
            draw_triangle(vec2(x - DOG_EAR, y), vec2(x, y - DOG_EAR), vec2(x, y), FOLD);
        }
        sketch::rect(r, faded(INK, 0.7), 7);
    }

    // ---- 3D placement on the table (world units) ---------------------------

    /// The wooden table: one textured slab with grain, and seams between the planks.
    pub fn draw_table(&self) {
        let (h, n) = (TABLE_HALF, PLANKS as f32);
        let uv = |x: f32, z: f32| ((x + h) / (2.0 * h), (z + h) / (2.0 * h));
        let corners = [(-h, -h), (-h, h), (h, h), (h, -h)];
        let vertices = corners
            .iter()
            .map(|&(x, z)| {
                let (u, v) = uv(x, z);
                Vertex::new(x, 0.0, z, u, v, WHITE)
            })
            .collect();
        draw_mesh(&Mesh {
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(self.wood.clone()),
        });

        // Seams between the planks: thin dark strips across the table.
        let plank = 2.0 * h / n;
        let seam = Color {
            r: 0.14,
            g: 0.09,
            b: 0.06,
            a: 0.85,
        };
        for i in 1..PLANKS {
            let z = -h + i as f32 * plank;
            draw_mesh(&quad(
                None,
                [
                    vec3(-h, 0.0005, z - 0.01),
                    vec3(-h, 0.0005, z + 0.01),
                    vec3(h, 0.0005, z + 0.01),
                    vec3(h, 0.0005, z - 0.01),
                ],
                seam,
            ));
        }
    }

    /// The leather cover behind the pages, with a soft shadow on the table.
    pub fn draw_cover(&self, stage: &Stage, r: Rect) {
        let shadow = Rect::new(r.x - 6.0, r.y + 6.0, r.w + 12.0, r.h + 12.0);
        draw_mesh(&quad(
            None,
            corners(stage, shadow, Y_SHADOW),
            Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.35,
            },
        ));
        draw_mesh(&quad(None, corners(stage, r, Y_COVER), COVER));

        // Stitched edge, inset from the cover's border.
        let inset = Rect::new(r.x + 5.0, r.y + 5.0, r.w - 10.0, r.h - 10.0);
        let c = corners(stage, inset, Y_COVER + 0.0005);
        let edge = faded(COVER_EDGE, 0.8);
        for i in 0..4 {
            draw_line_3d(c[i], c[(i + 1) % 4], edge);
        }
    }

    /// A page's printed texture, laid flat on the table.
    pub fn draw_page(&self, stage: &Stage, texture: &Texture2D, r: Rect) {
        draw_mesh(&quad(Some(texture), corners(stage, r, Y_PAGE), WHITE));
    }

    /// Shadow either side of the spine, where the pages curve into the binding.
    pub fn draw_gutter(&self, stage: &Stage, spine_x: f32, top: f32, h: f32) {
        let half = GUTTER_PX as f32;
        let steps = GUTTER_PX * 2;
        let mut vertices = Vec::with_capacity(2 * (steps as usize + 1));
        for i in 0..=steps {
            let x = spine_x - half + i as f32;
            let d = (x - spine_x).abs() / half;
            let a = 0.35 * (1.0 - d).max(0.0).powi(2);
            let colour = Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a,
            };
            let t = stage.to_world(vec2(x, top), Y_GUTTER);
            let b = stage.to_world(vec2(x, top + h), Y_GUTTER);
            vertices.push(Vertex::new(t.x, t.y, t.z, 0.0, 0.0, colour));
            vertices.push(Vertex::new(b.x, b.y, b.z, 0.0, 0.0, colour));
        }
        let mut indices = Vec::with_capacity(6 * steps as usize);
        for i in 0..steps {
            let a = u16::try_from(2 * i).unwrap_or(0);
            indices.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: None,
        });
    }

    /// The turning leaf at `theta` (`0` on the right, `PI` on the left).
    ///
    /// `r` is the page rectangle with its hinge on `r.x` (the spine). `front` is
    /// the face on the right and `back` the face on the left. The leaf lifts off
    /// the table as it turns, so it curls in three dimensions.
    pub fn draw_leaf(
        &self,
        stage: &Stage,
        r: Rect,
        theta: f32,
        front: &Texture2D,
        back: &Texture2D,
    ) {
        let cos = theta.cos();
        let fold = theta.sin();
        let front_side = cos >= 0.0;
        let taper = 0.04 * fold;

        // Shadow the leaf throws onto the page beneath it.
        let edge_x = r.x + r.w * cos;
        let reach = 18.0 * fold;
        let shadow_x = if front_side { edge_x } else { edge_x - reach };
        let shadow = Rect::new(shadow_x, r.y, reach, r.h);
        draw_mesh(&quad(
            None,
            corners(stage, shadow, Y_PAGE + Y_SHADOW),
            Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.12 * fold,
            },
        ));

        let mut vertices = Vec::with_capacity(2 * (LEAF_SEGMENTS as usize + 1));
        for i in 0..=LEAF_SEGMENTS {
            let s = i as f32 / LEAF_SEGMENTS as f32;
            let x = r.x + r.w * s * cos;
            let top = r.y + r.h * taper * s;
            let bottom = r.y + r.h * (1.0 - taper * s);
            let lift = Y_LEAF + CURL * fold * (PI * s).sin();

            // On the right the page reads left to right; on the left it is mirrored.
            let u = if front_side { s } else { 1.0 - s };
            let bend = 0.9 + 0.12 * (PI * s).sin();
            let side = if front_side { 1.0 } else { 0.92 };
            let k = bend * (1.0 - 0.10 * fold) * side;
            let colour = Color {
                r: k,
                g: k,
                b: k,
                a: 1.0,
            };

            let t = stage.to_world(vec2(x, top), lift);
            let b = stage.to_world(vec2(x, bottom), lift);
            // Texture rows are flipped when drawn to screen, so the top is v = 1.
            vertices.push(Vertex::new(t.x, t.y, t.z, u, 1.0, colour));
            vertices.push(Vertex::new(b.x, b.y, b.z, u, 0.0, colour));
        }

        let mut indices = Vec::with_capacity(6 * LEAF_SEGMENTS as usize);
        for i in 0..LEAF_SEGMENTS {
            let a = u16::try_from(2 * i).unwrap_or(0);
            indices.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }

        let texture = if front_side { front } else { back };
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(texture.clone()),
        });
    }
}

/// The four corners of a book rectangle on the table at `height`, in the order
/// top-left, bottom-left, bottom-right, top-right.
fn corners(stage: &Stage, r: Rect, height: f32) -> [Vec3; 4] {
    [
        stage.to_world(vec2(r.x, r.y), height),
        stage.to_world(vec2(r.x, r.y + r.h), height),
        stage.to_world(vec2(r.x + r.w, r.y + r.h), height),
        stage.to_world(vec2(r.x + r.w, r.y), height),
    ]
}

/// Pixels of the table's wood texture: long grain lines, wavering slightly, with pores.
fn wood_pixels() -> Vec<u8> {
    let n = usize::from(WOOD);
    let mut px = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        let fy = y as f32 / n as f32;
        // Each band of rows gets its own offset, so the grain lines do not repeat exactly.
        let band = hash01(u32::try_from(y / 4).unwrap_or(0));
        for x in 0..n {
            let fx = x as f32 / n as f32;
            let wave = (fx * TAU * 2.0).sin() * 0.6 + (fx * TAU * 5.0).sin() * 0.2;
            let line = (fy * 96.0 + wave + band * 3.0).fract();
            let ring = (line - 0.5).abs() * 2.0;
            let pore = hash01(u32::try_from(y * n + x).unwrap_or(0)) * 0.12;
            let t = (0.25 + 0.6 * ring * ring + pore).clamp(0.0, 1.0);
            let c = lerp(BOARD_DARK, BOARD_LIGHT, t);
            px.extend_from_slice(&[to_byte(c.r), to_byte(c.g), to_byte(c.b), 255]);
        }
    }
    px
}

/// A stable pseudo-random value in `0..=1` for `v`.
fn hash01(v: u32) -> f32 {
    let mut x = v.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65_535.0
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255"
)]
fn to_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A quad from four corners (top-left, bottom-left, bottom-right, top-right).
/// With a texture, the whole texture maps onto it, top to bottom.
fn quad(texture: Option<&Texture2D>, p: [Vec3; 4], colour: Color) -> Mesh {
    let uv = [(0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    let vertices = (0..4)
        .map(|i| Vertex::new(p[i].x, p[i].y, p[i].z, uv[i].0, uv[i].1, colour))
        .collect();
    Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: texture.cloned(),
    }
}
