//! A value read off an instrument: its figures large, its unit small beside them on the same line, its name over them.

use gpui::{
    App, ElementId, Font, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    Styled as _, TextRun, Window, div, font, prelude::FluentBuilder as _, px,
};

use crate::a11y::static_text;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::{NO_VALUE, Step};
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// One measured value: a latency, a count, a temperature, a code. Its figures are in saseon's lettering, all one width,
/// so a value that changes keeps its place digit for digit; told the [`Self::widest`] value it will show, it keeps room
/// for it, and nothing beside it moves either. With no [`Self::value`] it shows the dash of one not known.
///
/// Under its [`Self::label`] it stands at the start, as the label does; without one at the end, as at the end of a row,
/// where its unit keeps its place. A code is shown and read in groups ([`Self::grouped`]), and a value that is old says
/// how old and is muted ([`Self::stale`]). It is read as one line, "Latency, 5 ms, 2 min ago".
///
/// It is [`Sizable`]: at Medium the figures are [`Step::Figure`], at Large [`Step::Sign`], and smaller they are in the
/// mono face, [`Step::Value`], for a table or a line of facts.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::readout::Readout;
///
/// # fn view() -> impl IntoElement {
/// Readout::new("latency").label("Latency").value("5").unit("ms").widest("100")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Readout {
    id: ElementId,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    value: Option<SharedString>,
    unit: Option<SharedString>,
    widest: Option<SharedString>,
    group: Option<usize>,
    stale: Option<SharedString>,
    size: Option<Size>,
}

impl Readout {
    /// A value not known yet, with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            aria_label: None,
            value: None,
            unit: None,
            widest: None,
            group: None,
            stale: None,
            size: None,
        }
    }

    /// What is measured, drawn over the value and read before it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What is measured, for assistive technology alone, where what stands around the value says it to the eye.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The value, as it is written: `7.2`, `482913`.
    #[must_use]
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// What it is measured in, small beside it.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Keep room for `widest`, the widest value it will show, such as `100` or `−00.0`.
    #[must_use]
    pub fn widest(mut self, widest: impl Into<SharedString>) -> Self {
        self.widest = Some(widest.into());
        self
    }

    /// The value is a code: show it in groups of `group` characters, and read it a character at a time.
    #[must_use]
    pub fn grouped(mut self, group: usize) -> Self {
        self.group = Some(group.max(1));
        self
    }

    /// The value is an old one: mute it, and say `when` it was measured beside it ("2 min ago").
    #[must_use]
    pub fn stale(mut self, when: impl Into<SharedString>) -> Self {
        self.stale = Some(when.into());
        self
    }

    /// The step the figures are set in.
    const fn step(size: Size) -> Step {
        match size {
            Size::XSmall | Size::Small => Step::Value,
            Size::Medium | Size::Size(_) => Step::Figure,
            Size::Large => Step::Sign,
        }
    }

    /// `value` as it is shown: a code in its groups.
    fn shown(&self, value: &SharedString) -> SharedString {
        match self.group {
            Some(group) => groups(value, group, "", " ").into(),
            None => value.clone(),
        }
    }

    /// The whole as it is read: what it is, the value with its unit, how old it is.
    fn read(&self) -> SharedString {
        let value = match (&self.value, self.group) {
            (Some(value), Some(group)) => groups(value, group, " ", ", "),
            (Some(value), None) => value.to_string(),
            (None, _) => NO_VALUE.to_owned(),
        };
        let measure = match &self.unit {
            Some(unit) => format!("{value} {unit}"),
            None => value,
        };
        [
            self.aria_label.as_ref().or(self.label.as_ref()),
            Some(&measure.into()),
            self.stale.as_ref(),
        ]
        .into_iter()
        .flatten()
        .map(SharedString::as_ref)
        .collect::<Vec<&str>>()
        .join(", ")
        .into()
    }
}

/// `code` in groups of `group` characters: `between` two of one group, `apart` between two groups.
fn groups(code: &str, group: usize, between: &str, apart: &str) -> String {
    let characters: Vec<String> = code.chars().map(String::from).collect();
    characters
        .chunks(group)
        .map(|group| group.join(between))
        .collect::<Vec<_>>()
        .join(apart)
}

impl Sizable for Readout {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

/// The font of `step`.
fn font_of(step: Step) -> Font {
    let (family, _, _, weight) = step.font();
    Font {
        weight,
        ..font(family)
    }
}

/// How wide `text` is in `step`, up to a whole pixel of the screen, as GPUI lays it out.
fn width(text: &SharedString, step: Step, window: &Window) -> Pixels {
    let run = TextRun {
        len: text.len(),
        font: font_of(step),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.clone(), px(step.size()), &[run], None);
    let scale = window.scale_factor();
    px((f32::from(line.width) * scale).ceil() / scale)
}

/// How much of a line of `step` is under the line its letters stand on.
fn under(step: Step, window: &Window) -> Pixels {
    let system = window.text_system();
    let font = system.resolve_font(&font_of(step));
    let size = px(step.size());
    let (ascent, descent) = (system.ascent(font, size), system.descent(font, size).abs());
    (px(step.line_height()) - ascent + descent) / 2.
}

impl RenderOnce for Readout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let style = crate::styles::StyleSheet::current(cx).readout;
        let step = self
            .size
            .map(Self::step)
            .or(style.value)
            .unwrap_or(Step::Figure);
        let unit = style.unit.unwrap_or(Step::Mono);
        let read = self.read();
        let tone = if self.stale.is_some() || self.value.is_none() {
            Tone::Muted
        } else {
            style.tone.unwrap_or(Tone::Ink)
        };
        let shown = self
            .value
            .as_ref()
            .map_or_else(|| NO_VALUE.into(), |value| self.shown(value));
        // What the widest value would take more than this one.
        let spare = self.widest.as_ref().map(|widest| {
            let widest = width(&self.shown(widest), step, window);
            let room = (widest - width(&shown, step, window)).max(px(0.));
            div().flex_none().w(room)
        });
        // Small words beside the figures stand on the same line as they do.
        let raised = under(step, window) - under(unit, window);
        let beside = |words: SharedString, apart: Space| {
            div()
                .flex_none()
                .pl(px(apart.px()))
                .pb(raised.max(px(0.)))
                .step(unit)
                .tone(Tone::Muted, &theme)
                .child(words)
        };
        // Under its label the value starts where that does, and what it does not take is after it; at the end of a row
        // it is before it, so the unit keeps its place.
        let at_the_end = self.label.is_none();
        let (before, after) = if at_the_end {
            (spare, None)
        } else {
            (None, spare)
        };
        static_text(
            self.id,
            read,
            div()
                .flex()
                .flex_col()
                .flex_none()
                .gap_by(style.gap.unwrap_or(Space::Tight))
                .when(at_the_end, gpui::Styled::items_end)
                .children(self.label.map(|label| {
                    div()
                        .step(style.label.unwrap_or(Step::Mono))
                        .tone(Tone::Muted, &theme)
                        .child(label)
                }))
                .child(
                    div()
                        .flex()
                        .items_end()
                        .children(before)
                        .child(
                            div()
                                .flex_none()
                                .pb((-raised).max(px(0.)))
                                .step(step)
                                .tone(tone, &theme)
                                .child(shown),
                        )
                        .children(self.unit.map(|unit| beside(unit, Space::Tight)))
                        .children(self.stale.map(|when| beside(when, Space::Gap)))
                        .children(after),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;

    /// A labelled value, one with no label, an old one, a code, one not known, and the small and the large one.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let row = || div().flex().items_end().gap(px(24.));
            let theme = *cx.theme();
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .p(px(8.))
                .size_full()
                .bg(theme.ground())
                .child(
                    row()
                        .child(
                            Readout::new("latency")
                                .label("Latency")
                                .value("5")
                                .unit("ms")
                                .widest("100"),
                        )
                        .child(
                            Readout::new("bare")
                                .accessibility_label("Latency")
                                .value("7.2")
                                .unit("ms"),
                        )
                        .child(Readout::new("unknown").label("Load").unit("%")),
                )
                .child(
                    row()
                        .child(
                            Readout::new("old")
                                .label("Temperature")
                                .value("24")
                                .unit("°C")
                                .stale("2 min ago"),
                        )
                        .child(
                            Readout::new("code")
                                .label("Code")
                                .value("482913")
                                .grouped(3)
                                .with_size(Size::Large),
                        )
                        .child(
                            Readout::new("small")
                                .label("Uptime")
                                .value("14")
                                .unit("days")
                                .with_size(Size::Small),
                        ),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (560., 200.), []);

    #[test]
    fn a_code_is_read_a_character_at_a_time_in_its_groups() {
        assert_eq!(groups("482913", 3, "", " "), "482 913");
        assert_eq!(groups("482913", 3, " ", ", "), "4 8 2, 9 1 3");
        assert_eq!(groups("4829", 3, " ", ", "), "4 8 2, 9");
        assert_eq!(groups("", 3, " ", ", "), "");
    }

    /// Drawn with the system's own letters, since the test text system measures every one alike.
    #[cfg(target_os = "macos")]
    mod in_its_own_letters {
        use gpui::{AnyElement, InteractiveElement as _};

        use super::*;

        /// A value, and what stands beside it.
        struct Beside(&'static str);

        impl Render for Beside {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let mark = |id: &'static str| -> AnyElement {
                    div()
                        .debug_selector(move || id.to_owned())
                        .size(px(8.))
                        .into_any_element()
                };
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .child(
                                Readout::new("labelled")
                                    .label("Latency")
                                    .value(self.0)
                                    .unit("ms")
                                    .widest("100"),
                            )
                            .child(mark("after")),
                    )
                    .child(
                        div()
                            .flex()
                            .w(px(300.))
                            .justify_end()
                            .child(Readout::new("at-the-end").value(self.0).unit("ms"))
                            .child(mark("end")),
                    )
            }
        }

        fn app() -> gpui::TestAppContext {
            let app = gpui::TestAppContext::build_with_text_system(
                gpui::TestDispatcher::new(0),
                None,
                std::sync::Arc::new(gpui_platform_apple::AppleTextSystem::new()),
            );
            app.update(crate::init);
            app.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
            });
            app
        }

        #[test]
        fn a_value_that_grows_moves_nothing_beside_it() {
            let mut app = app();
            let mut places = Vec::new();
            for value in ["9", "10", "11", "100"] {
                let (_, window) = app.add_window_view(|_, _| Beside(value));
                window.run_until_parked();
                places.push(
                    ["after", "end"].map(|id| window.debug_bounds(id).expect("drawn").origin),
                );
            }
            assert!(
                places.windows(2).all(|pair| pair[0] == pair[1]),
                "{places:?}"
            );
        }

        /// The figures and the small words beside them stand on one line, at every size.
        #[test]
        fn the_unit_stands_on_the_line_the_figures_do() {
            let mut app = app();
            let (_, window) = app.add_window_view(|_, _| Beside("9"));
            window.update(|window, _| {
                // A capital of the lettering is seven tenths of its size and stands in the middle of its line.
                for step in [Step::Figure, Step::Sign] {
                    let below = (step.line_height() - step.size() * 0.7) / 2.;
                    assert!(
                        (f32::from(under(step, window)) - below).abs() < 0.1,
                        "{step:?}"
                    );
                }
            });
        }
    }
}
