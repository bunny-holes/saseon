//! Every part of saseon in one window. The pictures on saseon.xiyo.dev are taken of it on each platform GPUI draws on,
//! and its web build is the live window there.
//!
//! It is also the smallest whole app that uses saseon: the assets, the fonts, and a theme that follows the system's
//! light or dark look.

#![forbid(unsafe_code)]

mod gallery;
#[cfg(all(test, target_os = "macos"))]
mod pictures;

use gpui::{
    App, AppContext as _, Application, TaskExt as _, TitlebarOptions, Window, WindowAppearance,
    WindowBounds, WindowOptions, px, size,
};
use saseon::assets::{self, Assets};
use saseon::theme::Theme;

use crate::gallery::Gallery;

/// The window on a desktop: two columns of cards.
const WINDOW: (f32, f32) = (960., 870.);

/// Opens the gallery's window in `app` and runs it; closing the window quits.
pub fn run(app: Application) {
    app.with_assets(Assets).run(|cx| {
        assets::load_fonts(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.open_window(window_options(cx), |window, cx| {
            follow_appearance(window, cx);
            cx.new(|_| Gallery)
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// The web build's entry: the browser calls it when the module has loaded.
#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run(gpui_platform::single_threaded_web());
}

fn window_options(cx: &App) -> WindowOptions {
    let (width, height) = WINDOW;
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        )),
        titlebar: Some(TitlebarOptions {
            title: Some("saseon".into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    }
}

/// Takes the window's look now, and again each time the system changes it.
fn follow_appearance(window: &mut Window, cx: &mut App) {
    take_look(appearance(window), cx);
    window
        .observe_window_appearance(|window, cx| {
            take_look(appearance(window), cx);
            window.refresh();
        })
        .detach();
}

/// Sets the theme for a look and, on iOS, the status bar's text, which stays dark unless told.
fn take_look(appearance: WindowAppearance, cx: &mut App) {
    cx.set_global(theme_for(appearance));
    #[cfg(target_os = "ios")]
    gpui_platform_ios::ios::set_status_bar_style(match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => {
            gpui_platform_ios::StatusBarContentStyle::Light
        }
        WindowAppearance::Light | WindowAppearance::VibrantLight => {
            gpui_platform_ios::StatusBarContentStyle::Dark
        }
    });
}

/// The system's look, unless `SASEON_APPEARANCE` is `light` or `dark`: that holds one look, so a picture of each
/// can be taken without changing the system's.
fn appearance(window: &Window) -> WindowAppearance {
    match std::env::var("SASEON_APPEARANCE").as_deref() {
        Ok("light") => WindowAppearance::Light,
        Ok("dark") => WindowAppearance::Dark,
        _ => window.appearance(),
    }
}

fn theme_for(appearance: WindowAppearance) -> Theme {
    match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Theme::dark(),
        WindowAppearance::Light | WindowAppearance::VibrantLight => Theme::light(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dark_look_takes_the_dark_theme() {
        assert_eq!(theme_for(WindowAppearance::Dark), Theme::dark());
        assert_eq!(theme_for(WindowAppearance::VibrantDark), Theme::dark());
        assert_eq!(theme_for(WindowAppearance::Light), Theme::light());
        assert_eq!(theme_for(WindowAppearance::VibrantLight), Theme::light());
    }
}
