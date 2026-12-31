//! A tree: items in folders, each folder opened or closed in place, as GPUI Kit's `tree::Tree`.
//!
//! With [`TreeState::multiple`] enabled, subscribe to [`TreeState::selection_events`] for
//! [`crate::component::SelectionChange`] and read [`TreeState::selected_indices`] for the visible selection.
//!
//! The behaviour layer keeps the tree ([`TreeState`] of [`TreeItem`]s, laid out as [`TreeEntry`]s), its selection and its
//! keys: Up and Down move the selection, Right opens a folder or goes into it, Left closes it or goes to its parent,
//! Return opens or closes it; a press selects an entry and opens or closes a folder. [`Tree`] draws it in saseon's rows:
//! each entry indented by its depth, a chevron before a folder, the selected one turned over on the plate, as a chosen
//! [`crate::list::ListItem`]. Only the rows in view are drawn.
//!
//! As GPUI Kit's, [`tree`] (or [`Tree::new`]) takes the app's own row for each entry, a [`ListItem`] the tree marks
//! selected, disabled or right-clicked, with [`Tree::context_menu`] for a menu on a row; [`Tree::labels`] draws each
//! entry's label in saseon's row.
//!
//! ```
//! use saseon::{App, AppContext as _, Entity};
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

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base::{StyledExt as _, TreeEntryState};
pub use gpui_base::{TreeEntry, TreeEvent, TreeItem, TreeState};

use crate::draw::{Chamfer, Cut, Fade, chosen_plate, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::list::ListItem;
use crate::menu::{ContextMenuExt as _, PopupMenu};
use crate::scroll::ScrollableElement as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone, making, turned};

/// A row's height.
const ROW: f32 = 28.;
/// How far each level is set in.
const INDENT: f32 = 16.;
/// The side of a folder's chevron, and of the room a file keeps for one.
const CHEVRON: f32 = 14.;

type RenderItem = dyn Fn(usize, &TreeEntry, bool, &mut Window, &mut App) -> ListItem;
type ContextMenuBuilder =
    dyn Fn(usize, &TreeEntry, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

/// A [`Tree`] of `state`'s items, each drawn by `render_item`, as GPUI Kit's `tree::tree`.
pub fn tree<R>(state: &Entity<TreeState>, render_item: R) -> Tree
where
    R: Fn(usize, &TreeEntry, bool, &mut Window, &mut App) -> ListItem + 'static,
{
    Tree::new(state, render_item)
}

/// A tree of the items of a [`TreeState`], filling the box it is given, with a scrollbar over its right edge. It is one
/// stop in the tab order.
#[derive(IntoElement)]
pub struct Tree {
    state: Entity<TreeState>,
    style: StyleRefinement,
    render_item: Option<Rc<RenderItem>>,
    context_menu: Option<Rc<ContextMenuBuilder>>,
    scroll_bounce: Option<bool>,
}

impl Tree {
    /// The items of `state`, each drawn by `render_item` from its index, its entry and whether it is selected. The
    /// tree marks the row selected, disabled or right-clicked as the entry is.
    pub fn new<R>(state: &Entity<TreeState>, render_item: R) -> Self
    where
        R: Fn(usize, &TreeEntry, bool, &mut Window, &mut App) -> ListItem + 'static,
    {
        Self {
            render_item: Some(Rc::new(render_item)),
            ..Self::labels(state)
        }
    }

    /// The items of `state`, each its label in saseon's row.
    pub fn labels(state: &Entity<TreeState>) -> Self {
        Self {
            state: state.clone(),
            style: StyleRefinement::default(),
            render_item: None,
            context_menu: None,
            scroll_bounce: None,
        }
    }

    /// A menu on a row, made by `f` for the entry pressed with the right button. A disabled entry has none.
    #[must_use]
    pub fn context_menu<F>(mut self, f: F) -> Self
    where
        F: Fn(usize, &TreeEntry, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu
            + 'static,
    {
        self.context_menu = Some(Rc::new(f));
        self
    }

    /// Stretch at the ends, as the platform's own lists do: on by default on iOS, Android and macOS, off elsewhere; still
    /// while the system reduces motion.
    #[must_use]
    pub fn scroll_bounce(mut self, enabled: bool) -> Self {
        self.scroll_bounce = Some(enabled);
        self
    }
}

/// An entry's row as the app draws it, marked as the entry is, with the tree's menu on it.
fn app_row(
    ix: usize,
    entry: &TreeEntry,
    entry_state: TreeEntryState,
    render_item: &RenderItem,
    menu: Option<(Rc<ContextMenuBuilder>, Entity<TreeState>)>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    use crate::Disableable as _;

    let selected = entry_state.is_selected();
    let item = making(selected, cx, |cx| {
        render_item(ix, entry, selected, window, cx)
    })
    .disabled(entry.is_disabled())
    .selected(selected)
    .secondary_selected(entry_state.is_right_clicked());
    let Some((build, state)) = menu else {
        return item.into_any_element();
    };
    // Only the id: the entry holds its whole subtree.
    let id = entry.item().id.clone();
    div()
        .child(item)
        .context_menu(move |menu, window, cx| {
            let Some(entry) = state
                .read(cx)
                .entry(ix)
                .filter(|entry| entry.item().id == id && !entry.is_disabled())
                .cloned()
            else {
                return menu;
            };
            build(ix, &entry, menu, window, cx)
        })
        .into_any_element()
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
    let plate = theme.plate();
    let theme = if selected { theme.inverted() } else { *theme };
    let row = div()
        .id("row")
        .relative()
        .h(unit(ROW))
        .w_full()
        .flex()
        .items_center()
        .gap(unit(6.))
        .pl(unit(8. + INDENT * entry.depth() as f32))
        .pr(unit(8.))
        .step(Step::Body)
        .tone(Tone::Ink, &theme)
        .map(|row| {
            if selected {
                row.child(chosen_plate(Chamfer::Key, 0., plate))
            } else {
                row.fill(Fill::Panel, &theme)
            }
        })
        .when(!selected && !disabled, |row| {
            row.hover(move |style| style.bg(theme.panel2()))
        })
        .when(disabled, |row| row.fade(Fade::Disabled))
        .child(
            div()
                .size(unit(CHEVRON))
                .flex_none()
                .when_some(chevron, |slot, chevron| {
                    slot.child(
                        svg()
                            .path(chevron.path())
                            .size(unit(CHEVRON))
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
        );
    turned(selected, row)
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
            .child({
                let (render_item, menu, state) =
                    (self.render_item, self.context_menu, self.state.clone());
                let list = gpui_base::Tree::new(&self.state)
                    .item(
                        move |ix, entry, entry_state, window, cx| match &render_item {
                            Some(render_item) => app_row(
                                ix,
                                entry,
                                entry_state,
                                render_item.as_ref(),
                                menu.clone().map(|menu| (menu, state.clone())),
                                window,
                                cx,
                            ),
                            None => row(entry, entry_state, &theme),
                        },
                    )
                    .list_style(StyleRefinement::default().flex_grow_1().size_full())
                    .relative()
                    .size_full();
                gpui_base::ScrollBounce::new("tree-scroll-bounce", &scroll, list)
                    .when_some(self.scroll_bounce, gpui_base::ScrollBounce::enabled)
            })
            .refine_style(&self.style)
            .vertical_scrollbar(&scroll)
            .when(keyboard, |tree| {
                tree.child(focus_ring(Cut::default(), theme.ring()))
            })
            .map(crate::a11y::brought_into_view)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};
    use gpui::px;

    struct Probe {
        files: Entity<TreeState>,
    }

    impl Probe {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            Self { files: files(cx) }
        }
    }

    /// A folder with a folder, a file and a disabled file in it, and a file beside it.
    fn files<T>(cx: &mut Context<T>) -> Entity<TreeState> {
        {
            cx.new(|cx| {
                TreeState::new(cx).items([
                    TreeItem::new("src", "src").expanded(true).children([
                        TreeItem::new("src/list", "list")
                            .child(TreeItem::new("src/list/state.rs", "state.rs")),
                        TreeItem::new("src/lib.rs", "lib.rs"),
                        TreeItem::new("src/old.rs", "old.rs").disabled(true),
                    ]),
                    TreeItem::new("Cargo.toml", "Cargo.toml"),
                ])
            })
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(div().h(px(180.)).child(Tree::labels(&self.files)))
        }
    }

    crate::test::states!(Probe::new, (240., 196.), ["tree"]);

    /// The same files in rows the app draws, as GPUI Kit's tree takes them: each a [`ListItem`] of its label, the
    /// chosen file confirmed with a check and every folder with a count at its end, and a menu on a row.
    struct AppRows {
        files: Entity<TreeState>,
        ran: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    }

    impl AppRows {
        fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                files: files(cx),
                ran: std::rc::Rc::default(),
            }
        }
    }

    impl Render for AppRows {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let ran = self.ran.clone();
            div().size_full().p(px(8.)).bg(cx.theme().ground()).child(
                div().h(px(180.)).child(
                    tree(&self.files, |ix, entry, _, _, _| {
                        let folder = entry.is_folder();
                        let count = entry.item().children.len();
                        ListItem::new(ix)
                            .h(px(28.))
                            .py(px(0.))
                            .pl(px(8. + INDENT * entry.depth() as f32))
                            .check_icon(IconName::Check)
                            .confirmed(entry.item().id.as_ref() == "src/lib.rs")
                            .when(folder, |item| item.suffix(move |_, _| count.to_string()))
                            .child(entry.item().label.clone())
                    })
                    .context_menu(move |_, entry, menu, _, _| {
                        let (ran, id) = (ran.clone(), entry.item().id.to_string());
                        menu.item(
                            crate::menu::PopupMenuItem::new("Open")
                                .on_click(move |_, _, _| ran.borrow_mut().push(id.clone())),
                        )
                    }),
                ),
            )
        }
    }

    #[gpui::test]
    fn the_apps_rows_draw_and_take_a_menu(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::menu::init(cx);
        });
        let (probe, mut window) = crate::test::open(cx, AppRows::new);
        window.simulate_resize(gpui::size(px(240.), px(196.)));
        window.run_until_parked();
        insta::assert_snapshot!(
            "app_rows",
            format!(
                "{}\n{}",
                crate::test::a11y_tree(&mut window),
                crate::test::boxes(&mut window, &["tree"])
            )
        );
        // The second row, `list`, pressed with the right button, then its menu's item.
        let row = gpui::point(px(60.), px(8. + 28. + 14.));
        window.simulate_mouse_down(row, gpui::MouseButton::Right, gpui::Modifiers::none());
        window.simulate_mouse_up(row, gpui::MouseButton::Right, gpui::Modifiers::none());
        window.run_until_parked();
        // The menu's one item, at its top.
        let menu = window.debug_bounds("menu").expect("the row's menu is open");
        let open = menu.origin + gpui::point(px(24.), px(18.));
        let ran = probe.read_with(&window, |probe, _| probe.ran.clone());
        window.simulate_click(open, gpui::Modifiers::none());
        window.run_until_parked();
        assert_eq!(ran.borrow().as_slice(), ["src/list"]);
    }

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
    fn multiple_selection_reports_the_enabled_entries_in_display_order(cx: &mut TestAppContext) {
        use crate::component::{SelectionChange, SelectionEvents};
        use std::{cell::Cell, rc::Rc};

        let changes = Rc::new(Cell::new(0));
        let tree = cx.new(|cx| {
            TreeState::new(cx).multiple(true).items([
                TreeItem::new("a", "A"),
                TreeItem::new("b", "B").disabled(true),
                TreeItem::new("c", "C"),
            ])
        });
        let events: Entity<SelectionEvents> =
            tree.read_with(cx, |tree, _| tree.selection_events().clone());
        let count = changes.clone();
        let _subscription = cx.update(|cx| {
            cx.subscribe(&events, move |_, _: &SelectionChange, _| {
                count.set(count.get() + 1);
            })
        });
        tree.update(cx, |tree, cx| tree.set_selected_indices([2, 1, 0], cx));
        assert_eq!(
            tree.read_with(cx, |tree, _| tree.selected_indices()),
            [0, 2]
        );
        assert_eq!(changes.get(), 1);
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
