use gpui::{
    App, AppContext as _, Context, Entity, Global, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, TestAppContext, Window, div, px,
};

use super::*;
use crate::Disableable as _;
use crate::button::Button;
use crate::test::TestWindowExt as _;
use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode};

/// The app's settings the fields read and write.
#[derive(Clone)]
struct Prefs {
    compact: bool,
    confirm: bool,
    font: SharedString,
    size: f64,
    path: SharedString,
    density: SharedString,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            compact: false,
            confirm: true,
            font: "Sans".into(),
            size: 14.,
            path: "/usr/local/bin".into(),
            density: "Comfortable".into(),
        }
    }
}

impl Global for Prefs {}

fn prefs(cx: &App) -> &Prefs {
    cx.global::<Prefs>()
}

fn pages() -> Vec<SettingPage> {
    let defaults = Prefs::default();
    vec![
        SettingPage::new("General")
            .icon(crate::icon::IconName::Settings)
            .description("How the app looks and behaves.")
            .groups([
                SettingGroup::new().title("Appearance").items([
                    SettingItem::new(
                        "Compact rows",
                        SettingField::switch(
                            |cx: &App| prefs(cx).compact,
                            |on: bool, cx: &mut App| {
                                cx.global_mut::<Prefs>().compact = on;
                            },
                        )
                        .default_value(defaults.compact),
                    )
                    .description("Draw lists closer together."),
                    SettingItem::new(
                        "Font",
                        SettingField::dropdown(
                            vec![
                                ("Sans".into(), "Sans".into()),
                                ("Serif".into(), "Serif".into()),
                            ],
                            |cx: &App| prefs(cx).font.clone(),
                            |font: SharedString, cx: &mut App| cx.global_mut::<Prefs>().font = font,
                        )
                        .default_value(defaults.font.clone()),
                    )
                    .id("font"),
                ]),
                SettingGroup::new()
                    .title("Text")
                    .footer(|_, _| "Text settings apply to every window.")
                    .items([
                        SettingItem::new(
                            "Font size",
                            SettingField::number_input(
                                NumberFieldOptions {
                                    min: 8.,
                                    max: 72.,
                                    ..NumberFieldOptions::default()
                                },
                                |cx: &App| prefs(cx).size,
                                |size: f64, cx: &mut App| cx.global_mut::<Prefs>().size = size,
                            )
                            .default_value(defaults.size),
                        ),
                        SettingItem::new(
                            "Confirm before closing",
                            SettingField::checkbox(
                                |cx: &App| prefs(cx).confirm,
                                |on: bool, cx: &mut App| {
                                    cx.global_mut::<Prefs>().confirm = on;
                                },
                            ),
                        )
                        .disabled(true),
                    ]),
            ]),
        SettingPage::new("Advanced").group(
            SettingGroup::new().title("Tools").items([
                SettingItem::new(
                    "Tool path",
                    SettingField::input(
                        |cx: &App| prefs(cx).path.clone(),
                        |path: SharedString, cx: &mut App| cx.global_mut::<Prefs>().path = path,
                    ),
                )
                .layout(gpui::Axis::Vertical)
                .description("Where the command line tools are.")
                .keywords(["cli"])
                .id("tool-path"),
                SettingItem::new(
                    "Density",
                    SettingField::render(
                        |options: &RenderOptions, _: &mut Window, cx: &mut App| {
                            Button::new("density")
                                .label(prefs(cx).density.clone())
                                .disabled(options.is_disabled())
                        },
                    )
                    .on_reset(
                        |cx: &App| prefs(cx).density != Prefs::default().density,
                        |_, cx: &mut App| {
                            cx.global_mut::<Prefs>().density = Prefs::default().density;
                        },
                    ),
                ),
                SettingItem::render(|_, _, _| div().child("Made with saseon.")).keywords(["about"]),
            ]),
        ),
    ]
}

/// Settings on their first page, one setting changed from its default, so its page can be reset.
struct Probe {
    state: Entity<SettingsState>,
}

impl Probe {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.set_global(Prefs {
            compact: true,
            ..Prefs::default()
        });
        Self {
            state: cx.new(|cx| SettingsState::new(window, cx)),
        }
    }
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut pages = pages().into_iter();
        div()
            .size_full()
            .bg(cx.theme().ground())
            .text_color(cx.theme().ink())
            .child(
                div()
                    .debug_selector(|| "settings".into())
                    .size_full()
                    .child(
                        Settings::new("settings")
                            .state(&self.state)
                            .page(pages.next().expect("two pages"))
                            .section(SettingSection::new("More").pages(pages)),
                    ),
            )
    }
}

crate::test::states!(Probe::new, (880., 640.), ["settings"]);

fn open(cx: &mut TestAppContext) -> (Entity<Probe>, gpui::VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
    let (probe, window) = crate::test::open(cx, Probe::new);
    window.simulate_resize(gpui::size(px(880.), px(640.)));
    window.run_until_parked();
    (probe, window)
}

#[gpui::test]
fn toggling_the_only_changed_setting_keeps_it_in_place(cx: &mut TestAppContext) {
    let (_probe, mut window) = open(cx);
    let toggle = window
        .debug_bounds("toggle")
        .expect("Compact rows is visible");
    assert!(window.debug_bounds("reset").is_some());
    for changed in [false, true] {
        window.simulate_click(toggle.center(), gpui::Modifiers::none());
        window.run_until_parked();
        assert_eq!(window.debug_bounds("reset").is_some(), changed);
        assert_eq!(window.debug_bounds("toggle"), Some(toggle));
    }
}

#[gpui::test]
fn a_search_leaves_the_pages_that_hold_it(cx: &mut TestAppContext) {
    let (probe, mut window) = open(cx);
    let state = probe.read_with(&window, |probe, _| probe.state.clone());
    window.update(|window, cx| state.update(cx, |state, cx| state.set_query("cli", window, cx)));
    window.run_until_parked();
    let (selected, query) = state.read_with(&window, |state, cx| {
        (state.selected_index(), state.query(cx))
    });
    assert_eq!(selected.page_ix, 1, "General holds no setting of the cli");
    assert_eq!(query.as_ref(), "cli");
    assert!(window.debug_bounds("settings-no-results").is_none());

    window.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.set_query("nothing like it", window, cx);
        });
    });
    window.run_until_parked();
    assert!(window.debug_bounds("settings-no-results").is_some());
}

#[gpui::test]
fn a_reveal_opens_the_page_and_empties_a_search_that_hides_it(cx: &mut TestAppContext) {
    let (probe, mut window) = open(cx);
    let state = probe.read_with(&window, |probe, _| probe.state.clone());
    window
        .update(|window, cx| state.update(cx, |state, cx| state.set_query("compact", window, cx)));
    window.run_until_parked();
    state.update(&mut window, |state, cx| state.reveal_item("tool-path", cx));
    window.run_until_parked();
    let (selected, query) = state.read_with(&window, |state, cx| {
        (state.selected_index(), state.query(cx))
    });
    assert_eq!(
        selected,
        SelectIndex {
            page_ix: 1,
            group_ix: Some(0)
        }
    );
    assert!(query.is_empty());

    // An id no setting has is let go.
    state.update(&mut window, |state, cx| state.reveal_item("missing", cx));
    window.run_until_parked();
    assert_eq!(
        state
            .read_with(&window, |state, _| state.selected_index())
            .page_ix,
        1
    );
}

#[gpui::test]
fn a_field_resets_to_its_default(cx: &mut TestAppContext) {
    let (_, mut window) = open(cx);
    let field = SettingField::switch(
        |cx: &App| prefs(cx).compact,
        |on: bool, cx: &mut App| {
            cx.global_mut::<Prefs>().compact = on;
        },
    )
    .default_value(false);
    let plain = SettingField::switch(|_: &App| true, |_: bool, _: &mut App| {});
    window.update(|window, cx| {
        assert!(field.is_resettable(cx), "the probe turned it on");
        assert!(
            !plain.is_resettable(cx),
            "a field without a default cannot be reset"
        );
        field.reset(window, cx);
        assert!(!prefs(cx).compact);
        assert!(!field.is_resettable(cx));
    });
}

/// The page glides to the group that was gone to, and the sidebar keeps its mark on it while the page passes another and
/// when the end of the page stops it short. The wheel moves the mark again.
#[gpui::test]
fn the_sidebar_marks_the_group_the_page_goes_to(cx: &mut TestAppContext) {
    // How high the window is, and how far that lets the page go to its last group: to the top of it, or not.
    for (height, far) in [(200., 154.), (300., 101.)] {
        let (probe, mut window) = open(cx);
        window.simulate_resize(gpui::size(px(880.), px(height)));
        window.run_until_parked();
        let state = probe.read_with(&window, |probe, _| probe.state.clone());
        let marked = |window: &gpui::VisualTestContext| {
            state.read_with(window, |state, _| state.selected_index().group_ix)
        };
        // A button of the last group, which moves with the page.
        let button = |window: &mut gpui::VisualTestContext| {
            window.update(|window, _| window.find("decrement").bounds().center())
        };
        let start = button(&mut window);
        let last = SelectIndex {
            page_ix: 0,
            group_ix: Some(1),
        };
        state.update(&mut window, |state, cx| state.set_selected_index(last, cx));
        window.run_until_parked();
        assert_eq!(button(&mut window), start, "it does not jump");
        let mut asked = 1;
        while asked > 0 {
            window
                .executor()
                .advance_clock(std::time::Duration::from_millis(10));
            asked = window.update(Window::simulate_next_frame);
            window.run_until_parked();
            assert_eq!(marked(&window), last.group_ix);
        }
        let there = button(&mut window);
        assert_eq!(start.y - there.y, px(far));
        window.update(|window, _| window.refresh());
        window.run_until_parked();
        assert_eq!(marked(&window), last.group_ix, "and drawn again at rest");

        window.simulate_event(gpui::ScrollEvent {
            position: gpui::point(there.x, px(height - 20.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(far))),
            ..Default::default()
        });
        window.run_until_parked();
        assert_eq!(marked(&window), Some(0));
    }
}
