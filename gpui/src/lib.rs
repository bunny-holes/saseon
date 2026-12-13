//! GPUI, the release saseon pins, for an app to depend on under the name `gpui`:
//!
//! ```toml
//! [dependencies]
//! gpui = { package = "saseon-gpui", git = "https://github.com/bunny-holes/saseon", branch = "main" }
//! ```
//!
//! Everything here is GPUI's own, re-exported as it is, so an app writes `gpui::div` and `#[gpui::test]` as GPUI's
//! documents do and writes no GPUI version: it follows saseon, and the chain is gpui -> saseon -> the app.
//!
//! The name matters. GPUI's macros (`#[gpui::test]`, `#[derive(IntoElement)]`, `actions!` and the others) write
//! `::gpui::…` into the code they make, and Rust finds a name with `::` in front only among the crates the app depends
//! on itself, so a re-export inside saseon would not do.
//!
//! The platform behind `gpui::Application` is `saseon::platform`, and GPUI's own test support comes on with saseon's
//! `test-support`.

#![forbid(unsafe_code)]

pub use gpui::*;
