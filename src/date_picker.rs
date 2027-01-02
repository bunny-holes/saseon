//! A field that shows a day, or a span of days, and opens a [`Calendar`] under it to choose one.
//!
//! The field is drawn as a select's is. A press on it, or Return or Space while it has the focus, opens the calendar,
//! which then takes the keys; choosing a day, or the last day of a span, closes it and gives the app
//! [`DatePickerEvent::Change`]. Escape closes it with nothing chosen. With [`DatePicker::presets`], a column of
//! [`DateRangePreset`]s stands beside the calendar: a press on one chooses its day or span at once. With
//! [`DatePickerState::time_precision`] a [`TimeField`] stands under the calendar too: a day chosen keeps it open for the
//! time, each change is told as it happens, and a press on the chosen day again closes it.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, Window};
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

use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Subscription, Window, anchored, deferred, div,
    prelude::FluentBuilder as _, px, svg,
};
use jiff::civil;

use gpui_base::StyledExt as _;

use crate::button::{Button, ButtonVariants as _, height};
use crate::calendar::{Calendar, CalendarEvent, CalendarState, Date, Matcher};
use crate::draw::{Cut, Fade, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::popover::{GAP, floating};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, SANS, floats};
use crate::time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision};
use crate::{Disableable, Sizable, component::Size};

/// What a [`DatePickerState`] tells the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatePickerEvent {
    /// A day, or a whole span, was chosen, or the field was emptied; with a time precision, also each change of the
    /// day or the time while the calendar is open. The days come with their times ([`DateTime::date`] has the days
    /// alone).
    Change(DateTime),
}

/// The value of a [`DatePicker`], as GPUI Kit's: the day or the span's days, each with its time of day, which is the
/// picker's [`DatePickerState::default_time`] (midnight unless told) where it edits no time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateTime {
    /// One day and its time, or none.
    Single(Option<civil::DateTime>),
    /// A span's two ends, each or both missing while it is chosen.
    Range(Option<civil::DateTime>, Option<civil::DateTime>),
}

impl From<civil::DateTime> for DateTime {
    fn from(value: civil::DateTime) -> Self {
        Self::Single(Some(value))
    }
}

impl From<(civil::DateTime, civil::DateTime)> for DateTime {
    fn from((start, end): (civil::DateTime, civil::DateTime)) -> Self {
        Self::Range(Some(start), Some(end))
    }
}

impl DateTime {
    /// Whether a day is chosen.
    pub fn is_some(&self) -> bool {
        self.date().is_some()
    }

    /// Whether the day, or both ends of the span, are chosen.
    pub fn is_complete(&self) -> bool {
        self.date().is_complete()
    }

    /// The day, or the span's start.
    pub fn start(&self) -> Option<civil::DateTime> {
        match self {
            Self::Single(start) | Self::Range(start, _) => *start,
        }
    }

    /// The span's end; a single day has none.
    pub fn end(&self) -> Option<civil::DateTime> {
        match self {
            Self::Range(_, end) => *end,
            Self::Single(_) => None,
        }
    }

    /// The days without their times.
    pub fn date(&self) -> Date {
        match self {
            Self::Single(day) => Date::Single(day.map(civil::DateTime::date)),
            Self::Range(start, end) => Date::Range(
                start.map(civil::DateTime::date),
                end.map(civil::DateTime::date),
            ),
        }
    }

    /// The value written by `format`, as `strftime` does, a span's ends joined by ` - `; nothing while it is not
    /// complete.
    pub fn format(&self, format: &str) -> Option<SharedString> {
        match self {
            Self::Single(Some(day)) => Some(day.strftime(format).to_string().into()),
            Self::Range(Some(start), Some(end)) => {
                Some(format!("{} - {}", start.strftime(format), end.strftime(format)).into())
            }
            Self::Single(None) | Self::Range(..) => None,
        }
    }
}

/// A day or a span with a name, chosen with one press beside the calendar, as GPUI Kit's: "Yesterday", "Last 7 days".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateRangePreset {
    label: SharedString,
    value: DateTime,
    timed: bool,
}

impl DateRangePreset {
    /// A preset of the day `date`.
    pub fn single(label: impl Into<SharedString>, date: civil::Date) -> Self {
        Self {
            label: label.into(),
            value: DateTime::Single(Some(date.to_datetime(civil::Time::midnight()))),
            timed: false,
        }
    }

    /// A preset of a day and its time, or of a span's, as GPUI Kit's `DateRangePreset::date_time`.
    pub fn date_time(label: impl Into<SharedString>, value: impl Into<DateTime>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            timed: true,
        }
    }

    /// A preset of the span from `start` to `end`.
    pub fn range(label: impl Into<SharedString>, start: civil::Date, end: civil::Date) -> Self {
        let midnight = civil::Time::midnight();
        Self {
            label: label.into(),
            value: DateTime::Range(
                Some(start.to_datetime(midnight)),
                Some(end.to_datetime(midnight)),
            ),
            timed: false,
        }
    }
}

/// The day or span a [`DatePicker`] shows, with its times, the calendar it opens and whether that is open.
pub struct DatePickerState {
    calendar: Entity<CalendarState>,
    time_field: Entity<TimeFieldState>,
    focus: FocusHandle,
    open: bool,
    date: Date,
    date_format: Option<SharedString>,
    date_formatter: Option<Box<dyn Fn(DateTime) -> SharedString>>,
    number_of_months: Option<usize>,
    disabled: Option<Rc<Matcher>>,
    /// The time it edits to, or none where it edits days alone.
    precision: Option<TimePrecision>,
    hour_cycle: HourCycle,
    default_time: civil::Time,
    start_time: civil::Time,
    end_time: civil::Time,
    /// Whether the time field has the picker's precision, hour cycle and time, which builders cannot give it.
    pushed: bool,
    /// The years the calendar's year view goes through, where the app says.
    years: Option<(i32, i32)>,
    _timed: Subscription,
}

impl DatePickerState {
    /// A picker of one day, with no day chosen.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let calendar = Self::calendar(Date::Single(None), None, window, cx);
        let time_field = cx.new(|cx| TimeFieldState::new(window, cx));
        let timed = cx.subscribe(
            &time_field,
            |this: &mut Self, _, event: &TimeFieldEvent, cx| {
                let TimeFieldEvent::Change(time) = *event;
                this.start_time = time;
                this.tell(cx);
            },
        );
        Self {
            calendar,
            time_field,
            focus: cx.focus_handle(),
            open: false,
            date: Date::Single(None),
            date_format: None,
            date_formatter: None,
            number_of_months: None,
            disabled: None,
            precision: None,
            hour_cycle: HourCycle::default(),
            default_time: civil::Time::midnight(),
            start_time: civil::Time::midnight(),
            end_time: civil::Time::midnight(),
            pushed: false,
            years: None,
            _timed: timed,
        }
    }

    /// A calendar on `date` that tells the picker the day chosen in it.
    fn calendar(
        date: Date,
        years: Option<(i32, i32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<CalendarState> {
        let calendar = cx.new(|cx| {
            let mut calendar = CalendarState::new(window, cx);
            if let Some(years) = years {
                calendar.set_year_range(years, cx);
            }
            calendar.set_date(date, window, cx);
            calendar
        });
        cx.subscribe_in(
            &calendar,
            window,
            |this: &mut Self, _, event: &CalendarEvent, window, cx| {
                let CalendarEvent::Selected(date) = *event;
                this.picked(date, window, cx);
            },
        )
        .detach();
        calendar
    }

    /// A picker of a span of days, with none chosen.
    pub fn range(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut state = Self::new(window, cx);
        state.set_date(Date::Range(None, None), window, cx);
        state
    }

    /// How the field writes a day, as `strftime` does: `%Y/%m/%d` by default, followed by the time where it edits one
    /// (`%H:%M`, or `%I:%M %p` on a twelve-hour clock).
    #[must_use]
    pub fn date_format(mut self, format: impl Into<SharedString>) -> Self {
        self.date_format = Some(format.into());
        self.date_formatter = None;
        self
    }

    /// Write a complete selection with the given formatter. Empty and partial selections show the placeholder.
    /// If both this and [`Self::date_format`] are set, the last one wins.
    #[must_use]
    pub fn date_formatter<S: Into<SharedString> + 'static>(
        mut self,
        format: impl Fn(DateTime) -> S + 'static,
    ) -> Self {
        self.date_format = None;
        self.date_formatter = Some(Box::new(move |date| format(date).into()));
        self
    }

    /// Edit the time of day as well as the day, down to `precision`, as GPUI Kit's: a day chosen keeps the calendar
    /// open for the time, and each change is told as it happens. A span is edited in days alone.
    #[must_use]
    pub fn time_precision(mut self, precision: TimePrecision) -> Self {
        self.precision = Some(precision);
        self.default_time = precision.truncate(self.default_time);
        self.start_time = precision.truncate(self.start_time);
        self.end_time = precision.truncate(self.end_time);
        self.pushed = false;
        self
    }

    /// How the time field counts hours: 0 to 23 by default.
    #[must_use]
    pub fn hour_cycle(mut self, hour_cycle: HourCycle) -> Self {
        self.hour_cycle = hour_cycle;
        self.pushed = false;
        self
    }

    /// The time a day has before it is edited: midnight unless told.
    #[must_use]
    pub fn default_time(mut self, time: civil::Time) -> Self {
        let time = self.truncate(time);
        self.default_time = time;
        self.start_time = time;
        self.end_time = time;
        self.pushed = false;
        self
    }

    /// How many months the calendar shows side by side, unless the [`DatePicker`] says.
    #[must_use]
    pub fn number_of_months(mut self, months: usize) -> Self {
        self.number_of_months = Some(months.max(1));
        self
    }

    /// The days that cannot be chosen, as GPUI Kit's: weekdays (`vec![0, 6]`), a span, or a test.
    #[must_use]
    pub fn disabled_matcher(mut self, disabled: impl Into<Matcher>) -> Self {
        self.disabled = Some(Rc::new(disabled.into()));
        self
    }

    /// The years the calendar's year view goes through, `end` not among them: fifty years either side of this one by
    /// default.
    pub fn set_year_range(&mut self, range: (i32, i32), cx: &mut Context<Self>) {
        self.years = Some(range);
        self.calendar
            .update(cx, |calendar, cx| calendar.set_year_range(range, cx));
    }

    /// The day or span chosen.
    pub fn date(&self) -> Date {
        self.date
    }

    /// The day or span chosen, with their times.
    pub fn date_time(&self) -> DateTime {
        match self.date {
            Date::Single(day) => DateTime::Single(day.map(|day| day.to_datetime(self.start_time))),
            Date::Range(start, end) => DateTime::Range(
                start.map(|day| day.to_datetime(self.start_time)),
                end.map(|day| day.to_datetime(self.end_time)),
            ),
        }
    }

    /// Chooses `date`, a day or a span, keeping the time, without telling the app.
    pub fn set_date(&mut self, date: impl Into<Date>, window: &mut Window, cx: &mut Context<Self>) {
        let date = date.into();
        self.date = date;
        self.calendar
            .update(cx, |calendar, cx| calendar.set_date(date, window, cx));
        cx.notify();
    }

    /// Chooses the days and their times, without telling the app.
    pub fn set_date_time(
        &mut self,
        value: impl Into<DateTime>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.into();
        let start = value
            .start()
            .map_or(self.default_time, civil::DateTime::time);
        let end = value.end().map_or(start, civil::DateTime::time);
        self.start_time = self.truncate(start);
        self.end_time = self.truncate(end);
        self.push(window, cx);
        self.set_date(value.date(), window, cx);
    }

    /// The precision it edits times to now: none for a span.
    fn edited_precision(&self) -> Option<TimePrecision> {
        self.precision.filter(|_| self.date.is_single())
    }

    fn truncate(&self, time: civil::Time) -> civil::Time {
        self.precision
            .map_or(time, |precision| precision.truncate(time))
    }

    /// Gives the time field the picker's precision, hour cycle and time. An edit in the field comes back by its event,
    /// so this runs only when the picker's own time changes.
    fn push(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (precision, hour_cycle, time) = (
            self.precision.unwrap_or_default(),
            self.hour_cycle,
            self.start_time,
        );
        self.time_field.update(cx, |field, cx| {
            field.set_precision(precision, window, cx);
            field.set_hour_cycle(hour_cycle, window, cx);
            field.set_time(time, window, cx);
        });
        self.pushed = true;
    }

    /// Gives the calendar and the time field what builders could not before they are drawn.
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let disabled = self.disabled.clone();
        self.calendar.update(cx, |calendar, _| {
            calendar.set_disabled_matcher_shared(disabled);
        });
        if !self.pushed {
            self.push(window, cx);
        }
    }

    /// Tells the app the value, once the day or the span is whole.
    fn tell(&mut self, cx: &mut Context<Self>) {
        if self.date.is_complete() {
            cx.emit(DatePickerEvent::Change(self.date_time()));
        }
        cx.notify();
    }

    /// A day, or a span's last, chosen in the calendar: it closes and tells the app, unless it edits a time too,
    /// where it stays open for it and a press on the chosen day closes it.
    fn picked(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        if self.edited_precision().is_some() {
            if date == self.date {
                self.set_open(false, window, cx);
            } else {
                self.date = date;
                self.tell(cx);
            }
            return;
        }
        self.date = date;
        self.set_open(false, window, cx);
        cx.emit(DatePickerEvent::Change(self.date_time()));
    }

    /// Chooses a preset, closes the calendar and tells the app.
    fn choose(
        &mut self,
        preset: DateTime,
        timed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if timed {
            self.set_date_time(preset, window, cx);
        } else {
            self.set_date(preset.date(), window, cx);
        }
        self.set_open(false, window, cx);
        cx.emit(DatePickerEvent::Change(self.date_time()));
    }

    /// Empties the field, keeping whether it picks a day or a span, and tells the app.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let empty = match self.date {
            Date::Single(_) => Date::Single(None),
            Date::Range(..) => Date::Range(None, None),
        };
        self.start_time = self.default_time;
        self.end_time = self.default_time;
        self.push(window, cx);
        self.set_date(empty, window, cx);
        cx.emit(DatePickerEvent::Change(self.date_time()));
    }

    /// Opens or closes the calendar, and gives the focus to it or back to the field.
    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open && !self.open {
            // A new one each time, on what the field shows: the behaviour layer's keeps the month it was left on, the
            // day the arrow keys had gone to and the first day of a span, for as long as it lives.
            self.calendar = Self::calendar(self.date, self.years, window, cx);
        }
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
        if let Some(write) = &self.date_formatter {
            return match self.date_time() {
                date @ (DateTime::Single(Some(_)) | DateTime::Range(Some(_), Some(_))) => {
                    Some(write(date))
                }
                _ => None,
            };
        }
        let pattern: SharedString = match (&self.date_format, self.edited_precision()) {
            (Some(format), _) => format.clone(),
            (None, Some(precision)) => {
                format!("%Y/%m/%d {}", precision.format(self.hour_cycle)).into()
            }
            (None, None) => SharedString::new_static("%Y/%m/%d"),
        };
        let format = |day: civil::DateTime| day.strftime(pattern.as_ref()).to_string();
        match self.date_time() {
            DateTime::Single(Some(day)) => Some(format(day).into()),
            DateTime::Range(Some(start), end) => {
                Some(format!("{} – {}", format(start), end.map_or_default(format)).into())
            }
            DateTime::Single(None) | DateTime::Range(None, _) => None,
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
    appearance: bool,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    number_of_months: Option<usize>,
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
            appearance: true,
            placeholder: None,
            accessibility_label: None,
            number_of_months: None,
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

    /// How many months the calendar shows side by side: the state's, or one.
    #[must_use]
    pub fn number_of_months(mut self, months: usize) -> Self {
        self.number_of_months = Some(months.max(1));
        self
    }

    /// Whether the field is drawn as a box, as GPUI Kit's: without, it has no fill and no line, for a box of the app's
    /// own around it; the focus ring still goes round it.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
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
        self.state.update(cx, |state, cx| state.sync(window, cx));
        let (open, focus, calendar, shown, months, time_field) = {
            let state = self.state.read(cx);
            (
                state.open && !self.disabled,
                state.focus.clone(),
                state.calendar.clone(),
                state.shown(),
                self.number_of_months
                    .or(state.number_of_months)
                    .unwrap_or(1),
                state.edited_precision().map(|_| state.time_field.clone()),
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
            .gap(unit(8.))
            .w_full()
            .h(sized(self.size, height))
            .pl(unit(if small { 8. } else { 12. }))
            .pr(unit(if small { 4. } else { 8. }))
            .when(self.appearance, |field| {
                field
                    .bg(theme.panel())
                    .rounded(crate::draw::field_radius(cx))
                    .border_1()
                    .border_color(theme.field_edge(focused))
            })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(unit(if small { 12. } else { 14. }))
            .line_height(unit(if small { 16. } else { 20. }))
            .when(keyboard && !theme.is_quiet(), |field| {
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
            .when(self.disabled, |field| field.opacity(Fade::Disabled.share()))
            .child(
                svg()
                    .flex_none()
                    .path(IconName::Calendar.path())
                    .size(unit(16.))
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
            let theme = theme.floating();
            let outside = self.state.clone();
            div().absolute().top_full().left_0().child(
                deferred(
                    anchored().snap_to_window_with_margin(px(8.)).child(
                        div().mt(unit(GAP)).child(floats(
                            floating(&theme, cx).child(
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
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                Calendar::new(&calendar)
                                                    .number_of_months(months)
                                                    .with_size(self.size)
                                                    .border_0(),
                                            )
                                            .when_some(time_field, |column, field| {
                                                column.child(
                                                    div()
                                                        .debug_selector(|| "time".into())
                                                        .flex()
                                                        .justify_center()
                                                        .p(unit(8.))
                                                        .border_t_1()
                                                        .border_color(theme.hair())
                                                        .child(
                                                            TimeField::new(&field)
                                                                .with_size(self.size),
                                                        ),
                                                )
                                            }),
                                    ),
                            ),
                        )),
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
        .gap(unit(4.))
        .p(unit(8.))
        .border_r_1()
        .border_color(theme.hair())
        .children(presets.into_iter().enumerate().map(|(at, preset)| {
            let state = state.clone();
            let (value, timed) = (preset.value, preset.timed);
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
                    state.update(cx, |state, cx| state.choose(value, timed, window, cx));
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
                let DatePickerEvent::Change(value) = event;
                probe.changed.push(value.date().to_string());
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

    /// Closed with nothing chosen, the calendar keeps nothing: not the month, nor the day the arrow keys had gone to,
    /// nor the first day of a span.
    #[gpui::test]
    fn the_calendar_opens_on_what_the_field_shows(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(760.), px(400.)));
        // Opens the calendar, presses the keys in it, closes it, and returns what the field shows then.
        let mut visit = |state: &Entity<DatePickerState>, keys: &[&str]| {
            window.update(|window, cx| {
                state.update(cx, |state, cx| state.set_open(true, window, cx));
            });
            window.run_until_parked();
            for key in keys {
                window.update(|window, cx| window.press(key, cx));
            }
            window.run_until_parked();
            window.update(|window, cx| {
                state.update(cx, |state, cx| {
                    state.set_open(false, window, cx);
                    state.date()
                })
            })
        };
        let (day, span) =
            cx.read_entity(&probe, |probe, _| (probe.day.clone(), probe.span.clone()));
        let march = |day| Date::Single(Some(civil::date(2026, 3, day)));
        assert_eq!(visit(&day, &["down"]), march(14));
        assert_eq!(visit(&day, &["right", "space"]), march(15));
        assert_eq!(visit(&day, &["pagedown"]), march(15));
        assert_eq!(visit(&day, &["right", "space"]), march(16));
        let shown = visit(&span, &["space"]);
        assert_eq!(visit(&span, &["right", "space"]), shown);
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
                    let DatePickerEvent::Change(value) = event;
                    probe.changed.push(value.date().to_string());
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

    /// An open picker that edits the time too, its weekends out of reach, and a field drawn without its box.
    mod timed {
        use super::*;
        use crate::time_field::TimePrecision;

        struct Probe {
            state: Entity<DatePickerState>,
            bare: Entity<DatePickerState>,
            changed: Vec<String>,
        }

        impl Probe {
            fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
                let state = cx.new(|cx| {
                    let mut state = DatePickerState::new(window, cx)
                        .time_precision(TimePrecision::Minute)
                        .disabled_matcher(vec![0, 6]);
                    state.set_date_time(civil::date(2026, 3, 11).at(9, 30, 0, 0), window, cx);
                    state.set_year_range((2020, 2031), cx);
                    state.open = true;
                    state
                });
                let bare = cx.new(|cx| {
                    let mut state = DatePickerState::new(window, cx);
                    state.set_date(civil::date(2026, 3, 14), window, cx);
                    state
                });
                cx.subscribe(&state, |probe: &mut Self, _, event: &DatePickerEvent, _| {
                    let DatePickerEvent::Change(value) = event;
                    probe
                        .changed
                        .extend(value.format("%Y-%m-%d %H:%M").map(String::from));
                })
                .detach();
                Self {
                    state,
                    bare,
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
                    .child(probe("timed", 200., DatePicker::new(&self.state)))
                    .child(probe(
                        "bare",
                        160.,
                        DatePicker::new(&self.bare).appearance(false),
                    ))
            }
        }

        crate::test::states!(Probe::new, (520., 420.), ["timed", "time", "bare"]);

        #[gpui::test]
        fn a_new_day_keeps_it_open_for_the_time_and_the_chosen_day_closes_it(
            cx: &mut TestAppContext,
        ) {
            cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let (probe, mut window) = crate::test::open(cx, Probe::new);
            window.simulate_resize(gpui::size(px(520.), px(420.)));
            let state = probe.read_with(&window, |probe, _| probe.state.clone());
            window.update(|window, cx| {
                state.update(cx, |state, cx| state.set_open(true, window, cx));
            });
            window.run_until_parked();
            for key in ["right", "space"] {
                window.update(|window, cx| window.press(key, cx));
            }
            window.run_until_parked();
            assert!(
                state.read_with(&window, |state, _| state.open),
                "it stays open for the time"
            );
            assert_eq!(
                probe.read_with(&window, |probe, _| probe.changed.clone()),
                vec!["2026-03-12 09:30".to_owned()],
                "the new day keeps its time"
            );
            window.update(|window, cx| window.press("space", cx));
            window.run_until_parked();
            assert!(
                !state.read_with(&window, |state, _| state.open),
                "the chosen day again closes it"
            );
        }
    }
}
