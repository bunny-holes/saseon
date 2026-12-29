//! The examples of [`SpeechButton`] and [`SpeechWaveform`].

use std::f32::consts::TAU;
use std::time::Duration;

use saseon::speech::{
    AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechButton, SpeechError,
    SpeechRecognizer, SpeechSink, SpeechState, SpeechWaveform,
};
use saseon::{ActiveTheme as _, Sizable as _};
use saseon::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    Styled as _, Subscription, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["speech", "liquid"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space Return", "press")];

/// The words the demonstration hears, one each 400ms.
const WORDS: [&str; 5] = ["Lines", " meet", " at", " an", " angle."];

/// A recognizer that hears [`WORDS`], whatever is said.
struct Listener;

/// Its session: the words on their way.
struct Heard {
    sink: SpeechSink,
    _words: saseon::Task<()>,
}

impl RecognitionSession for Heard {
    fn push_audio(&mut self, _: &[i16], _: &mut App) {}

    fn finish(&mut self, cx: &mut App) {
        self.sink.finish(cx);
    }
}

impl SpeechRecognizer for Listener {
    fn start(
        &self,
        sink: SpeechSink,
        cx: &mut App,
    ) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        sink.ready(cx);
        let words = cx.spawn({
            let sink = sink.clone();
            async move |cx| {
                for word in WORDS {
                    cx.background_executor()
                        .timer(Duration::from_millis(400))
                        .await;
                    cx.update(|cx| sink.phrase(word, cx));
                }
            }
        });
        Ok(Box::new(Heard {
            sink,
            _words: words,
        }))
    }
}

/// A voice made up: a tone that swells and fades, 80ms at a time.
struct Voice;

impl AudioInput for Voice {
    fn start(
        &self,
        format: AudioFormat,
        sink: AudioSink,
        cx: &mut App,
    ) -> Result<Subscription, SpeechError> {
        let step = (format.sample_rate() as usize * 80 / 1000) * usize::from(format.channels());
        let task = cx.spawn(async move |cx| {
            for beat in 0..usize::MAX {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let swell = ((beat as f32 * 0.35).sin() * 0.5 + 0.5) * 0.6;
                let samples = (0..step)
                    .map(|ix| ((ix as f32 / 40. * TAU).sin() * swell * f32::from(i16::MAX)) as i16)
                    .collect();
                // The task stops when the session drops its subscription.
                cx.update(|cx| sink.push(samples, cx));
            }
        });
        Ok(Subscription::new(move || drop(task)))
    }
}

/// The speech state, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<SpeechState> =
        cx.new(|cx| SpeechState::new(cx).recognizer(Listener).input(Voice));
    cx.observe(&state, |_, _, cx| cx.notify()).detach();
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = *cx.theme();
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<SpeechState>().ok())
    else {
        return div().into_any_element();
    };
    let transcript = state.read(cx).transcript();
    let row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(SpeechButton::new(&state));
    let row = if example == "liquid" {
        row.child(
            SpeechWaveform::new(&state)
                .liquid()
                .w_full()
                .max_w(px(320.))
                .large(),
        )
    } else {
        row.child(SpeechWaveform::new(&state))
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .max_w(px(400.))
        .child(row)
        .child(
            div()
                .h(px(20.))
                .text_color(if transcript.is_empty() {
                    theme.muted()
                } else {
                    theme.ink()
                })
                .child(if transcript.is_empty() {
                    "Press the microphone and speak.".into()
                } else {
                    transcript
                }),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, Window};

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_the_button_and_space_starts_listening(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Speech, "speech");
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        // Its name says it is under way.
        assert!(line(&mut window, "Stop dictation").contains("Click"));
    }
}
