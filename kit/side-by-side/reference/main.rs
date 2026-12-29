//! The left-hand window uses the released GPUI Kit.
#![forbid(unsafe_code)]

use gpui_kit as ui;
use palette::Scheme;
mod palette {
    #[derive(Debug, PartialEq)]
    pub struct Scheme {
        name: &'static str,
        light: [f32; 3],
        dark: [f32; 3],
    }

    impl Scheme {
        pub const ALL: &'static [Self] = include!(concat!(env!("OUT_DIR"), "/schemes.rs"));

        pub fn name(&self) -> &'static str {
            self.name
        }

        pub fn accent(&self, dark: bool) -> crate::ui::Hsla {
            let [r, g, b] = if dark { self.dark } else { self.light };
            crate::ui::Rgba { r, g, b, a: 1. }.into()
        }
    }
}
use std::rc::Rc;
use ui::{
    App, Window,
    component::{Theme, ThemeConfig, ThemeMode, ThemeRegistry},
};

// Keep library-specific expressions beside the example they belong to.
macro_rules! library {
    ($local:expr, $kit:expr $(,)?) => {
        $kit
    };
}

#[path = "../comparison.rs"]
mod comparison;

const SHORT_NAME: &str = "Kit";
const NAME: &str = "GPUI Kit 1.2";
const INITIAL_SCHEME: Option<&Scheme> = None;
const FOOT_INSET: f32 = 0.;

fn init_theme(
    mode: Option<ThemeMode>,
    window: &mut Window,
    cx: &mut ui::Context<comparison::Comparison>,
) {
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(include_str!(concat!(env!("OUT_DIR"), "/themes.json")))
        .expect("saseon exports its built-in schemes in the pinned Kit theme format");
    change_theme(mode, window, cx);
}

// Keep Kit's typography, radii, shadows and other defaults. The export also
// describes those properties, but only its colours belong in this comparison.
fn change_scheme(scheme: Option<&'static Scheme>, cx: &mut App) {
    let registry = ThemeRegistry::global(cx);
    let config = |default: &Rc<ThemeConfig>, mode: &str| {
        let Some(scheme) = scheme else {
            return default.clone();
        };
        let key = format!("{} {mode}", scheme.name());
        let preset = registry
            .themes()
            .get(key.as_str())
            .expect("both looks of every built-in scheme were registered at startup");
        let mut config = default.as_ref().clone();
        config.name = preset.name.clone();
        config.colors = preset.colors.clone();
        Rc::new(config)
    };
    let light = config(registry.default_light_theme(), "light");
    let dark = config(registry.default_dark_theme(), "dark");
    Theme::update(cx, |theme| {
        theme.light_theme = light.clone();
        theme.dark_theme = dark.clone();
        theme.apply_config(if theme.mode.is_dark() { &dark } else { &light });
    });
}

fn presets(dark: bool) -> Vec<comparison::Preset> {
    use ui::component::ThemeColor;
    let mut choices: Vec<_> = Scheme::ALL
        .iter()
        .map(|scheme| (Some(scheme), scheme.accent(dark)))
        .collect();
    let colors = if dark {
        ThemeColor::dark()
    } else {
        ThemeColor::light()
    };
    choices.insert(0, (None, colors.primary));
    choices
}

fn change_theme(mode: Option<ThemeMode>, window: &mut Window, cx: &mut App) {
    match mode {
        Some(mode) => Theme::change(mode, Some(window), cx),
        None => Theme::sync_system_appearance(Some(window), cx),
    }
}

fn sidebar_menu(
    header: ui::component::sidebar::SidebarMenuItem,
    folded: bool,
) -> ui::component::sidebar::SidebarMenu {
    use ui::{Styled as _, component::sidebar::SidebarMenu, px};
    // Kit adds an extra 8 px above the folded list.
    SidebarMenu::new()
        .gap(px(2.))
        .mt(px(if folded { 0. } else { 8. }))
        .child(header)
}

const BACKGROUNDS: &[&str] = &["Background", "Sidebar", "Muted"];

fn background_color(index: usize, cx: &App) -> ui::Hsla {
    use ui::component::ActiveTheme as _;
    let theme = cx.theme();
    [theme.background, theme.sidebar, theme.muted][index]
}

fn backdrop(index: usize, cx: &App) -> impl ui::IntoElement {
    use ui::{Styled as _, div};
    div().absolute().inset_0().bg(background_color(index, cx))
}

fn main() {
    comparison::run(comparison::Side::Left);
}

// Linking saseon-test here would register the same GPUI actions as Kit.
#[cfg(test)]
fn check_layout(page: &str, window: &mut ui::VisualTestContext) {
    let body = window.debug_bounds("page-body").unwrap();
    if matches!(page, "Hidden" | "Picker") {
        assert!(window.debug_bounds("page-footer").is_none());
        return;
    }
    if page == "Closed" {
        assert!(window.debug_bounds("row-Default").is_none());
        return;
    }
    let row = if matches!(page, "Compact" | "Buttons" | "Appearance" | "Colors") {
        "row-Default"
    } else {
        "row-Medium"
    };
    let bounds = window.debug_bounds(row).unwrap();
    assert!(bounds.origin.x >= body.origin.x);
    assert!(bounds.right() <= body.right());
}

#[cfg(test)]
fn sidebar_bounds(
    window: &mut ui::VisualTestContext,
    _: &'static str,
    index: usize,
) -> ui::Bounds<ui::Pixels> {
    window.update(|window, _| {
        ui::base::test_support::find_all(window, &[], &"sidebar-item".into())[index].bounds()
    })
}

#[cfg(test)]
fn menu_bounds(window: &mut ui::VisualTestContext) -> Option<ui::Bounds<ui::Pixels>> {
    window.update(|window, _| {
        ui::base::test_support::find(window, &[], &"popup-menu".into()).map(|item| item.bounds())
    })
}

fn accent(cx: &App) -> ui::Hsla {
    Theme::global(cx).primary
}

#[cfg(test)]
fn check_example(index: usize, window: &mut ui::VisualTestContext) {
    window.simulate_accessibility_activation();
    window.run_until_parked();
    let tree = window.update(|window, _| window.debug_a11y_tree_json().expect("accessible window"));
    assert!(tree.contains(comparison::PAGES[index].label));
}
