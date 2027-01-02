//! A square of colour that opens a palette under it to choose another, with the colour's hex code to type.
//!
//! A press on the square, or Return or Space while it has the focus, opens the palette and puts the focus in the hex
//! field; a press on a colour, or Return or Space on one, chooses it and closes the palette, and so does Return in the
//! field. The app is told with [`ColorPickerEvent::Change`]. Escape closes the palette with nothing new chosen.
//!
//! The palette is the app's colours first ([`ColorPicker::featured_colors`]), then saseon's own: twelve of
//! [`palettes`](crate::theme::palettes) at three shades.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, Window};
//! use saseon::color_picker::{ColorPicker, ColorPickerState};
//!
//! struct View {
//!     tag: Entity<ColorPickerState>,
//! }
//!
//! impl View {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         Self { tag: cx.new(|cx| ColorPickerState::new(window, cx)) }
//!     }
//!
//!     fn draw(&self) -> impl IntoElement {
//!         ColorPicker::new(&self.tag).label("Tag colour")
//!     }
//! }
//! ```

use gpui::{
    AnyElement, App, ElementId, Entity, Focusable as _, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    anchored, deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{ColorSwatch, StyledExt as _};

pub use gpui_base::{ColorPickerEvent, ColorPickerState, HslaSliders};

use crate::button::height;
use crate::draw::{Cut, Fade, focus_ring, focus_visible};
use crate::input::Input;
use crate::popover::{GAP, floating};
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::palettes::{
    AMBER, BLUE, COOL_GREY, EMERALD, GREEN, ICE, LEAF, MINT, ORANGE, RED, ROSE, YELLOW,
};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Palette, Shade, Theme, Tone, floats};
use crate::{Disableable, Sizable, component::Size};

/// saseon's palettes the picker offers, round the colour wheel and then grey.
const HUES: [&Palette; 12] = [
    &RED, &ROSE, &ORANGE, &AMBER, &YELLOW, &LEAF, &GREEN, &EMERALD, &MINT, &ICE, &BLUE, &COOL_GREY,
];

/// The shades of each, a row each: light, middle and dark.
const SHADES: [Shade; 3] = [Shade::S300, Shade::S500, Shade::S700];

/// The side of a colour in the palette.
const SWATCH: f32 = 20.;

/// A colour picker: the square of a [`ColorPickerState`]'s colour, and its palette under it while it is open.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    state: Entity<ColorPickerState>,
    size: Size,
    disabled: bool,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    featured: Vec<Hsla>,
    field: bool,
    placeholder: Option<SharedString>,
    style: StyleRefinement,
}

impl ColorPicker {
    /// A picker of `state`'s colour.
    pub fn new(state: &Entity<ColorPickerState>) -> Self {
        Self {
            id: ("color-picker", state.entity_id()).into(),
            state: state.clone(),
            size: Size::default(),
            disabled: false,
            label: None,
            accessibility_label: None,
            featured: Vec::new(),
            field: false,
            placeholder: None,
            style: StyleRefinement::default(),
        }
    }

    /// The app's own colours, a row of them over saseon's palette.
    #[must_use]
    pub fn featured_colors(mut self, colors: Vec<Hsla>) -> Self {
        self.featured = colors;
        self
    }

    /// Words beside the square, and its name to a screen reader unless it has its own.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The square's name to a screen reader.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

/// GPUI Kit's `ColorSelect`: a [`ColorPicker`] drawn as a framed field for a form, as tall and as framed as the
/// inputs and selects beside it: a square of the colour, its hex code and a chevron, or [`Self::placeholder`] muted
/// while no colour is chosen. A press anywhere on it opens the same palette.
#[derive(IntoElement)]
pub struct ColorSelect {
    picker: ColorPicker,
}

impl ColorSelect {
    /// A field of `state`'s colour.
    pub fn new(state: &Entity<ColorPickerState>) -> Self {
        let mut picker = ColorPicker::new(state);
        picker.id = ("color-select", state.entity_id()).into();
        picker.field = true;
        Self { picker }
    }

    /// The app's own colours, a row of them over saseon's palette.
    #[must_use]
    pub fn featured_colors(mut self, colors: Vec<Hsla>) -> Self {
        self.picker = self.picker.featured_colors(colors);
        self
    }

    /// The words shown, muted, while no colour is chosen; its name to a screen reader too, unless it has its own.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.picker.placeholder = Some(placeholder.into());
        self
    }

    /// The field's name to a screen reader.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.picker = self.picker.accessibility_label(label);
        self
    }
}

impl Sizable for ColorSelect {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.picker = self.picker.with_size(size);
        self
    }
}

impl Disableable for ColorSelect {
    fn disabled(mut self, disabled: bool) -> Self {
        self.picker = self.picker.disabled(disabled);
        self
    }
}

impl Styled for ColorSelect {
    fn style(&mut self) -> &mut StyleRefinement {
        self.picker.style()
    }
}

impl gpui::Focusable for ColorSelect {
    fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        self.picker.focus_handle(cx)
    }
}

impl RenderOnce for ColorSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.picker.render(window, cx)
    }
}

/// The focus of its state, as GPUI Kit's.
impl gpui::Focusable for ColorPicker {
    fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        self.state.read(cx).focus_handle(cx)
    }
}

/// `color`'s hex code, upper case, as the hex field writes it: `#RRGGBB`, or `#RRGGBBAA` when it is not opaque.
fn hex_code(color: Hsla) -> String {
    let rgba = gpui::Rgba::from(color);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "each channel is clamped to 0..=1 first, so its byte is 0..=255"
    )]
    let byte = |channel: f32| (channel.clamp(0., 1.) * 255.).round() as u8;
    let (r, g, b, a) = (byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a));
    if a == u8::MAX {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    }
}

impl Sizable for ColorPicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Disableable for ColorPicker {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for ColorPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Opens or closes `state`'s palette, and puts the focus in its hex field or back on the square.
fn set_open(state: &Entity<ColorPickerState>, open: bool, window: &mut Window, cx: &mut App) {
    let focus = state.update(cx, |state, cx| {
        state.set_open(open, cx);
        if open {
            state.hex_input().focus_handle(cx)
        } else {
            state.focus_handle(cx)
        }
    });
    window.defer(cx, move |window, cx| focus.focus(window, cx));
}

/// The colours of a row, each a swatch that shows `state`'s colour while the pointer is on it and chooses it when
/// pressed.
fn row(
    state: &Entity<ColorPickerState>,
    name: &'static str,
    colors: impl IntoIterator<Item = Hsla>,
    chosen: Option<Hsla>,
    theme: &Theme,
) -> AnyElement {
    let theme = *theme;
    div()
        .flex()
        .gap(unit(4.))
        .children(colors.into_iter().enumerate().map(|(at, color)| {
            let hovered = state.clone();
            let clicked = state.clone();
            let selected = chosen == Some(color);
            ColorSwatch::new((name, at), color)
                .selected(selected)
                .size(unit(SWATCH))
                .bg(color)
                .border_1()
                .border_color(theme.hair())
                .cursor_pointer()
                .when(selected, |swatch| {
                    swatch.child(
                        div()
                            .absolute()
                            .inset(unit(-3.))
                            .border_2()
                            .border_color(theme.ink()),
                    )
                })
                .relative()
                .on_hover(move |color, hovered_now, window, cx| {
                    hovered.update(cx, |state, cx| {
                        if hovered_now {
                            state.preview_color(color, window, cx);
                        } else {
                            state.clear_preview(window, cx);
                        }
                    });
                })
                .on_click(move |color, _, window, cx| {
                    clicked.update(cx, |state, cx| state.select_color(color, window, cx));
                    set_open(&clicked, false, window, cx);
                })
                .into_any_element()
        }))
        .into_any_element()
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (open, focus, shown, chosen, hex) = {
            let state = self.state.read(cx);
            (
                state.is_open() && !self.disabled,
                state.focus_handle(cx),
                state.displayed_color(),
                state.value(),
                state.hex_input().clone(),
            )
        };
        let side = height(self.size);
        let keyboard = focus_visible(&focus, window);
        let focused = focus.is_focused(window) || open;
        let disabled = self.disabled;
        let toggle = self.state.clone();
        let square = if self.field {
            let small = side < 36.;
            div()
                .relative()
                .flex()
                .items_center()
                .gap(unit(8.))
                .w_full()
                .h(sized(self.size, side))
                .pl(unit(if small { 8. } else { 12. }))
                .pr(unit(if small { 4. } else { 8. }))
                .bg(theme.panel())
                .border_1()
                .rounded(crate::draw::field_radius(cx))
                .border_color(theme.field_edge(focused))
                .font_family(crate::theme::SANS)
                .text_size(unit(if small { 12. } else { 14. }))
                .line_height(unit(if small { 16. } else { 20. }))
                .child(
                    div()
                        .flex_none()
                        .size(unit(if small { 12. } else { 16. }))
                        .border_1()
                        .border_color(theme.hair())
                        .when_some(shown, gpui::Styled::bg),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .map(|words| match shown {
                            Some(color) => words.text_color(theme.ink()).child(hex_code(color)),
                            None => words
                                .text_color(theme.muted())
                                .children(self.placeholder.clone()),
                        }),
                )
                .child(
                    gpui::svg()
                        .flex_none()
                        .path(
                            if open {
                                crate::icon::IconName::ChevronUp
                            } else {
                                crate::icon::IconName::ChevronDown
                            }
                            .path(),
                        )
                        .size(unit(16.))
                        .text_color(theme.muted()),
                )
                .when(keyboard && !theme.is_quiet(), |field| {
                    field.child(focus_ring(Cut::default(), theme.ring()))
                })
                .into_any_element()
        } else {
            div()
                .relative()
                .flex_none()
                .size(sized(self.size, side))
                .p(unit(4.))
                .bg(theme.panel())
                .border_1()
                .rounded(crate::draw::field_radius(cx))
                .border_color(theme.field_edge(focused))
                .child(
                    div()
                        .size_full()
                        .border_1()
                        .border_color(theme.hair())
                        .when_some(shown, gpui::Styled::bg),
                )
                .when(keyboard && !theme.is_quiet(), |square| {
                    square.child(focus_ring(Cut::default(), theme.ring()))
                })
                .into_any_element()
        };
        let field = self.field;
        let popup = open.then(|| {
            let theme = theme.floating();
            let outside = self.state.clone();
            let mut rows = Vec::new();
            if !self.featured.is_empty() {
                rows.push(row(
                    &self.state,
                    "featured",
                    self.featured.iter().copied(),
                    chosen,
                    &theme,
                ));
            }
            for (at, shade) in SHADES.into_iter().enumerate() {
                let name = ["light", "middle", "dark"][at];
                rows.push(row(
                    &self.state,
                    name,
                    HUES.iter().map(|palette| palette.shade(shade).to_hsla()),
                    chosen,
                    &theme,
                ));
            }
            div().absolute().top_full().left_0().child(
                deferred(
                    anchored().snap_to_window_with_margin(px(8.)).child(
                        div().mt(unit(GAP)).child(floats(
                            floating(&theme, cx).child(
                                div()
                                    .id("palette")
                                    .occlude()
                                    .on_mouse_down_out(move |_, window, cx| {
                                        set_open(&outside, false, window, cx);
                                    })
                                    .flex()
                                    .flex_col()
                                    .gap(unit(8.))
                                    .p(unit(12.))
                                    .children(rows)
                                    .child(Input::new(&hex).with_size(Size::Small)),
                            ),
                        )),
                    ),
                )
                .with_priority(1),
            )
        });
        let opening = self.state.clone();
        let keys = self.state.clone();
        let name = self
            .accessibility_label
            .or_else(|| self.label.clone())
            .or_else(|| self.placeholder.clone().filter(|_| field));
        gpui_base::ColorPicker::new(self.id)
            .open(open)
            .disabled(disabled)
            .track_focus(&focus)
            .when_some(name, gpui_base::ColorPicker::accessibility_label)
            .on_open_change(move |open, window, cx| set_open(&opening, open, window, cx))
            .on_key_down(move |event, window, cx| {
                // Return and Space open the palette from the square; inside it they choose a colour.
                let key = event.keystroke.key.as_str();
                if !disabled
                    && !open
                    && matches!(key, "enter" | "space")
                    && keys.read(cx).focus_handle(cx).is_focused(window)
                {
                    set_open(&keys, true, window, cx);
                    cx.stop_propagation();
                }
            })
            .when(!disabled, |picker| {
                picker
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        // A press outside the open palette has closed it already: this press does not open it again.
                        if toggle.read(cx).is_open() == open {
                            set_open(&toggle, !open, window, cx);
                        }
                    })
            })
            .when(disabled, |picker| picker.fade(Fade::Disabled))
            .relative()
            .flex()
            .items_center()
            .gap(unit(8.))
            .when(field, Styled::w_full)
            .refine_style(&self.style)
            .child(square)
            .when_some(self.label, |picker, label| {
                picker.child(div().step(Step::Body).tone(Tone::Ink, &theme).child(label))
            })
            .children(popup)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};
    use saseon_kit::test::TestWindowExt as _;

    use super::*;
    use crate::theme::{Scheme, ThemeMode};

    /// A chosen colour with a label, an empty one, a small one, and one open over its palette with the app's colours.
    struct Probe {
        chosen: Entity<ColorPickerState>,
        empty: Entity<ColorPickerState>,
        small: Entity<ColorPickerState>,
        open: Entity<ColorPickerState>,
        changed: usize,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let blue = BLUE.shade(Shade::S500).to_hsla();
            let chosen = cx.new(|cx| ColorPickerState::new(window, cx).default_value(blue));
            let empty = cx.new(|cx| ColorPickerState::new(window, cx));
            let small = cx.new(|cx| ColorPickerState::new(window, cx).default_value(blue));
            let open = cx.new(|cx| {
                let mut state = ColorPickerState::new(window, cx).default_value(blue);
                state.set_open(true, cx);
                state
            });
            cx.subscribe(&empty, |probe: &mut Self, _, _: &ColorPickerEvent, _| {
                probe.changed += 1;
            })
            .detach();
            Self {
                chosen,
                empty,
                small,
                open,
                changed: 0,
            }
        }
    }

    /// A box holding `picker`, found by `name`.
    fn probe(name: &'static str, picker: ColorPicker) -> impl IntoElement {
        div().debug_selector(move || name.into()).child(picker)
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .items_start()
                .gap(px(16.))
                .p(px(8.))
                .bg(cx.theme().ground())
                .child(probe("chosen", ColorPicker::new(&self.chosen).label("Tag")))
                .child(probe(
                    "empty",
                    ColorPicker::new(&self.empty).accessibility_label("Highlight"),
                ))
                .child(probe("small", ColorPicker::new(&self.small).small()))
                .child(probe(
                    "open",
                    ColorPicker::new(&self.open)
                        .accessibility_label("Open")
                        .featured_colors(vec![cx.theme().accent(), cx.theme().ink()]),
                ))
        }
    }

    crate::test::states!(
        Probe::new,
        (560., 260.),
        ["chosen", "empty", "small", "open"]
    );

    /// GPUI Kit's `ColorSelect`: a chosen colour's field, an empty one with its placeholder, and a small one.
    mod select {
        use gpui::{
            AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _,
            Render, Styled as _, Window, div, px,
        };

        use super::super::{ColorPickerState, ColorSelect};
        use crate::Sizable as _;
        use crate::theme::palettes::BLUE;
        use crate::theme::{ActiveTheme as _, Shade};

        struct Probe {
            chosen: gpui::Entity<ColorPickerState>,
            empty: gpui::Entity<ColorPickerState>,
            small: gpui::Entity<ColorPickerState>,
        }

        impl Probe {
            fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
                let blue = BLUE.shade(Shade::S500).to_hsla();
                Self {
                    chosen: cx.new(|cx| ColorPickerState::new(window, cx).default_value(blue)),
                    empty: cx.new(|cx| ColorPickerState::new(window, cx)),
                    small: cx.new(|cx| ColorPickerState::new(window, cx).default_value(blue)),
                }
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .w(px(240.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(8.))
                    .bg(cx.theme().ground())
                    .child(
                        div()
                            .debug_selector(|| "chosen".into())
                            .child(ColorSelect::new(&self.chosen)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "empty".into())
                            .child(ColorSelect::new(&self.empty).placeholder("Pick a colour")),
                    )
                    .child(
                        div()
                            .debug_selector(|| "small".into())
                            .child(ColorSelect::new(&self.small).small()),
                    )
            }
        }

        crate::test::states!(Probe::new, (260., 140.), ["chosen", "empty", "small"]);

        #[test]
        fn a_colour_is_written_by_its_hex_code() {
            assert_eq!(
                super::super::hex_code(gpui::hsla(0., 1., 0.5, 1.)),
                "#FF0000"
            );
            assert_eq!(
                super::super::hex_code(gpui::hsla(0., 0., 1., 0.5)),
                "#FFFFFF80"
            );
        }
    }

    #[gpui::test]
    fn return_opens_the_palette_and_space_chooses_a_colour(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(crate::Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(560.), px(260.)));
        window.run_until_parked();
        let empty = probe.read_with(&window, |probe, _| probe.empty.clone());
        for key in ["tab", "tab", "enter"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(empty.read_with(&window, |state, _| state.is_open()));
        // The hex field is the palette's last stop: Shift-Tab goes back to the last colour.
        for key in ["shift-tab", "space"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        assert!(!empty.read_with(&window, |state, _| state.is_open()));
        assert_eq!(probe.read_with(&window, |probe, _| probe.changed), 1);
    }
}
