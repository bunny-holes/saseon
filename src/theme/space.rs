//! Space: one scale on a 4px grid, Tailwind's that the draft is drawn with, with a name for each use. An app's gaps,
//! paddings and bars stand on its steps as saseon's own parts do, so two screens of an app, or two apps, line up.
//!
//! Every step grows with the text ([`unit`]). The table has them at the default text size.
//!
//! | Step | px | Tailwind | Use |
//! | --- | --- | --- | --- |
//! | `Hair` | 2 | `0.5` | a mark against what it marks |
//! | `Tight` | 4 | `1` | an icon and its words; a line and the line it explains |
//! | `Near` | 8 | `2` | controls in a row; the lines of a group |
//! | `Gap` | 12 | `3` | the cards of a grid; a heading and what it heads |
//! | `Inset` | 16 | `4` | inside a box; groups in a row |
//! | `Margin` | 20 | `5` | the page's edge, where the window bar starts its own |
//! | `Section` | 24 | `6` | the sections of a page |
//! | `Wide` | 32 | `8` | round what stands alone, such as an empty page's words |
//!
//! A bar of controls is as tall as the controls with [`Space::Near`] over and under them ([`bar`]). An element takes a
//! step by saseon's `ThemeStyled`'s `gap_by`, `pad`, `pad_x` and `pad_y`.

use crate::component::Size;
use gpui::{AbsoluteLength, Pixels, Rems, Window, px, rems};

/// A measure given in pixels at the default text size of 16px, which grows and shrinks with the text: a zoomed window
/// keeps a control as far from its words as an unzoomed one does. Only a line, a cut, a drawing and a place under the
/// pointer are measured in `px`.
pub fn unit(pixels: f32) -> Rems {
    rems(pixels / 16.)
}

/// [`unit`] in the pixels of `window` as it is now, for what is compared with a place or a size in the window.
pub(crate) fn unit_in(window: &Window, pixels: f32) -> Pixels {
    unit(pixels).to_pixels(window.rem_size())
}

/// `measure` of a control drawn at `size`: a [`unit`], or pixels for a size the app gave in pixels, as GPUI Kit's.
pub(crate) fn sized(size: Size, measure: f32) -> AbsoluteLength {
    match size {
        Size::Size(_) => px(measure).into(),
        _ => unit(measure).into(),
    }
}

/// A step of space.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Space {
    /// 2px: a mark against what it marks.
    Hair,
    /// 4px: an icon and its words; a line and the line it explains.
    Tight,
    /// 8px: controls in a row; the lines of a group.
    Near,
    /// 12px: the cards of a grid; a heading and what it heads.
    Gap,
    /// 16px: inside a box; groups in a row.
    Inset,
    /// 20px: the page's edge, where the window bar starts its own.
    Margin,
    /// 24px: the sections of a page.
    Section,
    /// 32px: round what stands alone, such as an empty page's words.
    Wide,
}

impl Space {
    /// Every step, from the smallest.
    pub const ALL: [Self; 8] = [
        Self::Hair,
        Self::Tight,
        Self::Near,
        Self::Gap,
        Self::Inset,
        Self::Margin,
        Self::Section,
        Self::Wide,
    ];

    /// The step in pixels at the default text size: an element takes it as a [`unit`].
    pub const fn px(self) -> f32 {
        match self {
            Self::Hair => 2.,
            Self::Tight => 4.,
            Self::Near => 8.,
            Self::Gap => 12.,
            Self::Inset => 16.,
            Self::Margin => 20.,
            Self::Section => 24.,
            Self::Wide => 32.,
        }
    }
}

/// The height of a bar that holds controls `control` pixels tall: [`Space::Near`] over and under them, and a 1px rule.
/// A bar of regular buttons is 53px, of small ones 45px, of a line of small text 33px.
pub const fn bar(control: f32) -> f32 {
    control + 2. * Space::Near.px() + 1.
}
