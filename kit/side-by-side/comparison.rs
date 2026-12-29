//! Shared window, navigation and page state for both desktop apps.
#[path = "actions.rs"]
mod actions;
#[path = "buttons.rs"]
mod buttons;
#[path = "choices.rs"]
mod choices;
#[path = "containers.rs"]
mod containers;
#[path = "content.rs"]
mod content;
#[path = "data.rs"]
mod data;
#[path = "extensions.rs"]
mod extensions;
#[path = "feedback.rs"]
mod feedback;
#[path = "fields.rs"]
mod fields;
#[path = "layout.rs"]
mod layout;
#[path = "overlays.rs"]
mod overlays;
#[path = "panels.rs"]
mod panels;
#[path = "pickers.rs"]
mod pickers;
#[path = "samples.rs"]
mod samples;
#[cfg(test)]
use crate::ui::base;
use samples::Grid;

use crate::ui::{
    self, AppContext as _, Bounds, Context, Div, IntoElement, Render, TaskExt as _, Window,
    WindowBounds,
    assets::IconName as Symbol,
    component::{ThemeMode, TitleBar},
    px, size,
};

use crate::palette::{Scheme, ThemeMode as PaletteMode, Token};
pub(super) use ui::base::Side;

/// A colour scheme and its accent swatch. None is Kit's unmodified theme.
pub(super) type Preset = (Option<&'static Scheme>, ui::Hsla);

pub(super) fn scheme_presets(dark: bool) -> Vec<Preset> {
    let mode = if dark {
        PaletteMode::Dark
    } else {
        PaletteMode::Light
    };
    Scheme::ALL
        .into_iter()
        .map(|scheme| (Some(scheme), scheme.token(Token::Accent, mode).to_hsla()))
        .collect()
}

pub(super) fn run(side: Side) {
    ui::application()
        .with_assets(ui::assets::AllAssets)
        .run(move |cx| {
            ui::init(cx);
            follow_launcher(cx);
            let appearance = match std::env::args().nth(1).as_deref() {
                Some("light") => Some(ThemeMode::Light),
                Some("dark") => Some(ThemeMode::Dark),
                _ => None,
            };
            let selected = std::env::var("SASEON_COMPARISON_PAGE")
                .ok()
                .and_then(|name| {
                    PAGES.iter().position(|page| {
                        page.slug == name || page.label.eq_ignore_ascii_case(&name)
                    })
                })
                .unwrap_or_default();
            // Centre the pair as a unit, even when the display is smaller than requested.
            let mut bounds = Bounds::centered(None, size(px(1500.), px(900.)), cx);
            bounds.size.width = (bounds.size.width - px(12.)) / 2.;
            if matches!(side, Side::Right) {
                bounds.origin.x += bounds.size.width + px(12.);
            }
            let mut options = TitleBar::window_options();
            options.window_min_size = Some(size(px(390.), px(300.)));
            options.window_bounds = Some(WindowBounds::Windowed(bounds));
            if let Some(titlebar) = &mut options.titlebar {
                titlebar.title = Some(PAGES[selected].title().into());
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            ui::open_window(options, cx, move |window, cx| {
                cx.new(|cx| Comparison::new(selected, appearance, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

// The launcher holds the write end open for this window's lifetime. A pipe
// also closes on a crash, so an orphan cannot outlive the next launch.
fn follow_launcher(cx: &mut ui::App) {
    use std::io::Read as _;
    if std::env::var_os("SASEON_COMPARISON_PARENT").is_none() {
        return;
    }
    let (closed, receiver) = async_channel::bounded::<()>(1);
    std::thread::spawn(move || {
        let _ = std::io::stdin().read_exact(&mut [0]);
        drop(closed);
    });
    cx.spawn(async move |cx| {
        let _ = receiver.recv().await;
        cx.update(|cx| cx.quit());
    })
    .detach();
}

type RenderPage =
    fn(&str, &mut Comparison, &mut Window, &mut Context<Comparison>, Grid) -> (String, Div);

#[derive(Clone, Copy)]
pub(super) struct Page {
    pub(super) label: &'static str,
    pub(super) slug: &'static str,
    group: &'static str,
    icon: Symbol,
    render: RenderPage,
}

impl Page {
    fn title(&self) -> String {
        format!("{} · {}", crate::NAME, self.label)
    }
}

mod controls {
    use super::{Comparison, Context, Div, Grid, Window, buttons, choices};

    pub(super) fn render(
        slug: &str,
        view: &mut Comparison,
        _: &mut Window,
        cx: &mut Context<Comparison>,
        grid: Grid,
    ) -> (String, Div) {
        match slug {
            "button" => buttons::render(view, cx, grid),
            "checkbox" => choices::checkboxes(view, cx, grid),
            "radio" => choices::radios(view, cx, grid),
            "switch" => choices::switches(view, cx, grid),
            _ => unreachable!("unknown control"),
        }
    }
}

macro_rules! catalog {
    ($($category:ident $group:literal { $(($slug:literal, $label:literal, $icon:ident, $module:ident),)+ })+) => {
        pub(super) const PAGES: &[Page] = &[$($(Page {
            slug: $slug,
            label: $label,
            group: $group,
            icon: Symbol::$icon,
            render: $module::render,
        },)+)+];

        #[cfg(test)]
        mod catalog_pages {
            $(
                #[test]
                fn $category() {
                    super::check_category($group);
                }
            )+
        }

        #[cfg(test)]
        mod click_pages {
            $(
                #[test]
                fn $category() {
                    super::click_category($group);
                }
            )+
        }
    };
}

include!("catalog.rs");

/// The catalogue is kept in group order, so an index path from a filtered
/// command palette still points to the same page.
fn groups() -> impl Iterator<Item = &'static [Page]> {
    PAGES.chunk_by(|a, b| a.group == b.group)
}

fn section(index: usize) -> impl Iterator<Item = (usize, &'static Page)> {
    let group = PAGES[index].group;
    PAGES
        .iter()
        .enumerate()
        .filter(move |(_, page)| page.group == group)
}

pub(super) struct Comparison {
    focus: ui::FocusHandle,
    finder: Option<ui::Entity<ui::component::command::CommandState>>,
    selected: usize,
    // None follows the system even when its current colour matches a manual choice.
    pub(super) appearance: Option<ThemeMode>,
    scheme: Option<&'static Scheme>,
    buttons: buttons::Buttons,
    choices: choices::Choices,
    actions: actions::State,
    fields: fields::State,
    pickers: pickers::State,
    overlays: overlays::State,
    feedback: feedback::State,
    containers: containers::State,
    data: data::State,
    content: content::State,
    panels: panels::State,
    extensions: extensions::State,
    layout: layout::Layout,
    closed: std::collections::BTreeSet<(usize, &'static str)>,
}

impl Comparison {
    pub(super) fn new(
        selected: usize,
        appearance: Option<ThemeMode>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::init_theme(appearance, window, cx);
        // Read the current preset when the OS changes. Capturing the initial
        // scheme here would undo a selection made later in the Colors menu.
        cx.observe_window_appearance(window, |view, window, cx| {
            if view.appearance.is_none() {
                crate::change_theme(None, window, cx);
            }
        })
        .detach();
        Self {
            selected,
            appearance,
            scheme: crate::INITIAL_SCHEME,
            focus: cx.focus_handle(),
            finder: None,
            buttons: Default::default(),
            choices: Default::default(),
            actions: Default::default(),
            fields: Default::default(),
            pickers: Default::default(),
            overlays: Default::default(),
            feedback: Default::default(),
            containers: Default::default(),
            data: Default::default(),
            content: Default::default(),
            panels: Default::default(),
            extensions: Default::default(),
            layout: Default::default(),
            closed: Default::default(),
        }
    }

    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.finder.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        }
        if self.selected != index {
            self.selected = index;
            window.set_window_title(&PAGES[index].title());
            cx.notify();
        }
    }
}

impl Render for Comparison {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Kit leaves focus unchanged on pointer clicks. Keep window shortcuts
        // available on launch and when dismissing a menu with no prior focus.
        if window.focused(cx).is_none() {
            self.focus.focus(window, cx);
        }
        let grid = Grid::new(self.layout.page_width(window.viewport_size().width));
        let page = &PAGES[self.selected];
        let (status, content) = if let Some(state) = &self.finder {
            (
                format!("{} components", PAGES.len()),
                layout::finder(state, self, window.viewport_size().height, cx),
            )
        } else {
            (page.render)(page.slug, self, window, cx, grid)
        };
        layout::window(self, status, content, window.viewport_size().width, cx)
    }
}

#[cfg(test)]
fn test_window(
    appearance: Option<ThemeMode>,
) -> (
    ui::TestAppContext,
    ui::Entity<Comparison>,
    ui::VisualTestContext,
) {
    let mut app = ui::TestAppContext::single();
    app.update(ui::init);
    let mut view = None;
    let root = app.add_window(|window, cx| {
        let comparison = cx.new(|cx| Comparison::new(0, appearance, window, cx));
        view = Some(comparison.clone());
        base::Root::new(comparison, window, cx)
    });
    let mut window = ui::VisualTestContext::from_window(root.into(), &app);
    window.update(|window, _| window.activate_window());
    window.simulate_resize(size(px(744.), px(900.)));
    window.run_until_parked();
    (app, view.unwrap(), window)
}

#[cfg(test)]
fn check_category(group: &str) {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    window.update(|_, cx| cx.set_reduce_motion(true));
    for (index, page) in PAGES
        .iter()
        .enumerate()
        .filter(|(_, page)| page.group == group)
    {
        window.update(|window, cx| view.update(cx, |view, cx| view.select(index, window, cx)));
        for width in [744., 390.] {
            window.simulate_resize(size(px(width), px(900.)));
            window.run_until_parked();
            settle(&mut window);
            let body = window.debug_bounds("page-body").expect("page layout");
            let examples = window
                .debug_bounds("examples")
                .unwrap_or_else(|| panic!("missing example page for {}", page.slug));
            assert!(
                examples.size.height >= px(46.),
                "empty {} at {width}: {examples:?}",
                page.slug
            );
            assert!(
                examples.left() >= body.left() && examples.right() <= body.right() + px(1.),
                "{} overflows at {width}: {examples:?} in {body:?}",
                page.slug
            );
            let toolbar = window.debug_bounds("pages").expect("toolbar");
            let groups = window.debug_bounds("groups").expect("category picker");
            let mut edge = toolbar.left();
            for (_, tool) in section(index) {
                let at = window.debug_bounds(tool.label).expect("component icon");
                assert!(
                    at.left() >= edge && at.right() <= groups.left(),
                    "{} at {width}: {at:?}, {groups:?}",
                    tool.label
                );
                edge = at.right();
            }
            assert!(groups.right() <= toolbar.right());
            if width == 744. && index >= 4 {
                crate::check_example(index, &mut window);
            }
        }
    }
    app.quit();
}

/// Uses every enabled control on each page of `group` once, in a window tall
/// enough to show the whole page, and closes whatever opens with Escape. A
/// control that panics in either library fails here. Section headers are left
/// open so the controls below them stay reachable.
#[cfg(test)]
fn click_category(group: &str) {
    use ui::{ElementId, Modifiers, Role};
    let clickable = |role: Option<Role>| {
        matches!(
            role,
            Some(
                Role::Button
                    | Role::DefaultButton
                    | Role::Link
                    | Role::CheckBox
                    | Role::RadioButton
                    | Role::Switch
                    | Role::Tab
                    | Role::MenuItem
                    | Role::MenuItemCheckBox
                    | Role::MenuItemRadio
                    | Role::TreeItem
                    | Role::ListBoxOption
                    | Role::ListItem
                    | Role::Row
                    | Role::Cell
                    | Role::ComboBox
                    | Role::DisclosureTriangle
                    | Role::Slider
                    | Role::SpinButton
                    | Role::DateInput
                    | Role::TimeInput
                    | Role::ColorWell
            )
        )
    };
    // A section's disclosure is `toggle-{name}`, read as "Collapse {name}".
    let header = |item: &base::test_support::ElementSnapshot| {
        matches!(item.path().last(), Some(ElementId::Name(id)) if id.starts_with("toggle-"))
            && item
                .label()
                .is_some_and(|label| label.starts_with("Collapse ") || label.starts_with("Expand "))
    };
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    window.update(|_, cx| cx.set_reduce_motion(true));
    window.simulate_resize(size(px(744.), px(3200.)));
    for (index, page) in PAGES
        .iter()
        .enumerate()
        .filter(|(_, page)| page.group == group)
    {
        window.update(|window, cx| view.update(cx, |view, cx| view.select(index, window, cx)));
        settle(&mut window);
        let examples = window.debug_bounds("examples").expect("page layout");
        let controls = window.update(|window, _| {
            let mut found = base::test_support::snapshots(window)
                .into_iter()
                .filter(|item| {
                    item.visible()
                        && item.disabled() != Some(true)
                        && clickable(item.role())
                        && !header(item)
                        && examples.contains(&item.bounds().center())
                })
                .map(|item| (item.bounds().origin, item.path().to_vec()))
                .collect::<Vec<_>>();
            // Top to bottom, then left to right, as a person reads the page.
            found.sort_by(|(a, _), (b, _)| {
                (a.y, a.x)
                    .partial_cmp(&(b.y, b.x))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            found.into_iter().map(|(_, path)| path).collect::<Vec<_>>()
        });
        // Not every part registers with the test support, so a page can list
        // fewer controls than it shows. The count below says how many were used.
        let mut used = 0;
        for path in &controls {
            if view.read_with(&window, |view, _| view.selected) != index {
                window.update(|window, cx| {
                    view.update(cx, |view, cx| view.select(index, window, cx))
                });
                settle(&mut window);
            }
            let Some((id, scope)) = path.split_last() else {
                continue;
            };
            let target = window.update(|window, _| {
                base::test_support::find_all(window, scope, id)
                    .into_iter()
                    .find(|item| item.path() == path.as_slice() && item.visible())
                    .map(|item| item.bounds().center())
            });
            let Some(at) = target else {
                continue;
            };
            window.simulate_click(at, Modifiers::none());
            window.run_until_parked();
            settle(&mut window);
            window.simulate_keystrokes("escape");
            window.run_until_parked();
            used += 1;
        }
        eprintln!("{group} · {}: used {used} of {}", page.slug, controls.len());
        window.update(|window, cx| view.update(cx, |view, cx| view.select(index, window, cx)));
        settle(&mut window);
        assert!(
            window.debug_bounds("examples").is_some(),
            "{} no longer draws",
            page.slug
        );
    }
    app.quit();
}

#[test]
fn color_presets() {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    let choose = |window: &mut ui::VisualTestContext, index: usize, count: usize| {
        let menu = crate::menu_bounds(window).expect("the menu opened");
        let position = ui::point(
            menu.center().x,
            menu.origin.y + menu.size.height * ((index as f32 + 0.5) / count as f32),
        );
        window.simulate_click(position, ui::Modifiers::none());
        window.run_until_parked();
        assert!(crate::menu_bounds(window).is_none());
    };
    click(&mut window, "default-rest");
    let presets = crate::presets(false);
    for (i, &(scheme, _)) in presets.iter().enumerate() {
        click(&mut window, "colors");
        if i == 0 {
            crate::check_layout("Colors", &mut window);
        }
        choose(&mut window, i, presets.len());
        view.read_with(&window, |view, cx| {
            assert_eq!(view.scheme, scheme);
            assert_eq!(view.appearance, Some(ThemeMode::Light));
            assert_eq!(layout::hex(crate::accent(cx)), layout::hex(presets[i].1));
        });
        for (index, appearance) in [
            (2, Some(ThemeMode::Dark)),
            (0, None),
            (1, Some(ThemeMode::Light)),
        ] {
            click(&mut window, "appearance");
            choose(&mut window, index, 3);
            view.read_with(&window, |view, cx| {
                assert_eq!(view.scheme, scheme);
                assert_eq!(view.appearance, appearance);
                assert_eq!(view.buttons.clicks, 1);
                let dark = base::Theme::global(cx).appearance == base::ThemeAppearance::Dark;
                let accent = crate::presets(dark)[i].1;
                assert_eq!(layout::hex(crate::accent(cx)), layout::hex(accent));
            });
        }
    }
    click(&mut window, "colors");
    window.simulate_keystrokes("down enter");
    window.run_until_parked();
    view.read_with(&window, |view, cx| {
        assert_eq!(view.scheme, crate::INITIAL_SCHEME);
        assert_eq!(layout::hex(crate::accent(cx)), layout::hex(presets[0].1));
    });
    app.quit();
}

#[test]
fn appearance_menu() {
    let (app, view, mut window) = test_window(None);
    let open = |window: &mut ui::VisualTestContext| {
        let trigger = window.debug_bounds("appearance").unwrap();
        assert!(trigger.right() <= px(744.));
        window.simulate_click(trigger.center(), ui::Modifiers::none());
        window.run_until_parked();
    };
    open(&mut window);
    crate::check_layout("Appearance", &mut window);
    window.simulate_keystrokes("escape");
    window.run_until_parked();
    assert!(view.read_with(&window, |view, _| view.appearance.is_none()));
    assert!(crate::menu_bounds(&mut window).is_none());
    for (index, expected) in [
        (2, Some(ThemeMode::Dark)),
        (1, Some(ThemeMode::Light)),
        (0, None),
    ] {
        open(&mut window);
        let menu = crate::menu_bounds(&mut window).expect("the Appearance menu opened");
        let at = ui::point(
            menu.center().x,
            menu.origin.y + menu.size.height * ((index as f32 + 0.5) / 3.),
        );
        window.simulate_click(at, ui::Modifiers::none());
        window.run_until_parked();
        assert_eq!(view.read_with(&window, |view, _| view.appearance), expected);
        assert!(crate::menu_bounds(&mut window).is_none());
    }
    let mut colors = Vec::new();
    for (keys, expected) in [
        ("up enter", Some(ThemeMode::Dark)),
        ("down down enter", Some(ThemeMode::Light)),
        ("down enter", None),
    ] {
        open(&mut window);
        window.simulate_keystrokes(keys);
        window.run_until_parked();
        assert_eq!(
            view.read_with(&window, |view, _| view.appearance),
            expected,
            "{keys}"
        );
        window.update(|window, cx| {
            colors.push(layout::background_hex(0, cx));
            let mode = expected.unwrap_or_else(|| window.appearance().into());
            assert_eq!(
                base::Theme::global(cx).appearance == base::ThemeAppearance::Dark,
                mode == ThemeMode::Dark
            );
        });
    }
    assert_ne!(colors[0], colors[1]);
    assert!(
        colors
            .iter()
            .all(|hex| hex.len() == 7 && hex.starts_with('#'))
    );
    app.quit();
}

#[test]
fn layout_and_clicks() {
    use ui::Modifiers;
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    let buttons = window.debug_bounds("Buttons").unwrap().center();
    window.simulate_click(buttons, Modifiers::none());
    window.run_until_parked();
    crate::check_layout("Buttons", &mut window);
    for selector in ["default-rest", "default-disabled"] {
        let at = window.debug_bounds(selector).unwrap().center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }
    for label in ["Checkboxes", "Radios", "Switches"] {
        let at = window
            .debug_bounds(label)
            .expect("page tool is visible")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert_eq!(
            view.read_with(&window, |view, _| PAGES[view.selected].label),
            label
        );
        crate::check_layout(label, &mut window);
        choices::exercise(label, &mut window);
    }
    layout::exercise(&view, &mut window);
    // Returning to a page keeps its interaction history.
    window.simulate_click(buttons, Modifiers::none());
    window.run_until_parked();
    view.read_with(&window, |view, _| {
        assert_eq!(PAGES[view.selected].label, "Buttons");
        view.choices.verify();
        assert_eq!(view.buttons.clicks, 1);
        assert_eq!(view.buttons.last, "Default / Rest");
    });
    app.quit();
}

#[cfg(test)]
fn click(window: &mut ui::VisualTestContext, selector: &'static str) {
    let at = window
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    window.simulate_click(at, ui::Modifiers::none());
    window.run_until_parked();
}

#[cfg(test)]
fn settle(window: &mut ui::VisualTestContext) {
    // Kit animates changes to the sidebar width.
    window
        .executor()
        .advance_clock(std::time::Duration::from_millis(300));
    window.run_until_parked();
    window.update(|window, cx| window.simulate_next_frame(cx));
    window.run_until_parked();
}

#[test]
fn responsive_grid() {
    let (app, _, mut window) = test_window(Some(ThemeMode::Light));
    for width in [390., 480., 600., 744., 960.] {
        window.simulate_resize(size(px(width), px(720.)));
        window.run_until_parked();
        settle(&mut window);
        let mut edge = px(0.);
        for id in [
            "fold",
            "page-picker",
            "focus-mode",
            "colors",
            "appearance",
            "view-menu",
        ] {
            let b = window.debug_bounds(id).unwrap();
            assert!(
                b.origin.x >= edge && b.right() <= px(width),
                "{id} at {width}: {b:?}"
            );
            assert!(
                b.origin.y >= px(0.) && b.bottom() <= ui::component::TITLE_BAR_HEIGHT,
                "{id} at {width}: {b:?}"
            );
            assert!(b.size.width >= px(24.) && b.size.height >= px(24.));
            edge = b.right();
        }
        let body = window.debug_bounds("page-body").unwrap();
        let first = window.debug_bounds("default-rest").unwrap();
        let last = window.debug_bounds("default-disabled").unwrap();
        assert!(
            first.origin.x >= body.origin.x && last.right() <= body.right(),
            "{first:?}, {last:?} in {body:?}"
        );
        assert_eq!(
            first.origin.y < last.origin.y,
            width < 600.,
            "{width} {first:?} {last:?}"
        );
        if width == 390. {
            crate::check_layout("Compact", &mut window);
        }
    }
    window.simulate_resize(size(px(390.), px(720.)));
    window.run_until_parked();
    click(&mut window, "fold");
    settle(&mut window);
    let first = window.debug_bounds("default-rest").unwrap();
    let last = window.debug_bounds("default-disabled").unwrap();
    assert_eq!(first.origin.x, last.origin.x);
    assert!(first.bottom() <= last.origin.y);
    app.quit();
}

#[test]
fn categories_and_search() {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    click(&mut window, "groups");
    assert!(crate::menu_bounds(&mut window).is_some());
    window.simulate_keystrokes("down down enter");
    window.run_until_parked();
    assert_eq!(
        view.read_with(&window, |view, _| PAGES[view.selected].group),
        "Actions"
    );
    click(&mut window, "Tabs");
    assert_eq!(
        view.read_with(&window, |view, _| PAGES[view.selected].slug),
        "tabs"
    );
    click(&mut window, "page-picker");
    window.simulate_keystrokes("escape");
    window.run_until_parked();
    assert!(window.debug_bounds("finder").is_none());
    assert_eq!(
        view.read_with(&window, |view, _| PAGES[view.selected].slug),
        "tabs"
    );
    app.quit();
}

#[test]
fn navigation_in_focus_mode() {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    window.simulate_resize(size(px(390.), px(720.)));
    window.run_until_parked();
    click(&mut window, "focus-mode");
    let picker = window.debug_bounds("page-picker").unwrap();
    assert!(picker.origin.x >= window.debug_bounds("fold").unwrap().right());
    assert!(picker.right() <= window.debug_bounds("focus-mode").unwrap().origin.x);
    click(&mut window, "page-picker");
    crate::check_layout("Picker", &mut window);
    let finder = window
        .debug_bounds("finder")
        .expect("component search opened");
    assert!(
        finder.origin.x >= px(0.) && finder.right() <= px(390.),
        "{finder:?}"
    );
    window.simulate_input("checkbox");
    window.run_until_parked();
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    assert_eq!(view.read_with(&window, |v, _| v.selected), 1);
    assert!(window.debug_bounds("finder").is_none());
    assert!(window.debug_bounds("pages").is_none());
    let find = window.update(|_, cx| {
        if cx.platform_info().is_mac() {
            "cmd-k"
        } else {
            "ctrl-k"
        }
    });
    window.simulate_keystrokes(find);
    window.run_until_parked();
    assert!(window.debug_bounds("finder").is_some());
    window.simulate_input("color-picker");
    window.run_until_parked();
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    assert_eq!(
        view.read_with(&window, |v, _| PAGES[v.selected].slug),
        "color-picker"
    );
    let shortcut = window.update(|_, cx| {
        if cx.platform_info().is_mac() {
            "cmd-4"
        } else {
            "ctrl-4"
        }
    });
    window.simulate_keystrokes(shortcut);
    window.run_until_parked();
    assert_eq!(view.read_with(&window, |v, _| v.selected), 3);
    click(&mut window, "appearance");
    window.simulate_keystrokes("escape");
    window.run_until_parked();
    assert!(crate::menu_bounds(&mut window).is_none());
    assert!(window.debug_bounds("page-picker").is_some());
    window.simulate_keystrokes("escape");
    window.run_until_parked();
    assert!(window.debug_bounds("finder").is_none());
    assert!(window.debug_bounds("pages").is_some());
    app.quit();
}

// Native buttons activate on release. Exercise both edges of the key.
#[cfg(test)]
fn press(window: &mut ui::VisualTestContext, key: &str) {
    let keystroke =
        window.update(|_, cx| ui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
    window.simulate_event(ui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    window.simulate_event(ui::KeyUpEvent { keystroke });
    window.run_until_parked();
}

#[cfg(test)]
fn tab_to(window: &mut ui::VisualTestContext, id: &'static str) {
    // Kit deliberately leaves keyboard focus unchanged on a pointer click.
    // Reach the disclosure through the normal tab order in either window.
    let focused = |window: &mut ui::VisualTestContext| {
        window.update(|window, _| {
            base::test_support::find(window, &[], &id.into()).and_then(|item| item.focused())
                == Some(true)
        })
    };
    for _ in 0..24 {
        if focused(window) {
            break;
        }
        window.update(Window::focus_next);
        window.run_until_parked();
    }
    assert!(focused(window), "unreachable: {id}");
}

#[test]
fn toolbar_keys() {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    tab_to(&mut window, "Buttons");
    // The category picker is the final tool, after the four page icons.
    window.simulate_keystrokes("left left");
    press(&mut window, "enter");
    assert_eq!(view.read_with(&window, |v, _| v.selected), 3);
    window.simulate_keystrokes("right right");
    press(&mut window, "space");
    assert_eq!(view.read_with(&window, |v, _| v.selected), 0);
    app.quit();
}

#[test]
fn disclosure_tab_order() {
    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    window.simulate_resize(size(px(960.), px(720.)));
    window.run_until_parked();
    settle(&mut window);
    click(&mut window, "default-rest");
    click(&mut window, "disclosure-Variant");
    assert!(window.debug_bounds("row-Default").is_none());
    crate::check_layout("Closed", &mut window);
    tab_to(&mut window, "toggle-Variant");
    // With Variant closed, the next tab stop must be Size.
    window.update(Window::focus_next);
    window.run_until_parked();
    press(&mut window, "enter");
    assert!(window.debug_bounds("row-button-sizes").is_none());
    window.update(Window::focus_prev);
    window.run_until_parked();
    press(&mut window, "space");
    assert!(window.debug_bounds("row-Default").is_some());
    assert_eq!(view.read_with(&window, |v, _| v.buttons.clicks), 1);
    app.quit();
}

#[test]
fn sidebar_alignment() {
    let (app, _, mut window) = test_window(Some(ThemeMode::Light));
    let rows = |window: &mut ui::VisualTestContext| {
        [
            "sidebar-top",
            "nav-Buttons",
            "nav-Checkboxes",
            "nav-Radios",
            "nav-Switches",
            "backgrounds-0",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, id)| crate::sidebar_bounds(window, id, i))
        .collect::<Vec<_>>()
    };
    settle(&mut window);
    let folded = rows(&mut window);
    let tools = section(0)
        .map(|(_, page)| window.debug_bounds(page.label).unwrap())
        .collect::<Vec<_>>();
    window.simulate_click(folded[0].center(), ui::Modifiers::none());
    window.run_until_parked();
    settle(&mut window);
    let open = rows(&mut window);
    for (i, tool) in tools.iter().enumerate() {
        assert_eq!(tool.center(), ui::point(px(24. + 32. * i as f32), px(64.)));
    }
    assert!(open[0].size.width > folded[0].size.width);
    assert_eq!(
        tools,
        section(0)
            .map(|(_, page)| window.debug_bounds(page.label).unwrap())
            .collect::<Vec<_>>()
    );
    for (i, (a, b)) in folded.iter().zip(open).enumerate() {
        assert_eq!(a.center().y, px(122. + 30. * i as f32));
        assert_eq!(a.origin.x, px(8.));
        assert_eq!(b.origin.x, px(12.));
        assert_eq!(a.center().y, b.center().y);
    }
    click(&mut window, "fold");
    settle(&mut window);
    assert_eq!(folded, rows(&mut window));
    app.quit();
}

#[test]
fn icon_tooltips() {
    let (app, _, mut window) = test_window(Some(ThemeMode::Light));
    window.simulate_accessibility_activation();
    settle(&mut window);
    let heading = crate::sidebar_bounds(&mut window, "sidebar-top", 0).center();
    let page = crate::sidebar_bounds(&mut window, "nav-Checkboxes", 2).center();
    let button = window.debug_bounds("Buttons").unwrap().center();
    let palette = window.debug_bounds("colors").unwrap().center();
    for at in [heading, page, button, palette] {
        window.simulate_mouse_move(at, None, ui::Modifiers::none());
        window.run_until_parked();
        window
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        settle(&mut window);
        let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());
        assert!(tree.contains(r#""role": "Tooltip""#), "{at:?}");
    }
    window.simulate_mouse_move(ui::point(px(350.), px(70.)), None, ui::Modifiers::none());
    window.run_until_parked();
    settle(&mut window);
    let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());
    assert!(!tree.contains(r#""role": "Tooltip""#));
    app.quit();
}
