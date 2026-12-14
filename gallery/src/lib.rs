//! Every part of saseon in one window. The pictures on saseon.xiyo.dev are taken of it on each platform GPUI draws on,
//! and its web build is the live window there.
//!
//! It is also the smallest whole app that uses saseon: the assets, the fonts, and a theme that follows the system's
//! light or dark look.

#![forbid(unsafe_code)]

#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
mod frame;
mod gallery;
#[cfg(all(test, target_os = "macos"))]
mod pictures;
#[cfg(any(test, feature = "trace"))]
mod trace;

use gpui::{
    App, AppContext as _, Application, TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions,
    px, size,
};
use saseon::app::Commands;
use saseon::assets::Assets;
use saseon::theme::{Scheme, Theme, ThemeMode};

use crate::gallery::Gallery;

/// The window on a desktop: two columns of cards.
const WINDOW: (f32, f32) = (960., 870.);
/// saseon's homepage, which Help opens.
const HOMEPAGE: &str = "https://saseon.xiyo.dev";

gpui::actions!(
    gallery,
    [
        /// Opens saseon's homepage: the gallery's Help.
        OpenHomepage
    ]
);

/// Opens the gallery's window in `app` and runs it; closing the window quits, and so does Quit.
pub fn run(app: Application) {
    app.with_assets(Assets).run(|cx| {
        saseon::init(cx);
        // The keys and menus of the system it runs on. Quit quits at once, Event trace included, and Close closes the
        // window the keys went to; the main window's closing quits, below. Help opens the homepage.
        cx.on_action(|_: &OpenHomepage, cx| cx.open_url(HOMEPAGE));
        saseon::app::install(cx, Commands::new("saseon").help(OpenHomepage));
        // The new ring and the tips stand still when the system asks for less motion, and follow it as it changes.
        saseon::motion::follow_system_reduce_motion(cx);

        let build = |window: &mut gpui::Window, cx: &mut App| {
            let main = window.window_handle().window_id();
            cx.on_window_closed(move |cx, id| {
                if id == main {
                    cx.quit();
                }
            })
            .detach();
            Theme::sync_system_appearance(scheme(), held_mode(), window, cx);
            #[cfg(any(test, feature = "trace"))]
            trace::install(window, cx);
            #[cfg(target_os = "ios")]
            follow_status_bar(cx);
            cx.new(|_| Gallery::new())
        };
        // On a desktop the gallery draws saseon's own frame; a phone and a browser have none.
        #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
        saseon::open_window(cx, window_options(cx), move |window, cx| {
            let gallery = build(window, cx);
            cx.new(|_| frame::Framed::new(gallery))
        })
        .detach_and_log_err(cx);
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        saseon::open_window(cx, window_options(cx), build).detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// The web build's entry: the browser calls it when the module has loaded.
#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    saseon::platform::web_init();
    run(saseon::platform::single_threaded_web());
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

/// Keeps the iOS status bar's text readable on the theme: light on the dark look and dark on the light, which it stays
/// unless told.
#[cfg(target_os = "ios")]
fn follow_status_bar(cx: &mut App) {
    use saseon::ActiveTheme as _;

    fn take(cx: &mut App) {
        saseon::platform::set_status_bar_style(match cx.theme().mode {
            ThemeMode::Dark => saseon::platform::StatusBarContentStyle::Light,
            ThemeMode::Light => saseon::platform::StatusBarContentStyle::Dark,
        });
    }
    take(cx);
    cx.observe_global::<saseon::theme::Theme>(take).detach();
}

/// The look `SASEON_APPEARANCE` holds, `light` or `dark`, so a picture of each can be taken without changing the
/// system's. Otherwise none, and the gallery follows the system.
fn held_mode() -> Option<ThemeMode> {
    match std::env::var("SASEON_APPEARANCE").as_deref() {
        Ok("light") => Some(ThemeMode::Light),
        Ok("dark") => Some(ThemeMode::Dark),
        _ => None,
    }
}

/// The scheme the gallery draws in: saseon's own, unless `SASEON_SCHEME` names another (`silseon`, `gwangseon`), so
/// each can be looked at and pictured.
fn scheme() -> &'static Scheme {
    scheme_named(std::env::var("SASEON_SCHEME").ok().as_deref())
}

fn scheme_named(name: Option<&str>) -> &'static Scheme {
    Scheme::ALL
        .into_iter()
        .find(|scheme| Some(scheme.name()) == name)
        .unwrap_or(&Scheme::SASEON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scheme_is_taken_by_its_name_and_saseon_is_the_default() {
        assert_eq!(scheme_named(Some("silseon")), &Scheme::SILSEON);
        assert_eq!(scheme_named(Some("gwangseon")), &Scheme::GWANGSEON);
        assert_eq!(scheme_named(None), &Scheme::SASEON);
        assert_eq!(scheme_named(Some("no such scheme")), &Scheme::SASEON);
    }
}
