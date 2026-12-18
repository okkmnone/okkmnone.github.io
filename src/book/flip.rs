//! The open book: what each side of the spine shows, and how a turn moves a leaf across it.

use std::f32::consts::PI;

/// Length of one page turn, in seconds.
pub const DURATION: f64 = 0.8;

/// Something printed on one side of a leaf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The masthead, with the epigraph at this index.
    Masthead(usize),
    /// An index page (zero-based).
    Index(usize),
}

/// The two pages visible at once, either side of the spine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spread {
    pub left: Page,
    pub right: Page,
}

/// A turn in progress: one leaf swinging over the spine, and the pages it reveals.
#[derive(Debug, Clone, Copy)]
pub struct Flip {
    /// What the leaf shows while it lies on the right.
    pub right_face: Page,
    /// What the leaf shows while it lies on the left.
    pub left_face: Page,
    /// What stays visible on the left once the leaf has moved away.
    pub under_left: Page,
    /// What stays visible on the right once the leaf has moved away.
    pub under_right: Page,
    /// The right-hand page the reader ends up with, if it is new (it fades in).
    pub reveal: Option<Page>,
    /// `true` when the leaf swings from right to left, `false` for left to right.
    pub forward: bool,
    /// Clock time (seconds) the turn started.
    pub started: f64,
}

impl Flip {
    /// The turn from spread `from` to spread `to`.
    ///
    /// A forward turn lifts the leaf off the right page and lands it on the left;
    /// a backward turn lifts it off the left and lands it on the right.
    pub fn between(from: Spread, to: Spread, forward: bool, started: f64) -> Self {
        let reveal = (to.right != from.right).then_some(to.right);
        if forward {
            Self {
                right_face: from.right,
                left_face: to.left,
                under_left: from.left,
                under_right: to.right,
                reveal,
                forward,
                started,
            }
        } else {
            Self {
                right_face: to.right,
                left_face: from.left,
                under_left: to.left,
                under_right: from.right,
                reveal,
                forward,
                started,
            }
        }
    }

    /// Linear progress in `0.0..=1.0`.
    pub fn progress(&self, now: f64) -> f32 {
        #[allow(clippy::cast_possible_truncation, reason = "clamped to 0..=1")]
        {
            ((now - self.started) / DURATION).clamp(0.0, 1.0) as f32
        }
    }

    /// Whether the turn has finished by `now`.
    pub fn done(&self, now: f64) -> bool {
        now - self.started >= DURATION
    }

    /// Leaf angle in radians: `0` lies flat on the right, `PI` flat on the left.
    pub fn angle(&self, now: f64) -> f32 {
        let t = self.progress(now);
        let eased = t * t * (3.0 - 2.0 * t);
        if self.forward {
            PI * eased
        } else {
            PI * (1.0 - eased)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index_spread(masthead: usize, page: usize) -> Spread {
        Spread {
            left: Page::Masthead(masthead),
            right: Page::Index(page),
        }
    }

    #[test]
    fn forward_turn_lifts_the_right_page() {
        let f = Flip::between(index_spread(0, 0), index_spread(1, 1), true, 0.0);
        assert_eq!(f.right_face, Page::Index(0));
        assert_eq!(f.under_right, Page::Index(1));
        assert_eq!(f.reveal, Some(Page::Index(1)));
    }

    #[test]
    fn backward_turn_lifts_the_left_page() {
        let f = Flip::between(index_spread(0, 1), index_spread(1, 0), false, 0.0);
        assert_eq!(f.right_face, Page::Index(0));
        assert_eq!(f.under_right, Page::Index(1));
        assert_eq!(f.reveal, Some(Page::Index(0)));
    }

    #[test]
    fn progress_and_done() {
        let f = Flip::between(index_spread(0, 0), index_spread(0, 1), true, 10.0);
        assert!(f.progress(10.0).abs() < f32::EPSILON);
        assert!(!f.done(10.5));
        assert!(f.done(10.0 + DURATION));
    }

    #[test]
    fn angle_runs_the_right_way() {
        let forwards = Flip::between(index_spread(0, 0), index_spread(0, 1), true, 0.0);
        let backwards = Flip::between(index_spread(0, 1), index_spread(0, 0), false, 0.0);
        assert!(forwards.angle(0.0).abs() < 1e-4);
        assert!((forwards.angle(DURATION) - PI).abs() < 1e-4);
        assert!((backwards.angle(0.0) - PI).abs() < 1e-4);
        assert!(backwards.angle(DURATION).abs() < 1e-4);
    }
}
