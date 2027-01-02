//! Form: how round a corner is, how far a shadow falls, how thick a line is, how close hatching stands, how large a
//! dot is, how long a change takes and how much a thing that is not now keeps of itself. Each step is named by its use, as
//! [`Space`](crate::theme::Space) and [`Step`](crate::theme::Step) are, so an app's own drawing stands beside saseon's parts and a part
//! never picks a number.
//!
//! `web/line.css` writes the same steps, and a test fails when the two differ.

/// How round a corner is, by what has it.
///
/// | Step | px | Box |
/// | --- | --- | --- |
/// | `Key` | 6 | a command, a field, a chosen tab or page: what a finger covers |
/// | `Row` | 8 | a card, a notice, a box that floats beside its control |
/// | `Plate` | 10 | the box a window is about, a dialog |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Radius {
    /// 6px: a command, a field, a chosen tab or page.
    Key,
    /// 8px: a card, a notice, a box that floats beside its control.
    Row,
    /// 10px: the box a window is about, a dialog.
    Plate,
}

impl Radius {
    /// Every step, from the tightest.
    pub const ALL: [Self; 3] = [Self::Key, Self::Row, Self::Plate];

    /// The step's name in `web/line.css`: `key` in `--radius-key`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Row => "row",
            Self::Plate => "plate",
        }
    }

    /// The radius in pixels.
    pub const fn px(self) -> f32 {
        match self {
            Self::Key => 6.,
            Self::Row => 8.,
            Self::Plate => 10.,
        }
    }
}

impl From<Radius> for gpui::Pixels {
    fn from(radius: Radius) -> Self {
        gpui::px(radius.px())
    }
}

/// What `rounded` takes: `div().rounded(Radius::Key)`.
impl From<Radius> for gpui::AbsoluteLength {
    fn from(radius: Radius) -> Self {
        Self::Pixels(radius.into())
    }
}

/// How far a box stands over the window, by what floats: how soft and how far down its shadow falls.
///
/// | Step | px | Box |
/// | --- | --- | --- |
/// | `Float` | 10 | a box that floats beside its control, a notice, what the pointer carries |
/// | `Dialog` | 16 | what the window waits for: a dialog, a sheet |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lift {
    /// 10px: a box that floats beside its control, a notice, what the pointer carries.
    Float,
    /// 16px: what the window waits for, such as a dialog or a sheet.
    Dialog,
}

impl Lift {
    /// Every step, from the lowest.
    pub const ALL: [Self; 2] = [Self::Float, Self::Dialog];

    /// The step's name in `web/line.css`: `float` in `--lift-float`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Float => "float",
            Self::Dialog => "dialog",
        }
    }

    /// How far the box stands over what is under it, in pixels.
    pub const fn px(self) -> f32 {
        match self {
            Self::Float => 10.,
            Self::Dialog => 16.,
        }
    }
}

/// How thick a line is, by what it says.
///
/// | Step | px | Line |
/// | --- | --- | --- |
/// | `Hair` | 1 | a box's edge, a rule between two things |
/// | `Line` | 1.5 | a ring: the focus, a round key |
/// | `Mark` | 2 | a line that is read by itself: what joins two things, the line round one chosen |
/// | `Bar` | 4 | a line that fills: how far a hold has come |
/// | `Wall` | 6 | where nothing goes on |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stroke {
    /// 1px: a box's edge, a rule between two things.
    Hair,
    /// 1.5px: a ring, such as the focus or a round key's.
    Line,
    /// 2px: a line that is read by itself, such as what joins two things or the line round one chosen.
    Mark,
    /// 4px: a line that fills, such as how far a hold has come.
    Bar,
    /// 6px: where nothing goes on.
    Wall,
}

impl Stroke {
    /// Every step, from the thinnest.
    pub const ALL: [Self; 5] = [Self::Hair, Self::Line, Self::Mark, Self::Bar, Self::Wall];

    /// The step's name in `web/line.css`: `hair` in `--stroke-hair`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hair => "hair",
            Self::Line => "line",
            Self::Mark => "mark",
            Self::Bar => "bar",
            Self::Wall => "wall",
        }
    }

    /// The line's thickness in pixels.
    pub const fn px(self) -> f32 {
        match self {
            Self::Hair => 1.,
            Self::Line => 1.5,
            Self::Mark => 2.,
            Self::Bar => 4.,
            Self::Wall => 6.,
        }
    }
}

/// Hatching: lines at 45 degrees over what is not there, or not yet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Hatch;

impl Hatch {
    /// From one line to the next, across them, in pixels.
    pub const PERIOD: f32 = 6.;
    /// How thick a line is where the hatching is the ground of a thing, in pixels.
    pub const LINE: f32 = 1.4;
}

/// How large a dot is, by what it says: its diameter in half steps of the lattice the dots stand on.
///
/// The lattice is at 45 degrees, as hatching is: along a row a dot stands every second half step, and in the next row,
/// half a step down, half way between those. So what is drawn in dots is told apart by which dots are there, not by
/// colour alone.
///
/// | Step | Half steps | Dot |
/// | --- | --- | --- |
/// | `Field` | 0.36 | the field nothing stands in |
/// | `Edge` | 0.5 | the edge of a place that is free |
/// | `Lit` | 0.6 | what is there |
/// | `Hatched` | 0.68 | what is away: fewer dots, quieter, so a little larger |
/// | `Swollen` | 2 | right under the pointer, where the dots run together |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Dot {
    /// 0.36 of a half step: the field nothing stands in.
    Field,
    /// 0.5: the edge of a place that is free.
    Edge,
    /// 0.6: what is there.
    Lit,
    /// 0.68: what is away, drawn as hatching.
    Hatched,
    /// 2: right under the pointer, where the dots run together.
    Swollen,
}

impl Dot {
    /// Every step, from the smallest.
    pub const ALL: [Self; 5] = [
        Self::Field,
        Self::Edge,
        Self::Lit,
        Self::Hatched,
        Self::Swollen,
    ];

    /// The step's name in `web/line.css`: `lit` in `--dot-lit`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Field => "field",
            Self::Edge => "edge",
            Self::Lit => "lit",
            Self::Hatched => "hatched",
            Self::Swollen => "swollen",
        }
    }

    /// The dot's diameter, in half steps of its lattice.
    pub const fn share(self) -> f32 {
        match self {
            Self::Field => 0.36,
            Self::Edge => 0.5,
            Self::Lit => 0.6,
            Self::Hatched => 0.68,
            Self::Swollen => 2.,
        }
    }
}

/// How long a change takes, by what changes. A change that says nothing takes no time at all, and under the system's
/// Reduce Motion none does.
///
/// | Step | ms | What changes |
/// | --- | --- | --- |
/// | `Answer` | 150 | what answers the pointer: a tip comes, a ring lets go |
/// | `Settle` | 200 | a thing takes its place |
/// | `Slide` | 300 | a page or a box comes in |
/// | `Turn` | 800 | one turn of what is under way |
/// | `Sweep` | 2000 | one sweep of what has just come |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pace {
    /// 150ms: what answers the pointer, such as a tip that comes or a ring that lets go.
    Answer,
    /// 200ms: a thing takes its place.
    Settle,
    /// 300ms: a page or a box comes in.
    Slide,
    /// 800ms: one turn of what is under way.
    Turn,
    /// 2s: one sweep of what has just come.
    Sweep,
}

impl Pace {
    /// Every step, from the quickest.
    pub const ALL: [Self; 5] = [
        Self::Answer,
        Self::Settle,
        Self::Slide,
        Self::Turn,
        Self::Sweep,
    ];

    /// The step's name in `web/line.css`: `answer` in `--pace-answer`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Answer => "answer",
            Self::Settle => "settle",
            Self::Slide => "slide",
            Self::Turn => "turn",
            Self::Sweep => "sweep",
        }
    }

    /// The time in milliseconds.
    pub const fn ms(self) -> u64 {
        match self {
            Self::Answer => 150,
            Self::Settle => 200,
            Self::Slide => 300,
            Self::Turn => 800,
            Self::Sweep => 2000,
        }
    }

    /// The time, as an animation takes it.
    pub const fn duration(self) -> std::time::Duration {
        std::time::Duration::from_millis(self.ms())
    }
}

/// How much of itself a thing keeps while it is not wholly there: its opacity, by why.
///
/// | Step | Share | Thing |
/// | --- | --- | --- |
/// | `Disabled` | 0.45 | a control that does nothing now |
/// | `Faint` | 0.6 | a picture that is no longer how things are |
/// | `Lifted` | 0.8 | what the pointer carries, so what is under it shows |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Fade {
    /// 0.45: a control that does nothing now. Its words need no contrast then, and it says it is disabled.
    Disabled,
    /// 0.6: a picture that is no longer how things are. Not for words, which would fall under the contrast they need.
    Faint,
    /// 0.8: what the pointer carries, so what is under it shows.
    Lifted,
}

impl Fade {
    /// Every step, from what keeps least.
    pub const ALL: [Self; 3] = [Self::Disabled, Self::Faint, Self::Lifted];

    /// The step's name in `web/line.css`: `disabled` in `--fade-disabled`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Faint => "faint",
            Self::Lifted => "lifted",
        }
    }

    /// The share of itself the thing keeps, from 0 to 1.
    pub const fn share(self) -> f32 {
        match self {
            Self::Disabled => 0.45,
            Self::Faint => 0.6,
            Self::Lifted => 0.8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_scale_grows_from_its_first_step() {
        assert!(Radius::ALL.windows(2).all(|two| two[0].px() < two[1].px()));
        assert!(Lift::ALL.windows(2).all(|two| two[0].px() < two[1].px()));
        assert!(Stroke::ALL.windows(2).all(|two| two[0].px() < two[1].px()));
        assert!(Pace::ALL.windows(2).all(|two| two[0].ms() < two[1].ms()));
        assert!(
            Dot::ALL
                .windows(2)
                .all(|two| two[0].share() < two[1].share())
        );
        assert!(
            Fade::ALL
                .windows(2)
                .all(|two| two[0].share() < two[1].share())
        );
    }
}
