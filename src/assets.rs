//! The fonts and icons compiled into the library, so an app that uses it reads nothing from disk.

use std::borrow::Cow;

use gpui::{App, AssetSource, SharedString};

use crate::icon::IconName;
use crate::theme::{DISPLAY, MONO, SANS};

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
        Ok(IconName::ALL
            .into_iter()
            .find(|icon| icon.path() == path)
            .map(|icon| Cow::Borrowed(icon.bytes())))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(IconName::ALL
            .into_iter()
            .filter(|icon| icon.path().starts_with(path))
            .map(|icon| SharedString::from(icon.path()))
            .collect())
    }
}

/// Registers the compiled-in fonts with GPUI's text system: [`crate::init`] does, before the first window draws text.
pub(crate) fn load_fonts(cx: &mut App) {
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
        for icon in IconName::ALL {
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
        let expected: Vec<&str> = IconName::ALL.iter().map(|icon| icon.path()).collect();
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
