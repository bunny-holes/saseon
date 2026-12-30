//! The behaviour under saseon's parts: what a part does that knows no colour, no size and no shape. saseon
//! (<https://saseon.xiyo.dev>) draws its parts in its line language on top of it; an app reaches it through saseon,
//! which re-exports what an app uses.
//!
//! - [`window`]: a window with no system frame, for a design that draws its own, and the table of views
//!   [`window::view`] reads.
//! - [`title_bar`]: what a window's controls do and where each system puts them.
//! - [`app`]: the keys and menus of the system an app runs on, as a `SwiftUI` app has them; [`keys`]: their bindings.
//! - [`a11y`]: the accessibility properties GPUI's div has no method for.
//! - [`hover`], [`callback`], [`guard`], [`surface`]: the pointer and the keys of a control.
//! - [`image`]: pictures decoded and scaled down off the main thread.
//! - [`live_picture`]: a picture that changes in parts while it is shown, with a pointer of its own.
//! - [`native_menu`]: a menu the system draws, which can reach past the window.
//! - [`message_scroller`]: what a long list that starts at the bottom keeps between frames.
//! - [`motion`]: the system's Reduce Motion.
//! - [`platform`]: the platform GPUI runs on.
//!
//! [`init`] starts it, and saseon's `init` calls it.

#![forbid(unsafe_code)]

use gpui::{App, Global};

pub mod a11y;
pub mod app;
pub mod callback;
pub mod geometry;
pub mod guard;
pub mod hover;
pub mod image;
pub mod keys;
pub mod live_picture;
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod marks;
pub mod message_scroller;
pub mod motion;
pub mod native_menu;
#[cfg(not(target_os = "android"))]
pub mod platform;
#[doc(hidden)]
pub mod selection;
pub mod surface;
pub mod title_bar;
pub mod window;

/// Starts the behaviour layer of GPUI Kit (`gpui-base`) and the table [`window::view`] reads, once, at start, before
/// the first window. A second call changes nothing.
pub fn init(cx: &mut App) {
    if cx.has_global::<Started>() {
        return;
    }
    cx.set_global(Started);
    gpui_base::init(cx);
    window::keep_views(cx);
}

/// Set once [`init`] has run in an app.
struct Started;

impl Global for Started {}
