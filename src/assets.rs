//! The fonts and icons compiled into the library, so an app that uses it reads nothing from disk.

use std::borrow::Cow;

use gpui::{App, AssetSource, SharedString};

use crate::theme::{DISPLAY, MONO, SANS};

/// A glyph of the line language: a 24-unit square of 1.25-unit square-capped strokes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    /// A Mac.
    Mac,
    /// A Windows PC.
    Windows,
    /// An arrow pointing up.
    ArrowUp,
    /// Boxes laid out on a grid.
    Layout,
    /// A link between two things.
    Link,
    /// The pointer.
    Cursor,
    /// A pulse line: something is alive.
    Pulse,
    /// A network port.
    Port,
    /// A padlock.
    Lock,
    /// Switched off.
    Off,
    /// The power symbol.
    Power,
    /// Settings.
    Settings,
    /// A log of lines.
    Log,
    /// A bin: remove.
    Trash,
    /// A cross: close.
    Close,
    /// Undo.
    Undo,
    /// A clipboard.
    Clipboard,
    /// A key of a keyboard.
    Keycap,
    /// A warning.
    Warn,
    /// Copy.
    Copy,
    /// Information.
    Info,
    /// A crosshair.
    Crosshair,
    /// Minimize a window.
    Minimize,
    /// Maximize a window.
    Maximize,
    /// Restore a window.
    Restore,
}

impl Icon {
    /// Every icon, in the order they are declared.
    pub const ALL: [Icon; 25] = [
        Icon::Mac,
        Icon::Windows,
        Icon::ArrowUp,
        Icon::Layout,
        Icon::Link,
        Icon::Cursor,
        Icon::Pulse,
        Icon::Port,
        Icon::Lock,
        Icon::Off,
        Icon::Power,
        Icon::Settings,
        Icon::Log,
        Icon::Trash,
        Icon::Close,
        Icon::Undo,
        Icon::Clipboard,
        Icon::Keycap,
        Icon::Warn,
        Icon::Copy,
        Icon::Info,
        Icon::Crosshair,
        Icon::Minimize,
        Icon::Maximize,
        Icon::Restore,
    ];

    /// The path a `svg()` element asks the asset source for.
    pub fn path(self) -> &'static str {
        match self {
            Icon::Mac => "icons/mac.svg",
            Icon::Windows => "icons/windows.svg",
            Icon::ArrowUp => "icons/arrow-up.svg",
            Icon::Layout => "icons/layout.svg",
            Icon::Link => "icons/link.svg",
            Icon::Cursor => "icons/cursor.svg",
            Icon::Pulse => "icons/pulse.svg",
            Icon::Port => "icons/port.svg",
            Icon::Lock => "icons/lock.svg",
            Icon::Off => "icons/off.svg",
            Icon::Power => "icons/power.svg",
            Icon::Settings => "icons/settings.svg",
            Icon::Log => "icons/log.svg",
            Icon::Trash => "icons/trash.svg",
            Icon::Close => "icons/close.svg",
            Icon::Undo => "icons/undo.svg",
            Icon::Clipboard => "icons/clipboard.svg",
            Icon::Keycap => "icons/keycap.svg",
            Icon::Warn => "icons/warn.svg",
            Icon::Copy => "icons/copy.svg",
            Icon::Info => "icons/info.svg",
            Icon::Crosshair => "icons/crosshair.svg",
            Icon::Minimize => "icons/minimize.svg",
            Icon::Maximize => "icons/maximize.svg",
            Icon::Restore => "icons/restore.svg",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Icon::Mac => include_bytes!("../assets/icons/mac.svg"),
            Icon::Windows => include_bytes!("../assets/icons/windows.svg"),
            Icon::ArrowUp => include_bytes!("../assets/icons/arrow-up.svg"),
            Icon::Layout => include_bytes!("../assets/icons/layout.svg"),
            Icon::Link => include_bytes!("../assets/icons/link.svg"),
            Icon::Cursor => include_bytes!("../assets/icons/cursor.svg"),
            Icon::Pulse => include_bytes!("../assets/icons/pulse.svg"),
            Icon::Port => include_bytes!("../assets/icons/port.svg"),
            Icon::Lock => include_bytes!("../assets/icons/lock.svg"),
            Icon::Off => include_bytes!("../assets/icons/off.svg"),
            Icon::Power => include_bytes!("../assets/icons/power.svg"),
            Icon::Settings => include_bytes!("../assets/icons/settings.svg"),
            Icon::Log => include_bytes!("../assets/icons/log.svg"),
            Icon::Trash => include_bytes!("../assets/icons/trash.svg"),
            Icon::Close => include_bytes!("../assets/icons/close.svg"),
            Icon::Undo => include_bytes!("../assets/icons/undo.svg"),
            Icon::Clipboard => include_bytes!("../assets/icons/clipboard.svg"),
            Icon::Keycap => include_bytes!("../assets/icons/keycap.svg"),
            Icon::Warn => include_bytes!("../assets/icons/warn.svg"),
            Icon::Copy => include_bytes!("../assets/icons/copy.svg"),
            Icon::Info => include_bytes!("../assets/icons/info.svg"),
            Icon::Crosshair => include_bytes!("../assets/icons/crosshair.svg"),
            Icon::Minimize => include_bytes!("../assets/icons/minimize.svg"),
            Icon::Maximize => include_bytes!("../assets/icons/maximize.svg"),
            Icon::Restore => include_bytes!("../assets/icons/restore.svg"),
        }
    }
}

/// Each font file with the family name it must carry.
const FONTS: [(&str, &[u8]); 6] = [
    (
        DISPLAY,
        include_bytes!("../assets/fonts/chakra-petch-600.ttf"),
    ),
    (
        MONO,
        include_bytes!("../assets/fonts/jetbrains-mono-500.ttf"),
    ),
    (
        MONO,
        include_bytes!("../assets/fonts/jetbrains-mono-400.ttf"),
    ),
    (SANS, include_bytes!("../assets/fonts/inter-tight-400.ttf")),
    (SANS, include_bytes!("../assets/fonts/inter-tight-500.ttf")),
    (SANS, include_bytes!("../assets/fonts/inter-tight-600.ttf")),
];

/// The asset source of saseon's icons. Give it to `Application::with_assets`, or have the app's own source ask it
/// for the paths it does not have.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Icon::ALL
            .into_iter()
            .find(|icon| icon.path() == path)
            .map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .into_iter()
            .filter(|icon| icon.path().starts_with(path))
            .map(|icon| SharedString::from(icon.path()))
            .collect())
    }
}

/// Registers the compiled-in fonts with GPUI's text system. Call it once, before the first window draws text.
///
/// # Panics
///
/// Never in practice: the font bytes are fixed at compile time, and a test checks that each one parses.
pub fn load_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(
            FONTS
                .iter()
                .map(|&(_, bytes)| Cow::Borrowed(bytes))
                .collect(),
        )
        .expect("the font bytes are fixed at compile time and are a valid TrueType file");
}

#[cfg(test)]
mod tests {
    use gpui::FontWeight;
    use skrifa::string::StringId;
    use skrifa::{FontRef, MetadataProvider};

    use super::*;

    #[test]
    fn every_icon_loads_from_its_path() {
        for icon in Icon::ALL {
            let bytes = Assets
                .load(icon.path())
                .expect("loading never fails")
                .unwrap_or_else(|| panic!("{icon:?} loads"));
            assert!(bytes.starts_with(b"<svg"), "{icon:?} is an svg");
        }
    }

    #[test]
    fn a_path_with_no_icon_loads_nothing() {
        assert!(
            Assets
                .load("icons/none.svg")
                .expect("loading never fails")
                .is_none()
        );
    }

    #[test]
    fn listing_icons_names_every_icon() {
        let listed = Assets.list("icons/").expect("listing never fails");
        let expected: Vec<&str> = Icon::ALL.iter().map(|icon| icon.path()).collect();
        assert_eq!(listed, expected);
    }

    /// The family an OS finds a font file by: its typographic family when it has one, else its legacy family. A
    /// semibold file without a typographic family goes by a longer family name, and GPUI silently draws another font.
    fn family_the_os_reads(font: &[u8]) -> String {
        let font = FontRef::new(font).expect("a bundled font parses");
        let named = |id| {
            font.localized_strings(id)
                .english_or_first()
                .map(|name| name.to_string())
        };
        named(StringId::TYPOGRAPHIC_FAMILY_NAME)
            .or_else(|| named(StringId::FAMILY_NAME))
            .expect("a font names its family")
    }

    fn weight_of(font: &[u8]) -> f32 {
        let font = FontRef::new(font).expect("a bundled font parses");
        font.attributes().weight.value()
    }

    #[test]
    fn every_bundled_font_is_found_by_the_family_and_weight_the_views_ask_for() {
        let found: Vec<(&str, String, f32)> = FONTS
            .iter()
            .map(|&(family, font)| (family, family_the_os_reads(font), weight_of(font)))
            .collect();
        assert_eq!(
            found,
            [
                (DISPLAY, DISPLAY.to_string(), FontWeight::SEMIBOLD.0),
                (MONO, MONO.to_string(), FontWeight::MEDIUM.0),
                (MONO, MONO.to_string(), FontWeight::NORMAL.0),
                (SANS, SANS.to_string(), FontWeight::NORMAL.0),
                (SANS, SANS.to_string(), FontWeight::MEDIUM.0),
                (SANS, SANS.to_string(), FontWeight::SEMIBOLD.0),
            ]
        );
    }
}
