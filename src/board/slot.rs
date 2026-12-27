//! What a cell of a board says while something is being placed.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, canvas, div, point, prelude::FluentBuilder as _, px,
};

use super::join::stroke;
use super::piece::CUT;
use crate::callback::Callback;
use crate::draw::{Cut, Stroke, focus_ring, focus_visible, hatch_lines, polygon};
use crate::icon::{Icon, IconName};
use crate::label::Label;
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Theme, Tone};

/// How much of the accent fills a free slot under the pointer, and one something is dragged over.
const HOVER: f32 = 0.15;
const OVER: f32 = 0.2;
/// The hatching over a taken slot: 1px lines in the muted colour at this share, which stands 3:1 on the board.
const HATCH: f32 = Stroke::Hair.px();
const HATCHING: f32 = 0.8;
/// The cross over a taken slot: two lines this thick, corner to corner.
const CROSS: f32 = Stroke::Mark.px();
/// The line of a free slot, which its focus ring stands off.
const LINE: f32 = 1.;

/// A cell of a [`Board`](super::Board) while something is being placed: a free one takes it, a taken one refuses. A free
/// one is a dashed box with a crosshair, a button once it is given [`Self::on_click`]; what is dragged over it shows its
/// [`Self::words`] there. A taken one is hatched, and shows a cross under the pointer.
#[derive(IntoElement)]
pub struct Slot {
    id: ElementId,
    name: SharedString,
    taken: bool,
    over: bool,
    words: Option<SharedString>,
    on_click: Option<Callback<ClickEvent>>,
}

impl Slot {
    /// A free cell with a stable id. `name` is what assistive technology reads: what a press does ("Put it here").
    pub fn free(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            taken: false,
            over: false,
            words: None,
            on_click: None,
        }
    }

    /// A cell something stands in, with a stable id. `name` is what assistive technology reads: who has it.
    pub fn taken(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            taken: true,
            ..Self::free(id, name)
        }
    }

    /// Whether what is dragged is over it.
    #[must_use]
    pub fn over(mut self, over: bool) -> Self {
        self.over = over;
        self
    }

    /// What a free one shows in place of its crosshair while something is over it: that thing's name.
    #[must_use]
    pub fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = Some(words.into());
        self
    }

    /// Makes a free one a button that runs `click`, one stop in the tab order. A taken one never is.
    #[must_use]
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(click));
        self
    }

    fn draw_taken(self, theme: &Theme) -> impl IntoElement + use<> {
        let group = SharedString::from(format!("{}-group", self.id));
        let selector = self.id.to_string();
        let over = self.over;
        let layer = || div().absolute().top_0().left_0().size_full();
        crate::a11y::disabled(
            div()
                .id(self.id)
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(self.name)
                .size_full()
                .group(group.clone())
                .occlude()
                .cursor_not_allowed()
                .child(
                    layer()
                        .when(over, gpui::Styled::invisible)
                        .group_hover(group.clone(), gpui::Styled::invisible)
                        .child(hatch_lines(
                            Cut::top_right(CUT),
                            theme.muted().opacity(HATCHING),
                            HATCH,
                        )),
                )
                .child(
                    layer()
                        .when(!over, gpui::Styled::invisible)
                        .group_hover(group, gpui::Styled::visible)
                        .child(crossed_out()),
                ),
        )
    }

    fn draw_free(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let over = self.over;
        let selector = self.id.to_string();
        let focus = self.on_click.is_some().then(|| {
            window
                .use_keyed_state(
                    ElementId::Name(format!("{}-focus", self.id).into()),
                    cx,
                    |_, cx| cx.focus_handle().tab_stop(true),
                )
                .read(cx)
                .clone()
        });
        let keyboard = focus
            .as_ref()
            .is_some_and(|focus| focus_visible(focus, window));
        let words = self.words.filter(|_| over);
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(self.name)
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rule(Side::Around, Tone::Signal, &theme)
            .map(|slot| {
                if over {
                    slot.bg(theme.accent().opacity(OVER))
                } else {
                    slot.border_dashed()
                        .hover(move |style| style.bg(theme.accent().opacity(HOVER)))
                }
            })
            .when_some(focus, |slot, focus| slot.track_focus(&focus))
            .when_some(self.on_click, |slot, click| {
                slot.cursor_pointer()
                    .on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(match words {
                Some(words) => Label::title(words)
                    .max_w_full()
                    .truncate()
                    .tone(Tone::Ink, &theme)
                    .into_any_element(),
                None => Icon::new(IconName::Crosshair)
                    .tone(Tone::Signal, &theme)
                    .into_any_element(),
            })
            .when(keyboard, |slot| {
                // The ring stands off the slot's outer edge, and a child is placed from inside its line.
                let out = px(-LINE);
                slot.child(
                    div()
                        .absolute()
                        .top(out)
                        .left(out)
                        .right(out)
                        .bottom(out)
                        .child(focus_ring(Cut::default(), theme.ring())),
                )
            })
    }
}

impl RenderOnce for Slot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.taken {
            let theme = *cx.theme();
            self.draw_taken(&theme).into_any_element()
        } else {
            self.draw_free(window, cx).into_any_element()
        }
    }
}

/// The veil over a taken cell, cut as the piece under it, with a cross from corner to corner. The line toward the cut
/// corner ends on the cut.
fn crossed_out() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
            let plate = [
                at(0., 0.),
                at(width - CUT, 0.),
                at(width, CUT),
                at(width, height),
                at(0., height),
            ];
            if let Some(path) = polygon(&plate, PathBuilder::fill()) {
                window.paint_path(path, Theme::VEIL);
            }
            // The line up from the bottom left meets the cut, where x - y is the width less the cut, a share of the way.
            let share = (width - CUT + height) / (width + height);
            for ends in [
                [at(0., 0.), at(width, height)],
                [at(0., height), at(share * width, height - share * height)],
            ] {
                stroke(window, ends, PathBuilder::stroke(px(CROSS)), Theme::ON_VEIL);
            }
        },
    )
    .size_full()
}
