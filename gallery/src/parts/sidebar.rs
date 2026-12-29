//! The examples of [`Sidebar`].

use saseon::sidebar::{
    Sidebar, SidebarFooter, SidebarGroup, SidebarMenu, SidebarMenuItem, SidebarToggleButton,
};
use saseon::{ActiveTheme as _, Icon, IconName, Sizable as _};
use saseon::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["sidebar", "guide", "no-guide", "collapsed"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_row"),
    ("Down Up", "next_row"),
    ("Right Left", "open_submenu"),
    ("Return Space", "go_to_row"),
];

/// What the page holds: whether the sidebar is folded, and the place it shows.
pub(super) struct Places {
    folded: bool,
    at: SharedString,
}

/// The places, made the first time they are drawn.
pub(super) fn prepare(example: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_none() {
        let folded = example == "collapsed";
        demo.held = Some(
            cx.new(|_| Places {
                folded,
                at: "Inbox".into(),
            })
            .into_any(),
        );
    }
}

/// A row that, pressed, shows its place.
fn row(
    label: &'static str,
    icon: Option<IconName>,
    places: &Entity<Places>,
    page: &Entity<Demo>,
    cx: &App,
) -> SidebarMenuItem {
    let (places, page) = (places.clone(), page.clone());
    let item = SidebarMenuItem::new(label)
        .active(places.read(cx).at == label)
        .on_click(move |_, _, cx| {
            places.update(cx, |places, _| places.at = label.into());
            page.update(cx, |_, cx| cx.notify());
        });
    match icon {
        Some(icon) => item.icon(icon),
        None => item,
    }
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(places) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<Places>().ok())
    else {
        return div().into_any_element();
    };
    let page = cx.entity();
    let folders = row("Folders", Some(IconName::Folder), &places, &page, cx)
        .default_open(true)
        .click_to_toggle(true)
        .submenu_guide(example != "no-guide")
        .children([
            row("Work", None, &places, &page, cx),
            row("Trips", None, &places, &page, cx),
        ]);
    if matches!(example, "guide" | "no-guide") {
        return div()
            .h(px(128.))
            .flex()
            .child(Sidebar::new("places").child(SidebarMenu::new().child(folders)))
            .into_any_element();
    }
    let folded = places.read(cx).folded;
    let toggle = SidebarToggleButton::new().collapsed(folded).on_click({
        let (places, page) = (places.clone(), page.clone());
        move |_, _, cx| {
            places.update(cx, |places, _| places.folded = !places.folded);
            page.update(cx, |_, cx| cx.notify());
        }
    });
    let count = |cx: &App| {
        div()
            .text_color(cx.theme().muted())
            .child("12")
            .into_any_element()
    };
    let sidebar = Sidebar::new("places")
        .collapsed(folded)
        .header(toggle)
        .child(
            SidebarGroup::new("Mail").child(
                SidebarMenu::new()
                    .child(
                        row("Inbox", Some(IconName::Inbox), &places, &page, cx)
                            .suffix(move |_, cx| count(cx)),
                    )
                    .child(row("Starred", Some(IconName::Star), &places, &page, cx))
                    .child(folders),
            ),
        )
        .child(
            SidebarGroup::new("Account").child(SidebarMenu::new().child(row(
                "Settings",
                Some(IconName::Settings),
                &places,
                &page,
                cx,
            ))),
        )
        .footer(
            SidebarFooter::new()
                .child(
                    Icon::new(IconName::User)
                        .id("ann")
                        .accessibility_label("Signed in")
                        .small(),
                )
                .when(!folded, |footer| footer.child("Ann")),
        );
    div().h(px(220.)).flex().child(sidebar).into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    fn focused(window: &mut saseon::VisualTestContext) -> String {
        saseon::test::a11y_tree(window)
            .lines()
            .find(|line| line.ends_with("focused"))
            .unwrap_or_default()
            .to_owned()
    }

    #[saseon::test]
    fn the_keys_go_along_the_rows_and_open_one(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Sidebar, "sidebar");
        // The toggle button, then the first row.
        for _ in 0..2 {
            window.update(|window, cx| window.press("tab", cx));
        }
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("up", cx));
        window.update(|window, cx| window.press("down", cx));
        window.run_until_parked();
        assert!(focused(&mut window).contains("Starred"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Starred").contains("selected=true"));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Folders").contains("expanded=false"));
        window.update(|window, cx| window.press("right", cx));
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Work").contains("selected=true"));
    }

    #[saseon::test]
    fn the_toggle_folds_it_to_its_icons(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Sidebar, "sidebar");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Toggle sidebar").contains("expanded=false"));
        assert!(
            !saseon::test::a11y_tree(&mut window).contains("\"Work\""),
            "folded, the submenu goes"
        );
    }
}
