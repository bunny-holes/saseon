//! A patch to review, as GPUI Kit's `diff`: parse a patch into [`DiffFile`]s, keep one [`DiffState`] for them in the
//! view that owns them, and draw a [`Diff`] of it, split or unified, with folds, inline changes, conflicts,
//! decorations, annotations and selection. The parser, the state and the drawing are Kit's, taken into `saseon-kit`.
//!
//! Drawn in the line language: the code in the mono face on the panel, added lines tinted with the success role and
//! removed ones with the error role, folds and headers on `panel2`, and its buttons saseon's ghost buttons. Syntax is
//! not highlighted unless the app gives the state its own highlighter
//! ([`DiffState::with_syntax_highlighter`]), as GPUI Kit without a parser.

use std::rc::Rc;

use gpui::{App, Hsla, IntoElement as _, Pixels, Styled as _, px, svg};

use crate::Sizable as _;
use crate::button::{Button, ButtonVariants as _};
use crate::draw::{Cut, focus_ring};
use crate::icon::IconName;
use crate::theme::{MONO, Role, Shade, Theme};

pub use saseon_kit::diff::{
    Diff, DiffAnnotation, DiffChangeIndicator, DiffConflict, DiffConflictResolution,
    DiffDecoration, DiffEvent, DiffFile, DiffFileStatus, DiffGutterMarker, DiffHoverHighlight,
    DiffHunkSeparator, DiffInlineUnit, DiffLinePosition, DiffLineRange, DiffMode, DiffParseError,
    DiffParseOptions, DiffPlace, DiffSide, DiffSpanHighlight, DiffState, DiffTextPosition,
};

use saseon_kit::diff::{DiffButton, DiffIcon, DiffTheme};

/// Binds the diff's keys; [`crate::init`] calls it.
pub(crate) fn init(cx: &mut App) {
    saseon_kit::diff::init(cx);
}

/// What the diff draws with, from `theme`: the panel and its ink, the hairline, `panel2` under folds and headers, the
/// muted ink a step stronger for line numbers, the selection, and the success, error, secondary and warning roles for added lines,
/// removed lines, an incoming change and a marked span.
pub(crate) fn theme(theme: &Theme) -> DiffTheme {
    let mut diff = DiffTheme::default();
    diff.background = theme.panel();
    diff.border = theme.hair();
    diff.danger = theme.pair(Role::Error, Shade::S700, Shade::S400);
    diff.foreground = theme.ink();
    diff.info = theme.pair(Role::Secondary, Shade::S700, Shade::S400);
    diff.list_hover = theme.hover(theme.panel());
    diff.mono_font_family = MONO.into();
    diff.mono_font_size = px(13.);
    diff.muted = theme.panel2();
    // A step past the muted ink: the line numbers sit on the tint of an added or removed line, where `muted` falls
    // under 4.5:1 in a light look.
    diff.muted_foreground = theme.pair(Role::Surface, Shade::S700, Shade::S300);
    diff.primary = theme.signal();
    diff.primary_foreground = theme.on_pair(Role::Primary, Shade::S700, Shade::S400);
    diff.radius = px(0.);
    diff.selection = theme.selection();
    diff.success = theme.pair(Role::Success, Shade::S700, Shade::S400);
    diff.warning = theme.pair(Role::Warning, Shade::S700, Shade::S400);
    diff.icon = Rc::new(draw_icon);
    diff.button = Rc::new(|button, _, _| draw_button(&button).into_any_element());
    let ring = theme.ring();
    diff.focus_ring = Rc::new(move |_, _| focus_ring(Cut::default(), ring).into_any_element());
    diff
}

/// saseon's glyph for one of the diff's icons.
fn icon(name: DiffIcon) -> Option<IconName> {
    Some(match name {
        DiffIcon::ArrowDown => IconName::ArrowDown,
        DiffIcon::ArrowUp => IconName::ArrowUp,
        DiffIcon::ChevronsUpDown => IconName::ChevronsUpDown,
        DiffIcon::ChevronDown => IconName::ChevronDown,
        DiffIcon::ChevronRight => IconName::ChevronRight,
        DiffIcon::Plus => IconName::Plus,
        _ => return None,
    })
}

fn draw_icon(name: DiffIcon, color: Hsla, size: Pixels) -> gpui::AnyElement {
    match icon(name) {
        Some(name) => svg()
            .path(name.path())
            .size(size)
            .flex_none()
            .text_color(color)
            .into_any_element(),
        None => gpui::div().size(size).into_any_element(),
    }
}

/// One of the diff's buttons as a saseon ghost button, extra small: an icon alone, named by its accessibility label,
/// or words with the icon before them.
fn draw_button(button: &DiffButton) -> Button {
    let icon = button.icon_name().and_then(icon);
    let name = button.accessibility_label_text().cloned();
    let drawn = match (button.label_text().cloned(), icon) {
        (None, Some(icon)) => {
            Button::icon_only(button.id().clone(), icon, name.clone().unwrap_or_default())
        }
        (label, icon) => {
            let drawn =
                Button::new(button.id().clone()).label(label.or(name.clone()).unwrap_or_default());
            let drawn = match icon {
                Some(icon) => drawn.icon(icon),
                None => drawn,
            };
            match name {
                Some(name) => drawn.accessibility_label(name),
                None => drawn,
            }
        }
    };
    let drawn = drawn.ghost().xsmall();
    match button.click_handler() {
        Some(handler) => drawn.on_click(move |event, window, cx| handler(event, window, cx)),
        None => drawn,
    }
}

#[cfg(test)]
mod tests;
