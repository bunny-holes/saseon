//! saseon's fonts and icons, compiled in, so an app that uses saseon reads nothing from disk: the fonts the steps of
//! text are set in ([`fonts`], loaded by [`load_fonts`]), the line language's glyphs ([`IconName`]), and [`Assets`], the
//! GPUI asset source that holds them, with an app's own standing behind it ([`Assets::with`]).
//!
//! [`IconName`] names GPUI Kit's whole catalog, as Kit's does. The glyphs saseon has not drawn are Lucide's, in the
//! line's stroke, and are held only when an app asks: [`AllAssets`] holds every one, [`icon_assets!`] those it names.
//!
//! The fonts are under the SIL Open Font License 1.1, each with its authors' notice; Lucide's glyphs under the ISC
//! licence, and those Lucide took from Feather under MIT, in `LICENSE-LUCIDE`; the rest is MIT OR Apache-2.0.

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
    /// Saseon Stencil, bold: saseon's own lettering, for the name of a place and for what is measured.
    pub const STENCIL: &str = "Saseon Stencil";
    /// Chakra Petch, semibold: names and titles.
    pub const DISPLAY: &str = "Chakra Petch";
    /// Inter Tight, regular, medium and semibold: the words a control says.
    pub const SANS: &str = "Inter Tight";
    /// `JetBrains` Mono, regular and medium: values and the small upper-case lines.
    pub const MONO: &str = "JetBrains Mono";
}

/// Each font file with the family name it must carry.
const FONTS: [(&str, &[u8]); 7] = [
    (
        fonts::STENCIL,
        include_bytes!("../fonts/saseon-stencil-700.ttf"),
    ),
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
    /// saseon's icons, as GPUI Kit's `Assets::new` makes Kit's: the endpoint, where Kit's web build fetches its icons,
    /// is not used, since saseon's are compiled in everywhere.
    pub fn new(_endpoint: impl Into<SharedString>) -> Self {
        Self
    }

    /// saseon's icons with `app`'s assets behind them: a path saseon has is saseon's, any other is asked of `app`, and a
    /// listing lists both. An app's icons go under a folder of its own, not `icons/`, so they never meet saseon's.
    pub fn with<A: AssetSource>(app: A) -> WithAssets<A> {
        WithAssets { app }
    }
}

/// An application glyph included as SVG source. Store one per static asset,
/// then pass a reference to a button or icon. The first use registers its
/// bytes with [`Assets`]. Later frames reuse the same path and GPUI texture.
pub struct StaticIcon {
    svg: &'static [u8],
    path: std::sync::OnceLock<SharedString>,
}

impl StaticIcon {
    /// Construct an icon from a literal or `include_bytes!`.
    pub const fn new(svg: &'static [u8]) -> Self {
        Self {
            svg,
            path: std::sync::OnceLock::new(),
        }
    }
}

impl IconNamed for &'static StaticIcon {
    fn path(self) -> SharedString {
        self.path.get_or_init(|| hold(Arc::from(self.svg))).clone()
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
        Ok(find(&DRAWN_INDEX, path))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(listed(&DRAWN, path))
    }
}

/// Every icon [`IconName`] names, Lucide's with saseon's: GPUI Kit's `AllAssets`. It holds about 600 KB of SVG more
/// than [`Assets`]; [`icon_assets!`] holds only the glyphs it names.
#[derive(Clone, Copy, Debug, Default)]
pub struct AllAssets;

impl AllAssets {
    /// Every icon, as GPUI Kit's `AllAssets::new` makes Kit's: the endpoint is not used.
    pub fn new(_endpoint: impl Into<SharedString>) -> Self {
        Self
    }
}

impl AssetSource for AllAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match Assets.load(path)? {
            Some(bytes) => Ok(Some(bytes)),
            None => Ok(find(&LUCIDE_INDEX, path)),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut listed_all = Assets.list(path)?;
        listed_all.extend(listed(&LUCIDE, path));
        Ok(listed_all)
    }
}

/// A path and the SVG it holds.
type File = (&'static str, &'static [u8]);

/// The files of `icons`, read when compiling, so only these SVGs are in the program that uses the table.
const fn files<const N: usize>(icons: [IconName; N]) -> [File; N] {
    let mut files: [File; N] = [("", &[]); N];
    let mut at = 0;
    while at < N {
        files[at] = (icons[at].path(), icons[at].bytes());
        at += 1;
    }
    files
}

/// saseon's glyphs.
static DRAWN: [File; IconName::DRAWN.len()] = files(IconName::DRAWN);

/// Lucide's glyphs.
static LUCIDE: [File; IconName::LUCIDE.len()] = files(IconName::LUCIDE);

// Preserve the catalog order exposed by list(). Keeping the two indexes
// separate lets linkers omit Lucide when an app only uses Assets.
static DRAWN_INDEX: LazyLock<Vec<&File>> = LazyLock::new(|| index(&DRAWN));
static LUCIDE_INDEX: LazyLock<Vec<&File>> = LazyLock::new(|| index(&LUCIDE));

fn index(files: &[File]) -> Vec<&File> {
    let mut sorted = files.iter().collect::<Vec<_>>();
    sorted.sort_unstable_by_key(|file| file.0);
    sorted
}

fn find(files: &[&File], path: &str) -> Option<Cow<'static, [u8]>> {
    let at = files.binary_search_by(|file| file.0.cmp(path)).ok()?;
    Some(Cow::Borrowed(files[at].1))
}

/// The paths in `files` that start with `path`.
fn listed(files: &[File], path: &str) -> Vec<SharedString> {
    files
        .iter()
        .filter(|(at, _)| at.starts_with(path))
        .map(|&(at, _)| SharedString::new_static(at))
        .collect()
}

#[doc(hidden)]
pub mod __private {
    //! What [`icon_assets!`](crate::icon_assets) writes into the app that calls it.
    pub use gpui::{AssetSource, Result, SharedString};
}

/// An asset source that holds only the icons it names, GPUI Kit's macro: `icon_assets!(ExtraIcons, [Coffee, Bike])`
/// makes the unit struct `ExtraIcons`, which loads those glyphs (saseon's or Lucide's) and nothing else, so only their
/// SVGs are in the program. Stand it behind saseon's with [`Assets::with`], or give a visibility first
/// (`icon_assets!(pub ExtraIcons, [...])`).
///
/// ```
/// saseon_assets::icon_assets!(Extra, [Coffee, Check]);
///
/// let icons = saseon_assets::Assets::with(Extra);
/// # use gpui::AssetSource as _;
/// assert!(icons.load("icons/coffee.svg").unwrap().is_some());
/// ```
#[macro_export]
macro_rules! icon_assets {
    ($vis:vis $name:ident, [$($icon:ident),* $(,)?]) => {
        #[derive(Clone, Copy, Debug, Default)]
        $vis struct $name;

        impl $name {
            /// The files this source holds, read when compiling.
            const FILES: &'static [(&'static str, &'static [u8])] = &[$((
                $crate::IconName::$icon.path(),
                $crate::IconName::$icon.bytes(),
            )),*];
        }

        impl $crate::__private::AssetSource for $name {
            fn load(
                &self,
                path: &str,
            ) -> $crate::__private::Result<::std::option::Option<::std::borrow::Cow<'static, [u8]>>> {
                ::std::result::Result::Ok(
                    Self::FILES
                        .iter()
                        .find(|&&(at, _)| at == path)
                        .map(|&(_, bytes)| ::std::borrow::Cow::Borrowed(bytes)),
                )
            }

            fn list(
                &self,
                path: &str,
            ) -> $crate::__private::Result<::std::vec::Vec<$crate::__private::SharedString>> {
                ::std::result::Result::Ok(
                    Self::FILES
                        .iter()
                        .filter(|(at, _)| at.starts_with(path))
                        .map(|&(at, _)| $crate::__private::SharedString::new_static(at))
                        .collect(),
                )
            }
        }
    };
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
        for icon in IconName::DRAWN {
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
        let expected: Vec<&str> = IconName::DRAWN.iter().map(|icon| icon.path()).collect();
        assert_eq!(listed, expected);
    }

    #[test]
    fn every_name_loads_from_all_assets_and_lucides_only_from_there() {
        for &icon in IconName::ALL {
            let bytes = AllAssets
                .load(icon.path())
                .expect("loading never fails")
                .unwrap_or_else(|| panic!("{icon:?} loads"));
            assert_eq!(&*bytes, icon.bytes(), "{icon:?}");
            assert!(bytes.starts_with(b"<svg"), "{icon:?} is an svg");
        }
        for icon in IconName::LUCIDE {
            assert!(
                Assets.load(icon.path()).expect("loads").is_none(),
                "{icon:?}"
            );
        }
        let listed = AllAssets.list("icons/").expect("lists");
        assert_eq!(listed.len(), IconName::DRAWN.len() + IconName::LUCIDE.len());
    }

    #[test]
    fn the_catalog_is_gpui_kits_and_each_name_is_once() {
        let names: std::collections::HashSet<_> = IconName::ALL.iter().collect();
        assert_eq!(names.len(), IconName::ALL.len());
        // Kit 1.0's catalog: Lucide 1.43.0's 1818 glyphs and Kit's 12 of its own, all among saseon's names.
        assert!(IconName::ALL.len() >= 1830);
        assert_eq!(IconName::Coffee.path(), "icons/coffee.svg");
        assert_eq!(IconName::ZoomOut.path(), "icons/zoom-out.svg");
        let paths: std::collections::HashSet<_> = IconName::DRAWN
            .iter()
            .chain(&IconName::LUCIDE)
            .map(|icon| icon.path())
            .collect();
        assert_eq!(
            paths.len(),
            IconName::DRAWN.len() + IconName::LUCIDE.len(),
            "no file is two glyphs"
        );
    }

    #[test]
    fn lucides_glyphs_are_in_the_lines_stroke() {
        for icon in IconName::LUCIDE {
            let svg = std::str::from_utf8(icon.bytes()).expect("an svg is text");
            assert!(
                svg.starts_with(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.25" stroke-linecap="square" stroke-linejoin="miter">"##),
                "{icon:?}"
            );
        }
    }

    icon_assets!(Picked, [Coffee, Check]);

    #[test]
    fn a_picked_source_holds_only_what_it_names() {
        assert!(Picked.load("icons/coffee.svg").expect("loads").is_some());
        assert!(Picked.load("icons/check.svg").expect("loads").is_some());
        assert!(Picked.load("icons/bike.svg").expect("loads").is_none());
        assert_eq!(
            Picked.list("icons/").expect("lists"),
            ["icons/coffee.svg", "icons/check.svg"]
        );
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
                (fonts::STENCIL, fonts::STENCIL.to_string(), 700.),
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
