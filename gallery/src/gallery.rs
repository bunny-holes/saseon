//! The one view: a header, then a card for each part of the line language.

use gpui::{
    Context, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};
use saseon::assets::Icon;
use saseon::draw::{
    Border, Corner, Cut, NewRing, edged_plate, empty_ring, hatch, live_ring, marks_inside_plate,
    offline_ring, plate,
};
use saseon::text::micro;
use saseon::theme::{DISPLAY, MONO, SANS, Theme};
use saseon::ui::ask_dialog::{AskDialog, Question};
use saseon::ui::option_row::OptionRow;
use saseon::ui::tip::TipLabel;
use saseon::ui::toast::Toast;
use saseon::ui::toggle::Toggle;

/// The platform the gallery was built for, as its header names it: in capitals, as a micro line shows it.
const PLATFORM: &str = if cfg!(target_family = "wasm") {
    "WEB"
} else if cfg!(target_os = "ios") {
    "IOS"
} else if cfg!(target_os = "macos") {
    "MACOS"
} else if cfg!(target_os = "windows") {
    "WINDOWS"
} else {
    "LINUX"
};

const PADDING: f32 = 28.;
const GAP: f32 = 24.;
/// A card's width before it grows into the room left in its row: two side by side in a desktop window, one on a phone.
const CARD_BASIS: f32 = 400.;
const CARD_PADDING: f32 = 18.;
const CARD_CUT: f32 = 12.;
const SWATCH: (f32, f32) = (68., 40.);
const TILE: (f32, f32) = (120., 80.);
const RING: f32 = 36.;
const ICON: f32 = 20.;

/// Every part of saseon, in the theme the window's look takes.
pub(crate) struct Gallery;

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        // What the status bar and the home indicator cover on a phone; nothing on a desktop.
        let safe = window.insets().safe_area;
        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .bg(theme.ground)
            .text_color(theme.ink)
            .font_family(SANS)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .pt(px(PADDING) + safe.top)
                    .pr(px(PADDING) + safe.right)
                    .pb(px(PADDING) + safe.bottom)
                    .pl(px(PADDING) + safe.left)
                    .child(header(theme))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(GAP))
                            .child(card("COLOUR", tokens(theme), theme))
                            .child(card("TYPE", type_specimen(theme), theme))
                            .child(card("DRAWING", drawing(theme), theme))
                            .child(card("CONTROLS", controls(), theme))
                            .child(card("ICONS", icons(theme), theme))
                            .child(card("ASK", ask(), theme)),
                    ),
            )
    }
}

fn header(theme: Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .child(
                    div()
                        .relative()
                        .px(px(14.))
                        .py(px(4.))
                        .child(plate(Cut::bottom_right(10.), Some(theme.accent), None))
                        .child(
                            div()
                                .font_family(DISPLAY)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(26.))
                                .line_height(px(34.))
                                .text_color(theme.onaccent)
                                .child("SASEON"),
                        ),
                )
                .child(micro("A LINE LANGUAGE FOR GPUI").text_color(theme.muted)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(micro(PLATFORM).text_color(theme.ink))
                .child(live_ring(20., theme.accent)),
        )
}

/// A box with its name over what it shows.
fn card(title: &str, body: impl IntoElement, theme: Theme) -> impl IntoElement {
    div()
        .relative()
        .flex_grow(1.)
        .flex_basis(px(CARD_BASIS))
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(CARD_PADDING))
        .child(plate(
            Cut::bottom_right(CARD_CUT),
            Some(theme.panel),
            Some(theme.hair),
        ))
        .child(micro(title).text_color(theme.muted))
        .child(body)
}

fn tokens(theme: Theme) -> impl IntoElement {
    let swatches = [
        ("GROUND", theme.ground),
        ("PANEL", theme.panel),
        ("PANEL2", theme.panel2),
        ("INK", theme.ink),
        ("MUTED", theme.muted),
        ("HAIR", theme.hair),
        ("FAINT", theme.faint),
        ("ACCENT", theme.accent),
        ("PLATE", theme.plate),
        ("ONACCENT", theme.onaccent),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .children(swatches.map(|(name, color)| swatch(name, color, theme)))
}

fn swatch(name: &str, color: Hsla, theme: Theme) -> impl IntoElement {
    let (width, height) = SWATCH;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(width))
        .child(
            div()
                .h(px(height))
                .bg(color)
                .border_1()
                .border_color(theme.hair),
        )
        .child(micro(name).text_color(theme.muted))
}

fn type_specimen(theme: Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .font_family(DISPLAY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(30.))
                .line_height(px(36.))
                .child("Chakra Petch"),
        )
        .child(
            div()
                .text_size(px(16.))
                .line_height(px(24.))
                .child("Inter Tight sets what a window says."),
        )
        .child(
            div()
                .font_family(MONO)
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(theme.muted)
                .child("JetBrains Mono  0123456789  {}[]=>"),
        )
        .child(micro("MICRO: SMALL, SPACED, MONO").text_color(theme.muted))
}

fn drawing(theme: Theme) -> impl IntoElement {
    let (width, _) = TILE;
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .child(tile(
            "PLATE",
            width,
            plate(Cut::bottom_right(14.), Some(theme.panel2), Some(theme.ink)),
            theme,
        ))
        .child(tile(
            "DASHED",
            width,
            edged_plate(
                Cut::top_right_and_bottom_left(12.),
                None,
                Some(Border::Dashed(theme.muted)),
            ),
            theme,
        ))
        .child(tile(
            "HATCH",
            width,
            hatch(Cut::bottom_right(14.), theme.hair, theme.panel),
            theme,
        ))
        .child(tile(
            "MARKS",
            width,
            div()
                .size_full()
                .child(plate(Cut::top_right(12.), None, Some(theme.hair)))
                .child(marks_inside_plate(
                    &[Corner::TopLeft, Corner::BottomRight, Corner::BottomLeft],
                    theme.ink,
                )),
            theme,
        ))
        .child(tile("RINGS", 2. * width + 12., rings(theme), theme))
}

/// A drawn part in a box of its own, its name under it.
fn tile(name: &str, width: f32, art: impl IntoElement, theme: Theme) -> impl IntoElement {
    let (_, height) = TILE;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().relative().w(px(width)).h(px(height)).child(art))
        .child(micro(name).text_color(theme.muted))
}

fn rings(theme: Theme) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_around()
        .child(NewRing::new(RING, theme.accent))
        .child(live_ring(RING, theme.ink))
        .child(offline_ring(RING, theme.muted))
        .child(empty_ring(RING, theme.muted))
}

fn controls() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(Toggle::new("Off"))
                .child(Toggle::new("On").checked(true))
                .child(Toggle::new("Dimmed").disabled(true))
                .child(Toggle::new("Dimmed and on").checked(true).disabled(true)),
        )
        .child(OptionRow::new(Icon::Link, "Keep in sync").checked(true))
        .child(OptionRow::new(Icon::Lock, "Ask first"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(14.))
                .child(TipLabel::new("Settings"))
                .child(
                    Toast::new(Icon::Copy, "Copied twelve lines")
                        .part("Copied")
                        .part("12 lines"),
                ),
        )
}

fn icons(theme: Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.))
        .children(Icon::ALL.map(|icon| {
            svg()
                .path(icon.path())
                .size(px(ICON))
                .flex_none()
                .text_color(theme.ink)
        }))
}

fn ask() -> impl IntoElement {
    AskDialog::new(Question {
        icon: Icon::Trash,
        title: "Remove this one?".into(),
        detail: Some("It can be added again later.".into()),
        yes: "Remove".into(),
    })
}
