//! The gallery as an app on macOS, Windows, Linux and iOS.

#![forbid(unsafe_code)]

fn main() {
    saseon_gallery::run(gpui_platform::application());
}
