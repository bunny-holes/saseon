//! A line between groups of things, across or down.

use gpui::{
    App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::a11y::static_text;
use crate::space::Space;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};

/// GPUI Kit's `Separator` in saseon's lines: a 1px line in the hair across the width it is given, or down its height
/// ([`Self::vertical`]); dashed with [`Self::dashed`]. A [`Self::label`] stands in the middle of a line across, in the
/// mono face and muted, the line on both sides of it. It says nothing to assistive technology but its label.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::separator::Separator;
///
/// # fn view() -> impl IntoElement {
/// Separator::horizontal().label("Or")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Separator {
    axis: Axis,
    dashed: bool,
    label: Option<SharedString>,
    color: crate::theme::Color,
    style: gpui::StyleRefinement,
}

impl Separator {
    /// A line down the height it is given.
    pub fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            dashed: false,
            label: None,
            color: Tone::Hair.into(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// A line across the width it is given.
    pub fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            ..Self::vertical()
        }
    }

    /// A dashed line down.
    pub fn vertical_dashed() -> Self {
        Self::vertical().dashed()
    }

    /// A dashed line across.
    pub fn horizontal_dashed() -> Self {
        Self::horizontal().dashed()
    }

    /// Words in the middle of a line across.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The tone of the line, the hair unless told: GPUI Kit's `color`, which saseon takes from the theme.
    #[must_use]
    pub fn color(mut self, color: impl Into<crate::theme::Color>) -> Self {
        self.color = color.into();
        self
    }

    /// Draws the line dashed.
    #[must_use]
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Separator {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let color = self.color.resolve(&theme);
        let dashed = self.dashed;
        let line = move || {
            div()
                .flex_1()
                .when(dashed, gpui::Styled::border_dashed)
                .border_color(color)
        };
        match self.axis {
            Axis::Vertical => line()
                .debug_selector(|| "separator".to_owned())
                .h_full()
                .w(px(1.))
                .flex_none()
                .border_l_1()
                .refine_style(&self.style)
                .into_any_element(),
            Axis::Horizontal => {
                let row = div()
                    .debug_selector(|| "separator".to_owned())
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_by(Space::Near)
                    .refine_style(&self.style)
                    .child(line().border_t_1());
                match self.label {
                    Some(label) => row
                        .child(static_text(
                            ElementId::Name(format!("separator: {label}").into()),
                            label.clone(),
                            div()
                                .flex_none()
                                .step(Step::Mono)
                                .tone(Tone::Muted, &theme)
                                .child(label),
                        ))
                        .child(line().border_t_1())
                        .into_any_element(),
                    None => row.into_any_element(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(Separator::horizontal())
                .child(Separator::horizontal().label("Or"))
                .child(Separator::horizontal_dashed())
                .child(
                    div()
                        .flex()
                        .h(px(24.))
                        .gap(px(8.))
                        .child("One")
                        .child(Separator::vertical())
                        .child("Two")
                        .child(Separator::vertical_dashed().color(Tone::Muted))
                        .child("Three"),
                )
        }
    }

    /// The line fills what its margins leave of a column, and what its edges leave when it is placed by them.
    #[gpui::test]
    fn a_horizontal_line_keeps_inside_its_margins(cx: &mut gpui::TestAppContext) {
        struct Inset(bool);

        impl Render for Inset {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let line = Separator::horizontal();
                let line = if self.0 {
                    line.absolute().left(px(8.)).right(px(8.))
                } else {
                    line.mx(px(8.))
                };
                div().relative().flex().flex_col().size_full().child(line)
            }
        }

        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        for placed in [false, true] {
            let (_, window) = cx.add_window_view(move |_, _| Inset(placed));
            window.simulate_resize(gpui::size(px(240.), px(120.)));
            window.run_until_parked();
            let line = window.debug_bounds("separator").expect("the line is drawn");
            assert_eq!((line.left(), line.right()), (px(8.), px(232.)), "{placed}");
        }
    }

    crate::test::states!(|_, _| Probe, (240., 120.), ["separator"]);
}
