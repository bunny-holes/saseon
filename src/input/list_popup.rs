//! The list an input offers under it as the text is typed ([`super::Input::list`]): GPUI Kit's, an HTML
//! `<input list>`, in saseon's floating box.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Entity, EntityId, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, SharedString, Styled as _, Subscription, Window,
    deferred, div, px,
};

use super::{Enter, Escape, InputEvent, InputState, MoveDown, MoveUp};
use crate::list::{List, ListDelegate, ListEvent, ListState};
use crate::popover::{GAP, floating};
use crate::theme::unit;
use crate::theme::unit_in;
use crate::theme::{ActiveTheme as _, floats};

/// The tallest the list stands before it scrolls.
const MAX_HEIGHT: f32 = 240.;

/// A [`ListState`] with its delegate's type put away, so an input holds any.
pub(crate) trait InputList {
    fn id(&self) -> EntityId;
    fn watch(&self, menu: &mut Context<Menu>) -> Subscription;
    fn suggest(&self, query: &str, window: &mut Window, cx: &mut App);
    fn step(&self, down: bool, window: &mut Window, cx: &mut App);
    fn accept(&self, window: &mut Window, cx: &mut App) -> bool;
    fn height(&self, window: &mut Window, cx: &mut App) -> (Pixels, bool);
    fn element(&self) -> AnyElement;
}

impl<D: ListDelegate> InputList for Entity<ListState<D>> {
    fn id(&self) -> EntityId {
        self.entity_id()
    }

    fn watch(&self, menu: &mut Context<Menu>) -> Subscription {
        menu.subscribe(self, |menu, _, event: &ListEvent, cx| {
            if matches!(event, ListEvent::Confirm(_)) {
                menu.accepted(cx);
            }
        })
    }

    fn suggest(&self, query: &str, window: &mut Window, cx: &mut App) {
        self.update(cx, |list, cx| list.suggest(query, window, cx));
    }

    fn step(&self, down: bool, window: &mut Window, cx: &mut App) {
        self.update(cx, |list, cx| list.step(down, window, cx));
    }

    fn accept(&self, window: &mut Window, cx: &mut App) -> bool {
        self.update(cx, |list, cx| list.accept(window, cx))
    }

    fn height(&self, window: &mut Window, cx: &mut App) -> (Pixels, bool) {
        self.update(cx, |list, cx| list.rows_height(window, cx))
    }

    fn element(&self) -> AnyElement {
        List::new(self).into_any_element()
    }
}

/// What an input's list keeps between frames.
pub(crate) struct Menu {
    input: Entity<InputState>,
    list: Rc<dyn InputList>,
    /// Whether the list is offered: since a change of the text, until it is chosen from or put away.
    open: bool,
    /// The text as last seen, so a change that leaves it as it was starts nothing.
    text: SharedString,
    /// The search the last change asked for, started once the change's effects are done, so a chosen row that writes
    /// the text starts none.
    pending: Option<SharedString>,
    /// Set from a row being chosen until its effects are done: a change then is the chosen row being written.
    accepting: bool,
    _input: Subscription,
    _list: Subscription,
}

impl Menu {
    fn new(
        input: Entity<InputState>,
        list: Rc<dyn InputList>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = input.read(cx).value();
        let watch_input = cx.subscribe_in(&input, window, Self::on_input);
        let watch_list = list.watch(cx);
        Self {
            input,
            list,
            open: false,
            text,
            pending: None,
            accepting: false,
            _input: watch_input,
            _list: watch_list,
        }
    }

    fn on_input(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let text = input.read(cx).value();
        if text == self.text {
            return;
        }
        self.text = text.clone();
        if self.accepting || !input.focus_handle(cx).is_focused(window) {
            return;
        }
        self.pending = Some(text);
        let menu = cx.entity();
        window.defer(cx, move |window, cx| {
            menu.update(cx, |menu, cx| {
                if let Some(query) = menu.pending.take() {
                    menu.list.suggest(&query, window, cx);
                    menu.open = true;
                    cx.notify();
                }
            });
        });
    }

    /// A row was chosen, by a key or the pointer: put the list away, and let the text it writes start no search.
    fn accepted(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.open = false;
        self.accepting = true;
        let menu = cx.entity();
        cx.defer(move |cx| {
            menu.update(cx, |menu, cx| {
                menu.accepting = false;
                menu.text = menu.input.read(cx).value();
            });
        });
        cx.notify();
    }
}

/// One input's list for one frame.
pub(crate) struct ListPopup {
    menu: Entity<Menu>,
    list: Rc<dyn InputList>,
    shown: bool,
    height: Pixels,
}

impl ListPopup {
    /// The list `list` offers under `input`; none for an input that can't be written in, and none shown while the
    /// input has not the focus.
    pub(crate) fn new(
        input: &Entity<InputState>,
        list: Rc<dyn InputList>,
        editable: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Self> {
        if !editable {
            return None;
        }
        let key =
            gpui::ElementId::Name(format!("input-list-{}-{}", input.entity_id(), list.id()).into());
        let menu = window.use_keyed_state(key, cx, {
            let (input, list) = (input.clone(), Rc::clone(&list));
            move |window, cx| Menu::new(input, list, window, cx)
        });
        let focused = input.focus_handle(cx).is_focused(window);
        let open = menu.read(cx).open;
        let (height, loading) = if open && focused {
            let (height, loading) = list.height(window, cx);
            (height.min(unit_in(window, MAX_HEIGHT)), loading)
        } else {
            (px(0.), false)
        };
        let shown = open && focused && (height > px(0.) || loading);
        Some(Self {
            menu,
            list,
            shown,
            height,
        })
    }

    /// Adds the keys and, while it shows, the list to the input's frame. The keys are taken before the input's own
    /// only while they have something to do: otherwise Up and Down move the caret and Return and Escape reach the
    /// input as before.
    pub(crate) fn attach<E>(self, frame: E, cx: &App) -> E
    where
        E: gpui::InteractiveElement + gpui::ParentElement + gpui::Styled,
    {
        let Self {
            menu,
            list,
            shown,
            height,
        } = self;
        let frame = frame
            .capture_action({
                let (menu, list) = (menu.clone(), Rc::clone(&list));
                move |_: &MoveDown, window, cx| {
                    if shown {
                        list.step(true, window, cx);
                    } else {
                        let query = menu.read(cx).input.read(cx).value();
                        list.suggest(&query, window, cx);
                        menu.update(cx, |menu, cx| {
                            menu.open = true;
                            cx.notify();
                        });
                    }
                    cx.stop_propagation();
                }
            })
            .capture_action({
                let list = Rc::clone(&list);
                move |_: &MoveUp, window, cx| {
                    if shown {
                        list.step(false, window, cx);
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action({
                let list = Rc::clone(&list);
                move |_: &Enter, window, cx| {
                    if shown && list.accept(window, cx) {
                        cx.stop_propagation();
                    }
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                if shown {
                    menu.update(cx, |menu, cx| {
                        menu.open = false;
                        cx.notify();
                    });
                    cx.stop_propagation();
                }
            });
        if !shown {
            return frame;
        }
        let theme = cx.theme().floating();
        // Deferred, so it is drawn over what comes after the input; as wide as the input, under it.
        frame.child(
            deferred(
                div()
                    .debug_selector(|| "input-list".to_owned())
                    .absolute()
                    .top_full()
                    .left_0()
                    .right_0()
                    .pt(unit(GAP))
                    .occlude()
                    .child(floats(
                        floating(&theme, cx).child(div().h(height).child(list.element())),
                    )),
            )
            .with_priority(1),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Render, TestAppContext, VisualTestContext, Window};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::IndexPath;
    use crate::input::Input;
    use crate::list::ListItem;
    use crate::theme::{Scheme, Theme, ThemeMode};

    const HOSTS: [&str; 4] = ["alpha.local", "beta.local", "gamma.local", "alpine.local"];

    /// The hosts that hold the text, the chosen one written in the input.
    struct Hosts {
        input: Entity<InputState>,
        shown: Vec<&'static str>,
        selected: Option<IndexPath>,
    }

    impl ListDelegate for Hosts {
        type Item = ListItem;

        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> gpui::Task<()> {
            self.shown = if query.is_empty() {
                Vec::new()
            } else {
                HOSTS
                    .into_iter()
                    .filter(|host| host.contains(query))
                    .collect()
            };
            gpui::Task::ready(())
        }

        fn items_count(&self, _: usize, _: &App) -> usize {
            self.shown.len()
        }

        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) -> Option<ListItem> {
            let host = self.shown.get(ix.row)?;
            Some(ListItem::new(("host", ix.row)).title(*host))
        }

        fn set_selected_index(
            &mut self,
            ix: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<ListState<Self>>,
        ) {
            self.selected = ix;
        }

        fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
            if let Some(host) = self.selected.and_then(|ix| self.shown.get(ix.row)) {
                let host = (*host).to_owned();
                self.input
                    .update(cx, |input, cx| input.set_value(host, window, cx));
            }
        }
    }

    struct Probe {
        input: Entity<InputState>,
        hosts: Entity<ListState<Hosts>>,
        entered: usize,
        _enter: Subscription,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder("Host"));
            let hosts = cx.new(|cx| {
                ListState::new(
                    Hosts {
                        input: input.clone(),
                        shown: Vec::new(),
                        selected: None,
                    },
                    window,
                    cx,
                )
            });
            let enter = cx.subscribe(&input, |probe, _, event: &InputEvent, _| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    probe.entered += 1;
                }
            });
            Self {
                input,
                hosts,
                entered: 0,
                _enter: enter,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                div()
                    .w(px(240.))
                    .child(Input::new(&self.input).list(&self.hosts)),
            )
        }
    }

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::init(cx);
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(320.), px(320.)));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        (probe, window)
    }

    fn value(probe: &Entity<Probe>, window: &VisualTestContext) -> String {
        probe.read_with(window, |probe, cx| probe.input.read(cx).value().to_string())
    }

    fn shows(window: &mut VisualTestContext) -> bool {
        window.debug_bounds("input-list").is_some()
    }

    #[gpui::test]
    fn typing_offers_the_rows_and_down_and_return_choose_one(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        assert!(!shows(&mut window), "nothing typed, nothing offered");
        window.simulate_input("alp");
        window.run_until_parked();
        assert!(shows(&mut window), "the rows that hold the text show");
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(value(&probe, &window), "alpine.local");
        assert!(!shows(&mut window), "choosing puts the list away");
        assert_eq!(probe.read_with(&window, |probe, _| probe.entered), 0);
    }

    #[gpui::test]
    fn return_with_no_row_selected_sends_the_typed_text(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.simulate_input("beta");
        window.run_until_parked();
        assert!(shows(&mut window));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.entered), 1);
        assert_eq!(value(&probe, &window), "beta");
    }

    #[gpui::test]
    fn escape_puts_it_away_and_down_brings_it_back(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.simulate_input("a");
        window.run_until_parked();
        assert!(shows(&mut window));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!shows(&mut window));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(shows(&mut window));
    }

    #[gpui::test]
    fn the_list_stands_under_the_input_as_wide_as_it(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.simulate_input("alp");
        window.run_until_parked();
        let list = window.debug_bounds("input-list").expect("shown");
        // Inside the input's 1px line.
        assert_eq!(list.origin.x, px(9.));
        assert_eq!(list.size.width, px(238.));
        assert!(list.origin.y >= px(43.), "under the input: {list:?}");
        let tree = crate::test::a11y_tree(&mut window);
        assert!(
            tree.contains("alpha.local") && tree.contains("alpine.local"),
            "{tree}"
        );
        assert!(!tree.contains("beta.local"), "{tree}");
    }
}
