//! A field that shows a day, or a span of days, and opens a [`Calendar`] under it to choose one.
//!
//! The field is drawn as a select's is. A press on it, or Return or Space while it has the focus, opens the calendar,
//! which then takes the keys; choosing a day, or the last day of a span, closes it and gives the app
//! [`DatePickerEvent::Change`]. Escape closes it with nothing chosen. With [`DatePicker::presets`], a column of
//! [`DateRangePreset`]s stands beside the calendar: a press on one chooses its day or span at once.
//!
//! ```
//! use gpui::{AppContext as _, Context, Entity, IntoElement, Window};
//! use saseon::date_picker::{DatePicker, DatePickerState};
//!
//! struct View {
//!     due: Entity<DatePickerState>,
//! }
//!
//! impl View {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         Self { due: cx.new(|cx| DatePickerState::new(window, cx)) }
//!     }
//!
//!     fn draw(&self) -> impl IntoElement {
//!         DatePicker::new(&self.due).placeholder("Due")
//!     }
//! }
//! ```

use gpui::{
    App, AppContext as _, Context, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Subscription, Window, anchored, deferred, div,
    prelude::FluentBuilder as _, px, svg,
};

use gpui_base::StyledExt as _;

use crate::button::{Button, ButtonVariants as _, height};
use crate::calendar::{Calendar, CalendarEvent, CalendarState, Date};
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::popover::{GAP, floating};
use crate::theme::{ActiveTheme as _, SANS};
use crate::{Disableable, Sizable, component::Size};

/// What a [`DatePickerState`] tells the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatePickerEvent {
    /// A day, or a whole span, was chosen, or the field was emptied.
    Change(Date),
}

/// A day or a span with a name, chosen with one press beside the calendar, as GPUI Kit's: "Yesterday", "Last 7 days".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateRangePreset {
    label: SharedString,
    date: Date,
}

impl DateRangePreset {
    /// A preset of the day `date`.
    pub fn single(label: impl Into<SharedString>, date: crate::calendar::civil::Date) -> Self {
        Self {
            label: label.into(),
            date: Date::Single(Some(date)),
        }
    }

    /// A preset of the span from `start` to `end`.
    pub fn range(
        label: impl Into<SharedString>,
        start: crate::calendar::civil::Date,
        end: crate::calendar::civil::Date,
    ) -> Self {
        Self {
            label: label.into(),
            date: Date::Range(Some(start), Some(end)),
        }
    }
}

/// The day or span a [`DatePicker`] shows, the calendar it opens and whether that is open.
pub struct DatePickerState {
    calendar: Entity<CalendarState>,
    focus: FocusHandle,
    open: bool,
    date: Date,
    date_format: SharedString,
    _chosen: Subscription,
}

impl DatePickerState {
    /// A picker of one day, with no day chosen.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = cx.new(|cx| CalendarState::new(window, cx));
        let chosen = cx.subscribe_in(
            &calendar,
            window,
            |this: &mut Self, _, event: &CalendarEvent, window, cx| {
                let CalendarEvent::Selected(date) = *event;
                this.date = date;
                this.set_open(false, window, cx);
                cx.emit(DatePickerEvent::Change(date));
            },
        );
        Self {
            calendar,
            focus: cx.focus_handle(),
            open: false,
            date: Date::Single(None),
            date_format: SharedString::new_static("%Y/%m/%d"),
            _chosen: chosen,
        }
    }

    /// A picker of a span of days, with none chosen.
    pub fn range(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut state = Self::new(window, cx);
        state.set_date(Date::Range(None, None), window, cx);
        state
    }

    /// How the field writes a day, as `strftime` does: `%Y/%m/%d` by default.
    #[must_use]
    pub fn date_format(mut self, format: impl Into<SharedString>) -> Self {
        self.date_format = format.into();
        self
    }

    /// The day or span chosen.
    pub fn date(&self) -> Date {
        self.date
    }

    /// Chooses `date`, a day or a span, without telling the app.
    pub fn set_date(&mut self, date: impl Into<Date>, window: &mut Window, cx: &mut Context<Self>) {
        let date = date.into();
        self.date = date;
        self.calendar
            .update(cx, |calendar, cx| calendar.set_date(date, window, cx));
        cx.notify();
    }

    /// Chooses `date`, closes the calendar and tells the app, as a press on a preset does.
    fn choose(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        self.set_date(date, window, cx);
        self.set_open(false, window, cx);
        cx.emit(DatePickerEvent::Change(date));
    }

    /// Empties the field, keeping whether it picks a day or a span, and tells the app.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let empty = match self.date {
            Date::Single(_) => Date::Single(None),
            Date::Range(..) => Date::Range(None, None),
        };
        self.set_date(empty, window, cx);
        cx.emit(DatePickerEvent::Change(empty));
    }

    /// Opens or closes the calendar, and gives the focus to it or back to the field.
    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        let focus = if open {
            self.calendar.read(cx).focus_handle.clone()
        } else {
            self.focus.clone()
        };
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        cx.notify();
    }

    /// The words the field shows: the day, or the span's two ends, in the date format.
    fn shown(&self) -> Option<SharedString> {
        let format = |day: jiff::civil::Date| day.strftime(self.date_format.as_ref()).to_string();
        match self.date {
            Date::Single(Some(day)) => Some(format(day).into()),
            Date::Range(Some(start), end) => {
                Some(format!("{} – {}", format(start), end.map_or_default(format)).into())
            }
            Date::Single(None) | Date::Range(None, _) => None,
        }
    }
}

impl Focusable for DatePickerState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<DatePickerEvent> for DatePickerState {}

/// A date picker: the field of a [`DatePickerState`], and its calendar under it while it is open.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    state: Entity<DatePickerState>,
    size: Size,
    disabled: bool,
    cleanable: bool,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    number_of_months: usize,
    presets: Vec<DateRangePreset>,
    style: StyleRefinement,
}

impl DatePicker {
    /// A picker of `state`'s day.
    pub fn new(state: &Entity<DatePickerState>) -> Self {
        Self {
            id: ("date-picker", state.entity_id()).into(),
            state: state.clone(),
            size: Size::default(),
            disabled: false,
            cleanable: false,
            placeholder: None,
            accessibility_label: None,
            number_of_months: 1,
            presets: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Put `presets` in a column beside the calendar, each a ghost button that chooses its day or span.
    #[must_use]
    pub fn presets(mut self, presets: Vec<DateRangePreset>) -> Self {
        self.presets = presets;
        self
    }

    /// What the field shows while no day is chosen, and its name to a screen reader unless it has its own.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Whether the field shows a button that empties it while a day is chosen.
    #[must_use]
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    /// The field's name to a screen reader.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// How many months the calendar shows side by side, one by default.
    #[must_use]
    pub fn number_of_months(mut self, months: usize) -> Self {
        self.number_of_months = months.max(1);
        self
    }
}

impl Sizable for DatePicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for DatePicker {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for DatePicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (open, focus, calendar, shown) = {
            let state = self.state.read(cx);
            (
                state.open && !self.disabled,
                state.focus.clone(),
                state.calendar.clone(),
                state.shown(),
            )
        };
        let height = height(self.size);
        let small = height < 36.;
        let keyboard = focus_visible(&focus, window);
        let focused = focus.is_focused(window) || open;
        let selector = self.id.to_string();
        let clear = (self.cleanable && shown.is_some() && !self.disabled).then(|| {
            let state = self.state.clone();
            Button::icon_only(
                ElementId::Name(format!("{selector}-clear").into()),
                IconName::Close,
                "Clear",
            )
            .ghost()
            .tab_stop(false)
            .with_size(if small { Size::XSmall } else { Size::Small })
            .on_click(move |_, window, cx| state.update(cx, |state, cx| state.clear(window, cx)))
        });
        let toggle = self.state.clone();
        let trigger = div()
            .id("trigger")
            .debug_selector(move || selector)
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .h(px(height))
            .pl(px(if small { 8. } else { 12. }))
            .pr(px(if small { 4. } else { 8. }))
            .bg(theme.panel())
            .border_1()
            .border_color(if focused { theme.ink() } else { theme.hair() })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(if small { 16. } else { 20. }))
            .when(keyboard, |field| {
                field.child(focus_ring(Cut::default(), theme.ring()))
            })
            .when(!self.disabled, |field| {
                field
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        toggle.update(cx, |state, cx| {
                            // A press outside the open calendar has closed it already: this press does not open it
                            // again.
                            if state.open == open {
                                state.set_open(!open, window, cx);
                            }
                        });
                    })
            })
            .when(self.disabled, |field| field.opacity(0.45))
            .child(
                svg()
                    .flex_none()
                    .path(IconName::Calendar.path())
                    .size(px(16.))
                    .text_color(theme.muted()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(if shown.is_some() {
                        theme.ink()
                    } else {
                        theme.muted()
                    })
                    .children(shown.clone().or_else(|| self.placeholder.clone())),
            )
            .children(clear);
        let popup = open.then(|| {
            let outside = self.state.clone();
            div().absolute().top_full().left_0().child(
                deferred(
                    anchored().snap_to_window_with_margin(px(8.)).child(
                        div().mt(px(GAP)).child(
                            floating(&theme).child(
                                div()
                                    .occlude()
                                    .on_mouse_down_out(move |_, window, cx| {
                                        outside.update(cx, |state, cx| {
                                            state.set_open(false, window, cx);
                                        });
                                    })
                                    .flex()
                                    .when(!self.presets.is_empty(), |popup| {
                                        popup.child(presets(
                                            &self.state,
                                            self.presets,
                                            self.size,
                                            &theme,
                                        ))
                                    })
                                    .child(
                                        Calendar::new(&calendar)
                                            .number_of_months(self.number_of_months)
                                            .with_size(self.size)
                                            .border_0(),
                                    ),
                            ),
                        ),
                    ),
                )
                .with_priority(1),
            )
        });
        let name = self.accessibility_label.or(self.placeholder);
        let keys = self.state.clone();
        let opening = self.state.clone();
        let disabled = self.disabled;
        gpui_base::DatePicker::new(self.id, &focus)
            .open(open)
            .disabled(disabled)
            .on_open_change(move |open, window, cx| {
                opening.update(cx, |state, cx| state.set_open(open, window, cx));
            })
            .when_some(name, gpui::StatefulInteractiveElement::aria_label)
            .when_some(shown, gpui::StatefulInteractiveElement::aria_value)
            .on_key_down(move |event, window, cx| {
                // Return and Space open the calendar from the field; inside the calendar they choose its day.
                let key = event.keystroke.key.as_str();
                if !disabled
                    && !open
                    && matches!(key, "enter" | "space")
                    && keys.read(cx).focus.is_focused(window)
                {
                    keys.update(cx, |state, cx| state.set_open(true, window, cx));
                    cx.stop_propagation();
                }
            })
            .relative()
            .w_full()
            .refine_style(&self.style)
            .child(trigger)
            .children(popup)
    }
}

/// The presets' column: a ghost button for each, a hair line between it and the calendar.
fn presets(
    state: &Entity<DatePickerState>,
    presets: Vec<DateRangePreset>,
    size: Size,
    theme: &crate::theme::Theme,
) -> impl IntoElement {
    div()
        .debug_selector(|| "presets".into())
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(8.))
        .border_r_1()
        .border_color(theme.hair())
        .children(presets.into_iter().enumerate().map(|(at, preset)| {
            let state = state.clone();
            let date = preset.date;
            Button::new(("preset", at))
                .label(preset.label)
                .ghost()
                .tab_stop(false)
                .with_size(if size == Size::Large {
                    Size::Medium
                } else {
                    Size::Small
                })
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.choose(date, window, cx));
                })
        }))
}

#[cfg(test)]
mod tests {
    use gpui::{Render, TestAppContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::calendar::civil;
    use crate::theme::{Scheme, ThemeMode};

    /// An empty field with a placeholder, a chosen day that can be emptied, a span, and one that is open.
    struct Probe {
        empty: Entity<DatePickerState>,
        day: Entity<DatePickerState>,
        span: Entity<DatePickerState>,
        open: Entity<DatePickerState>,
        changed: Vec<String>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let empty = cx.new(|cx| DatePickerState::new(window, cx));
            let day = cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx);
                state.set_date(civil::date(2026, 3, 14), window, cx);
                state
            });
            let span = cx.new(|cx| {
                let mut state = DatePickerState::range(window, cx).date_format("%b %-d");
                state.set_date(
                    (civil::date(2026, 3, 27), civil::date(2026, 4, 3)),
                    window,
                    cx,
                );
                state
            });
            let open = cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx);
                state.set_date(civil::date(2026, 3, 14), window, cx);
                state.open = true;
                state
            });
            cx.subscribe(&empty, |probe: &mut Self, _, event: &DatePickerEvent, _| {
                let DatePickerEvent::Change(date) = event;
                probe.changed.push(date.to_string());
            })
            .detach();
            Self {
                empty,
                day,
                span,
                open,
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
                .child(probe(
                    "empty",
                    160.,
                    DatePicker::new(&self.empty).placeholder("Due"),
                ))
                .child(probe(
                    "day",
                    160.,
                    DatePicker::new(&self.day).cleanable(true),
                ))
                .child(probe("span", 180., DatePicker::new(&self.span).small()))
                .child(probe(
                    "open",
                    160.,
                    DatePicker::new(&self.open).accessibility_label("Start"),
                ))
        }
    }

    /// A box `width` wide holding `picker`, found by `name`.
    fn probe(name: &'static str, width: f32, picker: DatePicker) -> impl IntoElement {
        div()
            .debug_selector(move || name.into())
            .w(px(width))
            .child(picker)
    }

    crate::test::states!(Probe::new, (760., 400.), ["empty", "day", "span", "open"]);

    #[gpui::test]
    fn return_opens_the_calendar_and_its_keys_choose_a_day(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(760.), px(400.)));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        let empty = probe.read_with(&window, |probe, _| probe.empty.clone());
        assert!(empty.read_with(&window, |state, _| state.open));
        for key in ["right", "space"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(!empty.read_with(&window, |state, _| state.open));
        let changed = probe.read_with(&window, |probe, _| probe.changed.clone());
        assert_eq!(changed.len(), 1);
    }

    /// An open picker with a day and a span among its presets.
    mod presets {
        use super::*;

        struct Probe {
            state: Entity<DatePickerState>,
            changed: Vec<String>,
        }

        impl Probe {
            fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
                let state = cx.new(|cx| {
                    let mut state = DatePickerState::range(window, cx).date_format("%b %-d");
                    state.set_date(
                        (civil::date(2026, 3, 9), civil::date(2026, 3, 14)),
                        window,
                        cx,
                    );
                    state.open = true;
                    state
                });
                cx.subscribe(&state, |probe: &mut Self, _, event: &DatePickerEvent, _| {
                    let DatePickerEvent::Change(date) = event;
                    probe.changed.push(date.to_string());
                })
                .detach();
                Self {
                    state,
                    changed: Vec::new(),
                }
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let today = civil::date(2026, 3, 14);
                div()
                    .size_full()
                    .p(px(8.))
                    .bg(cx.theme().ground())
                    .child(probe(
                        "presets",
                        180.,
                        DatePicker::new(&self.state).presets(vec![
                            DateRangePreset::single("Yesterday", civil::date(2026, 3, 13)),
                            DateRangePreset::range("Last 7 days", civil::date(2026, 3, 7), today),
                        ]),
                    ))
            }
        }

        crate::test::states!(Probe::new, (520., 400.), ["presets"]);

        #[gpui::test]
        fn a_preset_chooses_its_day_and_closes_the_calendar(cx: &mut TestAppContext) {
            cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let (probe, mut window) = crate::test::open(cx, Probe::new);
            window.simulate_resize(gpui::size(px(520.), px(400.)));
            window.run_until_parked();
            let column = window
                .debug_bounds("presets")
                .expect("the presets are drawn");
            let first = column.origin + gpui::point(px(24.), px(20.));
            window.simulate_click(first, gpui::Modifiers::none());
            window.run_until_parked();
            let state = probe.read_with(&window, |probe, _| probe.state.clone());
            assert!(!state.read_with(&window, |state, _| state.open));
            let changed = probe.read_with(&window, |probe, _| probe.changed.clone());
            assert_eq!(changed.len(), 1);
        }
    }
}
