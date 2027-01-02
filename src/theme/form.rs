//! Form: how deep a corner is cut, how far a shadow falls, how thick a line is, how close hatching stands, how large a
//! dot is, how long a change takes and how much a thing that is not now keeps of itself. Each step is named by its use, as
//! [`Space`](crate::theme::Space) and [`Step`](crate::theme::Step) are, so an app's own drawing stands beside saseon's parts and a part
//! never picks a number.
//!
//! **A fill is a plate, and a plate has one cut**, at its top right ([`Chamfer`]). A shape that is only a line is
//! square, and so is a mark too small to be cut, under 24px. The window alone keeps two cuts, its top right and its
//! bottom left.
//!
//! **What floats casts its own shape** on what is under it, as far to the right as down and with an edge as hard as its
//! own ([`Lift`]). What stands in the page casts nothing, and no shadow is blurred.
//!
//! `web/line.css` writes the same steps, and a test fails when the two differ.

/// How deep a 45-degree cut goes into a corner, by what is cut.
///
/// | Step | px | Cut from |
/// | --- | --- | --- |
/// | `Key` | 8 | a filled command, a chosen tab or page: what a finger covers |
/// | `Row` | 14 | a row, a card, a notice, a box that floats beside its control |
/// | `Plate` | 22 | the box a window is about, a dialog |
/// | `Window` | 30 | the window itself |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Chamfer {
    /// 8px: a filled command, a chosen tab or page.
    Key,
    /// 14px: a row, a card, a notice, a box that floats beside its control.
    Row,
    /// 22px: the box a window is about, a dialog.
    Plate,
    /// 30px: the window itself.
    Window,
}

impl Chamfer {
    /// Every step, from the shallowest.
    pub const ALL: [Self; 4] = [Self::Key, Self::Row, Self::Plate, Self::Window];

    /// The step's name in `web/line.css`: `key` in `--cut-key`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Row => "row",
            Self::Plate => "plate",
            Self::Window => "window",
        }
    }

    /// How far the cut starts from the corner, along both of its sides, in pixels.
    pub const fn px(self) -> f32 {
        match self {
            Self::Key => 8.,
            Self::Row => 14.,
            Self::Plate => 22.,
            Self::Window => 30.,
        }
    }
}

/// How far a box stands over the window, by what floats: its shadow falls that far to the right and as far down, so at 45
/// degrees, as a cut goes. A cut at the top right then goes on in the shadow along one line.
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

    /// How far the shadow falls to the right, and as far down, in pixels.
    pub const fn px(self) -> f32 {
        match self {
            Self::Float => 10.,
            Self::Dialog => 16.,
        }
    }
}

/// How loud the edges of a window's boxes and controls are.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edges {
    /// Saseon's: a line in the ink round every box, and a hard shadow.
    #[default]
    Ink,
    /// The hairline round a box, a fill under the pointer in place of a line, the ring's colour round the field that is
    /// being written in, and a soft shadow.
    Quiet,
}

/// How thick a line is, by what it says.
///
/// | Step | px | Line |
/// | --- | --- | --- |
/// | `Hair` | 1 | a box's edge, a rule between two things |
/// | `Line` | 1.5 | a ring: the focus, a round key |
/// | `Mark` | 2 | a line that is read by itself: what joins two things, the brackets round one |
/// | `Bar` | 4 | a line that fills: how far a hold has come |
/// | `Wall` | 6 | where nothing goes on |
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stroke {
    /// 1px: a box's edge, a rule between two things.
    Hair,
    /// 1.5px: a ring, such as the focus or a round key's.
    Line,
    /// 2px: a line that is read by itself, such as what joins two things or the brackets round one.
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
        assert!(Chamfer::ALL.windows(2).all(|two| two[0].px() < two[1].px()));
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
