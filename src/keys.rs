//! The keys of the controls, as a `SwiftUI` app has them from the system: Tab and Shift-Tab between controls, Return and
//! Escape in a dialog, the arrows in a choice group or a list, the editing keys, and an input's keys. Each is a GPUI
//! action; [`crate::app::install`] binds it to the keys of the system the app runs on, and a view takes it with
//! `on_action`.
//!
//! - [`FocusNext`] and [`FocusPrevious`] move the focus in the window the keys went to; `install` does that for every
//!   app. A view that keeps the focus inside itself, a modal dialog for one, takes them first.
//! - [`Confirm`] and [`Cancel`] are a dialog's default and cancel buttons. Return is [`Confirm`] only inside
//!   [`DIALOG`], so elsewhere Return and Space press the focused button, as GPUI's click does. Escape is [`Cancel`]
//!   anywhere, for the nearest view that takes it, after an input: it empties an input made to (`clean_on_escape`) and
//!   goes on to [`Cancel`] otherwise.
//! - [`SelectNext`] and [`SelectPrevious`] move inside [`CHOICES`].
//! - [`Undo`], [`Redo`], [`Cut`], [`Copy`](struct@Copy), [`Paste`] and [`SelectAll`] go to the focused view, as the
//!   Edit menu's items do. A view that does not take them leaves the menu's items greyed out. They are the behaviour
//!   layer's own `input` actions, so the Edit menu reaches an [`crate::input::Input`] too.
//! - An input's own keys (by character, word and line, Shift to select, the deletions) are the behaviour layer's, bound
//!   by [`crate::init`] inside [`INPUT`] to the keys of the system saseon was built for. The marked text of an input
//!   method is the input's `EntityInputHandler`, not a key.
//!
//! A key that no view takes goes on to the view as a plain key press.

use gpui::{KeyBinding, OperatingSystem};

/// The key context of a dialog: Return there is [`Confirm`]. A dialog sets it with `key_context`.
pub const DIALOG: &str = "Dialog";
/// The key context of a choice group or a list: the arrows there are [`SelectNext`] and [`SelectPrevious`].
pub const CHOICES: &str = "Choices";
/// The key context of an [`crate::input::Input`]: the behaviour layer's own, where it binds an input's keys.
pub const INPUT: &str = "Input";

/// Copies the selection: ⌘C, Control-C elsewhere.
pub use gpui_base::input::Copy;
/// Cuts the selection: ⌘X, Control-X elsewhere.
pub use gpui_base::input::Cut;
/// Pastes: ⌘V, Control-V elsewhere.
pub use gpui_base::input::Paste;
/// Does again what Undo undid: ⇧⌘Z, Control-Y or Control-Shift-Z elsewhere.
pub use gpui_base::input::Redo;
/// Selects everything: ⌘A, Control-A elsewhere.
pub use gpui_base::input::SelectAll;
/// Undoes the last change: ⌘Z, Control-Z elsewhere. The behaviour layer's own, which an input takes.
pub use gpui_base::input::Undo;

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
    ]
);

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
        // A binding without a context matches as deep as an input's own, and the later of two as deep wins: so the
        // input's Escape comes first again, and it goes on to Cancel when it has nothing to empty.
        KeyBinding::new("escape", gpui_base::input::Escape, Some(INPUT)),
        KeyBinding::new("enter", Confirm, Some(DIALOG)),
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        Action, AppContext as _, Context, Div, FocusHandle, InteractiveElement as _, IntoElement,
        ParentElement as _, PlatformInfo, PlatformTarget, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, div, px,
    };

    use gpui_base::input;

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
        /// An input.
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
    /// adds, which move the focus, and for the behaviour layer's input actions [`FIELD`] names, which an input takes.
    /// Not its `IndentInline`, `MoveUp` or `MoveDown`: a one-line input takes none of them, so Tab, Up and Down go on.
    const EVERY_ACTION: [fn(Div) -> Div; 34] = [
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
        takes::<input::MoveLeft>,
        takes::<input::MoveRight>,
        takes::<gpui_base::actions::SelectLeft>,
        takes::<gpui_base::actions::SelectRight>,
        takes::<input::MoveToPreviousWord>,
        takes::<input::MoveToNextWord>,
        takes::<input::SelectToPreviousWordStart>,
        takes::<input::SelectToNextWordEnd>,
        takes::<input::MoveHome>,
        takes::<input::MoveEnd>,
        takes::<input::SelectToStartOfLine>,
        takes::<input::SelectToEndOfLine>,
        takes::<input::MoveToStart>,
        takes::<input::MoveToEnd>,
        takes::<input::SelectToStart>,
        takes::<input::SelectToEnd>,
        takes::<input::Backspace>,
        takes::<input::Delete>,
        takes::<input::DeleteToPreviousWordStart>,
        takes::<input::DeleteToNextWordEnd>,
        takes::<input::DeleteToBeginningOfLine>,
        takes::<input::DeleteToEndOfLine>,
        takes::<input::Enter>,
        takes::<input::Escape>,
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
                .child(control(&field).key_context(INPUT))
        }
    }

    /// How the probe's window opens.
    #[derive(Clone, Copy)]
    enum Opened {
        /// The probe is the window's root.
        Alone,
        /// Under the behaviour layer's root, with the layer started first, as `open_window` and `crate::init` give an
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
                let probe = cx.new(Probe::new);
                let root = cx.add_window({
                    let probe = probe.clone();
                    |window, cx| gpui_base::Root::new(probe, window, cx)
                });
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
                let expected = match opened {
                    Opened::Rooted if keys == ROOT_COPY => Some("input::Copy"),
                    _ => expected,
                };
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
        // An input takes Escape before any view round it.
        (Field, "escape", Some("input::Escape")),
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
        // Up and Down go on to a list round the field.
        (Field, "up", None),
        (Field, "down", None),
    ];

    /// macOS: Command for editing.
    const MAC: &[(Place, &str, Option<&str>)] = &[
        (Plain, "cmd-z", Some("input::Undo")),
        (Plain, "cmd-shift-z", Some("input::Redo")),
        (Plain, "cmd-x", Some("input::Cut")),
        (Plain, "cmd-c", Some("input::Copy")),
        (Plain, "cmd-v", Some("input::Paste")),
        (Plain, "cmd-a", Some("input::SelectAll")),
        (Plain, "ctrl-z", None),
        (Plain, "ctrl-c", None),
    ];

    /// Windows and Linux: Control for editing.
    const CONTROL: &[(Place, &str, Option<&str>)] = &[
        (Plain, "ctrl-z", Some("input::Undo")),
        (Plain, "ctrl-y", Some("input::Redo")),
        (Plain, "ctrl-shift-z", Some("input::Redo")),
        (Plain, "ctrl-x", Some("input::Cut")),
        (Plain, "ctrl-c", Some("input::Copy")),
        (Plain, "ctrl-v", Some("input::Paste")),
        (Plain, "ctrl-a", Some("input::SelectAll")),
        (Plain, "cmd-z", None),
        (Plain, "cmd-c", None),
    ];

    /// An input's own keys, which [`crate::init`] binds inside [`INPUT`] for the system saseon was built for: the text
    /// keys of every Mac text field.
    #[cfg(target_os = "macos")]
    const FIELD: &[(Place, &str, Option<&str>)] = &[
        (Field, "left", Some("input::MoveLeft")),
        (Field, "right", Some("input::MoveRight")),
        (Field, "shift-left", Some("ui::SelectLeft")),
        (Field, "shift-right", Some("ui::SelectRight")),
        (Field, "backspace", Some("input::Backspace")),
        (Field, "delete", Some("input::Delete")),
        (Field, "alt-left", Some("input::MoveToPreviousWord")),
        (Field, "alt-right", Some("input::MoveToNextWord")),
        (
            Field,
            "alt-shift-left",
            Some("input::SelectToPreviousWordStart"),
        ),
        (Field, "alt-shift-right", Some("input::SelectToNextWordEnd")),
        (Field, "cmd-left", Some("input::MoveHome")),
        (Field, "cmd-right", Some("input::MoveEnd")),
        (Field, "ctrl-a", Some("input::MoveHome")),
        (Field, "ctrl-e", Some("input::MoveEnd")),
        (Field, "cmd-shift-left", Some("input::SelectToStartOfLine")),
        (Field, "cmd-shift-right", Some("input::SelectToEndOfLine")),
        (Field, "cmd-up", Some("input::MoveToStart")),
        (Field, "cmd-down", Some("input::MoveToEnd")),
        (Field, "cmd-shift-up", Some("input::SelectToStart")),
        (Field, "cmd-shift-down", Some("input::SelectToEnd")),
        (Field, "ctrl-h", Some("input::Backspace")),
        (
            Field,
            "alt-backspace",
            Some("input::DeleteToPreviousWordStart"),
        ),
        (Field, "alt-delete", Some("input::DeleteToNextWordEnd")),
        (
            Field,
            "cmd-backspace",
            Some("input::DeleteToBeginningOfLine"),
        ),
        (Field, "ctrl-k", Some("input::DeleteToEndOfLine")),
        (Field, "cmd-a", Some("input::SelectAll")),
        (Field, "cmd-z", Some("input::Undo")),
        (Field, "enter", Some("input::Enter")),
    ];

    /// An input's own keys elsewhere: Control, Home and End.
    #[cfg(not(target_os = "macos"))]
    const FIELD: &[(Place, &str, Option<&str>)] = &[
        (Field, "left", Some("input::MoveLeft")),
        (Field, "right", Some("input::MoveRight")),
        (Field, "shift-left", Some("ui::SelectLeft")),
        (Field, "shift-right", Some("ui::SelectRight")),
        (Field, "backspace", Some("input::Backspace")),
        (Field, "delete", Some("input::Delete")),
        (Field, "ctrl-left", Some("input::MoveToPreviousWord")),
        (Field, "ctrl-right", Some("input::MoveToNextWord")),
        (
            Field,
            "ctrl-shift-left",
            Some("input::SelectToPreviousWordStart"),
        ),
        (
            Field,
            "ctrl-shift-right",
            Some("input::SelectToNextWordEnd"),
        ),
        (Field, "home", Some("input::MoveHome")),
        (Field, "end", Some("input::MoveEnd")),
        (Field, "shift-home", Some("input::SelectToStartOfLine")),
        (Field, "shift-end", Some("input::SelectToEndOfLine")),
        (Field, "ctrl-home", Some("input::MoveToStart")),
        (Field, "ctrl-end", Some("input::MoveToEnd")),
        (Field, "ctrl-shift-home", Some("input::SelectToStart")),
        (Field, "ctrl-shift-end", Some("input::SelectToEnd")),
        (
            Field,
            "ctrl-backspace",
            Some("input::DeleteToPreviousWordStart"),
        ),
        (Field, "ctrl-delete", Some("input::DeleteToNextWordEnd")),
        (Field, "ctrl-a", Some("input::SelectAll")),
        (Field, "ctrl-z", Some("input::Undo")),
        (Field, "enter", Some("input::Enter")),
    ];

    /// The key the behaviour layer's root binds to Copy: the one of the system saseon was built for, whatever the
    /// window's.
    const ROOT_COPY: &str = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };

    /// The system saseon was built for, whose input keys [`FIELD`] lists.
    const BUILT_FOR: OperatingSystem = if cfg!(target_os = "macos") {
        OperatingSystem::Mac
    } else if cfg!(windows) {
        OperatingSystem::Windows
    } else {
        OperatingSystem::Linux
    };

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
    /// which share saseon's "Dialog") change nothing a key reaches in a window `open_window` opened, but that the
    /// root's Copy key, bound for the system saseon was built for, reaches Copy whatever the window's system.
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

    /// An input's keys are the behaviour layer's, which [`crate::init`] binds for the system saseon was built for: each
    /// reaches its action inside [`INPUT`], and saseon's keys reach theirs round it.
    #[gpui::test]
    fn an_inputs_keys_reach_the_behaviour_layers_actions(cx: &mut TestAppContext) {
        let saseon = if takes_command(BUILT_FOR) {
            MAC
        } else {
            CONTROL
        };
        check(
            cx,
            BUILT_FOR,
            &[EVERYWHERE, saseon, FIELD].concat(),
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
