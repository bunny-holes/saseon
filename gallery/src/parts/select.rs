//! The examples of [`Select`].

use saseon::IndexPath;
use saseon::searchable_list::SearchableVec;
use saseon::select::{Select, SelectState};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["select", "searchable"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Return Space Down", "open_list"),
    ("Down Up", "next_item"),
    ("Escape", "close_list"),
];

const COUNTRIES: [&str; 8] = [
    "Argentina",
    "Brazil",
    "Canada",
    "Denmark",
    "Egypt",
    "France",
    "Ghana",
    "Hungary",
];

type Countries = SelectState<SearchableVec<&'static str>>;

/// The list, made the first time it is drawn: a select's state needs the window.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let searchable = example == "searchable";
    let state: Entity<Countries> = cx.new(|cx| {
        SelectState::new(
            SearchableVec::new(COUNTRIES.to_vec()),
            Some(IndexPath::new(2)),
            window,
            cx,
        )
        .searchable(searchable)
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<Countries>().ok())
    else {
        return div().into_any_element();
    };
    let select = Select::new(&state).id("country").placeholder("A country");
    div()
        .w_full()
        .max_w(px(280.))
        .child(if example == "searchable" {
            select.search_placeholder("Find a country").cleanable(true)
        } else {
            select
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_keys_open_the_list_and_choose(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Select, "select");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "A country").ends_with("focused"));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "A country").contains("value=Denmark"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "A country").contains("expanded=true"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "A country").contains("expanded=false"));
    }
}
