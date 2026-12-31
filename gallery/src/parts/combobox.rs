//! The examples of [`Combobox`].

use saseon::IndexPath;
use saseon::combobox::{Combobox, ComboboxState};
use saseon::searchable_list::SearchableVec;
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["combobox"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Return Space Down", "open_list"),
    ("Return", "choose_or_let_go"),
    ("Escape", "close_list"),
];

const LABELS: [&str; 6] = ["Bug", "Design", "Docs", "Question", "Release", "Security"];

type Labels = ComboboxState<SearchableVec<&'static str>>;

/// The list, made the first time it is drawn: a combobox's state needs the window.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<Labels> = cx.new(|cx| {
        ComboboxState::new(
            SearchableVec::new(LABELS.to_vec()),
            vec![IndexPath::new(1)],
            window,
            cx,
        )
        .multiple(true)
        .searchable(true)
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<Labels>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(280.))
        .child(
            Combobox::new(&state)
                .id("labels")
                .placeholder("Labels")
                .cleanable(true),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_chooses_several(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Combobox, "combobox");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Labels").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.simulate_input("do");
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Labels").contains("value=\"Design, Docs\""));
    }
}
