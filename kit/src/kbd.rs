// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/kbd.rs.
// Changed by saseon: kept how a keystroke is written and how the binding of an action is found, without the tag that
// draws it (saseon's `kbd::Kbd` draws it). The system is a parameter rather than the build's target, so a test writes
// one system's keys on any. The lookups give the keystroke rather than Kit's `Kbd`. Wrote the docs again.

//! How a keystroke is written for a system, and the keystroke an action is bound to: what GPUI Kit's `Kbd` shows.

use gpui::{
    Action, FocusHandle, KeyBinding, KeyContext, KeybindingKeystroke, Keystroke, OperatingSystem,
    Window,
};

/// The first keystroke bound to `action`, in `context` when one is given (`"Editor"`), as the window would run it.
pub fn binding_for_action(
    action: &dyn Action,
    context: Option<&str>,
    window: &Window,
) -> Option<Keystroke> {
    let key_context = context.and_then(|context| KeyContext::parse(context).ok());
    let binding = match key_context {
        Some(context) => window.highest_precedence_binding_for_action_in_context(action, context),
        None => window.highest_precedence_binding_for_action(action),
    }?;
    first(&binding)
}

/// The first keystroke bound to `action` where `focus_handle` is. GPUI finds the handle in the frame drawn last, so this
/// finds nothing for a handle drawn for the first time in this frame.
pub fn binding_for_action_in(
    action: &dyn Action,
    focus_handle: &FocusHandle,
    window: &Window,
) -> Option<Keystroke> {
    let binding = window.highest_precedence_binding_for_action_in(action, focus_handle)?;
    first(&binding)
}

/// The first keystroke bound to `action` with no key context, which runs wherever the focus is.
pub fn global_binding_for_action(action: &dyn Action, window: &Window) -> Option<Keystroke> {
    let binding =
        window.highest_precedence_binding_for_action_in_context(action, KeyContext::default())?;
    first(&binding)
}

/// A binding's first keystroke as it was bound. On Windows its inner keystroke is what the keyboard reports instead:
/// `alt-+` for `alt-shift-=`.
fn first(binding: &KeyBinding) -> Option<Keystroke> {
    binding
        .keystrokes()
        .first()
        .map(|key: &KeybindingKeystroke| Keystroke {
            modifiers: *key.modifiers(),
            key: key.key().into(),
            key_char: None,
        })
}

/// `key` as `os` writes it: the glyphs of macOS run together (`⌘⇧P`), the words of Windows and Linux joined by `+`
/// (`Ctrl+Shift+P`), modifiers first in the system's order: `fn`, then ⌃⌥⇧⌘ or Ctrl, Alt, Shift, Win.
///
/// macOS: <https://support.apple.com/en-us/HT201236>. Windows:
/// <https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec>.
pub fn format(key: &Keystroke, os: OperatingSystem) -> String {
    let mac = matches!(os, OperatingSystem::Mac);
    let pick = |on_mac: &'static str, elsewhere: &'static str| if mac { on_mac } else { elsewhere };
    let mut parts: Vec<String> = Vec::new();
    // `fn` is a modifier like the others. macOS writes it as the word printed on the key rather than a glyph, and GPUI
    // spells it first in `Keystroke::unparse`, so it leads here too.
    if key.modifiers.function {
        parts.push(pick("fn", "Fn").into());
    }
    if key.modifiers.control {
        parts.push(pick("⌃", "Ctrl").into());
    }
    if key.modifiers.alt {
        parts.push(pick("⌥", "Alt").into());
    }
    if key.modifiers.shift {
        parts.push(pick("⇧", "Shift").into());
    }
    if key.modifiers.platform {
        parts.push(pick("⌘", "Win").into());
    }
    let name = key.key.as_str();
    let written = match name {
        "ctrl" => pick("⌃", "Ctrl").to_owned(),
        "alt" => pick("⌥", "Alt").to_owned(),
        "shift" => pick("⇧", "Shift").to_owned(),
        "cmd" => pick("⌘", "Win").to_owned(),
        "space" => "Space".to_owned(),
        "backspace" => pick("⌫", "Backspace").to_owned(),
        "delete" => pick("⌫", "Delete").to_owned(),
        "escape" => pick("⎋", "Esc").to_owned(),
        "enter" => pick("⏎", "Enter").to_owned(),
        "pagedown" => "Page Down".to_owned(),
        "pageup" => "Page Up".to_owned(),
        "left" => pick("←", "Left").to_owned(),
        "right" => pick("→", "Right").to_owned(),
        "up" => pick("↑", "Up").to_owned(),
        "down" => pick("↓", "Down").to_owned(),
        _ => {
            let mut chars = name.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        }
    };
    parts.push(written);
    parts.join(if mac { "" } else { "+" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_writes_its_own_keys() {
        let key = Keystroke::parse("cmd-shift-p").expect("a keystroke");
        assert_eq!(format(&key, OperatingSystem::Mac), "⇧⌘P");
        assert_eq!(format(&key, OperatingSystem::Windows), "Shift+Win+P");
        let key = Keystroke::parse("ctrl-escape").expect("a keystroke");
        assert_eq!(format(&key, OperatingSystem::Linux), "Ctrl+Esc");
        assert_eq!(format(&key, OperatingSystem::Mac), "⌃⎋");
        let key = Keystroke::parse("pagedown").expect("a keystroke");
        assert_eq!(format(&key, OperatingSystem::Mac), "Page Down");
    }
}
