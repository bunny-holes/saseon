// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/input/state.rs (`AnyInputState` and
// `sync_focused_input_registry`) and crates/component/src/window_ext.rs (`focused_input`).
// Changed by saseon: the window's focused input is filed in a global by the window's id, not in Kit's root state, and
// read by `focused`; the bounds and selection helpers Kit keeps for its own root are left out. Wrote the docs again.

//! Whatever input has the focus in a window: GPUI Kit's `AnyInputState` and its registry.

use std::collections::HashMap;

use gpui::{App, Entity, FocusHandle, Focusable as _, Global, SharedString, Window, WindowId};
use gpui_base::OtpState;
use gpui_base::input::{EditorState, InputState, TextareaState};

/// Any input's state, whichever element draws it, as GPUI Kit's `AnyInputState`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyInputState {
    /// A one-line input's state.
    Input(Entity<InputState>),
    /// A text area's state.
    Textarea(Entity<TextareaState>),
    /// A code editor's state.
    Editor(Entity<EditorState>),
    /// A one-time code's state.
    Otp(Entity<OtpState>),
}

impl AnyInputState {
    /// The one-line input's state, if it is one.
    pub fn as_input(&self) -> Option<&Entity<InputState>> {
        match self {
            Self::Input(state) => Some(state),
            _ => None,
        }
    }

    /// The text area's state, if it is one.
    pub fn as_textarea(&self) -> Option<&Entity<TextareaState>> {
        match self {
            Self::Textarea(state) => Some(state),
            _ => None,
        }
    }

    /// The code editor's state, if it is one.
    pub fn as_editor(&self) -> Option<&Entity<EditorState>> {
        match self {
            Self::Editor(state) => Some(state),
            _ => None,
        }
    }

    /// The one-time code's state, if it is one.
    pub fn as_otp(&self) -> Option<&Entity<OtpState>> {
        match self {
            Self::Otp(state) => Some(state),
            _ => None,
        }
    }

    /// The text in it, a masked input's as it is drawn.
    pub fn value(&self, cx: &App) -> SharedString {
        match self {
            Self::Input(state) => state.read(cx).value(),
            Self::Textarea(state) => state.read(cx).value(),
            Self::Editor(state) => state.read(cx).value(),
            Self::Otp(state) => state.read(cx).value().clone(),
        }
    }

    /// Whether the input method still has uncommitted text in the field.
    pub fn is_composing(&self, cx: &App) -> bool {
        match self {
            Self::Input(state) => state.read(cx).is_composing(),
            Self::Textarea(state) => state.read(cx).is_composing(),
            Self::Editor(state) => state.read(cx).is_composing(),
            Self::Otp(_) => false,
        }
    }

    /// Its focus handle.
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self {
            Self::Input(state) => state.focus_handle(cx),
            Self::Textarea(state) => state.focus_handle(cx),
            Self::Editor(state) => state.focus_handle(cx),
            Self::Otp(state) => state.focus_handle(cx),
        }
    }
}

impl From<Entity<InputState>> for AnyInputState {
    fn from(state: Entity<InputState>) -> Self {
        Self::Input(state)
    }
}

impl From<Entity<TextareaState>> for AnyInputState {
    fn from(state: Entity<TextareaState>) -> Self {
        Self::Textarea(state)
    }
}

impl From<Entity<EditorState>> for AnyInputState {
    fn from(state: Entity<EditorState>) -> Self {
        Self::Editor(state)
    }
}

impl From<Entity<OtpState>> for AnyInputState {
    fn from(state: Entity<OtpState>) -> Self {
        Self::Otp(state)
    }
}

/// The input each window last filed as focused.
#[derive(Default)]
struct FocusedInputs(HashMap<WindowId, AnyInputState>);

impl Global for FocusedInputs {}

/// Files `state` as its window's focused input while it has the focus, and takes it out once the focus has gone: each
/// input calls it as it is drawn.
pub fn sync(state: impl Into<AnyInputState>, window: &Window, cx: &mut App) {
    let state = state.into();
    let focused = state.focus_handle(cx).is_focused(window);
    let id = window.window_handle().window_id();
    let filed = cx
        .try_global::<FocusedInputs>()
        .and_then(|inputs| inputs.0.get(&id))
        .is_some_and(|filed| *filed == state);
    if filed == focused {
        return;
    }
    let inputs = cx.default_global::<FocusedInputs>();
    if focused {
        inputs.0.insert(id, state);
    } else {
        inputs.0.remove(&id);
    }
}

/// The input that has the focus in `window`, if one does. One that lost it without being drawn again, as one taken out
/// of the window while focused, is forgotten here.
pub fn focused(window: &Window, cx: &mut App) -> Option<AnyInputState> {
    let id = window.window_handle().window_id();
    let state = cx.try_global::<FocusedInputs>()?.0.get(&id)?.clone();
    if state.focus_handle(cx).is_focused(window) {
        return Some(state);
    }
    cx.default_global::<FocusedInputs>().0.remove(&id);
    None
}
