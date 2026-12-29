use saseon::component::list::{ListDelegate, ListItem, ListState};
use saseon::component::{Disableable as _, IndexPath, SelectionKey};
use saseon::test::{a11y_tree, marks, open};
use saseon::{
    App, Context, Entity, Modifiers, SharedString, Task, TestAppContext, VisualTestContext, Window,
    px, size,
};

use super::{click, observe, select_all};

struct Items {
    keyed: bool,
    sections: [Vec<u64>; 3],
    lead: Option<IndexPath>,
    confirmed: Vec<u64>,
}

impl Items {
    fn id(&self, ix: IndexPath) -> u64 {
        self.sections[ix.section][ix.row]
    }
}

impl ListDelegate for Items {
    type Item = ListItem;

    fn sections_count(&self, _: &App) -> usize {
        self.sections.len()
    }
    fn items_count(&self, section: usize, _: &App) -> usize {
        self.sections[section].len()
    }
    fn item_key(&self, ix: IndexPath, _: &App) -> Option<SelectionKey> {
        self.keyed.then(|| self.id(ix).into())
    }
    fn is_item_disabled(&self, ix: IndexPath, _: &App) -> bool {
        self.id(ix) == 3
    }
    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        Some(format!("Item {}", self.id(ix)).into())
    }
    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let id = self.id(ix);
        Some(
            ListItem::new(format!("item-{id}"))
                .title(format!("Item {id}"))
                .disabled(self.is_item_disabled(ix, cx)),
        )
    }
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.lead = ix;
    }
    fn confirm(&mut self, _: bool, _: &mut Window, _: &mut Context<ListState<Self>>) {
        self.confirmed
            .push(self.id(self.lead.expect("a selected item")));
    }
    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.sections = match query {
            "even" => [vec![2], vec![], vec![4, 6]],
            "odd" => [vec![1], vec![], vec![3, 5]],
            "none" => Default::default(),
            _ => [vec![1, 2], vec![], vec![3, 4, 5, 6]],
        };
        Task::ready(())
    }
}

type State = Entity<ListState<Items>>;

fn list(cx: &mut TestAppContext, keyed: bool) -> (State, VisualTestContext) {
    let (state, window) = open(cx, |window, cx| {
        let delegate = Items {
            keyed,
            sections: [vec![1, 2], vec![], vec![3, 4, 5, 6]],
            lead: None,
            confirmed: vec![],
        };
        ListState::new(delegate, window, cx).multiple(true)
    });
    window.simulate_resize(size(px(232.), px(354.)));
    window.run_until_parked();
    (state, window)
}

fn selected(state: &State, window: &VisualTestContext) -> Vec<u64> {
    state.read_with(window, |s, cx| {
        s.selected_indices(cx)
            .into_iter()
            .map(|ix| s.delegate().id(ix))
            .collect()
    })
}

#[saseon::test]
fn clicks_ranges_confirmation_and_accessibility_agree(cx: &mut TestAppContext) {
    let (state, mut window) = list(cx, true);
    let secondary = window.update(|_, cx| Modifiers::secondary_key(cx));
    let events = state.read_with(&window, |s, _| s.selection_events().clone());
    let changes = observe(&mut window, &events);
    click(&mut window, "item-2", Modifiers::none(), 1);
    click(&mut window, "item-2", Modifiers::none(), 1);
    click(&mut window, "item-3", Modifiers::none(), 1);
    assert_eq!(changes.get(), 1);
    assert_eq!(selected(&state, &window), [2]);
    window.simulate_keystrokes("shift-down");
    assert_eq!(selected(&state, &window), [2, 4]);
    click(&mut window, "item-6", Modifiers::shift(), 1);
    assert_eq!(selected(&state, &window), [2, 4, 5, 6]);
    click(&mut window, "item-5", secondary, 1);
    assert_eq!(selected(&state, &window), [2, 4, 6]);
    window.simulate_keystrokes("enter");
    assert!(state.read_with(&window, |s, _| s.delegate().confirmed.is_empty()));
    let tree = a11y_tree(&mut window);
    let flags = marks();
    assert!(flags.contains("multiselectable"), "{flags}");
    for id in 1..=6 {
        let row = tree
            .lines()
            .find(|row| row.contains(&format!("ListItem \"Item {id}\"")))
            .expect("visible row");
        assert!(
            row.contains(&format!("selected={}", [2, 4, 6].contains(&id))),
            "{row}"
        );
    }
    click(&mut window, "item-4", secondary, 2);
    assert_eq!(selected(&state, &window), [4]);
    window.simulate_keystrokes("enter");
    assert_eq!(
        state.read_with(&window, |s, _| s.delegate().confirmed.clone()),
        [4, 4]
    );
    select_all(&mut window);
    let first = changes.get();
    select_all(&mut window);
    assert_eq!(changes.get(), first);
    assert_eq!(selected(&state, &window), [1, 2, 4, 5, 6]);
    window.simulate_keystrokes("escape");
    assert_eq!(selected(&state, &window), Vec::<u64>::new());
}

#[saseon::test]
fn search_keeps_identities_and_drops_positional_selection(cx: &mut TestAppContext) {
    for keyed in [true, false] {
        let (state, mut window) = list(cx, keyed);
        state.update_in(&mut window, |s, window, cx| {
            s.set_selected_indices(
                [
                    IndexPath::new(1),
                    IndexPath::new(0).section(2),
                    IndexPath::new(2).section(2),
                ],
                window,
                cx,
            );
        });
        assert_eq!(selected(&state, &window), [2, 5]);
        for (query, expected) in [
            ("even", vec![2]),
            ("odd", vec![5]),
            ("none", vec![]),
            ("", vec![2, 5]),
        ] {
            state.update_in(&mut window, |s, window, cx| s.set_query(query, window, cx));
            window.run_until_parked();
            assert_eq!(
                selected(&state, &window),
                if keyed { expected } else { vec![] }
            );
            assert_eq!(state.read_with(&window, |s, _| s.selected_index()), None);
        }
    }
}
