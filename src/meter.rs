//! Where a value stands in its range: a level, a load, a signal.

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::draw::Stroke;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// A bar as wide as its parent, filled up to where the value stands in its [`Self::range`]: how
/// much there is of something, such as a battery's charge or a room's loudness. How far a job has come is a
/// [`Progress`](crate::progress::Progress).
///
/// A mark stands at its [`Self::limit`], so the eye sees where that is before the value gets there; past it the bar is in
/// the warning colour. Assistive technology reads it as a meter with its value and its range,
/// or the words of [`Self::value_text`], where a value past its limit says so.
///
/// It is [`Sizable`]: 6, 10, 16 (the default) and 24px high.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::meter::Meter;
///
/// # fn view() -> impl IntoElement {
/// Meter::new("load").accessibility_label("Load").value(72.).limit(80.).value_text("72%")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Meter {
    id: ElementId,
    name: SharedString,
    value: f32,
    range: (f32, f32),
    limit: Option<f32>,
    value_text: Option<SharedString>,
    size: Size,
}

impl Meter {
    /// An empty meter from 0 to 100, with a stable id. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            value: 0.,
            range: (0., 100.),
            limit: None,
            value_text: None,
            size: Size::Medium,
        }
    }

    /// What assistive technology names it: what is measured.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Where the value stands.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// The least and the most it may be: 0 and 100 unless told.
    #[must_use]
    pub fn range(mut self, least: f32, most: f32) -> Self {
        self.range = (least, most);
        self
    }

    /// Warn past `limit`.
    #[must_use]
    pub fn limit(mut self, limit: f32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// What assistive technology reads as the value, such as `72%` or `91%, over the limit`.
    #[must_use]
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// The share of the range `value` stands at.
    fn share(&self, value: f32) -> f32 {
        let (least, most) = self.range;
        if most > least {
            ((value - least) / (most - least)).clamp(0., 1.)
        } else {
            0.
        }
    }
}

impl Sizable for Meter {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// How high the meter is at `size`.
const fn height(size: Size) -> f32 {
    match size {
        Size::XSmall => 6.,
        Size::Small => 10.,
        Size::Medium | Size::Size(_) => 16.,
        Size::Large => 24.,
    }
}

impl RenderOnce for Meter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let high = height(self.size);
        let active = crate::styles::StyleSheet::current(cx)
            .instruments
            .meter
            .unwrap_or(Tone::Ink);
        // Keep the accessible value current. Only the painted bars travel.
        let value = gpui_base::motion::transition(
            (self.id.clone(), "level"),
            self.share(self.value),
            gpui_base::motion::Transition::new(crate::motion::Pace::Settle.duration())
                .ease(crate::motion::standard),
            window,
            cx,
        );
        let limit = self.limit.map(|limit| self.share(limit));
        let (least, most) = self.range;
        let selector = self.id.clone();
        let part = || div().absolute().top_0().bottom_0().rounded_full();
        div()
            .id(self.id)
            .debug_selector(move || selector.to_string())
            .role(Role::Meter)
            .aria_label(self.name)
            .aria_numeric_value(f64::from(self.value.clamp(least, most.max(least))))
            .aria_min_numeric_value(f64::from(least))
            .aria_max_numeric_value(f64::from(most))
            .when_some(
                self.value_text,
                gpui::StatefulInteractiveElement::aria_value,
            )
            .w_full()
            .h(px(high))
            .flex_none()
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(high / 2.))
                    .rounded_full()
                    .bg(theme.hair())
                    .when(value > 0., |bar| {
                        // Over the limit the whole of it says so.
                        let over = limit.is_some_and(|limit| value > limit);
                        let tone = if over { Tone::Warning } else { active };
                        bar.child(part().left_0().w(relative(value)).bg(theme.tone(tone)))
                    })
                    // Where the limit is must be seen before the value gets there.
                    .when_some(limit, |bar, limit| {
                        bar.child(
                            div()
                                .absolute()
                                .left(relative(limit))
                                .top(px(-high / 4.))
                                .h(px(high))
                                .w(px(Stroke::Mark.px()))
                                .ml(px(-Stroke::Mark.px() / 2.))
                                .rounded_full()
                                .bg(theme.muted()),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    /// A value on its way, one near its limit and one past it, a range of its own, and each size.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(10.))
                .w(px(220.))
                .h_full()
                .bg(theme.panel())
                .child(
                    Meter::new("charge")
                        .accessibility_label("Charge")
                        .value(42.)
                        .value_text("42%"),
                )
                .child(
                    Meter::new("load")
                        .accessibility_label("Load")
                        .value(72.)
                        .limit(80.),
                )
                .child(
                    Meter::new("over")
                        .accessibility_label("Load")
                        .value(91.)
                        .limit(80.)
                        .value_text("91%, over the limit"),
                )
                .child(
                    Meter::new("signal")
                        .accessibility_label("Signal")
                        .range(-90., -30.)
                        .value(-60.)
                        .value_text("-60 dBm"),
                )
                .children(
                    [Size::XSmall, Size::Small, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            Meter::new(("size", at))
                                .accessibility_label("Size")
                                .value(50.)
                                .limit(80.)
                                .with_size(size)
                        }),
                )
        }
    }

    crate::test::states!(
        |_, _| Probe,
        (240., 190.),
        ["charge", "load", "over", "signal"]
    );

    #[test]
    fn a_range_of_nothing_is_empty() {
        assert_eq!(Meter::new("nothing").range(5., 5.).value(5.).share(5.), 0.);
    }
}
