//! Text a test can keep instead of a picture: the crate `saseon-test`, re-exported, with saseon's own harness. The
//! colours of a theme and the contrast of the pairs drawn with them; what a screen reader is told and where the boxes
//! stand; and everything a frame draws, with no GPU and no window, on any OS. A test snapshots the text (saseon keeps it
//! with insta, in `snapshots/` beside the test), so a change of look shows as a diff of it.
//!
//! It is behind the `test-support` feature, for an app's dev-dependencies: the same saseon as in `[dependencies]`, with
//! `features = ["test-support"]`. [`SceneTest`] and [`open`] start saseon ([`crate::init`]) and root a view as
//! [`crate::open_window`] does; GPUI Kit's UI test helpers come with them ([`TestWindowExt`], [`TestQueryExt`],
//! [`TestAppContextExt`]).

pub use saseon_test::*;

/// saseon in a test: [`crate::init`], and the root [`crate::open_window`] puts a window's view under, with its frame.
pub struct Saseon;

impl Harness for Saseon {
    fn init(cx: &mut gpui::App) {
        crate::init(cx);
    }

    fn root(
        view: gpui::AnyView,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<gpui_base::Root>,
    ) -> gpui_base::Root {
        crate::window::root(view, window, cx)
    }
}

/// A headless app with saseon started, which draws a view's frame as text: `saseon-test`'s scene with saseon's harness.
pub type SceneTest = saseon_test::SceneTest<Saseon>;

/// Opens a window with the view `build` makes, under the root [`crate::open_window`] puts it and with saseon started
/// by [`crate::init`], and makes it the active window, the one the keys go to: [`open_with`] with saseon's harness.
pub fn open<V: gpui::Render + 'static>(
    cx: &mut gpui::TestAppContext,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::Context<V>) -> V,
) -> (gpui::Entity<V>, gpui::VisualTestContext) {
    open_with::<Saseon, V>(cx, build)
}

/// Lays out every window's controls ([`TitleBar`](crate::title_bar::TitleBar)) as on `os`, whatever system the test
/// runs on, so what a test keeps is the same everywhere: the Close, Minimize and Full Screen of macOS from the left,
/// or the Minimize, Maximize and Close of Windows and Linux at the right.
pub fn system(cx: &mut gpui::App, os: gpui::OperatingSystem) {
    cx.set_global(crate::title_bar::LaidOutFor(os));
}
