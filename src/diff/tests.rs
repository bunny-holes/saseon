use gpui::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, TestAppContext, Window, div, px,
};

use super::*;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode};

const PATCH: &str = "\
--- a/greeting.rs
+++ b/greeting.rs
@@ -1,4 +1,4 @@
 fn greet() {
-    println!(\"hello\");
+    println!(\"hello, world\");
 }
-// old
+// new
";

/// The same patch split side by side and unified.
struct Probe {
    split: Entity<DiffState>,
    unified: Entity<DiffState>,
}

impl Probe {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let files = || DiffFile::parse(PATCH).expect("the patch is well formed");
        Self {
            split: cx.new(|cx| DiffState::new(files(), cx).with_mode(DiffMode::Split)),
            unified: cx.new(|cx| DiffState::new(files(), cx).with_mode(DiffMode::Unified)),
        }
    }
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(unit(16.))
            .p(unit(16.))
            .bg(theme.ground())
            .child(
                div()
                    .debug_selector(|| "split".into())
                    .h(unit(140.))
                    .child(Diff::new(&self.split)),
            )
            .child(
                div()
                    .debug_selector(|| "unified".into())
                    .h(unit(180.))
                    .child(Diff::new(&self.unified)),
            )
    }
}

crate::test::states!(Probe::new, (560., 380.), ["split", "unified"]);

#[gpui::test]
fn the_file_button_collapses_and_opens_the_file(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
    let (probe, mut window) = crate::test::open(cx, Probe::new);
    window.run_until_parked();
    let state = probe.read_with(&window, |probe, _| probe.unified.clone());
    let collapsed = |window: &mut gpui::VisualTestContext| {
        state.read_with(window, |state, _| state.is_file_collapsed("greeting.rs"))
    };
    assert!(!collapsed(&mut window));
    // The file's button is the first thing in its header, at the diff's top left.
    let bounds = window.debug_bounds("unified").expect("the diff is drawn");
    let button = bounds.origin + gpui::point(px(14.), px(14.));
    window.simulate_click(button, gpui::Modifiers::none());
    window.run_until_parked();
    assert!(collapsed(&mut window));
    window.simulate_click(button, gpui::Modifiers::none());
    window.run_until_parked();
    assert!(!collapsed(&mut window));
}

/// The diff takes keys of its own (it scrolls, selects and copies by them), so a reader has to see that it has the focus.
#[gpui::test]
fn the_keyboard_s_focus_shows_as_a_ring_around_the_diff(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
    let (_, mut window) = crate::test::open(cx, Probe::new);
    window.run_until_parked();
    assert!(window.debug_bounds("focus-ring").is_none());

    window.simulate_keystrokes("tab");
    window.run_until_parked();
    let ring = window.debug_bounds("focus-ring").expect("a ring");
    let diff = window.debug_bounds("split").expect("the first diff");
    assert!(ring.top() < diff.top() && ring.left() < diff.left());
    assert!(ring.bottom() > diff.bottom() && ring.right() > diff.right());

    // A press on the code leaves the focus there, and the pointer needs no ring.
    window.simulate_click(diff.center(), gpui::Modifiers::none());
    window.run_until_parked();
    assert!(window.debug_bounds("focus-ring").is_none());
}

/// The code's ink and the line numbers' muted ink on an added and a removed line, and the ink on a changed word inside
/// one, in every scheme and look: the tints Kit lays over the panel (12% of the role under a line, 30% more under a
/// changed word).
#[test]
fn the_code_reads_on_its_tints() {
    use crate::test::{self, Need, Pair};

    for scheme in Scheme::ALL {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(scheme, look);
            let diff = super::theme(&theme);
            let line = |status: gpui::Hsla| theme.panel().blend(status.opacity(0.12));
            let word = |status: gpui::Hsla| line(status).blend(status.opacity(0.3));
            let pairs = [
                Pair::new(
                    "ink on an added line",
                    diff.foreground,
                    line(diff.success),
                    Need::Text,
                ),
                Pair::new(
                    "ink on a removed line",
                    diff.foreground,
                    line(diff.danger),
                    Need::Text,
                ),
                Pair::new(
                    "muted ink on an added line: its number",
                    diff.muted_foreground,
                    line(diff.success),
                    Need::Text,
                ),
                Pair::new(
                    "muted ink on a removed line: its number",
                    diff.muted_foreground,
                    line(diff.danger),
                    Need::Text,
                ),
                Pair::new(
                    "ink on an added word",
                    diff.foreground,
                    word(diff.success),
                    Need::Text,
                ),
                Pair::new(
                    "ink on a removed word",
                    diff.foreground,
                    word(diff.danger),
                    Need::Text,
                ),
                Pair::new(
                    "muted ink on a fold",
                    diff.muted_foreground,
                    theme.panel().blend(diff.muted.opacity(0.35)),
                    Need::Text,
                ),
            ];
            insta::assert_snapshot!(
                format!("diff_contrast_{}_{name}", scheme.name()),
                test::contrast_table(&pairs)
            );
            let under: Vec<&str> = pairs
                .iter()
                .filter(|pair| !pair.passes())
                .map(Pair::what)
                .collect();
            assert!(under.is_empty(), "{} {name}: {under:?}", scheme.name());
        }
    }
}
