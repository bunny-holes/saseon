//! Text a test can keep instead of a picture: with saseon's own harness. The
//! colours of a theme and the contrast of the pairs drawn with them; what a screen reader is told and where the boxes
//! stand; and everything a frame draws, with no GPU and no window, on any OS. A test snapshots the text (saseon keeps it
//! with insta, in `snapshots/` beside the test), so a change of look shows as a diff of it.
//!
//! It is behind the `test-support` feature, for an app's dev-dependencies: the same saseon as in `[dependencies]`, with
//! `features = ["test-support"]`. [`SceneTest`] and [`open`] start saseon ([`crate::init`]) and root a view as
//! [`crate::open_window`] does; GPUI Kit's UI test helpers come with them ([`TestWindowExt`], [`TestQueryExt`],
//! [`TestAppContextExt`]).

mod support;
/// Text drawn by elements observed with [`crate::TestTextExt`].
pub use gpui_base::test_support::{TextSnapshot, texts};
pub use saseon_core::marks::{marks, note_marks};
pub use support::*;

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

/// A headless app with saseon started, which draws a view's frame as text.
pub type SceneTest = support::SceneTest<Saseon>;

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
    saseon_core::title_bar::lay_out_for(cx, os);
}

const INK: &str = "ink on panel: text, the switch's line while on, the live ring, a window control's line and sign";
const INK_HOVER: &str = "ink on panel2: a control under the pointer";
const INK_PAGE: &str = "ink on ground: the page, the dots of what is there";
const MUTED_DOTS: &str =
    "muted on ground: the hatching in dots of what is away and its name, a join that is down";
const SIGNAL_DOTS: &str = "signal on ground: the dots of the one piece, the edge of a free cell";
const MUTED: &str = "muted on panel: details, micro lines, an option's icon while off, the icon of a tab down the side";
const ONPLATE: &str =
    "onplate on plate: what is chosen, tips and toasts, a window control's sign under the pointer";
const ONACCENT: &str = "onaccent on accent: the button that goes ahead, icons on the accent, a switch's knob while on, a window control's sign while held down";
const HAIR: &str =
    "hair on panel: a switch's line and knob while off, the line of a bar down the side";
const RING: &str = "ring on panel: the focus ring, and the accent as a line or a small mark: the new ring, what is new, a slider's mark, how far a hold has come";
const LIT: &str =
    "the accent of the dark look on surface 950: what is on, lit in the case of an instrument";
const UNLIT: &str =
    "surface 500 on surface 950: the cell of a switch that is off, in the case of an instrument";
const OFF_RING: &str =
    "surface 50 on surface 500: the ring of a switch that is off, on an instrument";
const OFF_KNOB: &str =
    "surface 600 on 300, in dark 400 on 700: the knob of a cut switch that is off";
const RING_HOVER: &str = "ring on panel2: the focus ring round a control under the pointer";
const FAINT_RINGS: &str = "muted at 80% on panel: the offline and empty rings";
const SIGNAL: &str = "signal on panel: a link, what is under way";
const SIGNAL_HOVER: &str = "signal on panel2: a link under the pointer";
const SUCCESS: &str = "success on panel: what went well";
const WARNING: &str = "warning on panel: what asks for a look";
const ERROR: &str = "error on panel: what failed";
const FAINT_RINGS_PAGE: &str =
    "muted at 80% on ground: the offline and empty rings, a meter's strokes past its limit";
const WARNING_PAGE: &str = "warning on ground: a meter past its limit";
const ERROR_PAGE: &str = "error on ground: the ring of a lamp for what failed";
const ON_SUCCESS: &str = "onsuccess on success: a notice of what went well";
const ON_WARNING: &str = "onwarning on warning: a notice of what asks for a look";
const ON_ERROR: &str = "onerror on error: a notice of what failed";
const SELECTION: &str = "ink on selection: what is chosen in a field";
const ON_VEIL: &str = "on_veil on veil over white: text on a picture";
const ONPLATE_HOVER: &str =
    "onplate on the plate lightened: a plate button or chosen chip under the pointer";
const PLATE_MUTED: &str = "muted on plate, turned over: the details of a chosen row";
const PLATE_HAIR: &str = "hair on plate, turned over: a line on a chosen row";
const PLATE_SIGNAL: &str = "signal on plate, turned over: a link on a chosen row";
const PLATE_RING: &str = "ring on plate, turned over: the focus ring round a control on a chosen row, the new mark of a chosen row";
const SUCCESS_HOVER: &str = "success on panel2: a chip in that tone under the pointer";
const WARNING_HOVER: &str = "warning on panel2: a chip in that tone under the pointer";
const ERROR_HOVER: &str = "error on panel2: a chip in that tone under the pointer";
const DANGER: &str = "danger tone on panel: a danger button's words, icon and line at rest";
const DANGER_RAISED: &str =
    "danger tone on panel2: a danger ghost on a raised box, a danger choice off under the pointer";
const DANGER_GROUND: &str =
    "danger tone on ground: a danger ghost on the page, a danger choice off held down";
const ON_DANGER: &str = "onplate on the danger fill: a danger button filled, on or under the pointer, an armed guard, a close key under the pointer";
const ON_DANGER_LIT: &str = "onplate on the danger fill lit: a filled danger button or a danger choice on, under the pointer";
const ON_DANGER_HELD: &str = "onplate on the danger fill held: a danger button held down";
const THUMB: &str = "muted on panel: a message list's scrollbar thumb";
const THUMB_HELD: &str = "ink on panel: the thumb under the pointer or held";
const JOIN_WORDS: &str = "muted on panel2: what a join on a board says";
const JOIN_DOWN: &str = "muted at 80% on panel2: a join that is down";
const SLOT_HATCH: &str = "muted at 80% on panel2: the hatching of a taken cell";
const SLOT_WORDS: &str = "ink on accent at 20% over panel2: the name in a free cell";
const SLOT_CROSS: &str = "on_veil on veil over panel2: the cross on a taken cell";

/// Every pair of colours saseon's parts draw in `theme`, each with what it is drawn for and the contrast it needs. A
/// theme an app makes from its own [`Scheme`](crate::theme::Scheme) passes when each one [`Pair::passes`]; give the
/// pairs to [`contrast_table`] for the text to snapshot.
///
/// ```
/// use saseon::theme::{Scheme, Theme, ThemeMode};
///
/// for mode in ThemeMode::ALL {
///     let theme = Theme::new(&Scheme::SASEON, mode);
///     let under: Vec<_> = saseon::test::pairs(&theme).into_iter().filter(|pair| !pair.passes()).collect();
///     assert!(under.is_empty(), "{}", saseon::test::contrast_table(&under));
/// }
/// ```
pub fn pairs(theme: &crate::theme::Theme) -> Vec<Pair> {
    use crate::theme::{Role, Shade};

    let pair = |what, fore, back, need| Pair::new(what, fore, back, need);
    // The veil is drawn over a picture; over white it is at its lightest and its text at its least contrast.
    let veil = gpui::white().blend(crate::theme::Theme::VEIL);
    // What stands on the plate is drawn in the theme turned over.
    let on = theme.inverted();
    // An instrument's case, and what is in it, is a piece of the dark look in both looks.
    let night = crate::theme::Theme::new(theme.scheme(), crate::theme::ThemeMode::Dark);
    let shade = |shade: Shade| night.pair(Role::Surface, shade, shade);
    let case = shade(Shade::S950);
    vec![
        pair(INK, theme.ink(), theme.panel(), Need::Text),
        pair(INK_HOVER, theme.ink(), theme.panel2(), Need::Text),
        pair(INK_PAGE, theme.ink(), theme.ground(), Need::Text),
        pair(MUTED_DOTS, theme.muted(), theme.ground(), Need::Text),
        pair(SIGNAL_DOTS, theme.signal(), theme.ground(), Need::Graphic),
        pair(MUTED, theme.muted(), theme.panel(), Need::Text),
        pair(ONPLATE, theme.onplate(), theme.plate(), Need::Text),
        pair(ONACCENT, theme.onaccent(), theme.accent(), Need::Text),
        pair(HAIR, theme.hair(), theme.panel(), Need::Graphic),
        pair(RING, theme.ring(), theme.panel(), Need::Graphic),
        pair(LIT, night.accent(), case, Need::Graphic),
        pair(UNLIT, shade(Shade::S500), case, Need::Graphic),
        pair(
            OFF_RING,
            shade(Shade::S50),
            shade(Shade::S600),
            Need::Graphic,
        ),
        pair(
            OFF_KNOB,
            theme.pair(Role::Surface, Shade::S600, Shade::S400),
            theme.pair(Role::Surface, Shade::S300, Shade::S700),
            Need::Graphic,
        ),
        pair(RING_HOVER, theme.ring(), theme.panel2(), Need::Graphic),
        pair(
            FAINT_RINGS,
            theme.muted().opacity(crate::draw::FAINT_RING),
            theme.panel(),
            Need::Graphic,
        ),
        pair(SIGNAL, theme.signal(), theme.panel(), Need::Text),
        pair(SIGNAL_HOVER, theme.signal(), theme.panel2(), Need::Text),
        pair(SUCCESS, theme.success(), theme.panel(), Need::Text),
        pair(WARNING, theme.warning(), theme.panel(), Need::Text),
        pair(ERROR, theme.error(), theme.panel(), Need::Text),
        pair(
            FAINT_RINGS_PAGE,
            theme.muted().opacity(crate::draw::FAINT_RING),
            theme.ground(),
            Need::Graphic,
        ),
        pair(WARNING_PAGE, theme.warning(), theme.ground(), Need::Graphic),
        pair(ERROR_PAGE, theme.error(), theme.ground(), Need::Graphic),
        pair(ON_SUCCESS, theme.onsuccess(), theme.success(), Need::Text),
        pair(ON_WARNING, theme.onwarning(), theme.warning(), Need::Text),
        pair(ON_ERROR, theme.onerror(), theme.error(), Need::Text),
        pair(SELECTION, theme.ink(), theme.selection(), Need::Text),
        pair(ON_VEIL, crate::theme::Theme::ON_VEIL, veil, Need::Text),
        pair(
            ONPLATE_HOVER,
            theme.onplate(),
            theme.hover(theme.plate()),
            Need::Text,
        ),
        pair(PLATE_MUTED, on.muted(), theme.plate(), Need::Text),
        pair(PLATE_HAIR, on.hair(), theme.plate(), Need::Graphic),
        pair(PLATE_SIGNAL, on.signal(), theme.plate(), Need::Text),
        pair(PLATE_RING, on.ring(), theme.plate(), Need::Graphic),
        pair(SUCCESS_HOVER, theme.success(), theme.panel2(), Need::Text),
        pair(WARNING_HOVER, theme.warning(), theme.panel2(), Need::Text),
        pair(ERROR_HOVER, theme.error(), theme.panel2(), Need::Text),
        pair(
            DANGER,
            theme.danger(crate::theme::Danger::Tone),
            theme.panel(),
            Need::Text,
        ),
        pair(
            DANGER_RAISED,
            theme.danger(crate::theme::Danger::Tone),
            theme.panel2(),
            Need::Text,
        ),
        pair(
            DANGER_GROUND,
            theme.danger(crate::theme::Danger::Tone),
            theme.ground(),
            Need::Text,
        ),
        pair(
            ON_DANGER,
            theme.onplate(),
            theme.danger(crate::theme::Danger::Fill),
            Need::Text,
        ),
        pair(
            ON_DANGER_LIT,
            theme.onplate(),
            theme.danger(crate::theme::Danger::Lit),
            Need::Text,
        ),
        pair(
            ON_DANGER_HELD,
            theme.onplate(),
            theme.danger(crate::theme::Danger::Held),
            Need::Text,
        ),
        pair(THUMB, theme.muted(), theme.panel(), Need::Graphic),
        pair(THUMB_HELD, theme.ink(), theme.panel(), Need::Graphic),
        pair(JOIN_WORDS, theme.muted(), theme.panel2(), Need::Text),
        pair(
            JOIN_DOWN,
            theme.muted().opacity(crate::draw::FAINT_RING),
            theme.panel2(),
            Need::Graphic,
        ),
        pair(
            SLOT_HATCH,
            theme.muted().opacity(0.8),
            theme.panel2(),
            Need::Graphic,
        ),
        pair(
            SLOT_WORDS,
            theme.ink(),
            theme.panel2().blend(theme.accent().opacity(0.2)),
            Need::Text,
        ),
        pair(
            SLOT_CROSS,
            crate::theme::Theme::ON_VEIL,
            theme.panel2().blend(crate::theme::Theme::VEIL),
            Need::Graphic,
        ),
    ]
}

/// The two tests every part keeps of its states, written once: `each_state_keeps_its_tree_and_boxes` opens `$build`'s
/// view in a window `$w` by `$h` and snapshots its accessibility tree, the marks and the boxes of `$boxes` (each a
/// `debug_selector`) as `structure`; `each_state_keeps_its_scene` draws it in the light and the dark look and snapshots
/// each as `scene_light` and `scene_dark`. `$build` is a closure `|window, cx| -> View`, given the view's context.
#[cfg(test)]
macro_rules! states {
    ($build:expr, ($w:expr, $h:expr), $boxes:expr) => {
        #[gpui::test]
        fn each_state_keeps_its_tree_and_boxes(cx: &mut gpui::TestAppContext) {
            cx.update(|cx| {
                cx.set_global($crate::theme::Theme::new(
                    &$crate::theme::Scheme::SASEON,
                    $crate::theme::ThemeMode::Light,
                ))
            });
            let (_, mut window) = $crate::test::open(cx, $build);
            window.simulate_resize(gpui::size(gpui::px($w), gpui::px($h)));
            window.run_until_parked();
            insta::assert_snapshot!(
                "structure",
                format!(
                    "{}\n{}\n{}",
                    $crate::test::a11y_tree(&mut window),
                    $crate::test::marks(),
                    $crate::test::boxes(&mut window, &$boxes)
                )
            );
        }

        #[test]
        fn each_state_keeps_its_scene() {
            use gpui::AppContext as _;
            for (look, name) in [
                ($crate::theme::ThemeMode::Light, "light"),
                ($crate::theme::ThemeMode::Dark, "dark"),
            ] {
                let mut scene = $crate::test::SceneTest::new($crate::assets::Assets);
                scene.app().update(|cx| {
                    cx.set_global($crate::theme::Theme::new(
                        &$crate::theme::Scheme::SASEON,
                        look,
                    ))
                });
                insta::assert_snapshot!(
                    format!("scene_{name}"),
                    scene.draw(gpui::size(gpui::px($w), gpui::px($h)), |window, cx| {
                        cx.new(|cx| ($build)(window, cx))
                    })
                );
            }
        }
    };
}

#[cfg(test)]
pub(crate) use states;
