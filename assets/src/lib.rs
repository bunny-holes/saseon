//! saseon's fonts and icons, compiled in, so an app that uses saseon reads nothing from disk: the fonts the steps of
//! text are set in ([`fonts`], loaded by [`load_fonts`]), the line language's glyphs ([`IconName`]), and [`Assets`], the
//! GPUI asset source that holds them, with an app's own standing behind it ([`Assets::with`]).
//!
//! The fonts are under the SIL Open Font License 1.1, each with its authors' notice; the rest is MIT OR Apache-2.0.

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use gpui::{App, AssetSource, SharedString};

mod icon;

pub use icon::{IconName, IconNamed};

/// The families of the compiled-in fonts, by the names the files carry: what a step of text asks for.
pub mod fonts {
    /// Chakra Petch, semibold: names and titles.
    pub const DISPLAY: &str = "Chakra Petch";
    /// Inter Tight, regular, medium and semibold: the words a control says.
    pub const SANS: &str = "Inter Tight";
    /// `JetBrains` Mono, regular and medium: values and the small upper-case lines.
    pub const MONO: &str = "JetBrains Mono";
}

/// Each font file with the family name it must carry.
const FONTS: [(&str, &[u8]); 6] = [
    (
        fonts::DISPLAY,
        include_bytes!("../fonts/chakra-petch-600.ttf"),
    ),
    (
        fonts::MONO,
        include_bytes!("../fonts/jetbrains-mono-500.ttf"),
    ),
    (
        fonts::MONO,
        include_bytes!("../fonts/jetbrains-mono-400.ttf"),
    ),
    (fonts::SANS, include_bytes!("../fonts/inter-tight-400.ttf")),
    (fonts::SANS, include_bytes!("../fonts/inter-tight-500.ttf")),
    (fonts::SANS, include_bytes!("../fonts/inter-tight-600.ttf")),
];

/// The asset source of saseon's icons. Give it to `Application::with_assets`; an app with SVGs of its own gives
/// [`Assets::with`] its own source instead, which answers for the paths saseon does not have.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl Assets {
    /// saseon's icons with `app`'s assets behind them: a path saseon has is saseon's, any other is asked of `app`, and a
    /// listing lists both. An app's icons go under a folder of its own, not `icons/`, so they never meet saseon's.
    pub fn with<A: AssetSource>(app: A) -> WithAssets<A> {
        WithAssets { app }
    }
}

/// SVGs an app gave as bytes, by the path [`hold`] gave each.
static HELD: LazyLock<Mutex<HashMap<SharedString, Arc<[u8]>>>> = LazyLock::new(Mutex::default);

/// The folder of the SVGs [`hold`] keeps.
const HELD_FOLDER: &str = "held/";

/// Keeps the SVG `data` in saseon's asset source and gives the path it is found at, the same for the same bytes: how a
/// part draws an icon made from bytes (GPUI Kit's `Icon::data`) as it draws a glyph, in the part's own ink.
pub fn hold(data: Arc<[u8]>) -> SharedString {
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    let path = SharedString::from(format!("{HELD_FOLDER}{:016x}.svg", hasher.finish()));
    HELD.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(path.clone())
        .or_insert(data);
    path
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path.starts_with(HELD_FOLDER) {
            return Ok(HELD
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(path)
                .map(|data| Cow::Owned(data.to_vec())));
        }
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

/// saseon's icons with an app's assets behind them: [`Assets::with`].
#[derive(Clone, Debug)]
pub struct WithAssets<A> {
    app: A,
}

impl<A: AssetSource> AssetSource for WithAssets<A> {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match Assets.load(path)? {
            Some(bytes) => Ok(Some(bytes)),
            None => self.app.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut listed = Assets.list(path)?;
        listed.extend(self.app.list(path)?);
        Ok(listed)
    }
}

/// Registers the compiled-in fonts with GPUI's text system: saseon's `init` does, before the first window draws text.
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
    fn held_bytes_load_by_their_path() {
        let data: Arc<[u8]> = Arc::from(&b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"[..]);
        let path = hold(data.clone());
        assert_eq!(path, hold(data.clone()), "the same bytes are held once");
        let loaded = Assets.load(&path).expect("loading never fails");
        assert_eq!(loaded.as_deref(), Some(&data[..]));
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
                (fonts::DISPLAY, fonts::DISPLAY.to_string(), 600.),
                (fonts::MONO, fonts::MONO.to_string(), 500.),
                (fonts::MONO, fonts::MONO.to_string(), 400.),
                (fonts::SANS, fonts::SANS.to_string(), 400.),
                (fonts::SANS, fonts::SANS.to_string(), 500.),
                (fonts::SANS, fonts::SANS.to_string(), 600.),
            ]
        );
    }

    /// An app's own source, with one icon of its own.
    struct Mine;

    impl AssetSource for Mine {
        fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
            Ok((path == "mine/logo.svg").then_some(Cow::Borrowed(b"<svg mine/>".as_slice())))
        }

        fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
            Ok(if "mine/logo.svg".starts_with(path) {
                vec!["mine/logo.svg".into()]
            } else {
                Vec::new()
            })
        }
    }

    #[test]
    fn an_apps_own_assets_answer_behind_saseons() {
        let both = Assets::with(Mine);
        assert!(both.load("icons/check.svg").expect("loads").is_some());
        assert_eq!(
            both.load("mine/logo.svg").expect("loads").as_deref(),
            Some(b"<svg mine/>".as_slice())
        );
        assert!(both.load("none.svg").expect("loads").is_none());
        assert_eq!(both.list("mine/").expect("lists"), ["mine/logo.svg"]);
    }

    #[test]
    fn an_icon_is_named_by_its_path() {
        assert_eq!(IconNamed::path(IconName::Check), "icons/check.svg");
        assert_eq!(IconNamed::path("mine/logo.svg"), "mine/logo.svg");
    }
}
