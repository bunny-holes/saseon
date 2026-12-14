//! Saseon (사선, "diagonal line"): a line language for GPUI. Ink on a quiet panel, one accent, 45-degree cut corners,
//! hatching and crosshair marks, small letter-spaced mono lines, and a few controls drawn with them.
//!
//! It was drawn first as a web draft in Svelte (the `design/` folder of
//! [bunny-holes/burrow](https://github.com/bunny-holes/burrow)); "the draft" in these docs is that, and the sizes here
//! are measured against it. Colours come only from [`theme::Theme`]; nothing here knows what an app is about.
//!
//! An app gives [`assets::Assets`] to `Application::with_assets`, calls [`init`] once, and sets a [`theme::Theme`] as a
//! global before it draws, and [`app::install`] gives it the keys and menus of the system it runs on, as a `SwiftUI` app
//! has them. Parts are used by their full path (`saseon::draw::plate`); there is no prelude.
//!
//! An app reaches GPUI only through saseon: GPUI itself is the workspace's `saseon-gpui` crate, which the app depends on
//! under the name `gpui`, and the platform it starts on is [`platform`]. The GPUI release is written in saseon only.
//!
//! Under the parts is the behaviour layer of [GPUI Kit](https://github.com/longbridge/gpui-kit), `gpui-base`, drawn in
//! saseon's design. An app never sees it: [`init`] starts it.

#![forbid(unsafe_code)]

use gpui::App;

pub mod a11y;
pub mod app;
pub mod assets;
pub mod callback;
pub mod draw;
pub mod image;
pub mod keys;
pub mod motion;
#[cfg(not(target_os = "android"))]
pub mod platform;
#[cfg(test)]
mod site;
pub mod space;
pub mod style;
#[cfg(any(test, feature = "test-support"))]
pub mod testing;
pub mod text;
pub mod theme;
pub mod ui;
pub mod window;

/// Readies saseon in `app`, once, at start, before the first window: loads the compiled-in fonts, starts the behaviour
/// layer under the parts and keeps it in saseon's [`theme::Theme`], the one set now and each one set after, and starts
/// the table [`window::view`] reads. Call it before [`app::install`], whose keys then come first where the two bind the
/// same one, and before [`window::open`], which asserts it in a debug build.
///
/// # Panics
///
/// Never in practice: the font bytes are fixed at compile time, and a test checks that each one parses.
pub fn init(app: &mut App) {
    assets::load_fonts(app);
    gpui_base::init(app);
    theme::keep_base_in_theme(app);
    window::keep_views(app);
}
