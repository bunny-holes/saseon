//! The platform GPUI runs on: GPUI's `gpui_platform`, the crate behind `gpui::Application` on each system, re-exported
//! with what an app needs of one system's own, so the app has no GPUI crate of its own. [`application`] starts an app
//! on macOS, Windows, Linux and iOS; in the browser it is `web_init` and then `single_threaded_web`.
//!
//! saseon picks the features: CoreText draws the text on macOS, a window opens on Wayland or X11 on Linux, and the
//! browser runs on one thread, so the web build needs neither a nightly toolchain nor a cross-origin-isolated page.
//! Android has none here; its platform is an app's own, which hands GPUI an `Application` itself.
//!
//! With `test-support` it also has `current_headless_renderer`, and on macOS `AppleTextSystem`, CoreText, so a
//! picture drawn with no window draws as a window does.

pub use gpui_platform::*;

#[cfg(all(target_os = "macos", feature = "test-support"))]
pub use gpui_platform_apple::AppleTextSystem;
#[cfg(target_os = "ios")]
pub use gpui_platform_ios::{StatusBarContentStyle, ios::set_status_bar_style};

/// The native text system for a headless window, shared by captures on this thread.
/// On macOS this creates CoreText directly so a capture need not start another app.
#[cfg(feature = "capture")]
pub fn current_text_system() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
    thread_local! {
        static TEXT: std::sync::Arc<dyn gpui::PlatformTextSystem> = {
            #[cfg(target_os = "macos")]
            { std::sync::Arc::new(gpui_platform_apple::AppleTextSystem::new()) }
            #[cfg(not(target_os = "macos"))]
            { current_platform(true).text_system() }
        };
    }
    TEXT.with(Clone::clone)
}
