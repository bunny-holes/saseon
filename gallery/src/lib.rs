//! Every part of saseon in one window. The pictures on saseon.xiyo.dev are taken of it on each platform GPUI draws on,
//! and its web build is the live window there.
//!
//! It is also the smallest whole app that uses saseon: the assets, the fonts, and a theme that follows the system's
//! light or dark look.

#![forbid(unsafe_code)]

#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
mod frame;
mod gallery;
mod groups;
mod parts;
#[cfg(all(test, target_os = "macos"))]
mod pictures;
mod screens;
mod tones;
#[cfg(any(test, feature = "trace"))]
mod trace;

use saseon::app::Commands;
use saseon::assets::Assets;
use saseon::theme::{Oklch, Scheme, Theme, ThemeMode, Token, palettes};
use saseon::{
    AnyView, App, AppContext as _, Application, TaskExt as _, TitlebarOptions, WindowBounds,
    WindowOptions, px, size,
};

const LAGOON: Scheme = Scheme::new("lagoon", palettes::EMERALD, palettes::COOL_GREY)
    .with_token(
        Token::Ground,
        Oklch::new(0.968, 0.012, 192.),
        Oklch::new(0.158, 0.025, 238.),
    )
    .with_token(
        Token::Panel,
        Oklch::new(0.995, 0.003, 190.),
        Oklch::new(0.205, 0.029, 231.),
    )
    .with_token(
        Token::Panel2,
        Oklch::new(0.929, 0.02, 188.),
        Oklch::new(0.255, 0.036, 225.),
    )
    .with_token(
        Token::Accent,
        Oklch::new(0.47, 0.087, 182.),
        Oklch::new(0.84, 0.137, 177.),
    )
    .with_token(
        Token::OnAccent,
        Oklch::new(0.99, 0.004, 190.),
        Oklch::new(0.2, 0.03, 200.),
    )
    .with_token(
        Token::Signal,
        Oklch::new(0.43, 0.083, 182.),
        Oklch::new(0.84, 0.137, 177.),
    );

use crate::gallery::Gallery;
use crate::groups::Group;
use crate::parts::{Demo, Part};
use crate::screens::Screen;

/// The window on a desktop: two columns of cards.
const WINDOW: (f32, f32) = (960., 870.);
/// The window of a screen alone, wide enough for its board beside its column.
#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
const SCREEN: (f32, f32) = (1200., 850.);
/// saseon's homepage, which Help opens.
const HOMEPAGE: &str = "https://saseon.xiyo.dev";

saseon::actions!(
    gallery,
    [
        /// Opens saseon's homepage: the gallery's Help.
        OpenHomepage
    ]
);

/// Opens the gallery's window in `app` and runs it, as `SASEON_GROUP`, `SASEON_PART`, `SASEON_EXAMPLE`, `SASEON_SCREEN`,
/// `SASEON_APPEARANCE`, `SASEON_SCHEME` and `SASEON_PRESET` ask (`Launch`). Closing the window quits, and so does Quit.
pub fn run(app: Application) {
    launch(app, Launch::from_env());
}

/// What the gallery draws, and in which look and scheme.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Launch {
    /// One example of one part alone, or the whole gallery.
    part: Option<(Part, &'static str)>,
    /// One screen alone, or the whole gallery.
    screen: Option<Screen>,
    /// The group of parts the whole gallery opens at, or the language.
    group: Option<Group>,
    /// The look held, or none to follow the system's.
    mode: Option<ThemeMode>,
    scheme: &'static Scheme,
    /// On the comparison page only the preview takes the preset.
    preset: Option<screens::styles::Choice>,
}

impl Launch {
    /// What the names ask: a part's name (`checkbox`) and one of its examples (`disabled`), a screen's (`desk`) or a
    /// group's (`status`), a look (`light`, `dark`), a scheme's name (`silseon`) and a preset's (`fluent`). A name that
    /// names nothing asks for what is drawn without it: the whole gallery at its first page, the part's first example,
    /// the system's look, saseon's scheme.
    fn named(
        part: Option<&str>,
        example: Option<&str>,
        screen: Option<&str>,
        group: Option<&str>,
        look: Option<&str>,
        scheme: Option<&str>,
        preset: Option<&str>,
    ) -> Self {
        Self {
            part: part
                .and_then(Part::named)
                .map(|part| (part, part.example(example))),
            screen: screen.and_then(Screen::named),
            group: group.and_then(Group::named),
            mode: mode_named(look),
            scheme: if scheme.is_none()
                && screen == Some("desk")
                && part.is_none()
                && preset.is_some_and(|name| name.eq_ignore_ascii_case("neural"))
            {
                &LAGOON
            } else {
                scheme_named(scheme)
            },
            preset: preset.and_then(screens::styles::Choice::named),
        }
    }

    /// What a desktop or a phone asks with `SASEON_PART`, `SASEON_EXAMPLE`, `SASEON_SCREEN`, `SASEON_GROUP`,
    /// `SASEON_APPEARANCE`, `SASEON_SCHEME` and `SASEON_PRESET`.
    fn from_env() -> Self {
        let var = |name| std::env::var(name).ok();
        Self::named(
            var("SASEON_PART").as_deref(),
            var("SASEON_EXAMPLE").as_deref(),
            var("SASEON_SCREEN").as_deref(),
            var("SASEON_GROUP").as_deref(),
            var("SASEON_APPEARANCE").as_deref(),
            var("SASEON_SCHEME").as_deref(),
            var("SASEON_PRESET").as_deref(),
        )
    }
}

fn launch(app: Application, launch: Launch) {
    app.with_assets(Assets).run(move |cx| {
        saseon::init(cx);
        if (launch.part.is_some() || launch.screen != Some(Screen::Styles))
            && let Some(preset) = launch.preset
        {
            preset.sheet().install(cx);
        }
        // The keys and menus of the system it runs on. Quit quits at once, Event trace included, and Close closes the
        // window the keys went to; the main window's closing quits, below. Help opens the homepage.
        cx.on_action(|_: &OpenHomepage, cx| cx.open_url(HOMEPAGE));
        saseon::app::install(cx, Commands::new("saseon").help(OpenHomepage));
        // The new ring and the tips stand still when the system asks for less motion, and follow it as it changes.
        saseon::motion::follow_system_reduce_motion(cx);

        let build = move |window: &mut saseon::Window, cx: &mut App| {
            let main = window.window_handle().window_id();
            cx.on_window_closed(move |cx, id| {
                if id == main {
                    cx.quit();
                }
            })
            .detach();
            Theme::sync_system_appearance(launch.scheme, launch.mode, window, cx);
            #[cfg(any(test, feature = "trace"))]
            trace::install(window, cx);
            #[cfg(target_os = "ios")]
            follow_status_bar(cx);
            match (launch.part, launch.screen) {
                (Some((part, example)), _) => AnyView::from(cx.new(|_| Demo::new(part, example))),
                (None, Some(Screen::Styles)) => screens::styles::view(launch.preset, cx),
                (None, Some(screen)) => screen.view(cx),
                (None, None) => AnyView::from(cx.new(|_| Gallery::opened_at(launch.group))),
            }
        };
        // On a desktop the gallery draws saseon's own frame; a phone and a browser have none.
        #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
        let room = launch.screen.map_or(WINDOW, |_| SCREEN);
        #[cfg(not(any(target_os = "ios", target_family = "wasm")))]
        saseon::open_window(window_options(room, cx), cx, move |window, cx| {
            let gallery = build(window, cx);
            cx.new(|cx| frame::Framed::new(gallery, window, cx))
        })
        .detach_and_log_err(cx);
        #[cfg(any(target_os = "ios", target_family = "wasm"))]
        saseon::open_window(window_options(WINDOW, cx), cx, move |window, cx| {
            let shown = build(window, cx);
            cx.new(|_| Unframed(shown))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// The web build's entry: the page calls it once the module has loaded, with what its address asks (`?part=checkbox`,
/// `example=disabled`, `screen=desk`, `group=status`, `look=dark`, `scheme=silseon`, `preset=fluent`; see
/// [`Launch::named`]).
#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
#[expect(
    clippy::needless_pass_by_value,
    reason = "wasm-bindgen hands a function the page's strings owned"
)]
pub fn start(
    part: Option<String>,
    example: Option<String>,
    screen: Option<String>,
    group: Option<String>,
    look: Option<String>,
    scheme: Option<String>,
    preset: Option<String>,
) {
    saseon::platform::web_init();
    launch(
        saseon::platform::single_threaded_web(),
        Launch::named(
            part.as_deref(),
            example.as_deref(),
            screen.as_deref(),
            group.as_deref(),
            look.as_deref(),
            scheme.as_deref(),
            preset.as_deref(),
        ),
    );
}

/// The gallery, or one part alone, with no frame round it, as a phone and a browser draw it.
#[cfg(any(target_os = "ios", target_family = "wasm"))]
struct Unframed(AnyView);

#[cfg(any(target_os = "ios", target_family = "wasm"))]
impl saseon::Render for Unframed {
    fn render(
        &mut self,
        _: &mut saseon::Window,
        _: &mut saseon::Context<Self>,
    ) -> impl saseon::IntoElement {
        self.0.clone()
    }
}

fn window_options((width, height): (f32, f32), cx: &App) -> WindowOptions {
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
        saseon::platform::set_status_bar_style(match cx.theme().mode() {
            ThemeMode::Dark => saseon::platform::StatusBarContentStyle::Light,
            ThemeMode::Light => saseon::platform::StatusBarContentStyle::Dark,
        });
    }
    take(cx);
    cx.observe_global::<saseon::theme::Theme>(take).detach();
}

/// The look `look` holds, `light` or `dark`, so a picture of each can be taken without changing the system's. Otherwise
/// none, and the gallery follows the system.
fn mode_named(look: Option<&str>) -> Option<ThemeMode> {
    match look {
        Some("light") => Some(ThemeMode::Light),
        Some("dark") => Some(ThemeMode::Dark),
        _ => None,
    }
}

/// The scheme the gallery draws in: saseon's own, unless `SASEON_SCHEME` names another (`silseon`, `gwangseon`), so
/// each can be looked at and pictured.
#[cfg(all(test, target_os = "macos"))]
fn scheme() -> &'static Scheme {
    Launch::from_env().scheme
}

fn scheme_named(name: Option<&str>) -> &'static Scheme {
    if name == Some("lagoon") {
        return &LAGOON;
    }
    if name == Some("shadcn")
        && let Ok(scheme) = screens::styles::EXTERNAL.as_ref()
    {
        return scheme;
    }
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
        assert_eq!(scheme_named(Some("shadcn")).name(), "shadcn");
        assert_eq!(scheme_named(Some("silseon")), &Scheme::SILSEON);
        assert_eq!(scheme_named(Some("gwangseon")), &Scheme::GWANGSEON);
        assert_eq!(scheme_named(None), &Scheme::SASEON);
        assert_eq!(scheme_named(Some("no such scheme")), &Scheme::SASEON);
    }

    #[test]
    fn lagoon_contrast() {
        for mode in ThemeMode::ALL {
            let low: Vec<_> = saseon::test::pairs(&Theme::new(&LAGOON, mode))
                .into_iter()
                .filter(|p| !p.passes())
                .collect();
            assert!(low.is_empty(), "{}", saseon::test::contrast_table(&low));
        }
    }

    #[test]
    fn the_address_asks_for_a_part_a_look_and_a_scheme() {
        assert_eq!(
            Launch::named(
                Some("checkbox"),
                Some("disabled"),
                None,
                None,
                Some("dark"),
                Some("gwangseon"),
                Some("fluent"),
            ),
            Launch {
                part: Some((Part::Checkbox, "disabled")),
                screen: None,
                group: None,
                mode: Some(ThemeMode::Dark),
                scheme: &Scheme::GWANGSEON,
                preset: screens::styles::Choice::named("Fluent"),
            }
        );
        assert_eq!(
            Launch::named(
                Some("checkbox"),
                Some("no such example"),
                None,
                None,
                Some("dim"),
                None,
                Some("unknown"),
            ),
            Launch {
                part: Some((Part::Checkbox, "checkbox")),
                screen: None,
                group: None,
                mode: None,
                scheme: &Scheme::SASEON,
                preset: None,
            }
        );
        assert_eq!(
            Launch::named(
                Some("no such part"),
                None,
                Some("no such screen"),
                Some("no such group"),
                None,
                None,
                None,
            ),
            Launch {
                part: None,
                screen: None,
                group: None,
                mode: None,
                scheme: &Scheme::SASEON,
                preset: None,
            }
        );
        assert_eq!(
            Launch::named(None, None, None, Some("status"), None, None, None).group,
            Some(Group::Status)
        );
    }
}
