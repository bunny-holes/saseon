//! The examples of [`Diff`].

use saseon::diff::{Diff, DiffFile, DiffMode, DiffState};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["split", "unified"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

/// The change the examples review.
const PATCH: &str = "\
--- a/palette.rs
+++ b/palette.rs
@@ -1,8 +1,9 @@
 /// The colours of a line.
 pub struct Palette {
-    ink: Color,
-    paper: Color,
+    ink: Oklch,
+    panel: Oklch,
+    hair: Oklch,
 }

 impl Palette {
-    pub fn new(ink: Color, paper: Color) -> Self {
+    pub fn new(ink: Oklch, panel: Oklch, hair: Oklch) -> Self {
";

/// The state of the example's diff, made the first time it is drawn, in the example's mode.
pub(super) fn prepare(example: &str, demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let mode = if example == "unified" {
        DiffMode::Unified
    } else {
        DiffMode::Split
    };
    let files = DiffFile::parse(PATCH).expect("the example's patch is well formed");
    let state = cx.new(|cx| DiffState::new(files, cx).with_mode(mode));
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<DiffState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(700.))
        .h(px(300.))
        .child(Diff::new(&state))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_the_code(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Diff, "split");
        window.update(saseon::Window::focus_next);
        window.run_until_parked();
        assert!(line(&mut window, "Diff for palette.rs").contains("focused"));
    }

    #[saseon::test]
    fn a_second_tab_reaches_the_file_button(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Diff, "unified");
        window.update(saseon::Window::focus_next);
        window.update(saseon::Window::focus_next);
        window.run_until_parked();
        assert!(line(&mut window, "Collapse palette.rs").contains("focused"));
    }
}
