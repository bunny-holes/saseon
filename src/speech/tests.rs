use gpui::px;
use std::time::Duration;

use gpui::{
    AppContext as _, Context, InteractiveElement as _, Render, Subscription, TestAppContext, div,
};

use super::*;
use crate::theme::unit;
use crate::theme::{Scheme, Theme, ThemeMode};

/// A recognizer that hears nothing on its own: the test speaks through its sink.
struct Quiet;

struct Session;

impl RecognitionSession for Session {
    fn push_audio(&mut self, _: &[i16], _: &mut App) {}

    fn finish(&mut self, _: &mut App) {}
}

impl SpeechRecognizer for Quiet {
    fn start(
        &self,
        sink: SpeechSink,
        cx: &mut App,
    ) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        sink.ready(cx);
        sink.hypothesis("hello", cx);
        Ok(Box::new(Session))
    }
}

/// An input that sends a loud then a quiet stretch of audio as it starts.
struct Tone;

impl AudioInput for Tone {
    fn start(
        &self,
        _: AudioFormat,
        sink: AudioSink,
        cx: &mut App,
    ) -> Result<Subscription, SpeechError> {
        let mut samples = vec![i16::MAX / 2; 1_280 * 4];
        samples.extend(vec![0; 1_280 * 2]);
        sink.push(samples, cx);
        Ok(Subscription::new(|| {}))
    }
}

/// A state at rest, one listening, and one with no recognizer, shown with each part.
struct Probe {
    rest: Entity<SpeechState>,
    listening: Entity<SpeechState>,
    none: Entity<SpeechState>,
}

impl Probe {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        // The waveforms move with the clock; held still, they draw the same in every run.
        cx.set_reduce_motion(true);
        let state = |cx: &mut Context<Self>| {
            cx.new(|cx| SpeechState::new(cx).recognizer(Quiet).input(Tone))
        };
        let rest = state(cx);
        let listening = state(cx);
        listening.update(cx, SpeechState::start);
        Self {
            rest,
            listening,
            none: cx.new(SpeechState::new),
        }
    }
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(unit(16.))
            .p(unit(24.))
            .bg(theme.ground())
            .text_color(theme.ink())
            .child(
                div()
                    .debug_selector(|| "rest".into())
                    .flex()
                    .gap(unit(8.))
                    .child(SpeechButton::new(&self.rest))
                    .child(SpeechWaveform::new(&self.rest)),
            )
            .child(
                div()
                    .debug_selector(|| "listening".into())
                    .flex()
                    .gap(unit(8.))
                    .child(SpeechButton::new(&self.listening).small())
                    .child(SpeechWaveform::new(&self.listening).w(unit(48.)).xsmall())
                    .child(
                        SpeechWaveform::new(&self.listening)
                            .liquid()
                            .w(unit(200.))
                            .large(),
                    ),
            )
            .child(
                div()
                    .debug_selector(|| "unsupported".into())
                    .flex()
                    .gap(unit(8.))
                    .child(SpeechButton::new(&self.none))
                    .child(SpeechButton::new(&self.none).show_when_unsupported(true)),
            )
    }
}

crate::test::states!(
    Probe::new,
    (360., 200.),
    ["rest", "listening", "unsupported"]
);

#[gpui::test]
fn a_press_starts_and_stops_the_session(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
    let (probe, mut window) = crate::test::open(cx, Probe::new);
    window.run_until_parked();
    let state = probe.read_with(&window, |probe, _| probe.rest.clone());
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let _subscription = window.update(|_, cx| {
        let events = events.clone();
        cx.subscribe(&state, move |_, event: &SpeechEvent, _| {
            events.borrow_mut().push(format!("{event:?}"));
        })
    });
    let bounds = window.debug_bounds("rest").expect("the row is drawn");
    window.simulate_click(
        bounds.origin + gpui::point(px(8.), px(8.)),
        gpui::Modifiers::none(),
    );
    window.run_until_parked();
    assert_eq!(
        state.read_with(&window, |state, _| state.status()),
        SpeechStatus::Recording
    );
    assert_eq!(
        state
            .read_with(&window, |state, _| state.transcript())
            .as_ref(),
        "hello"
    );

    window.simulate_click(
        bounds.origin + gpui::point(px(8.), px(8.)),
        gpui::Modifiers::none(),
    );
    window.run_until_parked();
    assert_eq!(
        state.read_with(&window, |state, _| state.status()),
        SpeechStatus::Stopping
    );
    window.executor().advance_clock(Duration::from_secs(4));
    window.run_until_parked();
    assert_eq!(
        state.read_with(&window, |state, _| state.status()),
        SpeechStatus::Idle
    );
    assert_eq!(
        events.borrow().first().map(String::as_str),
        Some("Started"),
        "{:?}",
        events.borrow()
    );
    assert!(
        events
            .borrow()
            .last()
            .is_some_and(|event| event.contains("Final(\"hello\")"))
    );
}
