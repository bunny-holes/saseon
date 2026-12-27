//! What stands in a cell of a board, or waits on a shelf.

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Toggled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::callback::Callback;
use crate::draw::{
    Border, Chamfer, Cut, Fade, Stroke, edged_plate, focus_ring, focus_visible, hatch,
};
use crate::icon::Icon;
use crate::label::Label;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Theme, Tone};
use crate::{Placement, Selectable, Sizable as _};

/// How much a piece's top right corner is cut.
pub(super) const CUT: f32 = Chamfer::Row.px();
/// The stand under a piece: a stem down from its middle and a foot across the stem's end.
const STEM: f32 = 9.;
const FOOT: f32 = 30.;
/// The brackets round a chosen piece: four corners of two bars each, standing this far outside of it.
const BRACKET_LENGTH: f32 = 9.;
const BRACKET_WIDTH: f32 = Stroke::Mark.px();
const BRACKET_REACH: f32 = 6.;
/// How far under the piece its commands stand.
const COMMANDS_TOP: f32 = 5.;
/// What a piece keeps of itself while the pointer moves it over the board, so the one under it shows, and what stays of
/// it on the shelf meanwhile.
const LIFTED: f32 = Fade::Lifted.share();
const LEFT_BEHIND: f32 = 0.4;

/// What a [`Piece`] says of the thing it stands for, apart from its words.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PieceVariant {
    /// It is there: ink on the panel in an ink line.
    #[default]
    Default,
    /// The one the others stand round, filled with the accent.
    Accent,
    /// It has its cell, but something is still asked for: a dashed ink line.
    Pending,
    /// It is not there now: hatched, its words muted.
    Offline,
    /// It was just found and waits: an accent line.
    New,
    /// It was set aside, or stands elsewhere: a dashed hair line with nothing behind it, its words muted.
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
}

/// A thing on a [`Board`](super::Board) or a [`Shelf`](super::Shelf): a plate cut at its top right corner, with an icon
/// at its left and marks at its right, its name in the middle and a line under the name. [`PieceVariant`] says how the
/// thing stands; a chosen one ([`Selectable`]) stands in brackets.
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
    on_shelf: bool,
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
            on_shelf: false,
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

    pub(super) fn on_shelf(mut self) -> Self {
        self.on_shelf = true;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Face {
            fill,
            line,
            words,
            icon: glyph,
        } = self.variant.face(&theme);
        let cut = Cut::top_right(CUT);
        let commands_top = COMMANDS_TOP + if self.stands { STEM + 1. } else { 0. };
        let stands = self.stands && !self.lifted;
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

        let plate = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // The plate's line, which it draws over the box's edge.
            .p(px(1.))
            .text_color(words)
            .when(self.lifted, |plate| {
                plate.opacity(if self.on_shelf { LEFT_BEHIND } else { LIFTED })
            })
            .when(self.variant == PieceVariant::Offline, |plate| {
                plate.child(hatch(cut, theme.hair(), theme.panel()))
            })
            .child(edged_plate(cut, fill, Some(line)))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_start()
                    .h(px(20.))
                    .pad_x(Space::Near)
                    .pt(px(6.))
                    .children(self.icon.map(|icon| {
                        icon.with_size(crate::component::Size::Small)
                            .text_color(glyph)
                    }))
                    .child(
                        div()
                            .ml_auto()
                            .flex()
                            .gap_by(Space::Tight)
                            .children(self.marks),
                    ),
            )
            .child(caption(self.name.clone(), self.meta, self.variant, &theme))
            .when_some(self.on_lift, |plate, lift| {
                let hand = if self.lifted {
                    Div::cursor_grabbing
                } else {
                    Div::cursor_grab
                };
                hand(plate).on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    lift(event, window, cx);
                })
            });

        let selector = self.id.to_string();
        let is_button = self.on_click.is_some();
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .role(if is_button { Role::Button } else { Role::Group })
            .aria_label(self.label.unwrap_or(self.name))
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
            .when_some(self.on_click, |piece, click| {
                piece.on_click(move |event, window, cx| click(event, window, cx))
            })
            .when_some(self.on_nudge, |piece, nudge| {
                piece.on_key_down(move |event, window, cx| {
                    let Some(side) = side_of(event) else { return };
                    window.prevent_default();
                    cx.stop_propagation();
                    nudge(&side, window, cx);
                })
            })
            .child(plate)
            .when(stands, |piece| piece.child(stand(theme.ink())))
            .when(self.selected || (self.lifted && self.on_shelf), |piece| {
                piece.child(brackets(theme.ring()))
            })
            .when(!self.commands.is_empty(), |piece| {
                piece.child(
                    div()
                        .absolute()
                        .top_full()
                        .mt(px(commands_top))
                        .left_0()
                        .w_full()
                        .flex()
                        .justify_center()
                        .gap_by(Space::Tight)
                        .children(self.commands),
                )
            })
            .when(keyboard, |piece| piece.child(focus_ring(cut, theme.ring())))
    }
}

/// The name and the line under it, in the middle of what the row of icons leaves of the plate.
fn caption(
    name: SharedString,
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
        .pb(px(8.))
        .child(Label::title(name).max_w_full().truncate())
        .children(meta.map(|meta| {
            div()
                .max_w_full()
                .truncate()
                .step(Step::Mono)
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

fn brackets(color: Hsla) -> impl IntoElement {
    let bar = |width: f32, height: f32| div().absolute().w(px(width)).h(px(height)).bg(color);
    let across = || bar(BRACKET_LENGTH, BRACKET_WIDTH);
    let down = || bar(BRACKET_WIDTH, BRACKET_LENGTH);
    let out = px(-BRACKET_REACH);
    div()
        .absolute()
        .top(out)
        .left(out)
        .right(out)
        .bottom(out)
        .child(across().top_0().left_0())
        .child(down().top_0().left_0())
        .child(across().top_0().right_0())
        .child(down().top_0().right_0())
        .child(across().bottom_0().right_0())
        .child(down().bottom_0().right_0())
        .child(across().bottom_0().left_0())
        .child(down().bottom_0().left_0())
}
