//! A grid layout: cards a reader drags and resizes into place, such as the panels of a dashboard.
//!
//! The behaviour layer's, as GPUI Kit's: a [`GridLayoutState`] holds one [`GridArea`] per item, in cells of the grid,
//! and the rules it settles under (columns, compaction, collisions, whether items move and resize); a [`GridLayout`]
//! places each [`GridItem`] in its area and turns the pointer and the keys into changes, which the state tells with a
//! [`GridLayoutEvent`]. [`grid_layout`] gives one drawn in saseon's way: the grid's gap between cards, the standard
//! curve as they settle, a dashed accent box where a dragged card will land, a grip in the corner of a card that
//! resizes, the dragged card raised on a shadow, the chosen card ringed in the ink while the grid can be edited, and the
//! focus ring while the keys drive it.
//!
//! ```
//! use saseon::{AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Window};
//! use saseon::grid_layout::{GridArea, GridItem, GridLayoutState, grid_layout};
//!
//! struct Board {
//!     grid: Entity<GridLayoutState>,
//! }
//!
//! impl Render for Board {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         grid_layout("board", &self.grid, cx).item(GridItem::new("sales").child("Sales"))
//!     }
//! }
//! # let _ = |cx: &mut saseon::App| Board {
//! #     grid: cx.new(|cx| GridLayoutState::new(cx).cols(4).default_areas([GridArea::new("sales").col_span(2)])),
//! # };
//! ```

use gpui::{
    App, ElementId, Entity, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, div, prelude::FluentBuilder as _, px,
};
pub use gpui_base::grid_layout::{
    GridArea, GridItem, GridLayout, GridLayoutEvent, GridLayoutState, grid_drag_handle,
};
use gpui_base::{box_shadow, motion::Transition};

use crate::ActiveTheme as _;
use crate::draw::shadows;
use crate::draw::{Lift, Stroke};
use crate::motion::Pace;
use crate::space::Space;

/// The resize corner, whose grip darkens under the pointer.
const GRIP_GROUP: &str = "grid-layout-grip";

/// A [`GridLayout`] of `state`, drawn in saseon's way as the [module](self) says. Each part can still be changed on
/// what it gives back: `.gap(px(16.))` for more room.
pub fn grid_layout(
    id: impl Into<ElementId>,
    state: &Entity<GridLayoutState>,
    cx: &App,
) -> GridLayout {
    let theme = cx.theme();
    let editable = {
        let state = state.read(cx);
        state.is_draggable() || state.is_resizable()
    };
    let line = px(Stroke::Mark.px());
    let chosen = box_shadow(0., 0., 0., line, theme.ink());
    let ring = box_shadow(0., 0., 0., line, theme.ring());
    let raised = shadows(Lift::Float, theme.shadow());

    GridLayout::new(id, state)
        .gap(px(Space::Gap.px()))
        .transition(Transition::new(Pace::Settle.duration()).ease(crate::motion::standard))
        .dragging_item(move |style| style.shadow(raised))
        // Both rings are the card's shadow, so the focus ring takes the place of the chosen ring.
        .when(editable, |grid| {
            grid.selected_item(move |style| style.shadow(vec![chosen]))
        })
        .focused_item(move |style| style.shadow(vec![ring]))
        .placeholder(|_, cx| {
            let theme = cx.theme();
            div()
                .size_full()
                .bg(theme.accent().opacity(0.08))
                .rounded(crate::draw::Radius::Row)
                .border_1()
                .border_dashed()
                .border_color(theme.ring())
                .into_any_element()
        })
        .resize_handle(|_, cx| {
            let muted = cx.theme().muted();
            div()
                .group(GRIP_GROUP)
                .size_full()
                .child(
                    div()
                        .absolute()
                        .right(px(3.))
                        .bottom(px(3.))
                        .size(px(6.))
                        .border_r_2()
                        .border_b_2()
                        .border_color(muted.opacity(0.4))
                        .group_hover(GRIP_GROUP, |grip| grip.border_color(muted)),
                )
                .into_any_element()
        })
}

/// The behaviour layer's own, at the names GPUI Kit's `grid_layout` gives them.
pub use gpui_base::grid_layout::*;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
        Render, Styled as _, Window, div, px,
    };

    use super::{GridArea, GridItem, GridLayoutState, grid_layout};
    use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

    struct Board {
        grid: Entity<GridLayoutState>,
    }

    impl Board {
        fn new(editable: bool, cx: &mut Context<Self>) -> Self {
            let grid = cx.new(|cx| {
                GridLayoutState::new(cx)
                    .cols(4)
                    .draggable(editable)
                    .resizable(editable)
                    .default_areas([
                        GridArea::new("sales").col_span(2).row_span(2),
                        GridArea::new("users").col(2),
                        GridArea::new("errors").col(3),
                        GridArea::new("notes").col(2).row(1).col_span(2),
                    ])
            });
            if editable {
                grid.update(cx, |grid, cx| {
                    grid.set_selected_item(Some("users".into()), cx);
                });
            }
            Self { grid }
        }
    }

    impl Render for Board {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme();
            let card = |id: &'static str, name: &'static str| {
                GridItem::new(id).child(
                    div()
                        .debug_selector(move || format!("card-{id}"))
                        .size_full()
                        .p(px(8.))
                        .bg(theme.panel())
                        .step(Step::Body)
                        .text_color(theme.ink())
                        .child(name),
                )
            };
            div().size_full().p(px(8.)).bg(theme.ground()).child(
                grid_layout("board", &self.grid, cx).items([
                    card("sales", "Sales"),
                    card("users", "Users"),
                    card("errors", "Errors"),
                    card("notes", "Notes"),
                ]),
            )
        }
    }

    crate::test::states!(
        |_, cx| Board::new(false, cx),
        (360., 200.),
        ["card-sales", "card-users", "card-errors", "card-notes"]
    );

    mod editable {
        use super::Board;

        crate::test::states!(
            |_, cx| Board::new(true, cx),
            (360., 200.),
            ["card-sales", "card-users", "card-notes"]
        );
    }
}
