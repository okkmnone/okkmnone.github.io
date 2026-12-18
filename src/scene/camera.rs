//! Two shots of the book: a long shot of the table and a close reading shot,
//! joined by a smooth move. Built on glam, the maths crate macroquad uses.
//!
//! The book is laid out in pixels (see `layout`). The table is in world units,
//! with the book lying flat on it at `y = 0`. [`Stage`] maps between the two.

#![allow(
    clippy::trivially_copy_pass_by_ref,
    clippy::wrong_self_convention,
    reason = "These small Copy geometry values are kept behind borrowed camera/stage APIs for consistency across the scene boundary."
)]

use macroquad::math::{Mat4, Vec2, Vec3};
use macroquad::prelude::Camera3D;

/// World units per book pixel: a 560px page is about 0.93 units wide.
pub const UNITS_PER_PX: f32 = 1.0 / 600.0;
/// Vertical field of view in radians (40 degrees).
const FOVY: f32 = 0.698_131_7;
/// Near and far planes. They only set depth precision, not picking.
const NEAR: f32 = 0.05;
const FAR: f32 = 50.0;
/// Length of a move between shots, in seconds.
const MOVE_SECS: f64 = 1.1;

/// Maps book pixels (the 2D layout) to world units on the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    /// Book pixel at the middle of the book, which sits at the world origin.
    centre: Vec2,
}

impl Stage {
    /// A stage whose origin is the book pixel `centre`.
    pub const fn new(centre: Vec2) -> Self {
        Self { centre }
    }

    /// A point on the book at `height` above the table (book `y` grows downwards,
    /// world `z` grows toward the viewer).
    pub fn to_world(&self, book: Vec2, height: f32) -> Vec3 {
        let d = (book - self.centre) * UNITS_PER_PX;
        Vec3::new(d.x, height, d.y)
    }

    /// The book pixel under a world point (the height is ignored).
    pub fn to_book(&self, world: Vec3) -> Vec2 {
        Vec2::new(world.x, world.z) / UNITS_PER_PX + self.centre
    }
}

/// Where the camera is: what it looks at, how far away, and how steeply it looks down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub target: Vec3,
    pub dist: f32,
    /// Angle above the table, in radians: `0` is level, `PI / 2` straight down.
    pub pitch: f32,
}

impl Pose {
    /// The long shot: the table with the book small in the middle, seen obliquely.
    pub const TABLE: Pose = Pose {
        target: Vec3::ZERO,
        dist: 3.4,
        pitch: 0.84,
    };

    /// The reading shot: straight down on the open book, filling the screen.
    pub const READING: Pose = Pose {
        target: Vec3::ZERO,
        dist: 1.65,
        pitch: 1.40,
    };

    /// Where the camera sits for this pose.
    pub fn eye(&self) -> Vec3 {
        self.target
            + Vec3::new(
                0.0,
                self.dist * self.pitch.sin(),
                self.dist * self.pitch.cos(),
            )
    }

    /// Blends two poses; `t` in `0..=1`.
    pub fn lerp(a: Pose, b: Pose, t: f32) -> Pose {
        Pose {
            target: a.target.lerp(b.target, t),
            dist: a.dist + (b.dist - a.dist) * t,
            pitch: a.pitch + (b.pitch - a.pitch) * t,
        }
    }

    /// The macroquad camera for this pose.
    pub fn to_camera(&self) -> Camera3D {
        Camera3D {
            position: self.eye(),
            target: self.target,
            up: Vec3::Y,
            fovy: FOVY,
            ..Default::default()
        }
    }
}

/// Which shot the camera is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    /// The long shot of the table.
    Table,
    /// The close shot for reading.
    Reading,
}

/// The camera, with a smooth move from wherever it was to the shot it is heading for.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    shot: Shot,
    from: Pose,
    to: Pose,
    started: f64,
}

impl Camera {
    /// Starts on the long shot, at rest.
    pub fn new() -> Self {
        Self {
            shot: Shot::Table,
            from: Pose::TABLE,
            to: Pose::TABLE,
            started: -1000.0,
        }
    }

    /// The shot the camera is heading for, or on.
    pub fn shot(&self) -> Shot {
        self.shot
    }

    /// Whether the camera is still moving at `now`.
    pub fn moving(&self, now: f64) -> bool {
        now - self.started < MOVE_SECS
    }

    /// The camera's pose at `now`, eased between the last two shots.
    pub fn pose(&self, now: f64) -> Pose {
        #[allow(clippy::cast_possible_truncation, reason = "clamped to 0..=1")]
        let t = ((now - self.started) / MOVE_SECS).clamp(0.0, 1.0) as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        Pose::lerp(self.from, self.to, eased)
    }

    /// Starts moving to `shot`. Starting from mid-move is fine: it continues from where the camera is.
    pub fn go(&mut self, shot: Shot, now: f64) {
        if shot == self.shot {
            return;
        }
        self.from = self.pose(now);
        self.to = match shot {
            Shot::Table => Pose::TABLE,
            Shot::Reading => Pose::READING,
        };
        self.shot = shot;
        self.started = now;
    }
}

/// The book pixel under a screen point, on the table plane (`y = 0`).
///
/// Builds the same view and projection as macroquad's camera for `pose` and
/// casts a ray through `screen`. Returns `None` if the ray misses the table.
pub fn screen_to_book(pose: Pose, screen: Vec2, size: Vec2, stage: Stage) -> Option<Vec2> {
    let view = Mat4::look_at_rh(pose.eye(), pose.target, Vec3::Y);
    let proj = Mat4::perspective_rh_gl(FOVY, size.x / size.y, NEAR, FAR);
    let inverse = (proj * view).inverse();

    let ndc = Vec2::new(screen.x / size.x * 2.0 - 1.0, 1.0 - screen.y / size.y * 2.0);
    let near = inverse.project_point3(Vec3::new(ndc.x, ndc.y, -1.0));
    let far = inverse.project_point3(Vec3::new(ndc.x, ndc.y, 1.0));

    let dir = far - near;
    if dir.y.abs() < 1e-6 {
        return None;
    }
    let t = -near.y / dir.y;
    if t < 0.0 {
        return None;
    }
    Some(stage.to_book(near + dir * t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_round_trips() {
        let stage = Stage::new(Vec2::new(640.0, 380.0));
        let book = Vec2::new(500.0, 200.0);
        let back = stage.to_book(stage.to_world(book, 0.3));
        assert!(back.distance(book) < 1e-3);
    }

    #[test]
    fn the_centre_of_the_screen_looks_at_the_book_centre() {
        // The reading shot looks straight at the origin, which is the stage centre.
        let stage = Stage::new(Vec2::new(640.0, 380.0));
        let size = Vec2::new(1280.0, 720.0);
        let hit = screen_to_book(Pose::READING, size / 2.0, size, stage).expect("hit the table");
        assert!(hit.distance(stage.centre) < 0.5, "picked {hit:?}");
    }

    #[test]
    fn the_table_shot_still_picks_the_book() {
        let stage = Stage::new(Vec2::new(640.0, 380.0));
        let size = Vec2::new(1280.0, 720.0);
        let hit = screen_to_book(Pose::TABLE, size / 2.0, size, stage).expect("hit the table");
        assert!(hit.distance(stage.centre) < 0.5, "picked {hit:?}");
    }

    #[test]
    fn poses_blend_between_their_ends() {
        let a = Pose::TABLE;
        let b = Pose::READING;
        assert_eq!(Pose::lerp(a, b, 0.0), a);
        assert_eq!(Pose::lerp(a, b, 1.0), b);
        let mid = Pose::lerp(a, b, 0.5);
        assert!((mid.dist - f32::midpoint(a.dist, b.dist)).abs() < 1e-5);
    }

    #[test]
    fn camera_moves_and_settles() {
        let mut cam = Camera::new();
        assert_eq!(cam.shot(), Shot::Table);
        assert!(!cam.moving(0.0));

        cam.go(Shot::Reading, 10.0);
        assert_eq!(cam.shot(), Shot::Reading);
        assert!(cam.moving(10.2));
        assert_eq!(cam.pose(10.0), Pose::TABLE);
        // A hair past the end, to clear floating-point rounding.
        let done = 10.0 + MOVE_SECS + 0.01;
        assert!(Pose::lerp(Pose::TABLE, Pose::READING, 1.0).dist - cam.pose(done).dist < 1e-4);
        assert!(!cam.moving(done));
    }

    #[test]
    fn going_back_mid_move_starts_from_where_the_camera_is() {
        let mut cam = Camera::new();
        cam.go(Shot::Reading, 0.0);
        let halfway = cam.pose(MOVE_SECS / 2.0);
        cam.go(Shot::Table, MOVE_SECS / 2.0);
        assert_eq!(cam.pose(MOVE_SECS / 2.0), halfway);
    }
}
