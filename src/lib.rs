//! Saseon (사선, "diagonal line"): a line language for GPUI. Ink on a quiet panel, one accent, 45-degree cut corners,
//! hatching and crosshair marks, small letter-spaced mono lines, and a few controls drawn with them.
//!
//! It was drawn first as a web draft in Svelte (the `design/` folder of
//! [bunny-holes/burrow](https://github.com/bunny-holes/burrow)); "the draft" in these docs is that, and the sizes here
//! are measured against it. Colours come only from [`theme::Theme`]; nothing here knows what an app is about.
//!
//! Give [`assets::Assets`] to [`Application::with_assets`], call [`init`] once and open a window with
//! [`open_window`]. The default scheme uses the system appearance at startup. An app can select its
//! own scheme with [`Theme::sync_system_appearance`] and install system menus with [`app::install`].
//!
//! Use `saseon` as the application's one UI dependency. As in [GPUI Kit](https://github.com/longbridge/gpui-kit),
//! GPUI is at the crate root and in [`prelude`]. [`base`] supplies behaviour, [`component`] supplies the styled
//! controls and [`assets`] supplies their icons and fonts. [`Size`] is GPUI's geometry, [`component::Size`] a control
//! size. [`platform`] selects the backend. The macros use the same dependency, including when Cargo renames it.
//!
//! ```
//! use saseon::{component::button::Button, *};
//!
//! actions!(example, [Open]);
//!
//! #[derive(IntoElement)]
//! struct Greeting;
//!
//! impl RenderOnce for Greeting {
//!     fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
//!         div().child(Button::new("open").label("Open"))
//!     }
//! }
//! ```

#![forbid(unsafe_code)]

// Give derives inside the library and its doctests the same absolute path.
extern crate self as saseon;

pub mod a11y;
#[cfg(feature = "parts")]
pub mod accordion;
#[cfg(feature = "parts")]
pub mod alert;
pub mod assets;
#[cfg(feature = "parts")]
pub mod attachment;
#[cfg(feature = "parts")]
pub mod avatar;
#[cfg(feature = "parts")]
pub mod badge;
#[cfg(feature = "parts")]
pub mod board;
#[cfg(feature = "parts")]
pub mod breadcrumb;
#[cfg(feature = "parts")]
pub mod bubble;
pub mod button;
#[cfg(feature = "parts")]
pub mod calendar;
mod callback;
pub mod card;
#[cfg(feature = "carousel")]
pub mod carousel;
#[cfg(feature = "chart")]
pub mod chart;
pub mod checkbox;
pub mod chip;
#[cfg(feature = "parts")]
pub mod clipboard;
#[cfg(feature = "parts")]
pub mod collapsible;
#[cfg(feature = "parts")]
pub mod color_picker;
#[cfg(feature = "parts")]
pub mod combobox;
#[cfg(feature = "parts")]
pub mod command;
pub mod component;
#[cfg(feature = "parts")]
pub mod corner_label;
#[cfg(feature = "parts")]
pub mod date_picker;
#[cfg(feature = "parts")]
pub mod description_list;
pub mod dialog;
#[cfg(feature = "diff")]
pub mod diff;
#[cfg(feature = "parts")]
pub mod dock;
pub mod draw;
#[cfg(feature = "parts")]
pub mod empty;
#[cfg(feature = "parts")]
pub mod form;
#[cfg(feature = "parts")]
pub mod frame;
#[cfg(feature = "parts")]
pub mod grid_layout;
#[cfg(feature = "parts")]
pub mod group_box;
#[cfg(feature = "diff")]
pub mod highlighter;
pub mod history;
mod hover;
#[cfg(feature = "parts")]
pub mod hover_card;
pub mod icon;
pub mod image;
pub mod input;
pub mod kbd;
pub mod keys;
pub mod label;
#[cfg(feature = "parts")]
pub mod lamp;
pub mod link;
#[cfg(feature = "parts")]
pub mod linked_text;
pub mod list;
pub mod live_picture;
#[cfg(feature = "parts")]
pub mod marker;
pub mod menu;
#[cfg(feature = "parts")]
pub mod message;
#[cfg(feature = "parts")]
pub mod message_scroller;
#[cfg(feature = "parts")]
pub mod meter;
pub mod motion;
pub mod native_menu;
#[cfg(feature = "parts")]
pub mod nav_stack;
pub mod notification;
#[cfg(feature = "parts")]
pub mod pagination;
#[cfg(feature = "parts")]
pub mod plate;
#[cfg(feature = "chart")]
pub mod plot;
pub mod popover;
#[cfg(feature = "parts")]
pub mod progress;
pub mod progress_circle;
#[cfg(feature = "parts")]
pub mod questionnaire;
pub mod radio;
#[cfg(feature = "parts")]
pub mod rating;
#[cfg(feature = "parts")]
pub mod readout;
#[cfg(feature = "parts")]
pub mod resizable;
pub mod scroll;
#[cfg(feature = "parts")]
pub mod searchable_list;
#[cfg(feature = "parts")]
pub mod select;
pub mod separator;
#[cfg(feature = "parts")]
pub mod setting;
pub mod sheet;
pub mod shimmer;
#[cfg(feature = "parts")]
pub mod sidebar;
#[cfg(test)]
mod site;
#[cfg(feature = "parts")]
pub mod skeleton;
#[cfg(feature = "parts")]
pub mod slider;
pub mod space;
#[cfg(feature = "speech")]
pub mod speech;
pub mod spinner;
#[cfg(feature = "parts")]
pub mod status_bar;
#[cfg(feature = "parts")]
pub mod stepper;
pub mod styled;
pub mod styles;
pub mod surface;
pub mod switch;
#[cfg(feature = "parts")]
pub mod tab;
#[cfg(feature = "parts")]
pub mod table;
#[cfg(feature = "parts")]
pub mod tag;
#[cfg(any(test, feature = "test-support"))]
pub mod test;
pub mod text;
pub mod theme;
#[cfg(feature = "parts")]
pub mod time_field;
pub mod title_bar;
#[cfg(feature = "parts")]
pub mod toolbar;
pub mod tooltip;
#[cfg(feature = "parts")]
pub mod tree;
pub mod virtual_list;
pub mod window;
pub mod window_border;
mod window_ext;

/// A part that can be disabled: dimmed, out of the Tab order, deaf to the pointer and the keys. The behaviour layer's
/// own trait, as GPUI Kit's parts implement it.
pub use gpui_base::Disableable;
/// Where an item is in a list: its section, its row and its column, as GPUI Kit has it.
pub use gpui_base::IndexPath;
/// A part that can be selected: the choice that is current. The behaviour layer's own trait, as GPUI Kit's parts
/// implement it.
pub use gpui_base::Selectable;
/// A side of the window, left or right, as GPUI Kit has it: where a sidebar stands.
pub use gpui_base::Side;
/// A part that folds: told whether it is collapsed. The behaviour layer's own trait, as GPUI Kit's sidebar uses it.
pub use gpui_base::component_traits::Collapsible;
/// The behaviour layer's helpers GPUI Kit puts at its root: an axis and a length read as a layout reads them, the
/// edges of a box, a parent that keeps a text selection or runs code as it is laid out, the events of a scroll gesture,
/// a trap that keeps the focus inside a box, the state the behaviours share, and timing a stretch of code.
pub use gpui_base::{
    AxisExt, ElementExt, FocusTrapElement, GlobalState, InteractiveElementExt, LengthExt, Measure,
    OngoingScrollExt, measure, measure_if,
};
pub use icon::{Icon, IconName, IconNameExt};
/// The keys and menus of the system an app runs on, from `saseon-core`.
pub use saseon_core::app;
/// The platform GPUI runs on, from `saseon-core`.
#[cfg(not(target_os = "android"))]
pub use saseon_core::platform;
pub use saseon_kit::Sizable;
/// GPUI Kit's sizes as styles: the room of an input, a list or a table cell at each [`component::Size`].
pub use saseon_kit::StyleSized;
pub use saseon_kit::child_element::ChildElement;
#[cfg(all(
    feature = "driver",
    any(unix, windows),
    not(any(target_os = "ios", target_os = "android"))
))]
pub use saseon_kit::driver;
/// GPUI Kit's `LiveRegion`: text assistive technology announces whenever it changes.
pub use saseon_kit::live_region;
pub use styled::{StyledExt, ThemeStyled, h_flex, v_flex};
pub use theme::{ActiveTheme, Theme, ThemeMode};
pub use title_bar::TitleBar;
pub use tooltip::Placement;
pub use virtual_list::{VirtualList, VirtualListScrollHandle, h_virtual_list, v_virtual_list};
pub use window::open_window;
pub use window_border::WindowBorder;
pub use window_ext::WindowExt;

/// The language an app runs in, as GPUI Kit keeps it: a BCP 47 code, `en` until [`set_locale`] says another.
static LOCALE: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// The language an app runs in, as GPUI Kit's `locale`: `en` unless [`set_locale`] said another.
pub fn locale() -> String {
    let held = LOCALE
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if held.is_empty() {
        "en".to_owned()
    } else {
        held.clone()
    }
}

/// Set the language an app runs in, as GPUI Kit's `set_locale`, for the whole process.
pub fn set_locale(locale: &str) {
    let mut held = LOCALE
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    locale.clone_into(&mut held);
}

// Keep the Kit import surface. Explicit macros override the GPUI glob in the macro namespace
// while the traits with the same names still come from GPUI.
#[doc(hidden)]
pub use crate as gpui;
pub use ::gpui::*;
#[cfg(any(feature = "inspector", debug_assertions))]
pub use saseon_gpui_macros::derive_inspector_reflection;
pub use saseon_gpui_macros::{
    Action, AppContext, IntoElement, Render, VisualContext, bench, border_style_methods,
    box_shadow_style_methods, cursor_style_methods, margin_style_methods, overflow_style_methods,
    padding_style_methods, position_style_methods, property_test, register_action, style_helpers,
    test, visibility_style_methods,
};

/// GPUI's common traits with the derives that work through saseon.
pub mod prelude {
    pub use crate::{IntoElement, Render, VisualContext};
    pub use ::gpui::prelude::*;
}

/// Defines and registers unit actions, optionally in a namespace.
///
/// ```
/// saseon::actions!(editor, [Undo, Redo]);
/// saseon::actions!([Quit]);
/// ```
#[macro_export]
macro_rules! actions {
    ($namespace:path, [$($(#[$attr:meta])* $name:ident),* $(,)?]) => {
        $crate::actions!([$(
            #[action(namespace = $namespace)]
            $(#[$attr])* $name
        ),*]);
    };
    ([$($(#[$attr:meta])* $name:ident),* $(,)?]) => {
        $(
            #[derive(::std::clone::Clone, ::std::cmp::PartialEq, ::std::default::Default, ::std::fmt::Debug, $crate::Action)]
            $(#[$attr])*
            pub struct $name;
        )*
    };
}

/// GPUI Kit's behaviour layer, `gpui-base`, as `gpui_kit::base`.
pub use gpui_base as base;
/// Whether the app runs on a phone, as `gpui_kit::is_mobile`.
pub use gpui_base::is_mobile;
/// Observes a native element in UI tests and preserves its type in normal builds.
pub use gpui_base::{TestSupportExt, TestTextExt};
/// The browser integration used by [`platform`] on WebAssembly.
#[cfg(target_family = "wasm")]
pub use gpui_platform_web as web;
/// Starts the app on the platform it runs on, as `gpui_kit::application`.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub use saseon_core::platform::application;

/// Readies saseon in `app`, once, at start, before the first window: loads the compiled-in fonts, starts the behaviour
/// layer and keeps its colours in sync with [`Theme`]. If the app has not set a theme, the default is
/// [`theme::Scheme::SASEON`] in the current system appearance. Call it before [`app::install`]
/// and [`open_window`]. A second call changes nothing.
///
/// # Panics
///
/// Never in practice: the font bytes are fixed at compile time, and a test checks that each one parses.
pub fn init(app: &mut App) {
    if started(app) {
        return;
    }
    app.set_global(Started);
    saseon_assets::load_fonts(app);
    saseon_core::init(app);
    theme::keep_base_in_theme(app);
    #[cfg(all(
        feature = "driver",
        any(unix, windows),
        not(any(target_os = "ios", target_os = "android"))
    ))]
    driver::on_appearance(app, |dark, window, cx| {
        let mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        Theme::change(mode, Some(window), cx);
    });
    window::keep_views(app);
    window_ext::init(app);
    saseon_kit::system_notification::init(app);
    menu::init(app);
    list::init(app);
    #[cfg(feature = "parts")]
    table::init(app);
    #[cfg(feature = "carousel")]
    carousel::init(app);
    #[cfg(feature = "diff")]
    diff::init(app);
    native_menu::init(app);
}

/// Set once [`init`] has run in an app.
struct Started;

impl Global for Started {}

/// Whether [`init`] has run in `app`.
pub(crate) fn started(app: &App) -> bool {
    app.has_global::<Started>()
}
