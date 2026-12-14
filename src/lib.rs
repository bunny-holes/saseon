//! Saseon (사선, "diagonal line"): a line language for GPUI. Ink on a quiet panel, one accent, 45-degree cut corners,
//! hatching and crosshair marks, small letter-spaced mono lines, and a few controls drawn with them.
//!
//! It was drawn first as a web draft in Svelte (the `design/` folder of
//! [bunny-holes/burrow](https://github.com/bunny-holes/burrow)); "the draft" in these docs is that, and the sizes here
//! are measured against it. Colours come only from [`theme::Theme`]; nothing here knows what an app is about.
//!
//! An app gives [`assets::Assets`] to `Application::with_assets`, calls [`assets::load_fonts`] once, and sets a
//! [`theme::Theme`] as a global before it draws, and [`app::install`] gives it the keys and menus of the system it runs
//! on, as a `SwiftUI` app has them. Parts are used by their full path (`saseon::draw::plate`); there is no prelude.
//!
//! An app reaches GPUI only through saseon: GPUI itself is the workspace's `saseon-gpui` crate, which the app depends on
//! under the name `gpui`, and the platform it starts on is [`platform`]. The GPUI release is written in saseon only.

#![forbid(unsafe_code)]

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
