//! The examples of [`Settings`].

use saseon::IconName;
use saseon::setting::{
    NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection,
    Settings,
};
use saseon::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    SharedString, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["settings"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

/// What the settings change.
struct Prefs {
    compact: bool,
    font: SharedString,
    size: f64,
}

/// The settings' values, made the first time they are drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let prefs = cx.new(|_| Prefs {
        compact: true,
        font: "Sans".into(),
        size: 14.,
    });
    demo.held = Some(prefs.into_any());
}

fn appearance(prefs: &Entity<Prefs>) -> SettingGroup {
    let (read, write) = (prefs.clone(), prefs.clone());
    let (font, set_font) = (prefs.clone(), prefs.clone());
    SettingGroup::new().title("Appearance").items([
        SettingItem::new(
            "Compact rows",
            SettingField::switch(
                move |cx: &App| read.read(cx).compact,
                move |on: bool, cx: &mut App| write.update(cx, |prefs, _| prefs.compact = on),
            )
            .default_value(false),
        )
        .description("Draw lists closer together."),
        SettingItem::new(
            "Font",
            SettingField::dropdown(
                vec![
                    ("Sans".into(), "Sans".into()),
                    ("Serif".into(), "Serif".into()),
                ],
                move |cx: &App| font.read(cx).font.clone(),
                move |value: SharedString, cx: &mut App| {
                    set_font.update(cx, |prefs, _| prefs.font = value);
                },
            )
            .default_value("Sans"),
        ),
    ])
}

fn text(prefs: &Entity<Prefs>) -> SettingGroup {
    let (read, write) = (prefs.clone(), prefs.clone());
    SettingGroup::new().title("Text").item(SettingItem::new(
        "Font size",
        SettingField::number_input(
            NumberFieldOptions {
                min: 8.,
                max: 72.,
                ..NumberFieldOptions::default()
            },
            move |cx: &App| read.read(cx).size,
            move |size: f64, cx: &mut App| write.update(cx, |prefs, _| prefs.size = size),
        )
        .default_value(14.),
    ))
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(prefs) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<Prefs>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(700.))
        .h(px(220.))
        .child(
            Settings::new("settings")
                .sidebar_width(px(200.))
                .page(
                    SettingPage::new("General")
                        .icon(IconName::Settings)
                        .groups([appearance(&prefs), text(&prefs)]),
                )
                .section(
                    SettingSection::new("More").page(
                        SettingPage::new("About").icon(IconName::Info).group(
                            SettingGroup::new().item(SettingItem::render(|_, _, _| {
                                div().child("Made with saseon.")
                            })),
                        ),
                    ),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn tab_reaches_the_search(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Setting, "settings");
        window.update(saseon::Window::focus_next);
        window.run_until_parked();
        assert!(line(&mut window, "Search settings").contains("focused"));
    }
}
