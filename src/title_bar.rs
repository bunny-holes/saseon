//! The strip at the top of a window whose view draws up to its edge: [`TitleBar`]. On macOS the system's three lights
//! stand over it. Elsewhere it has the window's buttons at its right.

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    TitlebarOptions, Window, WindowOptions, div, point, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::StyledExt as _;
pub use saseon_core::title_bar::WindowKey;
use saseon_core::title_bar::{Side, system};

use crate::callback::Callback;
use crate::icon::IconName;
use crate::theme::ActiveTheme as _;

const HEIGHT: f32 = 40.;

/// How high a [`TitleBar`] is.
pub const TITLE_BAR_HEIGHT: gpui::Pixels = px(HEIGHT);

/// Where the first light of macOS stands, in the middle of the strip.
const LIGHTS: (f32, f32) = (14., 13.);
/// What the lights take at the start of the strip, with the gap after them.
const LIGHTS_WIDTH: f32 = 80.;
/// What the strip keeps free at an end with nothing of the window's.
const INSET: f32 = 8.;
/// How wide a button of the window is, where the strip draws them.
const BUTTON: f32 = 44.;

/// The strip at the top of a window. It moves the window, and a double click on it does what the system does on its own
/// title bars. It holds what the app puts in it.
///
/// ```
/// use saseon::{ParentElement as _, WindowOptions};
/// use saseon::title_bar::TitleBar;
///
/// let options = WindowOptions { ..TitleBar::window_options() };
/// let strip = TitleBar::new().child("Notes");
/// ```
#[derive(IntoElement)]
pub struct TitleBar {
    on_close: Option<Callback<ClickEvent>>,
    labels: Option<[SharedString; 4]>,
    keys: [bool; 3],
    side: Option<(gpui::Length, AnyElement)>,
    title: Vec<AnyElement>,
    style: StyleRefinement,
}

impl TitleBar {
    /// The title bar of a window whose view draws the strip.
    pub fn title_bar_options() -> TitlebarOptions {
        TitlebarOptions {
            appears_transparent: true,
            traffic_light_position: Some(point(px(LIGHTS.0), px(LIGHTS.1))),
            ..TitlebarOptions::default()
        }
    }

    /// The options of a window whose view draws the strip, which then moves the window.
    pub fn window_options() -> WindowOptions {
        WindowOptions {
            titlebar: Some(Self::title_bar_options()),
            app_owns_titlebar_drag: true,
            ..WindowOptions::default()
        }
    }

    /// An empty strip, with the window's buttons where the system draws none.
    pub fn new() -> Self {
        Self {
            on_close: None,
            labels: None,
            keys: [true; 3],
            side: None,
            title: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Where a strip at the window's left edge can begin: past the lights of macOS, which go away while the window fills
    /// the screen.
    pub fn start(window: &Window, cx: &App) -> gpui::Pixels {
        let lights = Side::of(system(cx)) == Side::Start && saseon_core::window::FRAMED;
        if lights && !window.is_fullscreen() {
            px(LIGHTS_WIDTH)
        } else {
            px(INSET)
        }
    }

    /// What stands over a sidebar as wide as `width`, before the rest of the strip, parted from it by a line.
    #[must_use]
    pub fn side(mut self, width: impl Into<gpui::Length>, content: impl IntoElement) -> Self {
        self.side = Some((width.into(), content.into_any_element()));
        self
    }

    /// Runs `close` in place of the app's Close when the strip's own Close is pressed.
    #[must_use]
    pub fn on_close_window(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Box::new(close));
        self
    }

    /// What assistive technology reads for the window's buttons where the strip draws them. In English unless told.
    #[must_use]
    pub fn labels(
        mut self,
        close: impl Into<SharedString>,
        minimize: impl Into<SharedString>,
        zoom: impl Into<SharedString>,
        restore: impl Into<SharedString>,
    ) -> Self {
        self.labels = Some([close.into(), minimize.into(), zoom.into(), restore.into()]);
        self
    }

    /// Whether the strip has the window's buttons where the system draws none. A window with two strips beside each
    /// other has them in the last.
    #[must_use]
    pub fn window_controls(mut self, visible: bool) -> Self {
        self.keys = [visible; 3];
        self
    }

    /// Only these of the window's buttons, where the strip draws them.
    #[must_use]
    pub fn keys(mut self, keys: impl IntoIterator<Item = WindowKey>) -> Self {
        self.keys = [false; 3];
        for key in keys {
            self.keys[key as usize] = true;
        }
        self
    }
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for TitleBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TitleBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.title.extend(elements);
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut style = self.style;
        let start = style.padding.left.take();
        let start = start.unwrap_or_else(|| Self::start(window, cx).into());
        let end = style.padding.right.take();
        // The system has its own buttons on macOS, and none on a phone or in a browser.
        let own = Side::of(system(cx)) == Side::End && saseon_core::window::FRAMED;
        let names = self.labels.unwrap_or_else(|| {
            [
                "Close".into(),
                "Minimize".into(),
                "Maximize".into(),
                "Restore".into(),
            ]
        });
        let buttons = (own && self.keys.contains(&true))
            .then(|| window_buttons(self.keys, names, self.on_close, window, cx));
        let end = match &buttons {
            Some(_) => px(0.).into(),
            None => end.unwrap_or(px(INSET).into()),
        };
        let handle = div()
            .id("window-bar-handle")
            .debug_selector(|| "window-bar-handle".to_owned())
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(self.title);
        // Windows moves the window from the handle itself, and maximizes or restores it on a double click there.
        #[cfg(windows)]
        let handle = handle.window_control_area(gpui::WindowControlArea::Drag);
        let strip = div()
            .debug_selector(|| "window-bar-strip".to_owned())
            .size_full()
            .flex()
            .items_center()
            .pr(end)
            .gap(px(16.))
            .text_color(theme.ink());
        let strip = match self.side {
            None => strip.pl(start),
            Some((width, content)) => strip.child(
                div()
                    .debug_selector(|| "window-bar-side".to_owned())
                    .flex_none()
                    .w(width)
                    .h_full()
                    .flex()
                    .items_center()
                    .pl(start)
                    .pr(px(INSET))
                    .border_r_1()
                    .border_color(theme.hair())
                    .child(div().flex_1().min_w(px(0.)).child(content)),
            ),
        };
        div()
            .id("window-bar")
            .debug_selector(|| "window-bar".to_owned())
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .border_b_1()
            .border_color(theme.hair())
            .refine_style(&style)
            // Off Windows the whole strip is the handle.
            .when(saseon_core::title_bar::STRIP_MOVES, |bar| {
                bar.on_mouse_down(MouseButton::Left, |event, window, _| {
                    // A control in the strip that took the press, such as a button or a toolbar, prevents the default:
                    // its click neither moves the window nor counts as a double click on the strip.
                    if !window.default_prevented() {
                        saseon_core::title_bar::press_strip(event.click_count, window);
                    }
                })
            })
            .child(strip.child(handle).children(buttons))
    }
}

/// Minimize, Maximize and Close at the right of the strip.
fn window_buttons(
    keys: [bool; 3],
    [close, minimize, maximize, restore]: [SharedString; 4],
    on_close: Option<Callback<ClickEvent>>,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let theme = *cx.theme();
    let zoomed = saseon_core::title_bar::is_zoomed(window);
    let button = |id: &'static str, icon: IconName, name: SharedString| {
        div()
            .id(id)
            .debug_selector(move || id.to_owned())
            .role(Role::Button)
            .aria_label(name)
            .flex()
            .items_center()
            .justify_center()
            .w(px(BUTTON))
            .h_full()
            .text_color(theme.muted())
            .hover(move |style| style.bg(theme.panel2()).text_color(theme.ink()))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(
                svg()
                    .path(icon.path())
                    .size(px(16.))
                    .text_color(theme.ink()),
            )
    };
    let (sign, zoom) = if zoomed {
        (IconName::Restore, restore)
    } else {
        (IconName::Maximize, maximize)
    };
    let minimize = button("window-minimize", IconName::Minimize, minimize);
    let zoom = button("window-zoom", sign, zoom);
    let close = button("window-close", IconName::Close, close);
    // Windows clicks the first two itself: Maximize offers its snap layouts.
    #[cfg(windows)]
    let (minimize, zoom) = (
        minimize.window_control_area(gpui::WindowControlArea::Min),
        zoom.window_control_area(gpui::WindowControlArea::Max),
    );
    div()
        .debug_selector(|| "window-bar-keys".to_owned())
        .flex()
        .flex_none()
        .h_full()
        .when(keys[WindowKey::Minimize as usize], |row| {
            row.child(minimize.on_click(|_, window, _| saseon_core::title_bar::minimize(window)))
        })
        .when(keys[WindowKey::Zoom as usize], |row| {
            row.child(zoom.on_click(|_, window, _| saseon_core::title_bar::zoom(window)))
        })
        .when(keys[WindowKey::Close as usize], |row| {
            row.child(close.on_click(move |event, window, cx| match &on_close {
                Some(on_close) => on_close(event, window, cx),
                None => saseon_core::app::close(window, cx),
            }))
        })
}
