//! Whole screens as a product has them, each made of saseon's parts alone: what the gallery's Screens page holds, and
//! what is drawn alone at `?screen=desk` or, on a desktop, with `SASEON_SCREEN`.

mod desk;
mod rig;
mod settings;
mod states;
pub(crate) mod styles;

use saseon::{AnyView, App, AppContext as _};

/// A screen, by the name an address takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Screen {
    /// Computers that share one keyboard and one pointer.
    Desk,
    /// A machine under load, read off its instruments.
    Rig,
    /// An app's settings.
    Settings,
    /// Every state a part has.
    States,
    /// The same controls in two independently styled regions.
    Styles,
}

impl Screen {
    /// Every screen, in the order of the page.
    pub(crate) const ALL: [Self; 5] = [
        Self::Desk,
        Self::Rig,
        Self::Settings,
        Self::States,
        Self::Styles,
    ];

    /// Its name in an address and in `SASEON_SCREEN`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Desk => "desk",
            Self::Rig => "rig",
            Self::Settings => "settings",
            Self::States => "states",
            Self::Styles => "styles",
        }
    }

    /// Its name on the page.
    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::Desk => "Desk",
            Self::Rig => "Rig",
            Self::Settings => "Settings",
            Self::States => "States",
            Self::Styles => "Styles",
        }
    }

    /// The screen of that name.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|screen| screen.name() == name)
    }

    /// The screen itself, as it is when it is opened.
    pub(crate) fn view(self, cx: &mut App) -> AnyView {
        match self {
            Self::Desk => cx.new(|_| desk::Desk::new()).into(),
            Self::Rig => cx.new(|_| rig::Rig::at(46.)).into(),
            Self::Settings => cx.new(|cx| settings::Settings::new(cx)).into(),
            Self::States => cx.new(|_| states::States::new()).into(),
            Self::Styles => styles::view(None, cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use saseon::assets::Assets;
    use saseon::test::{SceneTest, a11y_tree};
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{Context, IntoElement, Render, TestAppContext, Window, px, size};

    use super::*;

    /// A screen alone in its window.
    struct Alone(Screen, Option<AnyView>);

    impl Render for Alone {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let screen = self.0;
            self.1.get_or_insert_with(|| screen.view(cx)).clone()
        }
    }

    #[saseon::test]
    fn each_screen_keeps_what_a_screen_reader_is_told(cx: &mut TestAppContext) {
        for screen in Screen::ALL {
            cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let (_, mut window) = saseon::test::open(cx, |_, _| Alone(screen, None));
            window.simulate_resize(size(px(1200.), px(780.)));
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{}", screen.name()),
                a11y_tree(&mut window)
            );
        }
    }

    /// In a desktop's window, in both looks, and in a phone's.
    #[test]
    fn each_screen_keeps_its_scene() {
        for screen in Screen::ALL {
            for (look, width, name) in [
                (ThemeMode::Light, 1200., "light"),
                (ThemeMode::Dark, 1200., "dark"),
                (ThemeMode::Dark, 390., "phone"),
            ] {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
                // init installs the chart transition before the first paint. Capture the
                // complete line after its reveal, using the headless clock.
                let size = size(px(width), px(780.));
                let build = |_: &mut Window, cx: &mut App| cx.new(|_| Alone(screen, None));
                let frame = if screen == Screen::Rig {
                    scene.draw_after_waiting(
                        size,
                        build,
                        |_, _| {},
                        saseon::motion::Pace::Slide.duration(),
                    )
                } else {
                    scene.draw(size, build)
                };
                insta::assert_snapshot!(format!("scene_{}_{name}", screen.name()), frame);
            }
        }
    }
}
