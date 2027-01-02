//! The keys of the controls, as a `SwiftUI` app has them from the system: Tab and Shift-Tab between controls, Return and
//! Escape in a dialog, the arrows in a choice group or a list, the editing keys, and an input's keys. Each is a GPUI
//! action; [`crate::app::install`] binds it to the keys of the system the app runs on, and a view takes it with
//! `on_action`.
//!
//! - Tab and Shift-Tab are the behaviour layer's: the root of a window `open_window` opened moves the focus to
//!   the next control and back, and keeps it inside the innermost focus trap that holds it, a dialog for one
//!   (`gpui_base::FocusTrapElement`). saseon binds them to nothing.
//! - [`Confirm`] and [`Cancel`] are the behaviour layer's actions for a dialog's default and cancel buttons, which saseon
//!   re-exports where Kit has them. Inside [`DIALOG`] the behaviour layer binds Return to [`Confirm`] and Escape to
//!   [`Cancel`], so elsewhere Return and Space press the focused button, as GPUI's click does. Escape is [`Cancel`]
//!   anywhere else too, for the nearest view that takes it, after an input: it empties an input made to
//!   (`clean_on_escape`) and goes on to [`Cancel`] otherwise. An app takes [`Cancel`] rather than binding Escape
//!   itself: an Escape bound with no context would come before an input's again.
//! - [`SelectNext`] and [`SelectPrevious`] move inside [`CHOICES`].
//! - The Edit menu's actions, `input::Undo`, `Redo`, `Cut`, `Copy`, `Paste` and `SelectAll`, are
//!   the behaviour layer's own, in `gpui_base::input` where Kit puts them, which saseon re-exports as `saseon::input`; the keys here bind them for every view. They
//!   go to the focused view, as the Edit menu's items do, an input among them. A view that does not
//!   take them leaves the menu's items greyed out.
//! - An input's own keys (by character, word and line, Shift to select, the deletions) are the behaviour layer's, bound
//!   by [`crate::init`] inside [`INPUT`] to the keys of the system saseon was built for. The marked text of an input
//!   method is the input's `EntityInputHandler`, not a key.
//!
//! A key that no view takes goes on to the view as a plain key press.

use gpui::{KeyBinding, OperatingSystem};

/// The key context of a dialog, the behaviour layer's: Return there is [`Confirm`] and Escape [`Cancel`]. A dialog sets
/// it with `key_context`.
pub const DIALOG: &str = "Dialog";
/// A layer where the app-wide Escape shortcut must leave cancellation to the layer's controls.
#[doc(hidden)]
pub const KEEP_ON_ESCAPE: &str = "SaseonKeepOnEscape";
/// The key context of a choice group or a list: the arrows there are [`SelectNext`] and [`SelectPrevious`].
pub const CHOICES: &str = "Choices";
/// The key context of an input: the behaviour layer's own, where it binds an input's keys.
pub const INPUT: &str = "Input";

pub use gpui_base::actions::{Cancel, Confirm};

use gpui_base::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};

gpui::actions!(
    saseon,
    [
        /// Moves to the next choice of a choice group or the next row of a list: → and ↓ inside [`CHOICES`].
        SelectNext,
        /// Moves to the previous choice or row: ← and ↑ inside [`CHOICES`].
        SelectPrevious,
    ]
);

/// The key of the key event being handled, a modifier's too, by its place on the keyboard: its usage on the keyboard
/// page of the USB HID tables, where A is 0x04 and the left Shift 0xE1. A [`gpui::Keystroke`] names a key by what it
/// types here; this is for what is typed into elsewhere, where another layout or input method reads the key. None
/// outside a key event's handler, and on systems other than macOS, which do not say yet.
pub fn pressed_key() -> Option<u16> {
    saseon_os::key::pressed()
}

/// Whether `os` takes Command for its shortcuts, as macOS and iOS do, or Control, as the others do.
pub fn takes_command(os: OperatingSystem) -> bool {
    matches!(os, OperatingSystem::Mac | OperatingSystem::Ios)
}

/// The bindings of every key here, for `os`: those of macOS on macOS and iOS (with a keyboard), those of Windows and
/// Linux elsewhere. A browser follows the system it runs on.
pub(crate) fn bindings(os: OperatingSystem) -> Vec<KeyBinding> {
    let outside = format!("!{KEEP_ON_ESCAPE}");
    let mut keys = vec![
        // Escape inside a dialog is the behaviour layer's binding; outside, it is the same action for the nearest view.
        KeyBinding::new("escape", Cancel, Some(&outside)),
        // The fallback matches as deep as an input's own, and the later of two as deep wins: so the
        // input's Escape comes first again, and it goes on to Cancel when it has nothing to empty.
        KeyBinding::new("escape", gpui_base::input::Escape, Some(INPUT)),
        KeyBinding::new("right", SelectNext, Some(CHOICES)),
        KeyBinding::new("down", SelectNext, Some(CHOICES)),
        KeyBinding::new("left", SelectPrevious, Some(CHOICES)),
        KeyBinding::new("up", SelectPrevious, Some(CHOICES)),
    ];
    if takes_command(os) {
        keys.extend([
            KeyBinding::new("cmd-z", Undo, None),
            KeyBinding::new("cmd-shift-z", Redo, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-a", SelectAll, None),
        ]);
    } else {
        keys.extend([
            KeyBinding::new("ctrl-z", Undo, None),
            KeyBinding::new("ctrl-y", Redo, None),
            KeyBinding::new("ctrl-shift-z", Redo, None),
            KeyBinding::new("ctrl-x", Cut, None),
            KeyBinding::new("ctrl-c", Copy, None),
            KeyBinding::new("ctrl-v", Paste, None),
            KeyBinding::new("ctrl-a", SelectAll, None),
        ]);
    }
    keys
}
