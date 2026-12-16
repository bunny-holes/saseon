//! A tree: items in folders, each folder opened or closed in place, as GPUI Kit's `tree::Tree`.
//!
//! The behaviour layer keeps the tree ([`TreeState`] of [`TreeItem`]s, laid out as [`TreeEntry`]s), its selection and its
//! keys: Up and Down move the selection, Right opens a folder or goes into it, Left closes it or goes to its parent,
//! Return opens or closes it; a press selects an entry and opens or closes a folder. [`Tree`] draws it in saseon's rows:
//! each entry indented by its depth, a chevron before a folder, the selected one a step off the panel with an ink bar at
//! its start, as a chosen [`crate::list::ListItem`]. Only the rows in view are drawn.
//!
//! ```
//! use gpui::{App, AppContext as _, Entity};
//! use saseon::tree::{TreeItem, TreeState};
//!
//! fn files(cx: &mut App) -> Entity<TreeState> {
//!     cx.new(|cx| {
//!         TreeState::new(cx).items([TreeItem::new("src", "src")
//!             .expanded(true)
//!             .child(TreeItem::new("src/lib.rs", "lib.rs"))])
//!     })
//! }
//! ```

use gpui::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{StyledExt as _, TreeEntryState};
pub use gpui_base::{TreeEntry, TreeEvent, TreeItem, TreeState};

use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::scroll::ScrollableElement as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone};

/// A row's height.
const ROW: f32 = 28.;
/// How far each level is set in.
const INDENT: f32 = 16.;
/// The side of a folder's chevron, and of the room a file keeps for one.
const CHEVRON: f32 = 14.;

/// A tree of the items of a [`TreeState`], filling the box it is given, with a scrollbar over its right edge. It is one
/// stop in the tab order.
#[derive(IntoElement)]
pub struct Tree {
    state: Entity<TreeState>,
    style: StyleRefinement,
}

impl Tree {
    /// The items of `state`.
    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Tree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// An entry's row: set in by its depth, a chevron before a folder, its label.
fn row(entry: &TreeEntry, state: TreeEntryState, theme: &Theme) -> AnyElement {
    let selected = state.is_selected();
    let disabled = entry.is_disabled();
    let chevron = entry.is_folder().then(|| {
        if entry.is_expanded() {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        }
    });
    let theme = *theme;
    div()
        .id("row")
        .relative()
        .h(px(ROW))
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .pl(px(8. + INDENT * entry.depth() as f32))
        .pr(px(8.))
        .fill(if selected { Fill::Panel2 } else { Fill::Panel }, &theme)
        .step(Step::Body)
        .tone(Tone::Ink, &theme)
        .when(selected, |row| {
            row.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(3.))
                    .bg(theme.ink()),
            )
        })
        .when(!selected && !disabled, |row| {
            row.hover(move |style| style.bg(theme.panel2()))
        })
        .when(disabled, |row| row.opacity(0.45))
        .child(
            div()
                .size(px(CHEVRON))
                .flex_none()
                .when_some(chevron, |slot, chevron| {
                    slot.child(
                        svg()
                            .path(chevron.path())
                            .size(px(CHEVRON))
                            .text_color(theme.muted()),
                    )
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(entry.item().label.clone()),
        )
        .into_any_element()
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (focus, scroll) = {
            let state = self.state.read(cx);
            (
                gpui::Focusable::focus_handle(state, cx).tab_stop(true),
                state.scroll_handle().clone(),
            )
        };
        let keyboard = focus_visible(&focus, window);
        div()
            .id(("tree", self.state.entity_id()))
            .debug_selector(|| "tree".to_owned())
            .relative()
            .size_full()
            .fill(Fill::Panel, &theme)
            .child(
                gpui_base::Tree::new(&self.state)
                    .item(move |_, entry, state, _, _| row(entry, state, &theme))
                    .list_style(StyleRefinement::default().flex_grow_1().size_full())
                    .relative()
                    .size_full(),
            )
            .refine_style(&self.style)
            .vertical_scrollbar(&scroll)
            .when(keyboard, |tree| {
                tree.child(focus_ring(Cut::default(), theme.ring()))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};

    struct Probe {
        files: Entity<TreeState>,
    }

    impl Probe {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            let files = cx.new(|cx| {
                TreeState::new(cx).items([
                    TreeItem::new("src", "src").expanded(true).children([
                        TreeItem::new("src/list", "list")
                            .child(TreeItem::new("src/list/state.rs", "state.rs")),
                        TreeItem::new("src/lib.rs", "lib.rs"),
                        TreeItem::new("src/old.rs", "old.rs").disabled(true),
                    ]),
                    TreeItem::new("Cargo.toml", "Cargo.toml"),
                ])
            });
            Self { files }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(div().h(px(180.)).child(Tree::new(&self.files)))
        }
    }

    crate::test::states!(Probe::new, (240., 196.), ["tree"]);

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(240.), px(196.)));
        window.run_until_parked();
        (probe, window)
    }

    fn selected(probe: &Entity<Probe>, window: &VisualTestContext) -> Option<String> {
        probe.read_with(window, |probe, cx| {
            probe
                .files
                .read(cx)
                .selected_item()
                .map(|item| item.id.to_string())
        })
    }

    #[gpui::test]
    fn the_keys_go_along_and_open_a_folder(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert_eq!(selected(&probe, &window).as_deref(), Some("src/list"));
        window.update(|window, cx| window.press("right", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert_eq!(
            selected(&probe, &window).as_deref(),
            Some("src/list/state.rs"),
            "Right opens the folder, Down goes into it"
        );
    }
}
