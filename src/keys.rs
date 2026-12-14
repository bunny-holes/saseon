//! The keys of the controls, as a `SwiftUI` app has them from the system: Tab and Shift-Tab between controls, Return and
//! Escape in a dialog, the arrows in a choice group or a list, the editing keys, and a text field's keys. Each is a GPUI
//! action; [`crate::app::install`] binds it to the keys of the system the app runs on, and a view takes it with
//! `on_action`.
//!
//! - [`FocusNext`] and [`FocusPrevious`] move the focus in the window the keys went to; `install` does that for every
//!   app. A view that keeps the focus inside itself, a modal dialog for one, takes them first.
//! - [`Confirm`] and [`Cancel`] are a dialog's default and cancel buttons. Return is [`Confirm`] only inside
//!   [`DIALOG`], so elsewhere Return and Space press the focused button, as GPUI's click does. Escape is [`Cancel`]
//!   anywhere, for the nearest view that takes it.
//! - [`SelectNext`] and [`SelectPrevious`] move inside [`CHOICES`].
//! - [`Undo`], [`Redo`], [`Cut`], [`Copy`], [`Paste`] and [`SelectAll`] go to the focused view, as the Edit menu's
//!   items do. A view that does not take them leaves the menu's items greyed out.
//! - [`text`] holds a text field's keys, inside [`TEXT_FIELD`]. The marked text of an input method is the field's own
//!   `EntityInputHandler`, not a key.
//!
//! A key that no view takes goes on to the view as a plain key press.

use gpui::{KeyBinding, OperatingSystem};

/// The key context of a dialog: Return there is [`Confirm`]. A dialog sets it with `key_context`.
pub const DIALOG: &str = "Dialog";
/// The key context of a choice group or a list: the arrows there are [`SelectNext`] and [`SelectPrevious`].
pub const CHOICES: &str = "Choices";
/// The key context of a text field: the keys of [`text`].
pub const TEXT_FIELD: &str = "TextField";

gpui::actions!(
    saseon,
    [
        /// Moves the focus to the next control of the window: Tab.
        FocusNext,
        /// Moves the focus to the previous control of the window: Shift-Tab.
        FocusPrevious,
        /// Runs a dialog's default button: Return inside [`DIALOG`].
        Confirm,
        /// Runs a dialog's cancel button, or ends what a view is in the middle of: Escape.
        Cancel,
        /// Moves to the next choice of a choice group or the next row of a list: → and ↓ inside [`CHOICES`].
        SelectNext,
        /// Moves to the previous choice or row: ← and ↑ inside [`CHOICES`].
        SelectPrevious,
        /// Undoes the last change: ⌘Z, Control-Z elsewhere.
        Undo,
        /// Does again what Undo undid: ⇧⌘Z, Control-Y or Control-Shift-Z elsewhere.
        Redo,
        /// Cuts the selection: ⌘X, Control-X elsewhere.
        Cut,
        /// Copies the selection: ⌘C, Control-C elsewhere.
        Copy,
        /// Pastes: ⌘V, Control-V elsewhere.
        Paste,
        /// Selects everything: ⌘A, Control-A elsewhere.
        SelectAll,
    ]
);

/// A text field's keys, inside [`TEXT_FIELD`]: by character, word, line and the whole text, Shift to select, and the
/// deletions. On macOS the Control keys of Emacs that every Mac text field has (⌃A, ⌃E, ⌃K, ⌃D, ⌃H) too.
pub mod text {
    gpui::actions!(
        saseon_text,
        [
            /// Moves the cursor one character back: ←.
            Left,
            /// Moves the cursor one character on: →.
            Right,
            /// Extends the selection one character back: ⇧←.
            SelectLeft,
            /// Extends the selection one character on: ⇧→.
            SelectRight,
            /// Moves the cursor to the start of the word: ⌥←, Control-← elsewhere.
            WordLeft,
            /// Moves the cursor to the end of the word: ⌥→, Control-→ elsewhere.
            WordRight,
            /// Extends the selection to the start of the word: ⌥⇧←, Control-Shift-← elsewhere.
            SelectWordLeft,
            /// Extends the selection to the end of the word: ⌥⇧→, Control-Shift-→ elsewhere.
            SelectWordRight,
            /// Moves the cursor to the start of the line: ⌘← and ⌃A, Home elsewhere.
            LineStart,
            /// Moves the cursor to the end of the line: ⌘→ and ⌃E, End elsewhere.
            LineEnd,
            /// Extends the selection to the start of the line: ⌘⇧←, Shift-Home elsewhere.
            SelectToLineStart,
            /// Extends the selection to the end of the line: ⌘⇧→, Shift-End elsewhere.
            SelectToLineEnd,
            /// Moves the cursor to the start of the text: ⌘↑, Control-Home elsewhere.
            Start,
            /// Moves the cursor to the end of the text: ⌘↓, Control-End elsewhere.
            End,
            /// Extends the selection to the start of the text: ⌘⇧↑, Control-Shift-Home elsewhere.
            SelectToStart,
            /// Extends the selection to the end of the text: ⌘⇧↓, Control-Shift-End elsewhere.
            SelectToEnd,
            /// Deletes the character before the cursor, or the selection: ⌫ and ⌃H.
            DeleteBackward,
            /// Deletes the character after the cursor, or the selection: ⌦ and ⌃D, Delete elsewhere.
            DeleteForward,
            /// Deletes to the start of the word: ⌥⌫, Control-Backspace elsewhere.
            DeleteWordBackward,
            /// Deletes to the end of the word: ⌥⌦, Control-Delete elsewhere.
            DeleteWordForward,
            /// Deletes to the start of the line: ⌘⌫.
            DeleteToLineStart,
            /// Deletes to the end of the line: ⌃K.
            DeleteToLineEnd,
        ]
    );
}

/// Whether `os` takes Command for its shortcuts, as macOS and iOS do, or Control, as the others do.
pub(crate) fn takes_command(os: OperatingSystem) -> bool {
    matches!(os, OperatingSystem::Mac | OperatingSystem::Ios)
}

/// The bindings of every key here, for `os`: those of macOS on macOS and iOS (with a keyboard), those of Windows and
/// Linux elsewhere. A browser follows the system it runs on.
pub(crate) fn bindings(os: OperatingSystem) -> Vec<KeyBinding> {
    let mut keys = vec![
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("escape", Cancel, None),
        KeyBinding::new("enter", Confirm, Some(DIALOG)),
        KeyBinding::new("right", SelectNext, Some(CHOICES)),
        KeyBinding::new("down", SelectNext, Some(CHOICES)),
        KeyBinding::new("left", SelectPrevious, Some(CHOICES)),
        KeyBinding::new("up", SelectPrevious, Some(CHOICES)),
        KeyBinding::new("left", text::Left, Some(TEXT_FIELD)),
        KeyBinding::new("right", text::Right, Some(TEXT_FIELD)),
        KeyBinding::new("shift-left", text::SelectLeft, Some(TEXT_FIELD)),
        KeyBinding::new("shift-right", text::SelectRight, Some(TEXT_FIELD)),
        KeyBinding::new("backspace", text::DeleteBackward, Some(TEXT_FIELD)),
        KeyBinding::new("delete", text::DeleteForward, Some(TEXT_FIELD)),
    ];
    if takes_command(os) {
        keys.extend([
            KeyBinding::new("cmd-z", Undo, None),
            KeyBinding::new("cmd-shift-z", Redo, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("cmd-a", SelectAll, None),
            KeyBinding::new("alt-left", text::WordLeft, Some(TEXT_FIELD)),
            KeyBinding::new("alt-right", text::WordRight, Some(TEXT_FIELD)),
            KeyBinding::new("alt-shift-left", text::SelectWordLeft, Some(TEXT_FIELD)),
            KeyBinding::new("alt-shift-right", text::SelectWordRight, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-left", text::LineStart, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-a", text::LineStart, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-right", text::LineEnd, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-e", text::LineEnd, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-shift-left", text::SelectToLineStart, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-shift-right", text::SelectToLineEnd, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-up", text::Start, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-down", text::End, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-shift-up", text::SelectToStart, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-shift-down", text::SelectToEnd, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-h", text::DeleteBackward, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-d", text::DeleteForward, Some(TEXT_FIELD)),
            KeyBinding::new("alt-backspace", text::DeleteWordBackward, Some(TEXT_FIELD)),
            KeyBinding::new("alt-delete", text::DeleteWordForward, Some(TEXT_FIELD)),
            KeyBinding::new("cmd-backspace", text::DeleteToLineStart, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-k", text::DeleteToLineEnd, Some(TEXT_FIELD)),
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
            KeyBinding::new("ctrl-left", text::WordLeft, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-right", text::WordRight, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-shift-left", text::SelectWordLeft, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-shift-right", text::SelectWordRight, Some(TEXT_FIELD)),
            KeyBinding::new("home", text::LineStart, Some(TEXT_FIELD)),
            KeyBinding::new("end", text::LineEnd, Some(TEXT_FIELD)),
            KeyBinding::new("shift-home", text::SelectToLineStart, Some(TEXT_FIELD)),
            KeyBinding::new("shift-end", text::SelectToLineEnd, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-home", text::Start, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-end", text::End, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-shift-home", text::SelectToStart, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-shift-end", text::SelectToEnd, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-backspace", text::DeleteWordBackward, Some(TEXT_FIELD)),
            KeyBinding::new("ctrl-delete", text::DeleteWordForward, Some(TEXT_FIELD)),
        ]);
    }
    keys
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        Action, AppContext as _, Context, Div, FocusHandle, InteractiveElement as _, IntoElement,
        ParentElement as _, PlatformInfo, PlatformTarget, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, div, px,
    };

    use super::*;
    use crate::app::{Commands, install};

    /// Where the focus is when a key is pressed.
    #[derive(Clone, Copy, Debug)]
    enum Place {
        /// A control outside any context of these.
        Plain,
        /// A control inside a dialog.
        Dialog,
        /// A choice of a choice group.
        Choices,
        /// A text field.
        Field,
    }

    use Place::{Choices, Dialog, Field, Plain};

    /// A window with a control in each place, every one a tab stop, under a view that takes every action here: what
    /// the keys reach is then what the bindings and their contexts say, not what some view happens to take.
    struct Probe {
        focus: [FocusHandle; 4],
    }

    impl Probe {
        fn new(cx: &mut Context<Self>) -> Self {
            Self {
                focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            }
        }
    }

    /// `element` with a listener for `A` that takes it and does nothing else.
    fn takes<A: Action>(element: Div) -> Div {
        element.on_action(|_: &A, _, _| {})
    }

    /// A listener for every action here but Tab's and Shift-Tab's, which are left to the global listeners `install`
    /// adds, which move the focus.
    const EVERY_ACTION: [fn(Div) -> Div; 32] = [
        takes::<Confirm>,
        takes::<Cancel>,
        takes::<SelectNext>,
        takes::<SelectPrevious>,
        takes::<Undo>,
        takes::<Redo>,
        takes::<Cut>,
        takes::<Copy>,
        takes::<Paste>,
        takes::<SelectAll>,
        takes::<text::Left>,
        takes::<text::Right>,
        takes::<text::SelectLeft>,
        takes::<text::SelectRight>,
        takes::<text::WordLeft>,
        takes::<text::WordRight>,
        takes::<text::SelectWordLeft>,
        takes::<text::SelectWordRight>,
        takes::<text::LineStart>,
        takes::<text::LineEnd>,
        takes::<text::SelectToLineStart>,
        takes::<text::SelectToLineEnd>,
        takes::<text::Start>,
        takes::<text::End>,
        takes::<text::SelectToStart>,
        takes::<text::SelectToEnd>,
        takes::<text::DeleteBackward>,
        takes::<text::DeleteForward>,
        takes::<text::DeleteWordBackward>,
        takes::<text::DeleteWordForward>,
        takes::<text::DeleteToLineStart>,
        takes::<text::DeleteToLineEnd>,
    ];

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let [plain, dialog, choices, field] = self.focus.clone();
            let control = |focus: &FocusHandle| div().track_focus(focus).size(px(10.));
            EVERY_ACTION
                .iter()
                .fold(div().size_full(), |element, take| take(element))
                .child(control(&plain))
                .child(div().key_context(DIALOG).child(control(&dialog)))
                .child(div().key_context(CHOICES).child(control(&choices)))
                .child(control(&field).key_context(TEXT_FIELD))
        }
    }

    /// How the probe's window opens.
    #[derive(Clone, Copy)]
    enum Opened {
        /// The probe is the window's root.
        Alone,
        /// Under the behaviour layer's root, with the layer started first, as `window::open` and `crate::init` give an
        /// app: its keys are bound too, before saseon's.
        Rooted,
    }

    /// The probe's window, with the keys of `os` installed as an app installs them.
    fn probe(
        cx: &mut TestAppContext,
        os: OperatingSystem,
        opened: Opened,
    ) -> (gpui::Entity<Probe>, VisualTestContext) {
        cx.set_platform_info(PlatformInfo {
            os,
            target: PlatformTarget::Native,
        });
        if let Opened::Rooted = opened {
            cx.update(crate::init);
        }
        cx.update(|cx| install(cx, Commands::new("Example")));
        let (probe, mut window) = match opened {
            Opened::Alone => {
                let (probe, window) = cx.add_window_view(|_, cx| Probe::new(cx));
                (probe, window.clone())
            }
            Opened::Rooted => {
                let root = cx.add_window(|window, cx| {
                    let probe = cx.new(Probe::new);
                    crate::window::root(probe.into(), window, cx)
                });
                let probe = cx
                    .update(|cx| crate::window::view::<Probe>(root.into(), cx))
                    .expect("the root holds the probe");
                (probe, VisualTestContext::from_window(root.into(), cx))
            }
        };
        // As the window the keys go to is on a desktop. The test platform opens a window inactive.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        (probe, window)
    }

    /// The name of the action `keys` reach with the focus in `place`, if any view takes one.
    fn reached(
        probe: &gpui::Entity<Probe>,
        window: &mut VisualTestContext,
        place: Place,
        keys: &str,
    ) -> Option<&'static str> {
        let focus = probe.read_with(window, |probe, _| probe.focus[place as usize].clone());
        window.update(|window, cx| focus.focus(window, cx));
        window.run_until_parked();
        let seen = Rc::new(RefCell::new(None));
        let record = seen.clone();
        let _observing = window.update(|_, cx| {
            cx.observe_keystrokes(move |event, _, _| {
                *record.borrow_mut() = Some(event.action.as_ref().map(|action| action.name()));
            })
        });
        window.simulate_keystrokes(keys);
        let seen = seen.take();
        seen.expect("the window saw the keys")
    }

    /// Presses each key of `table` in its place and lists those that reach another action than the table says.
    fn check(
        cx: &mut TestAppContext,
        os: OperatingSystem,
        table: &[(Place, &str, Option<&str>)],
        opened: Opened,
    ) {
        let (probe, mut window) = probe(cx, os, opened);
        let wrong: Vec<String> = table
            .iter()
            .filter_map(|&(place, keys, expected)| {
                let actual = reached(&probe, &mut window, place, keys);
                (actual != expected)
                    .then(|| format!("{place:?} {keys}: {actual:?}, not {expected:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{os:?}:\n{}", wrong.join("\n"));
    }

    /// What every system has the same keys for.
    const EVERYWHERE: &[(Place, &str, Option<&str>)] = &[
        (Plain, "tab", Some("saseon::FocusNext")),
        (Plain, "shift-tab", Some("saseon::FocusPrevious")),
        (Field, "tab", Some("saseon::FocusNext")),
        (Plain, "escape", Some("saseon::Cancel")),
        (Dialog, "escape", Some("saseon::Cancel")),
        (Dialog, "enter", Some("saseon::Confirm")),
        // Outside a dialog Return and Space are the focused button's own press.
        (Plain, "enter", None),
        (Plain, "space", None),
        (Dialog, "space", None),
        (Choices, "right", Some("saseon::SelectNext")),
        (Choices, "down", Some("saseon::SelectNext")),
        (Choices, "left", Some("saseon::SelectPrevious")),
        (Choices, "up", Some("saseon::SelectPrevious")),
        (Plain, "right", None),
        (Plain, "down", None),
        (Field, "left", Some("saseon_text::Left")),
        (Field, "right", Some("saseon_text::Right")),
        (Field, "shift-left", Some("saseon_text::SelectLeft")),
        (Field, "shift-right", Some("saseon_text::SelectRight")),
        (Field, "backspace", Some("saseon_text::DeleteBackward")),
        (Field, "delete", Some("saseon_text::DeleteForward")),
        // Up and Down go on to a list round the field.
        (Field, "up", None),
        (Field, "down", None),
    ];

    /// macOS: Command for editing, and the text keys of every Mac text field.
    const MAC: &[(Place, &str, Option<&str>)] = &[
        (Plain, "cmd-z", Some("saseon::Undo")),
        (Plain, "cmd-shift-z", Some("saseon::Redo")),
        (Plain, "cmd-x", Some("saseon::Cut")),
        (Plain, "cmd-c", Some("saseon::Copy")),
        (Plain, "cmd-v", Some("saseon::Paste")),
        (Plain, "cmd-a", Some("saseon::SelectAll")),
        (Field, "cmd-a", Some("saseon::SelectAll")),
        (Plain, "ctrl-z", None),
        (Plain, "ctrl-c", None),
        (Field, "alt-left", Some("saseon_text::WordLeft")),
        (Field, "alt-right", Some("saseon_text::WordRight")),
        (Field, "alt-shift-left", Some("saseon_text::SelectWordLeft")),
        (
            Field,
            "alt-shift-right",
            Some("saseon_text::SelectWordRight"),
        ),
        (Field, "cmd-left", Some("saseon_text::LineStart")),
        (Field, "cmd-right", Some("saseon_text::LineEnd")),
        (Field, "ctrl-a", Some("saseon_text::LineStart")),
        (Field, "ctrl-e", Some("saseon_text::LineEnd")),
        (
            Field,
            "cmd-shift-left",
            Some("saseon_text::SelectToLineStart"),
        ),
        (
            Field,
            "cmd-shift-right",
            Some("saseon_text::SelectToLineEnd"),
        ),
        (Field, "cmd-up", Some("saseon_text::Start")),
        (Field, "cmd-down", Some("saseon_text::End")),
        (Field, "cmd-shift-up", Some("saseon_text::SelectToStart")),
        (Field, "cmd-shift-down", Some("saseon_text::SelectToEnd")),
        (Field, "ctrl-h", Some("saseon_text::DeleteBackward")),
        (Field, "ctrl-d", Some("saseon_text::DeleteForward")),
        (
            Field,
            "alt-backspace",
            Some("saseon_text::DeleteWordBackward"),
        ),
        (Field, "alt-delete", Some("saseon_text::DeleteWordForward")),
        (
            Field,
            "cmd-backspace",
            Some("saseon_text::DeleteToLineStart"),
        ),
        (Field, "ctrl-k", Some("saseon_text::DeleteToLineEnd")),
        (Field, "home", None),
        (Field, "ctrl-left", None),
    ];

    /// Windows and Linux: Control for editing, Home and End.
    const CONTROL: &[(Place, &str, Option<&str>)] = &[
        (Plain, "ctrl-z", Some("saseon::Undo")),
        (Plain, "ctrl-y", Some("saseon::Redo")),
        (Plain, "ctrl-shift-z", Some("saseon::Redo")),
        (Plain, "ctrl-x", Some("saseon::Cut")),
        (Plain, "ctrl-c", Some("saseon::Copy")),
        (Plain, "ctrl-v", Some("saseon::Paste")),
        (Plain, "ctrl-a", Some("saseon::SelectAll")),
        (Field, "ctrl-a", Some("saseon::SelectAll")),
        (Plain, "cmd-z", None),
        (Plain, "cmd-c", None),
        (Field, "ctrl-left", Some("saseon_text::WordLeft")),
        (Field, "ctrl-right", Some("saseon_text::WordRight")),
        (
            Field,
            "ctrl-shift-left",
            Some("saseon_text::SelectWordLeft"),
        ),
        (
            Field,
            "ctrl-shift-right",
            Some("saseon_text::SelectWordRight"),
        ),
        (Field, "home", Some("saseon_text::LineStart")),
        (Field, "end", Some("saseon_text::LineEnd")),
        (Field, "shift-home", Some("saseon_text::SelectToLineStart")),
        (Field, "shift-end", Some("saseon_text::SelectToLineEnd")),
        (Field, "ctrl-home", Some("saseon_text::Start")),
        (Field, "ctrl-end", Some("saseon_text::End")),
        (Field, "ctrl-shift-home", Some("saseon_text::SelectToStart")),
        (Field, "ctrl-shift-end", Some("saseon_text::SelectToEnd")),
        (
            Field,
            "ctrl-backspace",
            Some("saseon_text::DeleteWordBackward"),
        ),
        (Field, "ctrl-delete", Some("saseon_text::DeleteWordForward")),
        (Field, "alt-left", None),
        (Field, "cmd-left", None),
        (Field, "ctrl-k", None),
    ];

    #[gpui::test]
    fn every_key_reaches_its_action_on_macos(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Mac,
            &[EVERYWHERE, MAC].concat(),
            Opened::Alone,
        );
    }

    #[gpui::test]
    fn every_key_reaches_its_action_on_windows(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Windows,
            &[EVERYWHERE, CONTROL].concat(),
            Opened::Alone,
        );
    }

    #[gpui::test]
    fn every_key_reaches_its_action_on_linux(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Linux,
            &[EVERYWHERE, CONTROL].concat(),
            Opened::Alone,
        );
    }

    /// An iPad's keyboard has Command, as a Mac's does.
    #[gpui::test]
    fn an_ipad_keyboard_has_the_keys_of_macos(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Ios,
            &[EVERYWHERE, MAC].concat(),
            Opened::Alone,
        );
    }

    /// The behaviour layer's root and its keys (Tab, Shift-Tab and Copy at the root, Return and Escape in its dialogs,
    /// which share saseon's "Dialog") change nothing a key reaches in a window `window::open` opened.
    #[gpui::test]
    fn every_key_reaches_its_action_under_the_root_on_macos(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Mac,
            &[EVERYWHERE, MAC].concat(),
            Opened::Rooted,
        );
    }

    #[gpui::test]
    fn every_key_reaches_its_action_under_the_root_on_windows(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Windows,
            &[EVERYWHERE, CONTROL].concat(),
            Opened::Rooted,
        );
    }

    #[gpui::test]
    fn every_key_reaches_its_action_under_the_root_on_linux(cx: &mut TestAppContext) {
        check(
            cx,
            OperatingSystem::Linux,
            &[EVERYWHERE, CONTROL].concat(),
            Opened::Rooted,
        );
    }

    /// Tab moves the focus to the next stop and Shift-Tab back, in the window the keys went to.
    #[gpui::test]
    fn tab_and_shift_tab_move_the_focus(cx: &mut TestAppContext) {
        tab_round(cx, Opened::Alone);
    }

    /// And so under the behaviour layer's root.
    #[gpui::test]
    fn tab_and_shift_tab_move_the_focus_under_the_root(cx: &mut TestAppContext) {
        tab_round(cx, Opened::Rooted);
    }

    /// Tabs forward through the probe's stops and back.
    fn tab_round(cx: &mut TestAppContext, opened: Opened) {
        let (probe, mut window) = probe(cx, cx.update(|cx| cx.platform_info().os), opened);
        let focus = probe.read_with(&window, |probe, _| probe.focus.clone());
        let focused = |window: &mut VisualTestContext| {
            window.update(|window, _| focus.iter().position(|focus| focus.is_focused(window)))
        };
        window.update(|window, cx| focus[0].focus(window, cx));
        for expected in [1, 2, 3] {
            window.simulate_keystrokes("tab");
            assert_eq!(focused(&mut window), Some(expected));
        }
        for expected in [2, 1, 0] {
            window.simulate_keystrokes("shift-tab");
            assert_eq!(focused(&mut window), Some(expected));
        }
    }
}
