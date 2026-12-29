//! The key behind a key event, by its place on the keyboard.

/// The key of the key event the app is handling now, a modifier's too: its usage on the keyboard page (0x07) of the USB
/// HID usage tables, which name a key by where it is and tell the left ones from the right. None outside a key event,
/// for a key that page has none for (Fn), and on systems other than macOS, which do not say yet.
pub fn pressed() -> Option<u16> {
    #[cfg(target_os = "macos")]
    return usage(apple::key_code()?);
    #[cfg(not(target_os = "macos"))]
    None
}

#[cfg(target_os = "macos")]
mod apple {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEventType};

    /// The virtual key code of the event `AppKit` is delivering, when that is a key event.
    pub(super) fn key_code() -> Option<u16> {
        let app = NSApplication::sharedApplication(MainThreadMarker::new()?);
        let event = app.currentEvent()?;
        matches!(
            event.r#type(),
            NSEventType::KeyDown | NSEventType::KeyUp | NSEventType::FlagsChanged
        )
        .then(|| event.keyCode())
    }
}

/// The usage of a key by its code on a Mac (`kVK_…` in `Carbon`'s `Events.h`), which is by place too.
#[cfg(target_os = "macos")]
fn usage(key_code: u16) -> Option<u16> {
    /// The codes from 0x00 to 0x7E in rows of eight. 0 is no key.
    const USAGES: [u16; 0x80] = [
        // a s d f h g z x
        0x04, 0x16, 0x07, 0x09, 0x0b, 0x0a, 0x1d, 0x1b, // c v ISO-section b q w e r
        0x06, 0x19, 0x64, 0x05, 0x14, 0x1a, 0x08, 0x15, // y t 1 2 3 4 6 5
        0x1c, 0x17, 0x1e, 0x1f, 0x20, 0x21, 0x23, 0x22, // = 9 7 - 8 0 ] o
        0x2e, 0x26, 0x24, 0x2d, 0x25, 0x27, 0x30, 0x12, // u [ i p Return l j '
        0x18, 0x2f, 0x0c, 0x13, 0x28, 0x0f, 0x0d, 0x34, // k ; \ , / n m .
        0x0e, 0x33, 0x31, 0x36, 0x38, 0x11, 0x10, 0x37,
        // Tab Space ` Delete – Escape right-Command Command
        0x2b, 0x2c, 0x35, 0x2a, 0, 0x29, 0xe7, 0xe3,
        // Shift Caps-Lock Option Control right-Shift right-Option right-Control Fn
        0xe1, 0x39, 0xe2, 0xe0, 0xe5, 0xe6, 0xe4, 0,
        // F17 pad-. – pad-* – pad-+ – pad-Clear
        0x6c, 0x63, 0, 0x55, 0, 0x57, 0, 0x53,
        // volume-up volume-down mute pad-/ pad-Enter – pad-- F18
        0x80, 0x81, 0x7f, 0x54, 0x58, 0, 0x56, 0x6d,
        // F19 pad-= pad-0 pad-1 pad-2 pad-3 pad-4 pad-5
        0x6e, 0x67, 0x62, 0x59, 0x5a, 0x5b, 0x5c, 0x5d,
        // pad-6 pad-7 F20 pad-8 pad-9 Yen _ pad-,
        0x5e, 0x5f, 0x6f, 0x60, 0x61, 0x89, 0x87, 0x85, // F5 F6 F7 F3 F8 F9 Eisu F11
        0x3e, 0x3f, 0x40, 0x3c, 0x41, 0x42, 0x91, 0x44,
        // Kana F13 F16 F14 – F10 menu F12
        0x90, 0x68, 0x6b, 0x69, 0, 0x43, 0x65, 0x45,
        // – F15 Help Home Page-Up forward-Delete F4 End
        0, 0x6a, 0x49, 0x4a, 0x4b, 0x4c, 0x3d, 0x4d,
        // F2 Page-Down F1 ← → ↓ ↑ –
        0x3b, 0x4e, 0x3a, 0x50, 0x4f, 0x51, 0x52, 0,
    ];
    USAGES
        .get(usize::from(key_code))
        .copied()
        .filter(|&usage| usage != 0)
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::collections::BTreeSet;

    use super::usage;

    #[test]
    fn keys_go_by_their_place_and_side() {
        // A, Return, the two Options, the arrow up, F12, and the key of the number pad's Enter.
        for (code, expected) in [
            (0x00, 0x04),
            (0x24, 0x28),
            (0x3a, 0xe2),
            (0x3d, 0xe6),
            (0x7e, 0x52),
            (0x6f, 0x45),
            (0x4c, 0x58),
        ] {
            assert_eq!(usage(code), Some(expected), "{code:#x}");
        }
        assert_eq!(usage(0x3f), None, "Fn is no key of the page");
        assert_eq!(usage(0x100), None);
    }

    #[test]
    fn no_two_keys_are_one() {
        let usages: Vec<u16> = (0..0x80).filter_map(usage).collect();
        let different: BTreeSet<u16> = usages.iter().copied().collect();
        assert_eq!(different.len(), usages.len());
    }
}
