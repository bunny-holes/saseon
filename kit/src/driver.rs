// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.2.0 (418ca938), crates/kit/src/driver.rs.
// Changed by saseon: use the host theme and move Windows calls to saseon-os.

//! Drive the application's real windows in-process: pointer and keyboard
//! input, screenshots and recordings, without moving the system pointer and,
//! on macOS, without taking the foreground.
//!
//! The driver is for verifying UI, by a person or a coding agent, in the
//! running application. It starts only when all three hold:
//!
//! - the `driver` feature is enabled;
//! - the build has `debug_assertions`, or enables the `driver-in-release`
//!   feature (other release builds ignore the request);
//! - `GPUI_KIT_DRIVER` is `stdin` or `socket:<path>`, which names a Unix
//!   socket or, on Windows, a named pipe only the current user can open.
//!
//! With `driver-in-release`, any process run by the same user can take full
//! control of the application through the environment variable or the socket.
//! Enable it only in builds distributed internally to trusted machines.
//!
//! It starts when `saseon::open_window` first opens a window and controls
//! every window opened through it; the application needs no other change.
//! Commands arrive one per line and each gets a one-line JSON reply:
//!
//! ```text
//! $ printf 'click label:Save\nscreenshot /tmp/saved.png\n' \
//!     | GPUI_KIT_DRIVER=stdin cargo run --features driver
//! {"ok":true,"x":92.0,"y":64.0,"clicks":1}
//! {"ok":true,"path":"/tmp/saved.png","width":2048,"height":1536,"scale":2.0}
//! ```
//!
//! Elements are found through the observation behind [`crate::test`], so a
//! driver `click` sends the same events as `TestWindowExt::click` in a
//! headless test. On macOS the application is kept from becoming active;
//! set `GPUI_KIT_DRIVER_FOREGROUND=1` to keep normal activation.
//! `GPUI_KIT_DRIVER_SIZE=1200x800` fixes the size of new windows.
//!
//! Screenshots and recordings use GPUI's `render_to_image`: Metal on macOS,
//! WGPU on Linux, Direct3D 11 on Windows. See the "Driving an app" guide for
//! the full protocol.
use gpui::{App, Bounds, Window, WindowBounds, WindowOptions};

struct AppearanceHook(fn(bool, &mut Window, &mut App));
impl gpui::Global for AppearanceHook {}

/// Install the application theme handler shared by the driver's windows.
#[doc(hidden)]
pub fn on_appearance(cx: &mut App, apply: fn(bool, &mut Window, &mut App)) {
    cx.set_global(AppearanceHook(apply));
}

mod activation;
mod command;
mod launch;
#[cfg(windows)]
use saseon_os::driver_pipe as pipe;
mod pointer;
mod record;
mod reply;
mod runtime;
mod session;

#[doc(hidden)]
pub use record::{Encoder, Recording, RecordingSummary};
#[doc(hidden)]
pub use session::Session;

/// Refuses driver input for `window`: pointer, keyboard and text commands
/// targeting it fail with an error. Queries and screenshots still work.
///
/// Use it for windows that hold credentials or confirm irreversible actions.
/// It does nothing when the driver is not running.
///
/// ```ignore
/// saseon::open_window(options, cx, |window, cx| {
///     #[cfg(feature = "driver")]
///     saseon::driver::deny_input(window);
///     cx.new(|cx| SignIn::new(window, cx))
/// })
/// ```
pub fn deny_input(window: &Window) {
    session::deny(window.window_handle().window_id());
}

/// Starts the driver if requested and applies `GPUI_KIT_DRIVER_SIZE`.
#[doc(hidden)]
pub fn prepare_window(mut options: WindowOptions, cx: &mut App) -> WindowOptions {
    runtime::start_once(cx);
    if !runtime::is_running() {
        return options;
    }
    let Some(window_size) = std::env::var(launch::SIZE_VARIABLE)
        .ok()
        .and_then(|value| launch::parse_size(&value))
    else {
        return options;
    };
    options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
        options.display_id,
        window_size,
        cx,
    )));
    options
}

#[doc(hidden)]
pub fn window_opened(window: &Window) {
    runtime::add_window(window.window_handle());
}
