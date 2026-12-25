//! The shelf beside a board.

use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement as _, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use super::{CELL_ASPECT, MARGIN_BOTTOM, MARGIN_SIDE, MARGIN_TOP, Piece};
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Tone};

/// What a cell has under its four to three, so that a piece's commands do not touch the shelf's line.
const FOOT: f32 = 12.;

/// Where what is not on the [`Board`](super::Board) yet waits: a dashed row of cells as large as the board's, a [`Piece`]
/// in each. It keeps its [columns](Self::new) while it has fewer pieces, and scrolls sideways when it has more.
#[derive(IntoElement)]
pub struct Shelf {
    id: ElementId,
    columns: u16,
    name: Option<SharedString>,
    description: Option<SharedString>,
    pieces: Vec<Piece>,
    focus: Option<FocusHandle>,
}

impl Shelf {
    /// An empty shelf with a stable id that shows `columns` cells: as many as the board over it has.
    pub fn new(id: impl Into<ElementId>, columns: u16) -> Self {
        Self {
            id: id.into(),
            columns: columns.max(1),
            name: None,
            description: None,
            pieces: Vec::new(),
            focus: None,
        }
    }

    /// The name assistive technology says for the shelf, which it reads as a region.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// What assistive technology reads after the name: how many wait.
    #[must_use]
    pub fn accessibility_description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a piece after the ones there.
    #[must_use]
    pub fn piece(mut self, piece: Piece) -> Self {
        self.pieces.push(piece);
        self
    }

    /// Adds pieces, in order.
    #[must_use]
    pub fn pieces(mut self, pieces: impl IntoIterator<Item = Piece>) -> Self {
        self.pieces.extend(pieces);
        self
    }

    /// Lets the focus rest on the shelf itself through `focus`, for the app to bring it there: a ring shows round the
    /// shelf when the keyboard did. Whether Tab stops at it is the handle's.
    #[must_use]
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl RenderOnce for Shelf {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let keyboard = self
            .focus
            .as_ref()
            .is_some_and(|focus| focus_visible(focus, window));
        let count = self.pieces.len().max(usize::from(self.columns));
        let width = relative(1. / f32::from(self.columns));
        let mut pieces = self.pieces.into_iter();
        let selector = self.id.to_string();
        let row = div()
            .id(self.id)
            .debug_selector(move || selector)
            .role(Role::Region)
            .when_some(self.name, StatefulInteractiveElement::aria_label)
            .when_some(
                self.description,
                StatefulInteractiveElement::aria_description,
            )
            .when_some(self.focus.as_ref(), InteractiveElement::track_focus)
            .flex()
            .w_full()
            .overflow_x_scroll()
            .rule(Side::Around, Tone::Hair, &theme)
            .border_dashed()
            .children((0..count).map(|index| {
                div()
                    .w(width)
                    .flex_none()
                    .flex()
                    .flex_col()
                    .when(index > 0, |cell| {
                        cell.rule(Side::Left, Tone::Hair, &theme).border_dashed()
                    })
                    .child(
                        div()
                            .w_full()
                            .aspect_ratio(CELL_ASPECT)
                            .flex()
                            .flex_col()
                            .children(pieces.next().map(|piece| {
                                div()
                                    .flex_1()
                                    .mx(relative(MARGIN_SIDE))
                                    .mt(relative(MARGIN_TOP))
                                    .mb(relative(MARGIN_BOTTOM))
                                    .child(piece.on_shelf())
                            })),
                    )
                    .child(div().h(px(FOOT)))
            }));
        // It scrolls, so what it holds is clipped to it: the ring stands round the scrolling box.
        div()
            .relative()
            .w_full()
            .when(keyboard, |frame| {
                frame.child(focus_ring(Cut::default(), theme.ring()))
            })
            .child(row)
    }
}
