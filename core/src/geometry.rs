//! The shapes the behaviour gives a window and a box, as plain numbers: how much each corner of a box is cut. The design
//! says how much; saseon's line language cuts its corners at 45 degrees.

/// How much each corner is cut, in pixels. Zero keeps the corner square.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[non_exhaustive]
pub struct Cut {
    /// The top left corner's cut.
    pub top_left: f32,
    /// The top right corner's cut.
    pub top_right: f32,
    /// The bottom right corner's cut.
    pub bottom_right: f32,
    /// The bottom left corner's cut.
    pub bottom_left: f32,
}

impl Cut {
    /// Each corner cut by its own size, from the top left going clockwise.
    pub const fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// Only the bottom right corner is cut.
    pub fn bottom_right(size: f32) -> Self {
        Self {
            top_left: 0.,
            top_right: 0.,
            bottom_right: size,
            bottom_left: 0.,
        }
    }

    /// The top right and bottom left corners are cut: the shape of the draft's window.
    pub fn top_right_and_bottom_left(size: f32) -> Self {
        Self {
            top_left: 0.,
            top_right: size,
            bottom_right: 0.,
            bottom_left: size,
        }
    }

    /// Only the bottom left corner is cut.
    pub fn bottom_left(size: f32) -> Self {
        Self {
            bottom_left: size,
            ..Self::default()
        }
    }

    /// Only the top right corner is cut.
    pub fn top_right(size: f32) -> Self {
        Self {
            top_left: 0.,
            top_right: size,
            bottom_right: 0.,
            bottom_left: 0.,
        }
    }

    /// The cuts from the top left going clockwise: top left, top right, bottom right, bottom left.
    pub fn corners(self) -> [f32; 4] {
        [
            self.top_left,
            self.top_right,
            self.bottom_right,
            self.bottom_left,
        ]
    }

    /// The same cuts, grown to go round a box that is `gap` bigger on every side: the edge keeps its 45 degrees and
    /// its distance `gap` from the old one. This is the reverse of what `outline` does with an inset.
    #[must_use]
    pub fn grown(self, gap: f32) -> Self {
        let grow = |size: f32| {
            if size > 0. {
                size + gap * (2. - std::f32::consts::SQRT_2)
            } else {
                0.
            }
        };
        Self {
            top_left: grow(self.top_left),
            top_right: grow(self.top_right),
            bottom_right: grow(self.bottom_right),
            bottom_left: grow(self.bottom_left),
        }
    }
}
