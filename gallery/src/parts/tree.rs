//! The examples of [`Tree`].

use saseon::list::ListItem;
use saseon::tree::{Tree, TreeItem, TreeState, tree};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["tree", "rows"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus"),
    ("Down Up", "next_item"),
    ("Right", "open_folder"),
    ("Left", "close_folder"),
];

/// The files, made the first time they are drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let files: Entity<TreeState> = cx.new(|cx| {
        let mut files = TreeState::new(cx).items([
            TreeItem::new("src", "src").expanded(true).children([
                TreeItem::new("src/button", "button").children([
                    TreeItem::new("src/button/toggle.rs", "toggle.rs"),
                    TreeItem::new("src/button/toggle_group.rs", "toggle_group.rs"),
                ]),
                TreeItem::new("src/list", "list").children([
                    TreeItem::new("src/list/delegate.rs", "delegate.rs"),
                    TreeItem::new("src/list/state.rs", "state.rs"),
                ]),
                TreeItem::new("src/button.rs", "button.rs"),
                TreeItem::new("src/lib.rs", "lib.rs"),
                TreeItem::new("src/tree.rs", "tree.rs"),
            ]),
            TreeItem::new("Cargo.toml", "Cargo.toml"),
            TreeItem::new("README.md", "README.md"),
        ]);
        files.set_selected_index(Some(4), cx);
        files
    });
    demo.held = Some(files.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(files) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<TreeState>().ok())
    else {
        return div().into_any_element();
    };
    let shown = if example == "rows" {
        rows(&files).into_any_element()
    } else {
        Tree::labels(&files).into_any_element()
    };
    div()
        .w_full()
        .max_w(px(280.))
        .h(px(280.))
        .child(shown)
        .into_any_element()
}

/// The files in rows the app draws, as GPUI Kit's tree takes them: each name set in by its depth, a folder with the
/// count of what it holds at its end.
fn rows(files: &Entity<TreeState>) -> impl IntoElement {
    tree(files, |ix, entry, _, _, _| {
        let count = entry.item().children.len();
        let row = ListItem::new(ix)
            .h(px(28.))
            .py(px(0.))
            .pl(px(8. + 16. * entry.depth() as f32))
            .child(entry.item().label.clone());
        if entry.is_folder() {
            row.suffix(move |_, _| count.to_string())
        } else {
            row
        }
    })
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_keys_open_and_close_a_folder(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Tree, "tree");
        window.update(|window, cx| window.press("tab", cx));
        // From lib.rs up past button.rs and list to button.
        for key in ["up", "up", "up"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(line(&mut window, "button").contains("selected=true"));
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        assert!(line(&mut window, "button").contains("expanded=true"));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(line(&mut window, "button").contains("expanded=false"));
    }
}
