//! The examples of the grid layout.

use saseon::grid_layout::{GridArea, GridItem, GridLayoutState, grid_layout};
use saseon::{ActiveTheme as _, StyledExt as _, styled::ThemeStyled as _, text::Step};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px, rems,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["board"];

/// The keys the page lists, each with what it does by the name of its words.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "focus")];

/// The cards and where each starts, made the first time the board is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, _: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let grid = cx.new(|cx| {
        GridLayoutState::new(cx)
            .cols(4)
            .draggable(true)
            .resizable(true)
            .default_areas([
                GridArea::new("sales").col_span(2).row_span(2),
                GridArea::new("users").col(2),
                GridArea::new("errors").col(3),
                GridArea::new("notes").col(2).row(1).col_span(2),
            ])
    });
    demo.held = Some(grid.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(grid) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<GridLayoutState>().ok())
    else {
        return div().into_any_element();
    };
    let theme = cx.theme();
    let card = |id: &'static str, name: &'static str, figure: &'static str| {
        GridItem::new(id).child(
            div()
                .size_full()
                .p(px(12.))
                .v_flex()
                .gap(px(4.))
                .bg(theme.panel())
                .border_1()
                .border_color(theme.hair())
                .child(
                    div()
                        .step(Step::Label)
                        .text_color(theme.muted())
                        .child(name),
                )
                .child(
                    div()
                        .step(Step::Title)
                        .text_color(theme.ink())
                        .child(figure),
                ),
        )
    };
    div()
        .w_full()
        .max_w(px(400.))
        .child(
            grid_layout("board", &grid, cx)
                // A name over its figure, with the room round them.
                .row_height(rems(4.5))
                .items([
                    card("sales", "Sales", "1,284"),
                    card("users", "Users", "312"),
                    card("errors", "Errors", "4"),
                    card("notes", "Notes", "Ship Friday"),
                ]),
        )
        .into_any_element()
}
