//! A month of days to choose a day or a span of days from, with its months and years to page through.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, Window};
//! use saseon::calendar::{Calendar, CalendarState, civil};
//!
//! struct View {
//!     days: Entity<CalendarState>,
//! }
//!
//! impl View {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let days = cx.new(|cx| {
//!             let mut state = CalendarState::new(window, cx);
//!             state.set_date(civil::date(2026, 3, 14), window, cx);
//!             state
//!         });
//!         Self { days }
//!     }
//!
//!     fn draw(&self) -> impl IntoElement {
//!         Calendar::new(&self.days)
//!     }
//! }
//! ```

use gpui::{
    App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base::{Calendar as BaseCalendar, CalendarItemKind, LayoutDirection, StyledExt as _};
pub use gpui_base::{CalendarEvent, CalendarState, CalendarView, Date, Matcher};
/// The dates and times the calendar works in: `jiff`'s civil dates (`civil::date(2026, 3, 14)`), and the
/// [`civil::Weekday`] a week starts on.
pub use jiff::civil;
use jiff::civil::Weekday;

use crate::draw::{Chamfer, Cut, Fade, cut, focus_ring, focus_visible, plate};
use crate::icon::IconName;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{Sizable, component::Size};

/// The months' names, from January.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The days' names as a week's head shows them, from Sunday.
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// The side of a day's square at `size`.
const fn cell(size: Size) -> f32 {
    match size {
        Size::XSmall | Size::Small => 28.,
        Size::Large => 40.,
        Size::Medium | Size::Size(_) => 32.,
    }
}

/// GPUI Kit's `Calendar`: the behaviour layer's calendar, which pages the months and years and chooses with the
/// pointer and the keys, drawn in saseon's lines. A month is a grid of square days in ink on the panel, the days of the
/// next and last months muted; the day chosen is a plate, cut at its top right, the days between the two ends of a span
/// stand on `panel2`, and today is underlined in the accent. A press on the month or the year in its head shows the months or a page of
/// years to choose from.
///
/// The app holds a [`CalendarState`] and hears [`CalendarEvent::Selected`] once a day, or both ends of a span (a
/// state set to `Date::Range`), are chosen. It is one stop in the tab order: the arrows go a day or a week, Home and
/// End to the week's ends, Page Up and Page Down a month (a year with Shift), and Return or Space choose the day the
/// keys came to. The names of the months and days are English.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    size: Size,
    state: Entity<CalendarState>,
    style: StyleRefinement,
    number_of_months: usize,
    first_day_of_week: Weekday,
}

impl Calendar {
    /// The calendar of `state`, a month at a time, its weeks from Sunday.
    pub fn new(state: &Entity<CalendarState>) -> Self {
        Self {
            id: ("calendar", state.entity_id()).into(),
            size: Size::default(),
            state: state.clone(),
            style: StyleRefinement::default(),
            number_of_months: 1,
            first_day_of_week: Weekday::Sunday,
        }
    }

    /// How many months stand side by side: two for a span over a month's end.
    #[must_use]
    pub fn number_of_months(mut self, count: usize) -> Self {
        self.number_of_months = count;
        self
    }

    /// The day its weeks start on.
    #[must_use]
    pub fn first_day_of_week(mut self, day: Weekday) -> Self {
        self.first_day_of_week = day;
        self
    }
}

/// The days' squares at 28 (Small), 32 (the default) and 40 pixels (Large).
impl Sizable for Calendar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Calendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A month's name from its number, 1 for January.
fn month_name(month: i32) -> SharedString {
    usize::try_from(month - 1)
        .ok()
        .and_then(|at| MONTHS.get(at))
        .map_or_else(SharedString::default, |name| SharedString::new_static(name))
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let side = cell(self.size);
        let months = self.number_of_months.max(1);
        let rtl = LayoutDirection::global(cx).is_rtl();
        // The behaviour layer's calendar takes the keys but is no Tab stop; the handle's flag is shared by its copies.
        let focus = self.state.read(cx).focus_handle.clone().tab_stop(true);
        let keyboard = focus_visible(&focus, window);
        let calendar = BaseCalendar::new(self.id.clone(), &self.state)
            .number_of_months(months)
            .first_day_of_week(self.first_day_of_week)
            .label(|kind, value| match kind {
                CalendarItemKind::Previous => "Previous".into(),
                CalendarItemKind::Next => "Next".into(),
                CalendarItemKind::MonthToggle | CalendarItemKind::Month => month_name(value),
                CalendarItemKind::Weekday => usize::try_from(value)
                    .ok()
                    .and_then(|at| WEEKDAYS.get(at))
                    .map_or_else(SharedString::default, |name| SharedString::new_static(name)),
                _ => value.to_string().into(),
            })
            .item(move |item, state, _, _| {
                let kind = state.kind();
                let chevron = match kind {
                    CalendarItemKind::Previous => Some(if rtl {
                        IconName::ChevronRight
                    } else {
                        IconName::ChevronLeft
                    }),
                    CalendarItemKind::Next => Some(if rtl {
                        IconName::ChevronLeft
                    } else {
                        IconName::ChevronRight
                    }),
                    _ => None,
                };
                let item = match chevron {
                    Some(chevron) => item.clear_children().child(
                        svg()
                            .path(chevron.path())
                            .size(unit(16.))
                            .text_color(theme.muted()),
                    ),
                    None => item,
                };
                let wide = matches!(
                    kind,
                    CalendarItemKind::Month
                        | CalendarItemKind::Year
                        | CalendarItemKind::MonthToggle
                        | CalendarItemKind::YearToggle
                );
                let chosen = state.is_active() && kind != CalendarItemKind::Weekday;
                let today = if chosen {
                    theme.inverted().accent()
                } else {
                    theme.ring()
                };
                let item = item
                    .h(unit(side))
                    .map(|item| {
                        if wide {
                            item.px(unit(8.))
                        } else {
                            item.w(unit(side))
                        }
                    })
                    .when(
                        matches!(kind, CalendarItemKind::Month | CalendarItemKind::Year),
                        gpui::Styled::w_full,
                    )
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .relative()
                    .step(match kind {
                        CalendarItemKind::Weekday => Step::Small,
                        CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle => {
                            Step::Strong
                        }
                        _ => Step::Body,
                    })
                    .tone(
                        if chosen {
                            Tone::OnPlate
                        } else if state.is_muted() {
                            Tone::Muted
                        } else {
                            Tone::Ink
                        },
                        &theme,
                    )
                    .when(
                        state.is_disabled() && kind == CalendarItemKind::Day,
                        |item| item.fade(Fade::Disabled),
                    )
                    .when(state.is_in_range() && !state.is_active(), |item| {
                        item.fill(Fill::Panel2, &theme)
                    })
                    .when(
                        !state.is_active()
                            && !state.is_disabled()
                            && kind != CalendarItemKind::Weekday,
                        |item| {
                            item.cursor_pointer()
                                .hover(move |style| style.bg(theme.panel2()))
                        },
                    )
                    .when(state.is_today(), |item| {
                        item.child(
                            div()
                                .absolute()
                                .bottom(unit(4.))
                                .left(unit(side / 2. - 6.))
                                .w(unit(12.))
                                .h(unit(2.))
                                .bg(today),
                        )
                    });
                if !chosen {
                    return item.into_any_element();
                }
                // The plate stands behind the day, which holds its number already.
                div()
                    .relative()
                    .flex_none()
                    .when(
                        matches!(kind, CalendarItemKind::Month | CalendarItemKind::Year),
                        gpui::Styled::w_full,
                    )
                    .child(plate(cut(Chamfer::Key), Some(theme.plate()), None))
                    .child(item)
                    .into_any_element()
            })
            .gap(unit(4.))
            .w(unit(side * 7. * months as f32 + 16. * (months as f32 - 1.)));
        div()
            .id(("calendar-box", self.state.entity_id()))
            .relative()
            .flex_none()
            .p(unit(12.))
            .fill(Fill::Panel, &theme)
            .rule(crate::styled::Side::Around, Tone::Hair, &theme)
            .refine_style(&self.style)
            .child(calendar)
            .when(keyboard, |calendar| {
                calendar.child(focus_ring(Cut::default(), theme.ring()))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};
    use gpui::px;

    /// A day chosen in March 2026, a span over a month's end, and small.
    struct Probe {
        day: Entity<CalendarState>,
        span: Entity<CalendarState>,
        chosen: Vec<String>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let day = cx.new(|cx| {
                let mut state = CalendarState::new(window, cx);
                state.set_date(civil::date(2026, 3, 14), window, cx);
                state
            });
            let span = cx.new(|cx| {
                let mut state = CalendarState::new(window, cx);
                state.set_date(
                    (civil::date(2026, 3, 27), civil::date(2026, 4, 3)),
                    window,
                    cx,
                );
                state
            });
            cx.subscribe(&day, |probe: &mut Self, _, event: &CalendarEvent, _| {
                let CalendarEvent::Selected(date) = event;
                probe.chosen.push(date.to_string());
            })
            .detach();
            Self {
                day,
                span,
                chosen: Vec::new(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(
                    div()
                        .debug_selector(|| "day".into())
                        .child(Calendar::new(&self.day)),
                )
                .child(
                    div()
                        .debug_selector(|| "span".into())
                        .child(Calendar::new(&self.span).number_of_months(2).small()),
                )
        }
    }

    crate::test::states!(Probe::new, (760., 300.), ["day", "span"]);

    #[gpui::test]
    fn the_keys_go_along_the_days_and_choose_one(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(760.), px(300.)));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        // The test window sends Enter with no character, which the behaviour layer takes for a key the IME holds.
        for key in ["right", "down", "space"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let chosen = probe.read_with(&window, |probe, _| probe.chosen.clone());
        assert_eq!(chosen, ["2026-03-22"]);
    }
}
