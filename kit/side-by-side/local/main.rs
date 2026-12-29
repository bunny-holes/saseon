//! The right-hand window uses the current checkout.
#![forbid(unsafe_code)]

use saseon as ui;
use ui::theme as palette;
use ui::{App, Theme, ThemeMode, Window, theme::Scheme};

// Keep library-specific expressions beside the example they belong to.
macro_rules! library {
    ($local:expr, $kit:expr $(,)?) => {
        $local
    };
}

#[path = "../comparison.rs"]
mod comparison;

const SHORT_NAME: &str = "saseon";
const NAME: &str = "saseon";
const INITIAL_SCHEME: Option<&Scheme> = Some(&Scheme::SASEON);
const FOOT_INSET: f32 = ui::window_border::WINDOW_CUT;

fn init_theme(
    mode: Option<ThemeMode>,
    window: &mut Window,
    cx: &mut ui::Context<comparison::Comparison>,
) {
    #[cfg(test)]
    ui::test::system(cx, ui::OperatingSystem::Mac);
    let mode = mode.unwrap_or_else(|| window.appearance().into());
    cx.set_global(Theme::new(&Scheme::SASEON, mode));
}

fn presets(dark: bool) -> Vec<comparison::Preset> {
    use palette::{ThemeMode as PaletteMode, Token};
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

fn change_scheme(scheme: Option<&'static Scheme>, cx: &mut App) {
    let scheme = scheme.expect("saseon offers only its named schemes");
    Theme::update(cx, |theme| {
        let mut next = Theme::new(scheme, theme.mode());
        next.notification = theme.notification;
        *theme = next;
    });
}

fn change_theme(mode: Option<ThemeMode>, window: &mut Window, cx: &mut App) {
    Theme::change(mode, Some(window), cx);
}

fn sidebar_menu(
    header: ui::component::sidebar::SidebarMenuItem,
    folded: bool,
) -> ui::component::sidebar::SidebarMenu {
    use ui::{Styled as _, component::sidebar::SidebarMenu, px};
    // The sidebar insets the list by 8 px folded and 12 px expanded.
    SidebarMenu::new().child(header.mt(px(if folded { 12. } else { 8. })))
}

const BACKGROUNDS: &[&str] = &["Ground", "Panel", "Panel 2", "Hatch"];

fn background_color(index: usize, cx: &App) -> ui::Hsla {
    use ui::ActiveTheme as _;
    let theme = cx.theme();
    [theme.ground(), theme.panel(), theme.panel2(), theme.panel()][index]
}

fn backdrop(index: usize, cx: &App) -> impl ui::IntoElement {
    use ui::{
        ActiveTheme as _, IntoElement as _, Styled as _, div,
        draw::{Cut, hatch},
    };
    let color = background_color(index, cx);
    if index == 3 {
        return hatch(Cut::default(), cx.theme().faint(), color).into_any_element();
    }
    div().absolute().inset_0().bg(color).into_any_element()
}

fn main() {
    comparison::run(comparison::Side::Right);
}

#[cfg(test)]
fn check_layout(page: &str, window: &mut ui::VisualTestContext) {
    let tree = ui::test::a11y_tree(window);
    let selectors: &[&str] = match page {
        "Buttons" => &[
            "row-Variant",
            "row-Default",
            "row-Text",
            "row-Size",
            "row-Content",
        ],
        "Checkboxes" => &["row-Medium", "row-Parent", "row-Children"],
        "Radios" => &["row-Medium", "row-Vertical", "row-Disabled"],
        "Switches" => &["row-Medium", "row-Option A", "row-Option B"],
        "Picker" => &["finder"],
        "Appearance" | "Colors" => &["menu"],
        "Compact" | "Closed" => &[
            "row-Variant",
            "row-Default",
            "default-rest",
            "default-disabled",
            "row-Size",
        ],
        "Hidden" => &["row-Medium"],
        "Folded" => &["row-Medium"],
        _ => unreachable!(),
    };
    let chrome = [
        "window-bar",
        "fold",
        "page-picker",
        "groups",
        "focus-mode",
        "colors",
        "appearance",
        "view-menu",
        "pages",
        "Buttons",
        "Checkboxes",
        "Radios",
        "Switches",
        "nav-Buttons",
        "nav-Checkboxes",
        "nav-Radios",
        "nav-Switches",
        "backgrounds-0",
        "sidebar-top",
        "sidebar-bottom",
        "page-body",
        "page-footer",
    ];
    let rows = ui::test::boxes(window, &[&chrome[..], selectors].concat());
    let name = if page == "Buttons" {
        "structure".to_owned()
    } else {
        format!("{}_structure", page.to_lowercase())
    };
    insta::assert_snapshot!(name, format!("{tree}\n{rows}"));
}

#[test]
fn scenes() {
    use ui::{AppContext as _, px, size};
    for (index, page) in comparison::PAGES.iter().take(4).enumerate() {
        for (mode, label) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = ui::test::SceneTest::new(ui::assets::AllAssets);
            let frame = scene.draw(size(px(744.), px(900.)), |window, cx| {
                cx.new(|cx| comparison::Comparison::new(index, Some(mode), window, cx))
            });
            let name = if index == 0 {
                label.to_owned()
            } else {
                format!("{}_{label}", page.label.to_lowercase().replace(' ', "_"))
            };
            insta::assert_snapshot!(name, frame);
        }
    }
}

#[cfg(test)]
fn check_example(index: usize, window: &mut ui::VisualTestContext) {
    use ui::{AppContext as _, px, size};
    let page = &comparison::PAGES[index];
    let tree = ui::test::a11y_tree(window);
    let body = tree.split_once("  Main ").expect("a main region").1;
    let boxes = ui::test::boxes(window, &["page-body", "examples", "page-footer"]);
    let mut scene = ui::test::SceneTest::new(ui::assets::AllAssets);
    scene.app().update(|cx| cx.set_reduce_motion(true));
    let frame = scene.draw(size(px(744.), px(900.)), |window, cx| {
        cx.new(|cx| comparison::Comparison::new(index, Some(ThemeMode::Light), window, cx))
    });
    insta::assert_snapshot!(
        format!("example_{}", page.slug),
        format!("Main {body}\n{boxes}\n{frame}")
    );
}

#[test]
fn layout_scenes() {
    use ui::{AppContext as _, px, size};
    for (name, width, focus) in [
        ("compact", 390., false),
        ("focus", 390., true),
        ("expanded", 960., false),
    ] {
        let mut scene = ui::test::SceneTest::new(ui::assets::AllAssets);
        let frame = scene.draw(size(px(width), px(720.)), |window, cx| {
            cx.new(|cx| {
                let mut view = comparison::Comparison::new(0, Some(ThemeMode::Light), window, cx);
                if focus {
                    view.toggle_focus_mode();
                }
                view
            })
        });
        insta::assert_snapshot!(name, frame);
    }
}

#[cfg(test)]
fn sidebar_bounds(
    window: &mut ui::VisualTestContext,
    id: &'static str,
    _: usize,
) -> ui::Bounds<ui::Pixels> {
    window.debug_bounds(id).unwrap()
}

#[cfg(test)]
fn menu_bounds(window: &mut ui::VisualTestContext) -> Option<ui::Bounds<ui::Pixels>> {
    window.debug_bounds("menu")
}

fn accent(cx: &App) -> ui::Hsla {
    use ui::ActiveTheme as _;
    cx.theme().accent()
}
