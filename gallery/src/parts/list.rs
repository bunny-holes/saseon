//! The examples of [`List`].

use saseon::list::{List, ListDelegate, ListItem, ListState};
use saseon::{ActiveTheme as _, IndexPath, styled::ThemeStyled as _, text::Step, theme::Tone};
use saseon::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    Styled as _, Task, Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["list", "sections"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Down Up", "next_item"),
    ("Return", "choose_item"),
    ("Escape", "let_go"),
];

/// A release, by its minor and patch numbers.
type Release = (usize, usize);

/// Releases, newest first, in a section for each minor version when `sections`.
pub(super) struct Releases {
    sections: bool,
    shown: Vec<Vec<Release>>,
}

impl Releases {
    fn new(sections: bool) -> Self {
        let mut releases = Self {
            sections,
            shown: Vec::new(),
        };
        releases.narrow("");
        releases
    }

    fn narrow(&mut self, query: &str) {
        let all = (1..=30)
            .rev()
            .map(|minor| {
                (0..4)
                    .rev()
                    .map(|patch| (minor, patch))
                    .filter(|&(minor, patch)| format!("0.{minor}.{patch}").contains(query))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        self.shown = if self.sections {
            all
        } else {
            vec![all.concat()]
        };
    }
}

impl ListDelegate for Releases {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.narrow(query);
        Task::ready(())
    }

    fn sections_count(&self, _: &App) -> usize {
        self.shown.len()
    }

    fn items_count(&self, section: usize, _: &App) -> usize {
        self.shown.get(section).map_or(0, Vec::len)
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let (minor, patch) = *self.shown.get(ix.section)?.get(ix.row)?;
        let item = ListItem::new(format!("release-{minor}-{patch}"))
            .title(format!("Version 0.{minor}.{patch}"));
        Some(if patch == 0 {
            item.meta("New features")
        } else {
            item.meta("Fixes")
        })
    }

    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<impl IntoElement> {
        let &(minor, _) = self.shown.get(section)?.first()?;
        self.sections.then(|| {
            div()
                .px(px(12.))
                .pt(px(12.))
                .pb(px(4.))
                .step(Step::Label)
                .tone(Tone::Muted, cx.theme())
                .child(format!("0.{minor}"))
        })
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }
}

/// The list's state, made the first time it is drawn: it needs the window.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let sections = example == "sections";
    let state: Entity<ListState<Releases>> =
        cx.new(|cx| ListState::new(Releases::new(sections), window, cx).searchable(!sections));
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<ListState<Releases>>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(320.))
        .h(px(300.))
        .bg(cx.theme().panel())
        .child(
            List::new(&state)
                .accessibility_label("Releases")
                .search_placeholder("Find a version"),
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
    fn the_keys_find_and_choose_a_release(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::List, "list");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Find a version").contains("focused"));
        window.simulate_input("0.12");
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("up", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Version 0.12.3").contains("selected=true"));
        window.update(|window, cx| window.press("enter", cx));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!line(&mut window, "Version 0.12.3").contains("selected=true"));
    }
}
