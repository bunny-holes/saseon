//! What a cell of a board says while something is being placed.

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};

use super::BoardVariant;
use super::dots::{self, Lit, Screen};
use super::join::stroke;
use super::piece::{outline, over, placed};
use crate::callback::Callback;
use crate::draw::{
    Cut, Dot, Outline, Room, Stroke, focus_ring, focus_visible, paint_field, polygon, shaped_hatch,
};
use crate::icon::{Icon, IconName};
use crate::label::Label;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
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
///
/// On a board in dots ([`BoardVariant::Dots`]) a free one is the edge of a screen, its dots small until the pointer is on
/// it and all of them lit while something is over it, and the piece in a taken one is drawn as hatching.
#[derive(IntoElement)]
pub struct Slot {
    id: ElementId,
    name: SharedString,
    look: BoardVariant,
    half: dots::HalfStep,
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
            look: BoardVariant::default(),
            half: dots::HalfStep::default(),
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

    pub(super) fn is_taken(&self) -> bool {
        self.taken
    }

    pub(super) fn in_dots(mut self, half: dots::HalfStep, variant: BoardVariant) -> Self {
        self.look = variant;
        self.half = half;
        self
    }

    fn draw_taken(self, shape: Outline, theme: &Theme) -> impl IntoElement + use<> {
        let group = SharedString::from(format!("{}-group", self.id));
        let selector = self.id.clone();
        let over = self.over;
        let in_dots = self.look != BoardVariant::Plates;
        let layer = || div().absolute().top_0().left_0().size_full();
        crate::a11y::disabled(
            div()
                .id(self.id)
                .debug_selector(|| selector.to_string())
                .role(Role::Button)
                .aria_label(self.name)
                .size_full()
                .group(group.clone())
                .occlude()
                .cursor_not_allowed()
                // In dots the piece under it is the hatching.
                .when(!in_dots, |slot| {
                    slot.child(
                        layer()
                            .when(over, gpui::Styled::invisible)
                            .group_hover(group.clone(), gpui::Styled::invisible)
                            .child(shaped_hatch(
                                shape,
                                None,
                                theme.muted().opacity(HATCHING),
                                HATCH,
                            )),
                    )
                })
                .child(
                    layer()
                        .when(!over, gpui::Styled::invisible)
                        .group_hover(group, gpui::Styled::visible)
                        .map(|layer| {
                            if in_dots {
                                layer.child(refused(theme))
                            } else {
                                layer.child(crossed_out(shape))
                            }
                        }),
                ),
        )
    }

    fn draw_free(self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = *cx.theme();
        let over = self.over;
        let selector = self.id.clone();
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
        let in_dots = self.look != BoardVariant::Plates;
        let group = SharedString::from(format!("{}-group", self.id));
        let words = self.words.filter(|_| over);
        let slot = div()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .role(Role::Button)
            .aria_label(self.name)
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .when_some(focus, |slot, focus| slot.track_focus(&focus))
            .when_some(self.on_click, |slot, click| {
                slot.cursor_pointer()
                    .on_click(move |event, window, cx| click(event, window, cx))
            });
        if self.look == BoardVariant::Neural {
            let shape = Outline::Rounded(1000.);
            return slot
                .child(shape.plate(
                    Some(theme.panel()),
                    Some(crate::draw::Border::Dashed(theme.signal())),
                ))
                .child(match words {
                    Some(words) => Label::title(words)
                        .max_w_full()
                        .truncate()
                        .into_any_element(),
                    None => Icon::new(IconName::Plus)
                        .tone(Tone::Signal, &theme)
                        .into_any_element(),
                })
                .when(keyboard, |slot| slot.child(shape.focus(theme.ring())));
        }
        if in_dots {
            let shape = outline(cx, self.look, self.half.get());
            return slot
                .group(group.clone())
                .child(free_in_dots(
                    over,
                    words,
                    dots::name_step(self.half.get()),
                    group,
                    &theme,
                ))
                .when(keyboard, |slot| slot.child(shape.focus(theme.ring())));
        }
        slot.rule(Side::Around, Tone::Signal, &theme)
            .map(|slot| {
                if over {
                    slot.bg(theme.accent().opacity(OVER))
                } else {
                    slot.border_dashed()
                        .hover(move |style| style.bg(theme.accent().opacity(HOVER)))
                }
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

/// A free cell in dots: the edge of a screen with a crosshair in it, its dots larger while the pointer is on `group`, or
/// the whole screen with the `words` of what is over it, set in `step`.
fn free_in_dots(
    is_over: bool,
    words: Option<SharedString>,
    step: Step,
    group: SharedString,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let (color, ground) = (theme.signal(), theme.ground());
    let screen = |lit, dot| Screen {
        lit,
        dot,
        color,
        swell: None,
    };
    let frame = div().size_full().flex().items_center().justify_center();
    if !is_over {
        let edge = |dot| {
            let screen = screen(Lit::Edge, dot);
            over(move |bounds, window| {
                let lattice = dots::lattice_of(bounds);
                screen.paint(lattice, &[], window);
                dots::paint_crosshair(lattice, color, window);
            })
        };
        let layer = || div().absolute().top_0().left_0().size_full();
        return frame.child(edge(Dot::Edge)).child(
            layer()
                .invisible()
                .group_hover(group, gpui::Styled::visible)
                .child(edge(Dot::Lit)),
        );
    }
    let place = super::piece::Place::default();
    let named = std::rc::Rc::clone(&place);
    let screen = screen(Lit::All, Dot::Lit);
    frame
        .child(over(move |bounds, window| {
            let lattice = dots::lattice_of(bounds);
            let rooms: Vec<Room> = named
                .get()
                .map(|bounds| dots::room_for_name(lattice, bounds))
                .into_iter()
                .collect();
            for room in &rooms {
                room.clear(lattice, ground, window);
            }
            screen.paint(lattice, &rooms, window);
        }))
        .children(words.map(|words| {
            div()
                .relative()
                .max_w(gpui::relative(dots::NAME))
                .child(placed(&place))
                .child(
                    Label::new(words)
                        .step(step)
                        .max_w_full()
                        .truncate()
                        .tone(Tone::Ink, theme),
                )
        }))
}

/// A taken cell in dots under the pointer: the field again in place of the piece, with a cross in its middle.
fn refused(theme: &Theme) -> impl IntoElement + use<> {
    let theme = *theme;
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, cx: &mut App| {
            let lattice = dots::lattice_of(bounds);
            window.paint_quad(gpui::fill(bounds, theme.ground()));
            paint_field(lattice, bounds, theme.field(), window, cx);
            let screen = Screen {
                lit: Lit::Crossed,
                dot: Dot::Lit,
                color: theme.ink(),
                swell: None,
            };
            screen.paint(lattice, &[], window);
        },
    )
    .size_full()
}

impl RenderOnce for Slot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.taken {
            let theme = *cx.theme();
            let shape = outline(cx, self.look, self.half.get());
            self.draw_taken(shape, &theme).into_any_element()
        } else {
            crate::a11y::brought_into_view(self.draw_free(window, cx)).into_any_element()
        }
    }
}

/// The veil over a taken cell, cut as the piece under it, with a cross from corner to corner. The line toward the cut
/// corner ends on the cut.
fn crossed_out(shape: Outline) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
            if let Some(path) = polygon(&shape.points(bounds, 0.), PathBuilder::fill()) {
                window.paint_path(path, Theme::VEIL);
            }
            let (inset, cut) = match shape {
                Outline::Rounded(radius) => (radius.min(width.min(height) / 2.) / 2., 0.),
                Outline::Cut(cut) => (0., cut.top_right),
            };
            let fraction = 1. - cut / (width + height).max(1.);
            for ends in [
                [at(inset, inset), at(width - inset, height - inset)],
                [
                    at(inset, height - inset),
                    at(fraction * width - inset, height - fraction * height + inset),
                ],
            ] {
                stroke(window, ends, PathBuilder::stroke(px(CROSS)), Theme::ON_VEIL);
            }
        },
    )
    .size_full()
}
