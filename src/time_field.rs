//! A time of day typed and stepped a part at a time: the hour, the minute, the second and the half of the day.
//!
//! The field is drawn as an input is, and the part the keys edit is the text field's selection. The keys are the
//! behaviour layer's: digits type the part, ↑ and ↓ step it, ← and → and Tab go between the parts, Backspace empties it.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, Window};
//! use saseon::time_field::{TimeField, TimeFieldState};
//!
//! struct View {
//!     start: Entity<TimeFieldState>,
//! }
//!
//! impl View {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         Self { start: cx.new(|cx| TimeFieldState::new(window, cx)) }
//!     }
//!
//!     fn draw(&self) -> impl IntoElement {
//!         TimeField::new(&self.start)
//!     }
//! }
//! ```

use gpui::{
    App, ElementId, Entity, Focusable as _, FontWeight, IntoElement, ParentElement as _,
    RenderOnce, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::{StyledExt as _, TimeField as BaseTimeField};

pub use gpui_base::{HourCycle, TimeFieldEvent, TimeFieldState, TimePrecision, TimeSegment};

use crate::button::height;
use crate::draw::{Cut, Fade, focus_ring, focus_visible};
use crate::styled::ThemeStyled as _;
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, SANS};
use crate::{Disableable, Sizable, component::Size};

/// A time field: the parts of a [`TimeFieldState`]'s time in a box drawn as an input is.
#[derive(IntoElement)]
pub struct TimeField {
    id: ElementId,
    state: Entity<TimeFieldState>,
    size: Size,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl TimeField {
    /// A field for `state`'s time.
    pub fn new(state: &Entity<TimeFieldState>) -> Self {
        Self {
            id: ("time-field", state.entity_id()).into(),
            state: state.clone(),
            size: Size::default(),
            disabled: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }
}

impl TimeField {
    /// Whether the time is wrong, as GPUI Kit's: the field is lined in the danger tone.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Sizable for TimeField {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for TimeField {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for TimeField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let height = height(self.size);
        let small = height < 36.;
        let focus = self.state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let disabled = self.disabled;
        let field = BaseTimeField::new(self.id, &self.state)
            .disabled(disabled)
            .render_segment(move |segment, state, _, _| {
                segment
                    .px(unit(2.))
                    .when(state.is_selected(), |segment| {
                        segment.fill(Fill::Selection, &theme)
                    })
                    .into_any_element()
            })
            .flex()
            .items_center()
            .h(sized(self.size, height))
            .px(unit(if small { 6. } else { 10. }))
            .bg(theme.panel())
            .rounded(crate::draw::field_radius(cx))
            .border_1()
            .border_color(if self.invalid {
                theme.danger(crate::theme::Danger::Tone)
            } else {
                theme.field_edge(focused)
            })
            .text_color(theme.ink())
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(unit(if small { 12. } else { 14. }))
            .line_height(unit(if small { 16. } else { 20. }))
            .tabular()
            .when(disabled, |field| field.fade(Fade::Disabled));
        // The behaviour layer's field takes no children: the ring goes round it from a box of its size.
        div()
            .relative()
            .flex_none()
            .refine_style(&self.style)
            .child(field)
            .when(keyboard && !theme.is_quiet(), |field| {
                field.child(focus_ring(Cut::default(), theme.ring()))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, InteractiveElement as _, Render, TestAppContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};
    use gpui::px;

    /// A time to the minute, one to the second on a twelve-hour clock, small, and one that cannot be edited.
    struct Probe {
        minute: Entity<TimeFieldState>,
        second: Entity<TimeFieldState>,
        fixed: Entity<TimeFieldState>,
        changed: Vec<String>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let minute = cx.new(|cx| {
                let mut state = TimeFieldState::new(window, cx);
                state.set_time(jiff::civil::time(9, 30, 0, 0), window, cx);
                state
            });
            let second = cx.new(|cx| {
                let mut state = TimeFieldState::new(window, cx)
                    .precision(TimePrecision::Second)
                    .hour_cycle(HourCycle::H12);
                state.set_time(jiff::civil::time(18, 5, 42, 0), window, cx);
                state
            });
            let fixed = cx.new(|cx| TimeFieldState::new(window, cx));
            cx.subscribe(&minute, |probe: &mut Self, _, event: &TimeFieldEvent, _| {
                let TimeFieldEvent::Change(time) = event;
                probe.changed.push(time.to_string());
            })
            .detach();
            Self {
                minute,
                second,
                fixed,
                changed: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(
                    div()
                        .debug_selector(|| "minute".into())
                        .child(TimeField::new(&self.minute)),
                )
                .child(
                    div()
                        .debug_selector(|| "second".into())
                        .child(TimeField::new(&self.second).small()),
                )
                .child(
                    div()
                        .debug_selector(|| "disabled".into())
                        .child(TimeField::new(&self.fixed).disabled(true)),
                )
        }
    }

    crate::test::states!(Probe::new, (420., 60.), ["minute", "second", "disabled"]);

    #[gpui::test]
    fn the_keys_step_and_type_the_parts(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(420.), px(60.)));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        for key in ["up", "right", "4", "5"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let changed = probe.read_with(&window, |probe, _| probe.changed.clone());
        assert_eq!(changed.last().map(String::as_str), Some("10:45:00"));
    }
}
