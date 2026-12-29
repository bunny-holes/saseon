//! What stands in a cell of a board, or waits on a shelf.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Div, ElementId, Hsla, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _, PathBuilder,
    Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Toggled, Window, canvas, div, point, prelude::FluentBuilder as _, px, relative,
};

use super::BoardVariant;
use super::dots::{self, Lit, Screen};
use crate::callback::Callback;
use crate::draw::{
    Border, Chamfer, Dot, Fade, Hatch, Outline, Room, Stroke, focus_visible, shaped_hatch,
};
use crate::icon::Icon;
use crate::label::Label;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Fill, Theme, Tone};
use crate::{Placement, Selectable, Sizable as _};

/// The monitor and the row for the same thing use one edge. On a small
/// lattice use a key's cut, so there is still room for its name.
pub(super) fn outline(cx: &App, look: BoardVariant, half: f32) -> Outline {
    let scale = if look == BoardVariant::Dots && half < 4. {
        Chamfer::Key
    } else {
        Chamfer::Row
    };
    Outline::current(cx, scale, true)
}
/// The stand under a piece: a stem down from its middle and a foot across the stem's end.
const STEM: f32 = 9.;
const FOOT: f32 = 30.;
/// How far under the piece its commands stand.
const COMMANDS_TOP: f32 = 5.;
/// How far from a plate the wall on one of its sides stands.
const WALL_OUT: f32 = 6.;

/// What a [`Piece`] says of the thing it stands for, apart from its words. In dots ([`BoardVariant::Dots`]) it says so by
/// which of its dots are lit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PieceVariant {
    /// It is there: ink on the panel in an ink line. In dots the display is lit.
    #[default]
    Default,
    /// The one the others stand round, filled with the accent in either view.
    Accent,
    /// It has its cell, but something is still asked for: a dashed ink line. In dots: every other one of its edge.
    Pending,
    /// It is not there now: hatched, its words muted. In dots: hatching, muted.
    Offline,
    /// It was just found and waits: an accent line. In dots: its edge, in the signal colour.
    New,
    /// It was set aside, or stands elsewhere: a dashed hair line with nothing behind it, its words muted. In dots: every
    /// other one of its edge, small and muted.
    Aside,
}

/// What a piece is drawn with.
struct Face {
    fill: Option<Hsla>,
    line: Border,
    words: Hsla,
    icon: Hsla,
}

impl PieceVariant {
    fn face(self, theme: &Theme) -> Face {
        let (panel, ink, muted) = (theme.panel(), theme.ink(), theme.muted());
        let (fill, line, words, icon) = match self {
            Self::Default => (Some(panel), Border::Solid(ink), ink, ink),
            Self::Accent => {
                let on = theme.onaccent();
                (Some(theme.accent()), Border::Solid(ink), on, on)
            }
            Self::Pending => (Some(panel), Border::Dashed(ink), ink, ink),
            Self::Offline => (None, Border::Solid(ink), muted, muted),
            Self::New => (Some(panel), Border::Solid(theme.accent()), ink, muted),
            Self::Aside => (None, Border::Dashed(theme.hair()), muted, muted),
        };
        Face {
            fill,
            line,
            words,
            icon,
        }
    }

    /// Which dots it lights on a board in dots, how large and in what colour, and the colour of its words.
    fn lit(self, theme: &Theme) -> (Lit, Dot, Hsla, Hsla) {
        let (ink, muted, signal) = (theme.ink(), theme.muted(), theme.signal());
        match self {
            Self::Default => (Lit::All, Dot::Lit, theme.hair(), ink),
            Self::Accent => (
                Lit::All,
                Dot::Lit,
                theme.on(Fill::Accent).hair(),
                theme.onaccent(),
            ),
            Self::Pending => (Lit::BrokenEdge, Dot::Lit, ink, ink),
            Self::Offline => (Lit::Hatching, Dot::Hatched, muted, muted),
            Self::New => (Lit::Edge, Dot::Lit, signal, ink),
            Self::Aside => (Lit::BrokenEdge, Dot::Edge, muted, muted),
        }
    }
}

/// A thing on a [`Board`](super::Board) or a [`Shelf`](super::Shelf): a plate cut at its top right corner, with an icon
/// at its left and marks at its right, its name in the middle and a line under the name. On a board in dots
/// ([`BoardVariant::Dots`]) it is a screen of dots, which leave its name a clear room, the icon is beside the name and the
/// marks stand where the corner is cut away; in a small cell the name is as large as in a row. [`PieceVariant`] says how the thing stands; a chosen one ([`Selectable`])
/// stands in brackets.
///
/// It only says until it is given something to do: with [`Self::on_click`] or [`Self::on_nudge`] it is one stop in the
/// tab order, and with [`Self::on_lift`] the pointer can pick it up.
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says one thing the app sets by itself; none depends on another"
)]
pub struct Piece {
    id: ElementId,
    name: SharedString,
    label: Option<SharedString>,
    variant: PieceVariant,
    icon: Option<Icon>,
    marks: Vec<AnyElement>,
    meta: Option<SharedString>,
    commands: Vec<AnyElement>,
    stands: bool,
    selected: bool,
    lifted: bool,
    pointer: Option<Point<f32>>,
    walls: Vec<Placement>,
    /// Handed by the board or the shelf it stands on.
    on_shelf: bool,
    look: BoardVariant,
    half: dots::HalfStep,
    phase: Option<dots::Phase>,
    pub(super) bracket_offset: Point<Pixels>,
    refused: bool,
    on_click: Option<Callback<ClickEvent>>,
    on_lift: Option<Callback<MouseDownEvent>>,
    on_nudge: Option<Callback<Placement>>,
}

impl Piece {
    /// A piece with a stable id for the thing called `name`.
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            label: None,
            variant: PieceVariant::default(),
            icon: None,
            marks: Vec::new(),
            meta: None,
            commands: Vec::new(),
            stands: false,
            selected: false,
            lifted: false,
            pointer: None,
            walls: Vec::new(),
            on_shelf: false,
            look: BoardVariant::default(),
            half: dots::HalfStep::default(),
            phase: None,
            bracket_offset: Point::default(),
            refused: false,
            on_click: None,
            on_lift: None,
            on_nudge: None,
        }
    }

    /// The name assistive technology says in place of its own: what its look, its marks and its cell say to the eye.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What it says of the thing.
    #[must_use]
    pub fn with_variant(mut self, variant: PieceVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The icon at its top left: what kind of thing it is.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Adds a small mark at its top right, 14px square, in the colour of its words: an icon, or a ring of
    /// [`crate::draw`].
    #[must_use]
    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.marks.push(mark.into_any_element());
        self
    }

    /// A line under its name in the mono face: a code, an address.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Adds a small command under it, in the room its cell leaves there.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.commands.push(action.into_any_element());
        self
    }

    /// Whether it stands on a foot, as a screen on a desk does. It is off its foot while it is lifted.
    #[must_use]
    pub fn stand(mut self, stands: bool) -> Self {
        self.stands = stands;
        self
    }

    /// Whether the pointer has it: over the board it goes with the pointer and shows what is under it, and what stays on
    /// a shelf is faint and in brackets.
    #[must_use]
    pub fn lifted(mut self, lifted: bool) -> Self {
        self.lifted = lifted;
        self
    }

    /// Shows a pointer on it, `at` a share of it across and down, each from 0 to 1: where the pointer of the thing it
    /// stands for is. In dots, those round the pointer swell until they run together under it, and keep still under the
    /// system's Reduce Motion. Assistive technology is not told: put it in the [`Self::accessibility_label`].
    #[must_use]
    pub fn pointer(mut self, at: Point<f32>) -> Self {
        self.pointer = Some(at);
        self
    }

    /// Shows a wall on `side`: a bar as long as the side, where nothing goes on. A piece may have one on each side.
    /// Assistive technology is not told: put it in the [`Self::accessibility_label`].
    #[must_use]
    pub fn wall(mut self, side: Placement) -> Self {
        self.walls.push(side);
        self
    }

    /// Makes it a button that runs `click`: a press on it, or Space or Return on the focused piece.
    #[must_use]
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(click));
        self
    }

    /// Runs `lift` as the pointer presses it, which may be the start of a drag:
    /// [`Board::on_drag`](super::Board::on_drag) says the rest. The pointer over it is an open hand.
    #[must_use]
    pub fn on_lift(
        mut self,
        lift: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_lift = Some(Box::new(lift));
        self
    }

    /// Runs `nudge` with the side an arrow key points to while it has the focus.
    #[must_use]
    pub fn on_nudge(mut self, nudge: impl Fn(&Placement, &mut Window, &mut App) + 'static) -> Self {
        self.on_nudge = Some(Box::new(nudge));
        self
    }

    pub(super) fn is_lifted(&self) -> bool {
        self.lifted
    }

    /// How far under its plate it reaches: where a join down from it starts.
    pub(super) fn drop(&self) -> f32 {
        if self.stands { STEM } else { 0. }
    }

    pub(super) fn has_foot(&self) -> bool {
        self.stands
    }

    pub(super) fn on_shelf(mut self) -> Self {
        self.on_shelf = true;
        self
    }

    /// Drawn as a screen of dots on a lattice of that `half` step, and as one that is away where its cell `refuses` what
    /// is being placed.
    pub(super) fn in_dots(
        mut self,
        half: dots::HalfStep,
        refuses: bool,
        phase: Option<dots::Phase>,
    ) -> Self {
        self.phase = phase;
        self.look = BoardVariant::Dots;
        self.half = half;
        self.refused = refuses && !self.lifted;
        self
    }
}

/// Marks the thing chosen.
impl Selectable for Piece {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

/// The side an arrow key points to.
fn side_of(event: &KeyDownEvent) -> Option<Placement> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "left" => Some(Placement::Left),
        "right" => Some(Placement::Right),
        "up" => Some(Placement::Top),
        "down" => Some(Placement::Bottom),
        _ => None,
    }
}

impl RenderOnce for Piece {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let acts = self.on_click.is_some() || self.on_nudge.is_some();
        let focus = acts.then(|| {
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
        let stands = self.stands && !self.lifted;
        let bracketed = self.selected || (self.lifted && self.on_shelf);
        let in_dots = self.look == BoardVariant::Dots;
        let shape = outline(cx, self.look, self.half.get());
        let neural = self.phase.is_some();
        let face = if in_dots {
            self.screen(shape, stands, &theme, cx.reduce_motion(), keyboard)
        } else {
            let name = if window.viewport_size().width < px(480.) {
                Step::Strong
            } else {
                Step::Name
            };
            self.plate(shape, name, &theme)
        };
        let face = face
            .when(self.lifted, |face| {
                face.fade(if self.on_shelf {
                    Fade::Faint
                } else {
                    Fade::Lifted
                })
            })
            .when_some(self.on_lift.take(), |face, lift| {
                let hand = if self.lifted {
                    Div::cursor_grabbing
                } else {
                    Div::cursor_grab
                };
                hand(face).on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    lift(event, window, cx);
                })
            });

        let selector = self.id.to_string();
        let is_button = self.on_click.is_some();
        let piece = div()
            .id(self.id.clone())
            .debug_selector(move || selector)
            .role(if is_button { Role::Button } else { Role::Group })
            .aria_label(self.label.take().unwrap_or_else(|| self.name.clone()))
            .when(is_button && neural, gpui::Styled::cursor_pointer)
            .when(is_button, |piece| {
                piece.aria_toggled(if self.selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .relative()
            .size_full()
            .when_some(focus, |piece, focus| piece.track_focus(&focus))
            .when_some(self.on_click.take(), |piece, click| {
                piece.on_click(move |event, window, cx| click(event, window, cx))
            })
            .when_some(self.on_nudge.take(), |piece, nudge| {
                piece.on_key_down(move |event, window, cx| {
                    let Some(side) = side_of(event) else { return };
                    window.prevent_default();
                    cx.stop_propagation();
                    nudge(&side, window, cx);
                })
            })
            .child(face)
            .when(!in_dots, |piece| {
                piece
                    .when(stands, |piece| piece.child(stand(theme.ink())))
                    .children(
                        self.walls
                            .iter()
                            .map(|side| wall(*side, self.stands, theme.ink())),
                    )
            })
            .when(bracketed && !neural, |piece| {
                let delta = self.bracket_offset;
                piece.child(over(move |mut bounds, window| {
                    bounds.origin.x +=
                        bounds.size.width * (f32::from(delta.x) * dots::ACROSS / dots::WIDTH);
                    bounds.origin.y +=
                        bounds.size.height * (f32::from(delta.y) * dots::DOWN / dots::HEIGHT);
                    paint_selection(bounds, shape, theme.ink(), window);
                }))
            })
            .when(!self.commands.is_empty(), |piece| {
                let under = div().absolute().left_0().w_full();
                let under = if in_dots {
                    under.top(relative(if self.stands {
                        dots::UNDER_FOOT
                    } else {
                        dots::UNDER_SCREEN
                    }))
                } else {
                    let stand = if self.stands { STEM + 1. } else { 0. };
                    under.top_full().mt(px(COMMANDS_TOP + stand))
                };
                piece.child(
                    under
                        .flex()
                        .justify_center()
                        .gap_by(Space::Tight)
                        .children(std::mem::take(&mut self.commands)),
                )
            })
            .when(keyboard && !neural, |piece| {
                piece.child(shape.focus(theme.ring()))
            });
        crate::a11y::brought_into_view(piece)
    }
}

/// On a desk a selection is a set of brackets, not a second, rectangular
/// silhouette fighting the cut of the selected object.
fn paint_selection(bounds: Bounds<Pixels>, shape: Outline, ink: Hsla, window: &mut Window) {
    let gap = Space::Near.px().min(f32::from(bounds.size.width) / 16.);
    let outer = bounds.dilate(px(gap));
    let arm = px(Space::Gap.px()).min(outer.size.height / 4.);
    let line = || PathBuilder::stroke(px(Stroke::Mark.px()));
    match shape {
        Outline::Rounded(_) => {
            if let Some(path) = crate::draw::polygon(&shape.points(bounds, -gap), line()) {
                window.paint_path(path, ink);
            }
        }
        Outline::Cut(cut) => {
            let depth = px(cut.grown(gap).top_right);
            let (left, right) = (outer.left(), outer.right());
            let (top, bottom) = (outer.top(), outer.bottom());
            let mut path = line();
            for (corner, x, y) in [
                (outer.origin, left + arm, top + arm),
                (outer.bottom_left(), left + arm, bottom - arm),
                (outer.bottom_right(), right - arm, bottom - arm),
            ] {
                path.move_to(point(x, corner.y));
                path.line_to(corner);
                path.line_to(point(corner.x, y));
            }
            let end = if depth > px(0.) { arm / 2. } else { arm };
            path.move_to(point(right - depth - end, top));
            path.line_to(point(right - depth, top));
            if depth > px(0.) {
                path.line_to(point(right, top + depth));
            }
            path.line_to(point(right, top + depth + end));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
    }
}

/// A canvas over its whole parent, which is `relative`, that paints with `paint`.
pub(super) fn over(paint: impl Fn(Bounds<Pixels>, &mut Window) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window: &mut Window, _: &mut App| paint(bounds, window),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Where something was laid out, for what is painted before it to know.
pub(super) type Place = Rc<std::cell::Cell<Option<Bounds<Pixels>>>>;

/// Writes down where its parent is, which is `relative`.
pub(super) fn placed(place: &Place) -> impl IntoElement + use<> {
    let place = Rc::clone(place);
    canvas(
        move |bounds, _, _| place.set(Some(bounds)),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl Piece {
    /// It as a plate, with what is on it.
    fn plate(&mut self, shape: Outline, name_step: Step, theme: &Theme) -> Div {
        let header = self.icon.is_some() || !self.marks.is_empty();
        let Face {
            fill,
            line,
            words,
            icon: glyph,
        } = self.variant.face(theme);
        let (ink, ground) = (theme.ink(), fill.unwrap_or_else(|| theme.panel()));
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // The plate's line, which it draws over the box's edge.
            .p(px(1.))
            .text_color(words)
            .when(self.variant == PieceVariant::Offline, |plate| {
                plate.child(shaped_hatch(
                    shape,
                    Some(theme.panel()),
                    theme.hair(),
                    Hatch::LINE,
                ))
            })
            .child(shape.plate(fill, Some(line)))
            .when(header, |plate| {
                plate.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_start()
                        .h(px(20.))
                        .pad_x(Space::Near)
                        .pt(px(6.))
                        .children(self.icon.take().map(|icon| {
                            icon.with_size(crate::component::Size::Small)
                                .text_color(glyph)
                        }))
                        .child(
                            div()
                                .ml_auto()
                                .flex()
                                .gap_by(Space::Tight)
                                .children(std::mem::take(&mut self.marks)),
                        ),
                )
            })
            .child(caption(
                self.name.clone(),
                name_step,
                header,
                self.meta.take(),
                self.variant,
                theme,
            ))
            .when_some(self.pointer, |plate, at| {
                plate.child(over(move |bounds, window| {
                    let bounded = |along: f32| along.clamp(0., 1.);
                    let center = point(
                        bounds.left() + bounds.size.width * bounded(at.x),
                        bounds.top() + bounds.size.height * bounded(at.y),
                    );
                    dots::paint_pointer_at(center, ink, ground, window);
                }))
            })
    }

    /// It as a screen of dots, with what is on it: the name in a room the dots leave clear, and the marks where the
    /// corner is cut away.
    fn screen(
        &mut self,
        shape: Outline,
        foot: bool,
        theme: &Theme,
        still: bool,
        keyboard: bool,
    ) -> Div {
        let variant = if self.refused {
            PieceVariant::Offline
        } else {
            self.variant
        };
        let (lit, dot, color, mut words) = variant.lit(theme);
        let phase = self.phase.take();
        let node = super::neural::Node {
            variant,
            selected: self.selected || (self.lifted && self.on_shelf),
            focused: keyboard,
        };
        let neural = phase.is_some();
        if phase.is_some() && variant == PieceVariant::Accent {
            words = theme.ink();
        }
        let (surface, border) = match variant {
            PieceVariant::Default => (theme.panel(), Some(Border::Solid(theme.ink()))),
            PieceVariant::Accent => (theme.accent(), Some(Border::Solid(theme.signal()))),
            PieceVariant::Offline => (theme.panel(), Some(Border::Solid(theme.muted()))),
            // The broken or new edge is itself the border.
            _ => (theme.panel(), None),
        };
        let pointer = self.pointer;
        let screen = Screen {
            lit,
            dot,
            color,
            swell: pointer.filter(|_| !still),
        };
        let (ink, ground) = (theme.ink(), theme.ground());
        let stand = match variant {
            PieceVariant::Offline | PieceVariant::Aside => theme.muted(),
            PieceVariant::Accent | PieceVariant::New => theme.signal(),
            _ => ink,
        };
        let detail = if variant == PieceVariant::Accent && phase.is_none() {
            theme.onaccent()
        } else {
            theme.muted()
        };
        let (name, marks) = (Place::default(), Place::default());
        let (named, marked) = (Rc::clone(&name), Rc::clone(&marks));
        let walls = std::mem::take(&mut self.walls);
        let stands = self.stands;
        let icon = self.icon.take();
        let marks_shown = std::mem::take(&mut self.marks);
        div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(words)
            .when(phase.is_none(), |face| {
                face.child(shape.plate(Some(surface), border))
            })
            .when_some(phase, |face, phase| {
                face.child(node.layer(phase, theme, still))
            })
            .child(over(move |bounds, window| {
                let lattice = dots::lattice_of(bounds);
                if neural {
                    for side in &walls {
                        dots::paint_wall(lattice, *side, false, ink, window);
                    }
                    return;
                }
                let mark = marked
                    .get()
                    .map(|bounds| Room::of(lattice, bounds, dots::CLEAR_MARK));
                let name = named
                    .get()
                    .map(|bounds| dots::room_for_name(lattice, bounds));
                if let Some(mark) = mark {
                    mark.clear(lattice, ground, window);
                }
                screen.paint_on(lattice, name, mark, window);
                if foot {
                    dots::paint_stand(lattice, stand, window);
                }
                for side in &walls {
                    dots::paint_wall(lattice, *side, stands, ink, window);
                }
            }))
            .child(
                div()
                    .relative()
                    .max_w(relative(dots::NAME))
                    .flex()
                    .items_center()
                    .gap_by(Space::Near)
                    .child(placed(&name))
                    .children(icon.map(|icon| {
                        icon.with_size(crate::component::Size::Small)
                            .text_color(words)
                    }))
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                Label::new(self.name.clone())
                                    .step(if neural && self.half.get() >= 5. {
                                        Step::Title
                                    } else {
                                        dots::name_step(self.half.get())
                                    })
                                    .max_w_full()
                                    .truncate(),
                            )
                            .children(self.meta.take().map(|meta| {
                                div()
                                    .max_w_full()
                                    .truncate()
                                    .step(Step::Mono)
                                    .text_color(detail)
                                    .child(meta)
                            })),
                    ),
            )
            .when(!marks_shown.is_empty(), |face| {
                face.child(
                    div()
                        .absolute()
                        .top_0()
                        .right_0()
                        .flex()
                        .gap_by(Space::Tight)
                        .child(placed(&marks))
                        .children(marks_shown),
                )
            })
            .when_some(pointer, |face, at| {
                face.child(over(move |bounds, window| {
                    dots::paint_pointer(dots::lattice_of(bounds), at, words, surface, window);
                }))
            })
    }
}

/// The name and the line under it, in the middle of what the row of icons leaves of the plate.
fn caption(
    name: SharedString,
    name_step: Step,
    header: bool,
    meta: Option<SharedString>,
    variant: PieceVariant,
    theme: &Theme,
) -> impl IntoElement {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .pad_x(Space::Tight)
        .when(header, |caption| caption.pb(px(8.)))
        .child(
            Label::new(name)
                .step(name_step)
                .max_w_full()
                .truncate()
                .when(variant == PieceVariant::Offline, |label| {
                    label.bg(theme.panel()).pad_x(Space::Tight)
                }),
        )
        .children(meta.map(|meta| {
            div()
                .max_w_full()
                .truncate()
                .step(Step::Mono)
                .when(variant == PieceVariant::Offline, |line| {
                    line.bg(theme.panel()).pad_x(Space::Tight)
                })
                // On the accent the line keeps the words' colour, which is the one that reads there.
                .when(variant != PieceVariant::Accent, |line| {
                    line.tone(Tone::Muted, theme)
                })
                .child(meta)
        }))
}

fn stand(ink: Hsla) -> impl IntoElement {
    let bar = || div().absolute().top_full().left(relative(0.5)).bg(ink);
    div()
        .child(bar().w(px(1.)).h(px(STEM)))
        .child(bar().mt(px(STEM)).ml(px(-FOOT / 2.)).w(px(FOOT)).h(px(1.)))
}

/// The wall on `side` of a plate, past its stand when it is under one that `stands`.
fn wall(side: Placement, stands: bool, ink: Hsla) -> impl IntoElement {
    let bar = div().absolute().bg(ink);
    let (thick, out) = (px(Stroke::Wall.px()), px(WALL_OUT));
    let along = |bar: Div| bar.top_0().bottom_0().w(thick);
    let across = |bar: Div| bar.left_0().right_0().h(thick);
    match side {
        Placement::Left => along(bar).right_full().mr(out),
        Placement::Right => along(bar).left_full().ml(out),
        Placement::Top => across(bar).bottom_full().mb(out),
        Placement::Bottom => {
            let stand = px(if stands { STEM + 1. } else { 0. });
            across(bar).top_full().mt(out + stand)
        }
    }
}
