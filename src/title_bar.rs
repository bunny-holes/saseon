//! The title strip of a window that has no system frame: the strip that changes fill as one under the pointer, the
//! window's three controls where the system puts them, and the handle that moves the window. The app puts its title in;
//! what the controls do beyond Close is the window's own business, so the part does it, and so is what a double click on
//! the strip does: what the system does on its own title bars.
//!
//! The controls are saseon's own keys, not the system's lights: three keys in one plate cut as the window is, a seam
//! between each two, every sign engraved in ink at all times. The key under the pointer lights in ink, the key held down
//! takes the accent, and its name shows under it.
//!
//! [`Strip`] is the strip alone, with no keys and no handle, for a row laid out as a title strip inside a view.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, TitlebarOptions, Window, WindowOptions, div, px, svg,
};

use crate::callback::Callback;
use crate::draw::{Cut, plate};
use crate::hover::Hover;
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, Theme};
use crate::tooltip::{Placement, tooltip_on};
use crate::window_border::WINDOW_CUT;
use gpui_base::StyledExt as _;

/// How tall the strip is, as the draft's title bar.
const HEIGHT: f32 = 40.;

/// How tall the strip is, under GPUI Kit's name: the draft's 40px, where Kit's is 34px.
pub const TITLE_BAR_HEIGHT: gpui::Pixels = px(HEIGHT);
/// The first control stands 20px from the window's left, the draft's `pl-5`, clear of the crosshair in the corner. In a
/// window without one it stands as far from the left as from the top.
const START: f32 = 20.;
/// A small key in the strip stands 5.5px from its top, where the slant of the window's cut corner has come 5.5px nearer
/// to the edge. Ending this much short of the cut it keeps 3.5px from the slant.
const CLEAR: f32 = 2.;
/// The cut of the strip's fill under the pointer. The strip stands inside the frame's 1px line, so a cut this much
/// smaller than the frame's puts the fill's slant against the inside of the line's slant: the line is 1px across, the
/// slant moves `√2` along the edge for each pixel across, and the strip starts 1px in on both edges.
const HOVER_CUT: f32 = WINDOW_CUT - (2. - std::f32::consts::SQRT_2);
/// The keys stand in one plate cut as the window is, at a small size: at the top right and the bottom left.
const BANK_CUT: f32 = 6.;
/// A key's fill stands 1px inside the plate's line on both edges of a cut corner, so its cut is smaller by as much as
/// `HOVER_CUT` is.
const KEY_CUT: f32 = BANK_CUT - (2. - std::f32::consts::SQRT_2);
/// A key inside the plate's line; keys are 1px apart, the seam between them.
const KEY_WIDTH: f32 = 30.;
const KEY_HEIGHT: f32 = 22.;
/// The bank stands this far down the strip. Centred in the strip's 39px above its rule, it would stand 7.5px down, its
/// lines between two pixels.
const BANK_TOP: f32 = 8.;
/// A sign at the size the library's icon buttons draw theirs.
const SIGN: f32 = 16.;

pub use saseon_core::title_bar::WindowKey;
use saseon_core::title_bar::{Side, system, zoom_names};

/// The title strip of a frameless window. Its children are the title, laid out on the handle that moves the window.
/// [`open_window`](crate::open_window) draws one above the view, with the window's title in it, unless the window's
/// options ask for none or for one the view draws.
#[derive(IntoElement)]
pub struct TitleBar {
    on_close: Option<Callback<ClickEvent>>,
    /// The names [`Self::labels`] gave; until then, the system's.
    labels: Option<[SharedString; 4]>,
    keys: [bool; 3],
    highlight_on_hover: bool,
    maximized: bool,
    preview: Option<Preview>,
    side: Option<(gpui::Length, AnyElement)>,
    title: Vec<AnyElement>,
    style: gpui::StyleRefinement,
}

impl TitleBar {
    /// GPUI Kit's `title_bar_options`: a title bar the app draws, so [`open_window`](crate::open_window) puts no strip
    /// above the view, and the view puts its own `TitleBar` first in its rows.
    pub fn title_bar_options() -> TitlebarOptions {
        TitlebarOptions {
            appears_transparent: true,
            ..TitlebarOptions::default()
        }
    }

    /// GPUI Kit's `window_options`: [`Self::title_bar_options`] for a window that draws its own `TitleBar`, which moves
    /// the window itself, so the system does not take its presses as its own.
    pub fn window_options() -> WindowOptions {
        WindowOptions {
            titlebar: Some(Self::title_bar_options()),
            app_owns_titlebar_drag: true,
            ..WindowOptions::default()
        }
    }

    /// A strip whose Close control does what the app's Close does ([`Commands::on_close`](crate::app::Commands::on_close)),
    /// which closes the window until the app says otherwise, unless [`Self::on_close_window`] says what it does.
    pub fn new() -> Self {
        Self {
            on_close: None,
            labels: None,
            keys: [true; 3],
            highlight_on_hover: true,
            maximized: false,
            preview: None,
            side: None,
            title: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Stands `content` over a column at the window's left that is `width` wide, after the window's keys where the system
    /// has them there. The line at the column's end goes on up through the strip, and the children begin after it. Two
    /// strips side by side are not one: each lights up by itself, and follows a corner that only one of them stands in.
    #[must_use]
    pub fn side(mut self, width: impl Into<gpui::Length>, content: impl IntoElement) -> Self {
        self.side = Some((width.into(), content.into_any_element()));
        self
    }

    /// Run `close` on the Close control in place of the app's Close, as GPUI Kit's `on_close_window` does: closing a
    /// window is the app's to decide (hide it, ask, quit). saseon draws the control on every system, so it runs on every
    /// system.
    #[must_use]
    pub fn on_close_window(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Box::new(close));
        self
    }

    /// The names the controls are read by and their tips show, in the app's language: Close, Minimize, then the third
    /// key's two, `zoom` while the window does not fill the screen and `restore` while it does. The strip picks one
    /// from the window as it picks the key's sign ([`Self::maximized`]): on macOS Full Screen and Exit Full Screen, the
    /// system's names, and elsewhere Maximize and Restore, which are the names until given.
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

    /// Whether the strip shows the window's keys, as GPUI Kit's: without them it has no bank, as with an empty
    /// [`Self::keys`]; with them it shows all three.
    #[must_use]
    pub fn window_controls(self, visible: bool) -> Self {
        if visible {
            self.keys([WindowKey::Close, WindowKey::Minimize, WindowKey::Zoom])
        } else {
            self.keys([])
        }
    }

    /// Highlight the whole strip under the pointer (the default). Turn this
    /// off for bars with their own surfaces. The keys still light up and
    /// the handle still moves the window.
    #[must_use]
    pub fn highlight_on_hover(mut self, enabled: bool) -> Self {
        self.highlight_on_hover = enabled;
        self
    }

    /// Shows only `keys`, in the system's order whatever order they are given in: a window that never minimises or fills
    /// the screen, such as a picture in picture, leaves those keys out. With none, the strip has no bank.
    #[must_use]
    pub fn keys(mut self, keys: impl IntoIterator<Item = WindowKey>) -> Self {
        self.keys = [false; 3];
        for key in keys {
            self.keys[key as usize] = true;
        }
        self
    }

    /// Shows the sign that restores and fills the strip square under the pointer, as if the window filled the screen.
    /// The strip reads the window itself: for the sign, full screen on macOS and maximized elsewhere; for the fill,
    /// either. This is for a picture of the strip.
    #[must_use]
    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    /// Draws the strip in a picture of a window, as a gallery shows one, not for the window it stands in: Minimize and
    /// the third key call `on_minimize` and `on_zoom`, a press on the strip moves nothing, and on Windows the system
    /// is not handed the keys. The third key's sign follows [`maximized`](Self::maximized) alone.
    #[must_use]
    pub fn preview(
        mut self,
        on_minimize: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        on_zoom: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.preview = Some(Preview {
            on_minimize: Box::new(on_minimize),
            on_zoom: Box::new(on_zoom),
        });
        self
    }
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

/// Its style over saseon's, as GPUI Kit's `TitleBar` takes one: a fill of the app's, a height. A padding at its left or
/// right takes the place of the strip's own there, so a strip that starts beside a column, or whose content may come
/// nearer the cut corner, says how far in its content stands.
impl gpui::Styled for TitleBar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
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
        // What stands in the strip keeps clear of what the frame has in its corners, and takes the room where it has
        // nothing there.
        let frame = crate::window_border::frame_of(window, cx);
        let start = if frame.has_marks() { START } else { BANK_TOP };
        let start = style.padding.left.take().unwrap_or(px(start).into());
        // Where the controls stand and what the third is called are the system's: the one the app runs on.
        let os = system(cx);
        let side = Side::of(os);
        let [close_label, minimize_label, zoom_label, restore_label] =
            self.labels.unwrap_or_else(|| {
                let (zoom, restore) = zoom_names(os);
                [
                    "Close".into(),
                    "Minimize".into(),
                    zoom.into(),
                    restore.into(),
                ]
            });
        let on_close = self.on_close;
        let previewing = self.preview.is_some();
        // On macOS the third key does what the system's green button does: the window fills a space of its own, full
        // screen, and the key brings it back. A double click on the strip still zooms it, as on the system's title bars.
        let (on_minimize, on_zoom): (Callback<ClickEvent>, Callback<ClickEvent>) =
            match self.preview {
                Some(preview) => (preview.on_minimize, preview.on_zoom),
                None => (
                    Box::new(|_, window, _| saseon_core::title_bar::minimize(window)),
                    Box::new(|_, window, _| saseon_core::title_bar::zoom(window)),
                ),
            };
        let filled = !previewing && saseon_core::title_bar::is_zoomed(window);
        // A window that fills its screen has no cut, so neither has the fill under the pointer.
        let square = self.maximized || (!previewing && saseon_core::window::fills_screen(window));
        let corner = if square { 0. } else { frame.corner() };
        let end = px((corner - CLEAR).max(BANK_TOP)).into();
        let end = style.padding.right.take().unwrap_or(end);
        let (zoom_sign, zoom_label) = if self.maximized || filled {
            (IconName::Restore, restore_label)
        } else {
            (IconName::Maximize, zoom_label)
        };
        // The keys stand in the order of the system's own buttons, and those shown take the bank's corners: the first
        // the bottom left, the last the top right.
        let order = match side {
            Side::Start => [WindowKey::Close, WindowKey::Minimize, WindowKey::Zoom],
            Side::End => [WindowKey::Minimize, WindowKey::Zoom, WindowKey::Close],
        };
        let shown: Vec<WindowKey> = order
            .into_iter()
            .filter(|key| self.keys[*key as usize])
            .collect();
        let place = |key: WindowKey| {
            let at = shown
                .iter()
                .position(|shown| *shown == key)
                .expect("only a key shown is placed");
            match (at == 0, at + 1 == shown.len()) {
                (true, true) => Place::Only,
                (true, false) => Place::First,
                (false, true) => Place::Last,
                (false, false) => Place::Middle,
            }
        };
        let mut on_close = Some(on_close);
        let mut on_minimize = Some(on_minimize);
        let mut on_zoom = Some(on_zoom);
        let mut labels = [Some(close_label), Some(minimize_label), Some(zoom_label)];
        let mut bank_keys = Vec::new();
        for key in shown.iter().copied() {
            let label = labels[key as usize].take().expect("each key is shown once");
            let drawn = match key {
                WindowKey::Close => {
                    let on_close = on_close.take().expect("each key is shown once");
                    key_of(
                        "close",
                        IconName::Close,
                        label,
                        place(key),
                        &theme,
                        window,
                        cx,
                    )
                    .on_click(move |event, window, cx| match &on_close {
                        Some(on_close) => on_close(event, window, cx),
                        None => saseon_core::app::close(window, cx),
                    })
                }
                WindowKey::Minimize => {
                    let on_minimize = on_minimize.take().expect("each key is shown once");
                    let minimize = key_of(
                        "minimize",
                        IconName::Minimize,
                        label,
                        place(key),
                        &theme,
                        window,
                        cx,
                    )
                    .on_click(move |event, window, cx| on_minimize(event, window, cx));
                    // Windows clicks this itself, as its own button.
                    #[cfg(windows)]
                    let minimize = if previewing {
                        minimize
                    } else {
                        minimize.window_control_area(gpui::WindowControlArea::Min)
                    };
                    minimize
                }
                WindowKey::Zoom => {
                    let on_zoom = on_zoom.take().expect("each key is shown once");
                    let zoom = key_of("zoom", zoom_sign, label, place(key), &theme, window, cx)
                        .on_click(move |event, window, cx| on_zoom(event, window, cx));
                    // Windows clicks this itself, as its own button: Maximize restores a maximized window and offers
                    // the snap layouts.
                    #[cfg(windows)]
                    let zoom = if previewing {
                        zoom
                    } else {
                        zoom.window_control_area(gpui::WindowControlArea::Max)
                    };
                    zoom
                }
                // A key a later saseon-core adds: drawn once saseon draws it.
                _ => continue,
            };
            if !bank_keys.is_empty() {
                bank_keys.push(
                    div()
                        .flex_none()
                        .w(px(1.))
                        .h_full()
                        .bg(theme.ink())
                        .into_any_element(),
                );
            }
            bank_keys.push(drawn.into_any_element());
        }
        let controls = (!bank_keys.is_empty()).then(|| {
            div()
                .debug_selector(|| "window-bar-keys".to_owned())
                .relative()
                .flex()
                .flex_none()
                .self_start()
                .mt(px(BANK_TOP))
                .h(px(KEY_HEIGHT + 2.))
                .p(px(1.))
                .child(plate(
                    Cut::top_right_and_bottom_left(BANK_CUT),
                    Some(theme.panel()),
                    Some(theme.ink()),
                ))
                .children(bank_keys)
        });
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
        let handle = if previewing {
            handle
        } else {
            handle.window_control_area(gpui::WindowControlArea::Drag)
        };
        let strip = div()
            .debug_selector(|| "window-bar-strip".to_owned())
            .relative()
            .size_full()
            .flex()
            .items_center()
            .pr(end)
            .gap(px(16.))
            .text_color(theme.ink());
        let (before, after) = match side {
            Side::Start => (controls, None),
            Side::End => (None, controls),
        };
        let strip = match self.side {
            None => strip.pl(start).children(before),
            Some((width, content)) => strip.child(
                div()
                    .debug_selector(|| "window-bar-side".to_owned())
                    .flex_none()
                    .w(width)
                    .h_full()
                    .flex()
                    .items_center()
                    .pl(start)
                    .pr(px(BANK_TOP))
                    .gap(px(16.))
                    .border_r_1()
                    .border_color(theme.hair())
                    .children(before)
                    .child(div().flex_1().min_w(px(0.)).child(content)),
            ),
        };
        let strip = strip.child(handle).children(after);
        // The whole strip changes fill as one under the pointer, edge to edge inside the frame's line and along its cut
        // corner; the frame draws its crosshair over it. It goes when the window stops being the active one.
        let hover = self
            .highlight_on_hover
            .then(|| Hover::of("window-bar-hover", window, cx));
        let lit = hover.as_ref().is_some_and(Hover::on);
        let bar = div()
            .id("window-bar")
            .debug_selector(|| "window-bar".to_owned())
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .border_b_1()
            .border_color(theme.hair())
            .refine_style(&style);
        bar.when_some(hover, |bar, hover| hover.listen(bar))
            .when(lit, |bar| {
                let cut = if square {
                    Cut::default()
                } else {
                    Cut::top_right(HOVER_CUT)
                };
                bar.child(
                    div()
                        .debug_selector(|| "window-bar-lit".to_owned())
                        .absolute()
                        .inset_0()
                        .child(plate(cut, Some(theme.panel2()), None)),
                )
            })
            // Off Windows the whole strip but the controls is the handle, its ends too. Pressed, it moves the window;
            // pressed twice, it does what the system does on its own title bars: on macOS, what "Double-click a
            // window's title bar" in the system settings says (Fill, Zoom, Minimize or nothing, never full screen);
            // elsewhere, Maximize.
            .when(saseon_core::title_bar::STRIP_MOVES && !previewing, |bar| {
                bar.on_mouse_down(gpui::MouseButton::Left, |event, window, _| {
                    // A control in the strip that took the press, such as a button or a toolbar, prevents the default:
                    // its click neither moves the window nor counts as a double click on the strip.
                    if !window.default_prevented() {
                        saseon_core::title_bar::press_strip(event.click_count, window);
                    }
                })
            })
            .child(strip)
    }
}

/// What Minimize and the third key do in a picture of a window.
struct Preview {
    on_minimize: Callback<ClickEvent>,
    on_zoom: Callback<ClickEvent>,
}

/// Where a key stands in the bank, which says which of the bank's cut corners its fill follows.
#[derive(Clone, Copy)]
enum Place {
    First,
    Middle,
    Last,
    /// The bank's one key, with both its corners.
    Only,
}

impl Place {
    fn cut(self) -> Cut {
        match self {
            Self::First => Cut::bottom_left(KEY_CUT),
            Self::Middle => Cut::default(),
            Self::Last => Cut::top_right(KEY_CUT),
            Self::Only => Cut::top_right_and_bottom_left(KEY_CUT),
        }
    }
}

/// One control: a key of the bank, its sign engraved in ink at all times. Under the pointer the key lights in ink and
/// its sign turns the panel's colour, and its name shows under it until the key is pressed; held down, it takes the
/// accent. Both go when the window stops being the active one, as when this key has minimised it.
fn key_of(
    name: &'static str,
    sign: IconName,
    label: SharedString,
    place: Place,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    // The key keeps whether it is held and whether the pointer is on it itself, and draws each as a plate of its own.
    let held = window.use_keyed_state(
        ElementId::Name(format!("window-bar-{name}-held").into()),
        cx,
        |_, _| false,
    );
    let is_held = *held.read(cx);
    let hover = Hover::of(
        ElementId::Name(format!("window-bar-{name}-hover").into()),
        window,
        cx,
    );
    let (lit, resting) = (hover.on(), hover.resting());
    let press = {
        let held = held.clone();
        move |_: &gpui::MouseDownEvent, _: &mut Window, cx: &mut App| {
            hold(&held, true, cx);
            // A press on a control is the control's: it does not move the window.
            if !cfg!(windows) {
                cx.stop_propagation();
            }
        }
    };
    let release =
        move |_: &gpui::MouseUpEvent, _: &mut Window, cx: &mut App| hold(&held, false, cx);
    let key = div()
        .id(name)
        .debug_selector(move || format!("window-bar-{name}"))
        .role(Role::Button)
        .aria_label(label.clone())
        .relative()
        .flex_none()
        .w(px(KEY_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, press)
        .on_mouse_up(gpui::MouseButton::Left, release.clone())
        .on_mouse_up_out(gpui::MouseButton::Left, release)
        .when(lit, |key| {
            key.child(
                div()
                    .debug_selector(move || format!("window-bar-{name}-lit"))
                    .absolute()
                    .inset_0()
                    .child(plate(place.cut(), Some(theme.plate()), None)),
            )
        })
        .when(is_held, |key| {
            key.child(plate(place.cut(), Some(theme.accent()), None))
        })
        .child(
            svg()
                .path(sign.path())
                .size(px(SIGN))
                .text_color(if is_held {
                    theme.onaccent()
                } else if lit {
                    theme.onplate()
                } else {
                    theme.ink()
                }),
        );
    tooltip_on(hover.listen(key), label, Placement::Bottom, resting)
}

/// Holds a key down or lets it go, and draws it again when that changes.
fn hold(held: &gpui::Entity<bool>, value: bool, cx: &mut App) {
    held.update(cx, |held, cx| {
        if *held != value {
            *held = value;
            cx.notify();
        }
    });
}

/// A full-width row that changes fill as one when the pointer enters it.
/// Add the title and controls as children. The host owns window dragging and the
/// space for any native buttons, so the strip never takes their clicks.
pub fn strip(theme: &Theme) -> Div {
    Strip::new(theme).build()
}

/// A configurable title strip. Only the background changes opacity.
pub struct Strip {
    theme: Theme,
    rule: bool,
    opacity: f32,
}

impl Strip {
    /// An opaque strip without a bottom border.
    pub fn new(theme: &Theme) -> Self {
        Self {
            theme: *theme,
            rule: false,
            opacity: 1.,
        }
    }

    /// Show a one-pixel rule along the lower edge.
    #[must_use]
    pub fn rule(mut self, visible: bool) -> Self {
        self.rule = visible;
        self
    }

    /// Set the fill opacity for both idle and hover. Check text contrast against the host's backdrop.
    #[must_use]
    pub fn surface_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0., 1.);
        self
    }

    /// The row to populate with your title, status and controls.
    pub fn build(self) -> Div {
        let theme = self.theme;
        div()
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .bg(theme.panel().opacity(self.opacity))
            .text_color(theme.ink())
            .when(self.rule, |bar| bar.border_b_1().border_color(theme.hair()))
            .hover(|style| style.bg(theme.panel2().opacity(self.opacity)))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };

    use gpui::OperatingSystem;

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::window_border::WindowBorder;

    #[derive(Clone, Copy)]
    enum State {
        /// The controls as the system puts them.
        Plain,
        Named,
        /// Close alone, as a picture in picture has it.
        CloseOnly,
        /// Close and Minimize at the end, as a small tool window has them elsewhere.
        NoZoom,
    }

    struct Probe {
        state: State,
        closed: Rc<Cell<usize>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let closed = self.closed.clone();
            let bar = TitleBar::new()
                .on_close_window(move |_, _, _| closed.set(closed.get() + 1))
                .child(static_text("title", "Title", div().child("Title")));
            let bar = match self.state {
                State::Plain => bar,
                State::Named => bar.labels("Fermer", "Réduire", "Agrandir", "Restaurer"),
                State::CloseOnly => bar.keys([WindowKey::Close]),
                State::NoZoom => bar.keys([WindowKey::Close, WindowKey::Minimize]),
            };
            WindowBorder::new()
                .child(bar)
                .child(div().debug_selector(|| "body".to_owned()).flex_1())
        }
    }

    /// Each state on a system: the controls of all three systems are kept, whatever system the test runs on.
    const STATES: [(State, OperatingSystem, &str); 6] = [
        (State::Plain, OperatingSystem::Mac, "start"),
        (State::Plain, OperatingSystem::Windows, "end"),
        (State::Plain, OperatingSystem::Linux, "end_linux"),
        (State::Named, OperatingSystem::Mac, "named"),
        (State::CloseOnly, OperatingSystem::Mac, "close_only"),
        (State::NoZoom, OperatingSystem::Windows, "no_zoom"),
    ];

    const BOXES: [&str; 9] = [
        "window-bar",
        "window-bar-strip",
        "window-bar-close",
        "window-bar-minimize",
        "window-bar-zoom",
        "window-bar-handle",
        "mark",
        "body",
        "tip",
    ];

    #[gpui::test]
    fn the_controls_stand_where_the_system_puts_them_and_close_goes_to_the_app(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (state, os, name) in STATES {
            cx.update(|cx| test::system(cx, os));
            let closed = Rc::new(Cell::new(0));
            let probe_closed = closed.clone();
            let (_, window) = cx.add_window_view(move |_, _| Probe {
                state,
                closed: probe_closed,
            });
            let mut window: VisualTestContext = window.clone();
            window.simulate_resize(size(px(480.), px(200.)));
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &BOXES)
                )
            );
            // Under the pointer, the close ring's name shows under it.
            let at = window
                .debug_bounds("window-bar-close")
                .expect("the close ring is drawn")
                .center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}_close_under_the_pointer"),
                test::boxes(&mut window, &["window-bar-close", "tip"])
            );
            window.simulate_click(at, Modifiers::none());
            assert_eq!(closed.get(), 1, "{name}");
        }
    }

    /// Past the title, at the strip's right end: not in the handle's box, but still the strip's.
    const PAST_THE_TITLE: (f32, f32) = (440., 20.);

    /// Windows moves the window itself from the strip's hit test, so only the other systems press here.
    #[cfg(not(windows))]
    fn press_past_the_title(cx: &mut TestAppContext, click_count: usize) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| test::system(cx, OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|_, _| Probe {
            state: State::Plain,
            closed: Rc::default(),
        });
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.run_until_parked();
        let (x, y) = PAST_THE_TITLE;
        window.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(x), px(y)),
            click_count,
            ..Default::default()
        });
    }

    /// A press anywhere on the strip but a control moves the window. The test window cannot move and says so, which is
    /// how this test sees the move start.
    #[cfg(not(windows))]
    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn a_press_on_the_strip_moves_the_window(cx: &mut TestAppContext) {
        press_past_the_title(cx, 1);
    }

    /// A button in the title takes its press: the window stays where it is, or the test window would say it cannot move,
    /// and the button is clicked, once or twice.
    #[cfg(not(windows))]
    #[gpui::test]
    fn a_press_on_a_button_in_the_strip_is_the_buttons(cx: &mut TestAppContext) {
        struct Tools(Rc<Cell<usize>>);

        impl Render for Tools {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let pressed = self.0.clone();
                TitleBar::new().child(
                    div().debug_selector(|| "tool".to_owned()).child(
                        crate::button::Button::new("tool")
                            .label("Tool")
                            .on_click(move |_, _, _| pressed.set(pressed.get() + 1)),
                    ),
                )
            }
        }

        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| test::system(cx, OperatingSystem::Mac));
        let pressed = Rc::new(Cell::new(0));
        let counted = pressed.clone();
        let (_, window) = cx.add_window_view(move |_, _| Tools(counted));
        window.simulate_resize(size(px(480.), px(200.)));
        window.run_until_parked();
        let at = window
            .debug_bounds("tool")
            .expect("the button is drawn")
            .center();
        for click_count in [1, 2] {
            window.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                click_count,
                ..Default::default()
            });
            window.simulate_event(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                click_count,
                ..Default::default()
            });
        }
        assert_eq!(pressed.get(), 2);
    }

    /// The second press of a double click asks the system what its title bars do then, and does not move the window.
    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn a_double_click_on_the_strip_does_what_the_system_does(cx: &mut TestAppContext) {
        press_past_the_title(cx, 2);
    }

    /// On macOS the third key fills a space of its own with the window, full screen, as the system's green button does,
    /// and brings it back; a double click on the strip zooms it instead.
    #[cfg(target_os = "macos")]
    #[gpui::test]
    fn the_third_key_makes_the_window_full_screen_and_back(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| test::system(cx, OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|_, _| Probe {
            state: State::Plain,
            closed: Rc::default(),
        });
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.run_until_parked();
        let at = window
            .debug_bounds("window-bar-zoom")
            .expect("the third key is drawn")
            .center();
        window.simulate_accessibility_activation();
        for full_screen in [true, false] {
            window.simulate_click(at, Modifiers::none());
            window.run_until_parked();
            assert_eq!(
                window.update(|window, _| window.is_fullscreen()),
                full_screen
            );
            // The key is read by what it does now: the system's names.
            window.refresh().expect("the test window is open");
            window.run_until_parked();
            let tree = test::a11y_tree(&mut window);
            assert_eq!(tree.contains("Exit Full Screen"), full_screen, "{tree}");
            assert_eq!(tree.contains("\"Full Screen\""), !full_screen, "{tree}");
        }
    }

    /// A picture of a window that fills the screen reads the third key by the name that brings it back.
    #[gpui::test]
    fn the_third_key_of_a_window_that_fills_the_screen_is_read_by_its_way_back(
        cx: &mut TestAppContext,
    ) {
        struct Picture;
        impl Render for Picture {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                TitleBar::new()
                    .preview(|_, _, _| {}, |_, _, _| {})
                    .labels("Fermer", "Réduire", "Agrandir", "Restaurer")
                    .maximized(true)
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Picture);
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.simulate_accessibility_activation();
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(tree.contains("Restaurer"), "{tree}");
        assert!(!tree.contains("Agrandir"), "{tree}");
    }

    /// In a picture of a window the keys call the app, not the window, and a press on the strip moves nothing: the test
    /// window cannot move or minimise and would say so.
    #[gpui::test]
    fn a_preview_calls_the_app_and_leaves_the_window_alone(cx: &mut TestAppContext) {
        struct Picture {
            calls: Rc<std::cell::RefCell<Vec<&'static str>>>,
        }

        impl Render for Picture {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let call = |name| {
                    let calls = self.calls.clone();
                    move |_: &ClickEvent, _: &mut Window, _: &mut App| calls.borrow_mut().push(name)
                };
                WindowBorder::new()
                    .child(
                        TitleBar::new()
                            .on_close_window(call("close"))
                            .preview(call("minimize"), call("zoom"))
                            .child(static_text("title", "Title", div().child("Title"))),
                    )
                    .child(div().flex_1())
            }
        }

        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let calls = Rc::default();
        let picture_calls = Rc::clone(&calls);
        let (_, window) = cx.add_window_view(move |_, _| Picture {
            calls: picture_calls,
        });
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.run_until_parked();
        for selector in ["window-bar-minimize", "window-bar-zoom", "window-bar-close"] {
            let at = window
                .debug_bounds(selector)
                .expect("the key is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
            window.run_until_parked();
        }
        assert_eq!(*calls.borrow(), ["minimize", "zoom", "close"]);
        assert!(!window.update(|window, _| window.is_fullscreen()));
        let (x, y) = PAST_THE_TITLE;
        for click_count in [1, 2] {
            window.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position: point(px(x), px(y)),
                click_count,
                ..Default::default()
            });
        }
    }

    #[gpui::test]
    fn a_key_lights_up_on_an_unlit_strip(cx: &mut TestAppContext) {
        struct Keys;
        impl Render for Keys {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                TitleBar::new().highlight_on_hover(false)
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| test::system(cx, OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|_, _| Keys);
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        let key = window
            .debug_bounds("window-bar-minimize")
            .expect("Minimize is visible");
        window.simulate_mouse_move(key.center(), None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("window-bar-minimize-lit").is_some());
        assert!(window.debug_bounds("window-bar-lit").is_none());
        window.deactivate_window();
        window.run_until_parked();
        assert!(window.debug_bounds("window-bar-minimize-lit").is_none());
    }

    /// A press on Minimize puts its name away at once, and when the window is minimised, which makes it no longer the
    /// active one and sends no pointer move, the strip and the key let go of the pointer too: the window comes back with
    /// nothing lit and no name. The test window cannot minimise, so the strip is a preview and the test takes the window
    /// out of the front as the system does.
    #[gpui::test]
    fn minimising_leaves_no_name_and_nothing_lit(cx: &mut TestAppContext) {
        struct Picture {
            minimised: Rc<Cell<usize>>,
        }

        impl Render for Picture {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let minimised = self.minimised.clone();
                WindowBorder::new()
                    .child(
                        TitleBar::new()
                            .on_close_window(|_, _, _| {})
                            .preview(
                                move |_, _, _| minimised.set(minimised.get() + 1),
                                |_, _, _| {},
                            )
                            .child(static_text("title", "Title", div().child("Title"))),
                    )
                    .child(div().flex_1())
            }
        }

        const SEEN: [&str; 4] = [
            "window-bar-lit",
            "window-bar-minimize",
            "window-bar-minimize-lit",
            "tip",
        ];

        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| test::system(cx, OperatingSystem::Mac));
        let minimised = Rc::new(Cell::new(0));
        let picture_minimised = minimised.clone();
        let (_, window) = cx.add_window_view(move |_, _| Picture {
            minimised: picture_minimised,
        });
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(480.), px(200.)));
        // The test window opens in the back; a person's is in front.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        let at = window
            .debug_bounds("window-bar-minimize")
            .expect("the key is drawn")
            .center();
        let mut steps = String::new();
        let mut step = |name: &str, window: &mut VisualTestContext| {
            window.run_until_parked();
            for line in [name, &test::boxes(window, &SEEN)] {
                steps.push_str(line);
                steps.push('\n');
            }
            (
                window.debug_bounds("window-bar-lit").is_some(),
                window.debug_bounds("window-bar-minimize-lit").is_some(),
                window.debug_bounds("tip").is_some(),
            )
        };

        window.simulate_mouse_move(at, None, Modifiers::none());
        assert_eq!(step("under the pointer", &mut window), (true, true, true));
        window.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        assert_eq!(step("pressed", &mut window), (true, true, false));
        window.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        assert_eq!(minimised.get(), 1, "the key was clicked");
        assert_eq!(step("clicked", &mut window), (true, true, false));
        window.deactivate_window();
        assert_eq!(step("minimised", &mut window), (false, false, false));
        window.update(|window, _| window.activate_window());
        assert_eq!(step("back", &mut window), (false, false, false));
        insta::assert_snapshot!("minimised", steps);
    }

    #[test]
    fn the_strip_changes_fill_as_one_and_the_rings_show_their_signs_under_the_pointer() {
        for (look, look_name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| {
                cx.set_global(theme);
                test::system(cx, OperatingSystem::Mac);
            });
            let mut frames = String::new();
            // The close key's centre is 1px of line, 20px, 1px of the bank's line and 15px from the window's left, and
            // 1px of line, 8px, 1px and 11px down.
            for (step, x, y, held) in [
                ("idle", 240., 120., false),
                ("strip", 240., 20., false),
                ("minimize", 68., 21., false),
                ("close", 37., 21., false),
                ("held", 68., 21., true),
                ("leave", 240., 120., false),
            ] {
                let frame = scene.draw_after(
                    size(px(480.), px(200.)),
                    |_, cx| {
                        cx.new(|_| Probe {
                            state: State::Plain,
                            closed: Rc::default(),
                        })
                    },
                    |window, cx| {
                        let position = point(px(x), px(y));
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position,
                                ..Default::default()
                            }),
                            cx,
                        );
                        if held {
                            window.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    button: MouseButton::Left,
                                    position,
                                    click_count: 1,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    },
                );
                let strip = if y < 40. {
                    theme.panel2()
                } else {
                    theme.panel()
                };
                assert!(frame.contains(&test::hex(strip)), "{step}: {frame}");
                // The key under the pointer lights in ink, and the key held down takes the accent; the strip does
                // neither. A press on a key stays the key's, or the test window, which cannot move, would fail.
                let filled = |color, key: &str| {
                    let fill = format!("path  {} ", test::hex(color));
                    frame
                        .lines()
                        .any(|line| line.starts_with(&fill) && line.contains(key))
                };
                let (minimize, close) = ("53,10 30x22", "22,10 30x22");
                assert_eq!(
                    filled(theme.plate(), minimize),
                    matches!(step, "minimize" | "held"),
                    "{step}: {frame}"
                );
                assert_eq!(
                    filled(theme.plate(), close),
                    step == "close",
                    "{step}: {frame}"
                );
                assert_eq!(filled(theme.accent(), minimize), held, "{step}: {frame}");
                frames.push_str(step);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{look_name}"), frames);
        }
    }

    /// GPUI Kit's `window_controls` shows the three keys or none, as `keys` does, and the strip is Kit's height.
    #[test]
    fn window_controls_shows_all_the_keys_or_none() {
        struct Strip(fn(TitleBar) -> TitleBar);

        impl Render for Strip {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                (self.0)(TitleBar::new().on_close_window(|_, _, _| {})).child(static_text(
                    "title",
                    "Title",
                    div().child("Title"),
                ))
            }
        }

        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let mut draw = |keys: fn(TitleBar) -> TitleBar| {
            scene.draw(size(px(480.), TITLE_BAR_HEIGHT), move |_, cx| {
                cx.new(|_| Strip(keys))
            })
        };
        let shown = draw(|bar| bar.window_controls(true));
        assert_eq!(shown, draw(|bar| bar));
        let hidden = draw(|bar| bar.window_controls(false));
        assert_eq!(hidden, draw(|bar| bar.keys([])));
        assert_ne!(hidden, shown);
    }

    /// The strip keeps its content clear of the cut corner and its keys clear of the crosshair, and takes that room where
    /// the window has neither. What stands over a column ends where the column does.
    #[gpui::test]
    fn the_strip_makes_room_for_what_the_window_has_in_its_corners(cx: &mut TestAppContext) {
        struct Over;

        impl Render for Over {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                TitleBar::new().side(px(260.), div())
            }
        }

        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::test::system(cx, OperatingSystem::Mac);
        });
        for (plain, start, end) in [(false, START, 28.), (true, BANK_TOP, BANK_TOP)] {
            let (_, window) = cx.add_window_view(move |window, cx| {
                crate::window_border::frame(window, cx);
                crate::window_border::set_window_border(window, cx, move |border| {
                    if plain {
                        border.cut(Cut::default()).marks(false)
                    } else {
                        border
                    }
                });
                Over
            });
            window.simulate_resize(size(px(700.), px(200.)));
            window.run_until_parked();
            let mut at = |name| window.debug_bounds(name).expect("it is drawn");
            let (strip, side) = (at("window-bar-strip"), at("window-bar-side"));
            assert_eq!(at("window-bar-keys").left() - strip.left(), px(start));
            assert_eq!(side.right() - strip.left(), px(260.));
            let handle = at("window-bar-handle");
            assert_eq!(strip.right() - handle.right(), px(end));
            assert_eq!(handle.left() - side.right(), px(16.));
        }
    }

    /// A padding the app gives stands in place of the strip's own, not beside it.
    #[gpui::test]
    fn a_padding_takes_the_place_of_the_strips_own(cx: &mut TestAppContext) {
        struct Padded(bool);

        impl Render for Padded {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let bar = TitleBar::new().window_controls(false);
                if self.0 {
                    bar.pl(px(0.)).pr(px(12.))
                } else {
                    bar
                }
            }
        }

        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (padded, left, right) in [(false, START, WINDOW_CUT - CLEAR), (true, 0., 12.)] {
            let (_, window) = cx.add_window_view(move |_, _| Padded(padded));
            window.simulate_resize(size(px(480.), px(200.)));
            window.run_until_parked();
            let handle = window
                .debug_bounds("window-bar-handle")
                .expect("the handle is drawn");
            assert_eq!(handle.left(), px(left));
            assert_eq!(handle.right(), px(480. - right));
        }
    }

    /// A window that fills its screen has no cut, and neither has the strip's fill under the pointer: in a picture of
    /// one, as here, and in a window that is maximized or full screen, which the strip reads itself.
    #[test]
    fn the_strip_of_a_window_that_fills_its_screen_fills_square() {
        struct Picture;

        impl Render for Picture {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                WindowBorder::new()
                    .maximized(true)
                    .child(
                        TitleBar::new()
                            .on_close_window(|_, _, _| {})
                            .preview(|_, _, _| {}, |_, _, _| {})
                            .maximized(true)
                            .child(static_text("title", "Title", div().child("Title"))),
                    )
                    .child(div().flex_1())
            }
        }

        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| {
            cx.set_global(theme);
            test::system(cx, OperatingSystem::Windows);
        });
        let frame = scene.draw_after(
            size(px(480.), px(200.)),
            |_, cx| cx.new(|_| Picture),
            |window, cx| {
                window.dispatch_event(
                    PlatformInput::MouseMove(MouseMoveEvent {
                        position: point(px(240.), px(20.)),
                        ..Default::default()
                    }),
                    cx,
                );
            },
        );
        let fill = format!("path  {} ", test::hex(theme.panel2()));
        let strip = frame
            .lines()
            .find(|line| line.starts_with(&fill))
            .expect("the strip is filled under the pointer");
        assert!(strip.ends_with("corners 1,1 479,1 479,40 1,40"), "{frame}");
        insta::assert_snapshot!(frame);
    }
}

#[cfg(test)]
mod strip_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, MouseMoveEvent, PlatformInput, Render,
        TestAppContext, VisualTestContext, Window, point, px, size,
    };

    use super::*;
    use crate::a11y::static_text;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            strip(cx.theme())
                .debug_selector(|| "bar".into())
                .h(px(40.))
                .justify_center()
                .child(static_text("name", "Example", div().child("Example")))
        }
    }

    #[gpui::test]
    fn hovering_preserves_the_label_and_bounds(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(200.), px(80.)));
        for (state, y) in [("idle", 60.), ("hover", 20.), ("leave", 60.)] {
            window.simulate_mouse_move(point(px(100.), px(y)), None, gpui::Modifiers::none());
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{state}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &["bar"])
                )
            );
        }
    }

    #[test]
    fn the_whole_strip_changes_fill_and_changes_back() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let mut frames = String::new();
            for (state, x, y) in [
                ("idle", 5., 60.),
                ("edge", 5., 20.),
                ("label", 100., 20.),
                ("leave", 100., 60.),
            ] {
                let frame = scene.draw_after(
                    size(px(200.), px(80.)),
                    |_, cx| cx.new(|_| Probe),
                    |window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position: point(px(x), px(y)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                let fill = if y < 40. {
                    theme.panel2()
                } else {
                    theme.panel()
                };
                assert!(frame.contains(&test::hex(fill)), "{state}: {frame}");
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }
}
