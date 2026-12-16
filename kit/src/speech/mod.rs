// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/speech/mod.rs.
// Changed by saseon: the button is saseon's, and there is no `speech` feature yet: a state captures only from the
// input an app gives it and recognizes only with its recognizer, as Kit's does without the feature.

//! Speech input: capture audio, recognize it and hand the text to the caller.
//!
//! [`SpeechState`] owns a session and [`SpeechIndicator`] and [`SpeechWaveform`] render it. Recognition and audio
//! capture are both replaceable: implement [`SpeechRecognizer`] to use any speech service and [`AudioInput`] to feed
//! audio from anywhere.

mod indicator;
mod level;
mod recognizer;
mod state;
mod surface;
mod waveform;

use std::rc::Rc;

pub use indicator::SpeechIndicator;
pub use recognizer::{
    AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechError, SpeechRecognizer,
    SpeechSink,
};
pub use state::{SpeechEvent, SpeechState, SpeechStatus};
pub use waveform::SpeechWaveform;

/// The input a [`SpeechState`] captures from unless told otherwise: none yet.
fn default_input() -> Option<Rc<dyn AudioInput>> {
    None
}

/// The recognizer a [`SpeechState`] falls back to: none yet.
fn system_recognizer() -> Option<Rc<dyn SpeechRecognizer>> {
    None
}
