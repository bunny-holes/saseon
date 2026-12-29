//! A machine under load, read off its instruments: a plate for what matters most, the rest beside it, the last minutes as
//! a chart, and an alarm that says itself in colour, in shape and in words. Nothing moves when a value does.

use std::time::Duration;

use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariants as _};
use saseon::chart::LineChart;
use saseon::description_list::DescriptionList;
use saseon::group_box::{GroupBox, GroupBoxVariants as _};
use saseon::icon::IconName;
use saseon::lamp::{Lamp, LampState};
use saseon::meter::Meter;
use saseon::plate::Plate;
use saseon::readout::Readout;
use saseon::slider::{Slider, SliderState};
use saseon::space::Space;
use saseon::status_bar::StatusBar;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::text::Step;
use saseon::theme::{Fill, Tone};
use saseon::{ActiveTheme as _, Disableable as _, Sizable as _};
use saseon::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

/// How warm the machine may get, in degrees.
const LIMIT: f32 = 80.;
/// How long it is held to stop it.
const HOLD: Duration = Duration::from_millis(800);
/// The width of a window under which the instruments stand one under another.
const NARROW: f32 = 760.;

/// One minute of the last ten, and how warm the machine was in it, as a share of how warm it is now.
const MINUTES: [(&str, f32); 10] = [
    ("-9", 0.71),
    ("-8", 0.74),
    ("-7", 0.7),
    ("-6", 0.78),
    ("-5", 0.83),
    ("-4", 0.81),
    ("-3", 0.88),
    ("-2", 0.93),
    ("-1", 0.97),
    ("now", 1.),
];

/// What the app behind the screen keeps.
pub(super) struct Rig {
    /// How hard the machine works, from 0 to 100: made the first time it is drawn, at `starts`.
    load: Option<Entity<SliderState>>,
    starts: f32,
    /// Whether the alarm that sounds was heard.
    heard: bool,
}

/// What the instruments read at one load.
#[derive(Clone, Copy)]
struct Reading {
    load: f32,
    temperature: f32,
    fan: f32,
    power: f32,
}

impl Reading {
    fn at(load: f32) -> Self {
        Self {
            load,
            temperature: 28. + load * 0.62,
            fan: 800. + load * 24.,
            power: 12. + load * 1.9,
        }
    }

    fn over(self) -> bool {
        self.temperature > LIMIT
    }
}

impl Rig {
    /// The machine as hard at work as `load` says, from 0 to 100.
    pub(super) const fn at(load: f32) -> Self {
        Self {
            load: None,
            starts: load,
            heard: false,
        }
    }

    fn load(&mut self, cx: &mut Context<Self>) -> Entity<SliderState> {
        self.load
            .get_or_insert_with(|| {
                let load = cx.new(|_| {
                    SliderState::new()
                        .max(100.)
                        .step(1.)
                        .default_value(self.starts)
                });
                cx.observe(&load, |rig, load, cx| {
                    // An alarm that has gone sounds again the next time.
                    rig.heard &= Reading::at(load.read(cx).value().end()).over();
                    cx.notify();
                })
                .detach();
                load
            })
            .clone()
    }

    /// The reading everything turns on. Over its limit it is a plate of the error colour, says so, and takes the word
    /// that it was heard; it is as large as before.
    fn temperature(&self, reading: Reading, cx: &Context<Self>) -> impl IntoElement {
        let over = reading.over();
        let (fill, says, read) = if over {
            (Fill::Error, format!("Over {LIMIT:.0} °C"), "over its limit")
        } else {
            (
                Fill::Panel,
                format!("Limit {LIMIT:.0} °C"),
                "within its limit",
            )
        };
        Plate::new("temperature", fill)
            .accessibility_label("Temperature")
            .gap_by(Space::Inset)
            .justify_between()
            .flex_1()
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_by(Space::Inset)
                    .child(
                        Readout::new("temperature-now")
                            .label("Temperature")
                            .value(format!("{:.1}", reading.temperature))
                            .unit("°C")
                            .widest("100.0")
                            .large(),
                    )
                    .child(
                        Button::new("heard")
                            .label(if self.heard { "Heard" } else { "Quiet" })
                            .plate()
                            .disabled(!over || self.heard)
                            .on_click(cx.listener(|rig, _, _, cx| {
                                rig.heard = true;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_by(Space::Near)
                    .child(
                        Meter::new("temperature-meter")
                            .accessibility_label("Temperature")
                            .range(20., 100.)
                            .value(reading.temperature)
                            .limit(LIMIT)
                            .value_text(format!("{:.1} °C, {read}", reading.temperature))
                            .large(),
                    )
                    .child(static_text(
                        "temperature-says",
                        says.clone(),
                        div().step(Step::Mono).child(says),
                    )),
            )
    }

    fn instruments(reading: Reading) -> [impl IntoElement; 4] {
        [
            Self::instrument("Load", reading.load, "%", (100., Some(90.))),
            Self::instrument("Fan", reading.fan, "rpm", (3200., None)),
            Self::instrument("Power", reading.power, "W", (240., Some(180.))),
            Self::instrument("Flow", 4. + reading.load / 25., "l/min", (12., None)),
        ]
    }

    fn instrument(
        name: &'static str,
        value: f32,
        unit: &'static str,
        (most, limit): (f32, Option<f32>),
    ) -> impl IntoElement {
        let meter = Meter::new(format!("{name}-meter"))
            .accessibility_label(name)
            .range(0., most)
            .value(value)
            .value_text(format!("{value:.0} {unit}"));
        div().flex_1().flex_basis(px(180.)).min_w_0().flex().child(
            GroupBox::new()
                .id(name)
                .outline()
                .accessibility_label(name)
                .child(
                    Readout::new(format!("{name}-now"))
                        .label(name)
                        .value(format!("{value:.0}"))
                        .unit(unit)
                        .widest(format!("{most:.0}")),
                )
                .child(match limit {
                    Some(limit) => meter.limit(limit),
                    None => meter,
                }),
        )
    }

    /// The last minutes, as high as the window leaves room for.
    fn minutes(reading: Reading) -> impl IntoElement {
        GroupBox::new()
            .id("minutes")
            .title("Last ten minutes")
            .outline()
            .flex_1()
            .child(
                div().flex_1().min_h(px(140.)).child(
                    LineChart::new(MINUTES)
                        .x(|(minute, _)| *minute)
                        .y(move |(_, share)| f64::from(reading.temperature * share)),
                ),
            )
    }
}

impl Render for Rig {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let narrow = window.viewport_size().width < px(NARROW);
        let slider = self.load(cx);
        let reading = Reading::at(slider.read(cx).value().end());
        let (state, word) = match (reading.over(), self.heard) {
            _ if reading.load == 0. => (LampState::Off, "Stopped"),
            (true, false) => (LampState::Failed, "Too warm"),
            (true, true) => (LampState::Waiting, "Cooling"),
            (false, _) => (LampState::On, "Running"),
        };
        div()
            .id("rig-screen")
            .size_full()
            .flex()
            .flex_col()
            .fill(Fill::Ground, &theme)
            .step(Step::Body)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_by(Space::Inset)
                    .pad_x(Space::Section)
                    .pad_y(Space::Inset)
                    .rule(Side::Bottom, Tone::Hair, &theme)
                    .child(static_text(
                        "rig-name",
                        "Rig 4",
                        div().step(Step::Sign).child("Rig 4"),
                    ))
                    .child(
                        div().flex_1().child(
                            DescriptionList::strip()
                                .item("Uptime", "14 days", 1)
                                .item("Firmware", "2.1.0", 1)
                                .item("Hall", "B", 1),
                        ),
                    )
                    .child(Lamp::new("rig-state", state, word).large()),
            )
            .child(
                div()
                    .id("rig-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_by(Space::Inset)
                    .pad(Space::Section)
                    .child({
                        let row = div().flex_none().flex().gap_by(Space::Inset);
                        let row = if narrow { row.flex_col() } else { row };
                        row.child(self.temperature(reading, cx)).child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_wrap()
                                .gap_by(Space::Inset)
                                .children(Self::instruments(reading)),
                        )
                    })
                    .child(Self::minutes(reading))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_by(Space::Section)
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_by(Space::Near)
                                    .child(static_text(
                                        "load-name",
                                        "Load",
                                        div()
                                            .step(Step::Label)
                                            .tone(Tone::Muted, &theme)
                                            .child("Load"),
                                    ))
                                    .child(
                                        Slider::new(&slider)
                                            .accessibility_label("Load")
                                            .value_text(format!("{:.0}%", reading.load)),
                                    ),
                            )
                            .child(
                                Button::panel_key("stop", IconName::Power, "Stop")
                                    .tooltip("Hold to stop the machine")
                                    .on_hold(HOLD, {
                                        let slider = slider.clone();
                                        move |(), window, cx| {
                                            slider.update(cx, |load, cx| {
                                                load.set_value(0., window, cx);
                                            });
                                        }
                                    }),
                            ),
                    ),
            )
            .child(
                StatusBar::new()
                    .large()
                    .left(DescriptionList::strip().large().item(
                        "Now",
                        if reading.over() {
                            "Temperature over its limit"
                        } else {
                            "All within limits"
                        },
                        1,
                    )),
            )
    }
}

#[cfg(test)]
mod tests {
    use saseon::test::a11y_tree;
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{Modifiers, TestAppContext, VisualTestContext, size};

    use super::*;

    fn open(cx: &mut TestAppContext, load: f32) -> (Entity<Rig>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (rig, window) = saseon::test::open(cx, move |_, _| Rig::at(load));
        window.simulate_resize(size(px(1200.), px(780.)));
        window.run_until_parked();
        (rig, window)
    }

    #[saseon::test]
    fn past_its_limit_the_alarm_is_told_in_words_until_it_is_heard(cx: &mut TestAppContext) {
        let (rig, mut window) = open(cx, 84.);
        let tree = a11y_tree(&mut window);
        assert!(
            tree.contains("Over 80 °C") && tree.contains("Too warm"),
            "{tree}"
        );
        assert!(tree.contains("80.1 °C, over its limit"), "{tree}");
        let quiet = window.debug_bounds("heard").expect("drawn").center();
        window.simulate_click(quiet, Modifiers::none());
        window.run_until_parked();
        assert!(rig.read_with(&window, |rig, _| rig.heard));
        assert!(a11y_tree(&mut window).contains("Cooling"));
    }

    #[saseon::test]
    fn a_step_of_the_load_over_the_limit_moves_nothing(cx: &mut TestAppContext) {
        let places = |window: &mut VisualTestContext| {
            ["temperature", "heard", "Load", "Flow", "stop"]
                .map(|id| window.debug_bounds(id).expect(id))
        };
        let (_, mut window) = open(cx, 83.);
        let before = places(&mut window);
        let (_, mut window) = open(cx, 84.);
        assert_eq!(before, places(&mut window));
    }
}
