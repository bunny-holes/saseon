//! Space: one scale on a 4px grid, Tailwind's that the draft is drawn with, with a name for each use. An app's gaps,
//! paddings and bars stand on its steps as saseon's own parts do, so two screens of an app, or two apps, line up.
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
//! A bar of controls is as tall as the controls with [`Space::Near`] over and under them ([`bar`]).

use gpui::{Styled, px};

/// A step of space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    /// The step in pixels.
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

/// Space by its step on any element that has a style.
pub trait Spacing: Styled + Sized {
    /// The gap between the box's children.
    #[must_use]
    fn gap_by(self, space: Space) -> Self {
        self.gap(px(space.px()))
    }

    /// Padding on every side.
    #[must_use]
    fn pad(self, space: Space) -> Self {
        self.p(px(space.px()))
    }

    /// Padding on the left and the right.
    #[must_use]
    fn pad_x(self, space: Space) -> Self {
        self.px(px(space.px()))
    }

    /// Padding at the top and the bottom.
    #[must_use]
    fn pad_y(self, space: Space) -> Self {
        self.py(px(space.px()))
    }
}

impl<E: Styled> Spacing for E {}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, TestAppContext,
        VisualTestContext, Window, div,
    };

    use super::*;
    use crate::testing;

    /// The scale grows, each step is on the 4px grid but the hair, and the bars hold the controls.
    #[test]
    fn the_scale_is_on_the_grid() {
        let mut table = String::new();
        for space in Space::ALL {
            writeln!(table, "{space:?}  {}", space.px()).expect("a String takes any text");
        }
        insta::assert_snapshot!("scale", table);
        assert!(Space::ALL.windows(2).all(|two| two[0].px() < two[1].px()));
        assert!(Space::ALL[1..].iter().all(|space| space.px() % 4. == 0.));
        assert_eq!(bar(36.), 53.);
        assert_eq!(bar(28.), 45.);
        assert_eq!(bar(16.), 33.);
    }

    /// Three boxes laid out by step: padded and gapped as the steps say.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .debug_selector(|| "row".to_owned())
                .flex()
                .pad(Space::Inset)
                .gap_by(Space::Near)
                .child(div().debug_selector(|| "a".to_owned()).size(px(10.)))
                .child(
                    div()
                        .debug_selector(|| "b".to_owned())
                        .pad_x(Space::Gap)
                        .pad_y(Space::Tight)
                        .child(div().size(px(10.))),
                )
        }
    }

    #[gpui::test]
    fn boxes_stand_on_the_steps(cx: &mut TestAppContext) {
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!("boxes", testing::boxes(&mut window, &["row", "a", "b"]));
    }
}
