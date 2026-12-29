//! What a part says of itself, a box for each state: the same few parts at rest, chosen, focused, disabled, waiting,
//! failed, done, held and dragged. The pointer, the keyboard and a held button show theirs when they are used.

use std::time::Duration;

use saseon::alert::Alert;
use saseon::board::{Board, BoardVariant, Cell, Piece, Slot};
use saseon::button::{Button, ButtonVariants as _, Toggle};
use saseon::draw::{Chamfer, Cut, cut, focus_ring};
use saseon::form::{field, v_form};
use saseon::group_box::{GroupBox, GroupBoxVariants as _};
use saseon::icon::IconName;
use saseon::input::{Input, InputState};
use saseon::lamp::{Lamp, LampState};
use saseon::list::ListItem;
use saseon::progress::Progress;
use saseon::skeleton::Skeleton;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::switch::Switch;
use saseon::text::Step;
use saseon::theme::{Fill, Theme, Tone};
use saseon::{ActiveTheme as _, Disableable as _};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

/// How long a button that holds is held.
const HOLD: Duration = Duration::from_millis(800);
/// A box's width before it grows into the room left in its row, and how wide its board gets.
const BOX: f32 = 280.;
const DESK: f32 = 420.;

pub(super) struct States {
    /// The text in the fields, made the first time they are drawn: one that is right, one that is not.
    fields: Option<[Entity<InputState>; 2]>,
    presses: usize,
    holds: usize,
}

impl States {
    pub(super) const fn new() -> Self {
        Self {
            fields: None,
            presses: 0,
            holds: 0,
        }
    }

    fn fields(&mut self, window: &mut Window, cx: &mut Context<Self>) -> [Entity<InputState>; 2] {
        self.fields
            .get_or_insert_with(|| {
                ["ann@studio.dev", "ann@"]
                    .map(|text| cx.new(|cx| InputState::new(window, cx).default_value(text)))
            })
            .clone()
    }
}

/// Parts side by side.
fn row() -> saseon::Div {
    div().flex().flex_wrap().items_center().gap_by(Space::Near)
}

/// The box of one state: its name, what it looks like in a line, and the parts in it.
fn state(name: &'static str, looks: &'static str, parts: Vec<AnyElement>) -> impl IntoElement {
    div().flex_1().flex_basis(px(BOX)).min_w_0().child(
        GroupBox::new()
            .id(name)
            .title(name)
            .accessibility_label(name)
            .outline()
            .footer(looks)
            .children(parts),
    )
}

/// A control as the keyboard finds it: the ring stands round it only while it has the focus, so here it is drawn.
fn ringed(theme: &Theme, cut: Cut, control: impl IntoElement) -> impl IntoElement {
    div()
        .relative()
        .child(control)
        .child(focus_ring(cut, theme.ring()))
}

impl Render for States {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let [right, wrong] = self.fields(window, cx);
        let pressed = format!("Pressed {}", self.presses);
        let held = format!("Held {}", self.holds);
        let boxes = [
            state(
                "At rest",
                "A line is square. What is filled is cut at its top right.",
                vec![
                    row()
                        .child(Button::new("rest-line").label("Line"))
                        .child(Button::new("rest-plate").label("Plate").plate())
                        .child(Button::new("rest-primary").label("Primary").primary())
                        .into_any_element(),
                    Input::new(&right)
                        .accessibility_label("Mail")
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Under the pointer, and pressed",
                "The pointer is a step off the panel. A press turns a control over.",
                vec![
                    row()
                        .child(
                            Button::new("press")
                                .label("Point and press")
                                .on_click(cx.listener(|states, _, _, cx| {
                                    states.presses += 1;
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .step(Step::Mono)
                                .tone(Tone::Muted, &theme)
                                .child(pressed),
                        )
                        .into_any_element(),
                    ListItem::new("point")
                        .title("A row")
                        .on_click(|_, _, _| {})
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Chosen",
                "The chosen one is the plate, and what it holds is drawn in the other look.",
                vec![
                    row()
                        .child(
                            Toggle::new("chosen-toggle")
                                .label("Chosen")
                                .checked(true)
                                .on_click(|_, _, _| {}),
                        )
                        .child(
                            Toggle::new("not-toggle")
                                .label("Not")
                                .on_click(|_, _, _| {}),
                        )
                        .child(
                            Switch::new("chosen-switch")
                                .accessibility_label("On")
                                .checked(true),
                        )
                        .into_any_element(),
                    ListItem::new("chosen-row")
                        .title("A chosen row")
                        .meta("12 of 80")
                        .selected(true)
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Focused",
                "The ring, 3px off, wherever the keyboard is. Press Tab to move it.",
                vec![
                    row()
                        .gap_by(Space::Inset)
                        .child(ringed(
                            &theme,
                            Cut::default(),
                            Button::new("focus-line").label("Line"),
                        ))
                        .child(ringed(
                            &theme,
                            cut(Chamfer::Key),
                            Button::new("focus-plate").label("Plate").plate(),
                        ))
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Disabled",
                "Faded to 0.45, out of the Tab order and deaf to the pointer.",
                vec![
                    row()
                        .child(Button::new("off-line").label("Line").disabled(true))
                        .child(
                            Button::new("off-plate")
                                .label("Plate")
                                .plate()
                                .disabled(true),
                        )
                        .child(
                            Switch::new("off-switch")
                                .accessibility_label("Not now")
                                .disabled(true),
                        )
                        .into_any_element(),
                    ListItem::new("off-row")
                        .title("A row not now")
                        .on_click(|_, _, _| {})
                        .disabled(true)
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Waiting",
                "Hatched where nothing is yet. What turns stands still under Reduce Motion.",
                vec![
                    row()
                        .child(Button::new("loading").label("Saving").loading(true))
                        .child(Lamp::new("waiting", LampState::Waiting, "Waiting"))
                        .into_any_element(),
                    Progress::new("unknown")
                        .accessibility_label("Copy")
                        .loading(true)
                        .into_any_element(),
                    Skeleton::new().h(px(28.)).w_full().into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Failed",
                "The error colour, never alone: a cross, a word, what to do.",
                vec![
                    v_form()
                        .child(
                            field()
                                .label("Mail")
                                .error("It has no domain.")
                                .child(Input::new(&wrong).accessibility_label("Mail that fails")),
                        )
                        .into_any_element(),
                    Lamp::new("failed", LampState::Failed, "Could not connect").into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Done",
                "What went well says so once, and steps back.",
                vec![
                    Alert::success("done", "Every file was copied.").into_any_element(),
                    Progress::new("all")
                        .accessibility_label("Copied")
                        .value(100.)
                        .value_text("All of it")
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Held",
                "It runs only once it is held for its time. Let go early and nothing does.",
                vec![
                    row()
                        .child(
                            Button::dial("held-dial", IconName::Power, "Power")
                                .tooltip("Hold it down")
                                .on_hold(
                                    HOLD,
                                    cx.listener(|states, (): &(), _, cx| {
                                        states.holds += 1;
                                        cx.notify();
                                    }),
                                ),
                        )
                        .child(
                            Button::new("held-button")
                                .label("Hold")
                                .danger()
                                .tooltip("Hold it down")
                                .on_hold(
                                    HOLD,
                                    cx.listener(|states, (): &(), _, cx| {
                                        states.holds += 1;
                                        cx.notify();
                                    }),
                                ),
                        )
                        .child(div().step(Step::Mono).tone(Tone::Muted, &theme).child(held))
                        .into_any_element(),
                ],
            )
            .into_any_element(),
            state(
                "Dragged, and where it may be let go",
                "What is carried is lifted. A cell that takes it is a dotted edge in the accent.",
                vec![
                    div()
                        .max_w(px(DESK))
                        .child(
                            Board::new("drag", 3, 1)
                                .with_variant(BoardVariant::Dots)
                                .accessibility_label("Cells")
                                .piece(
                                    Cell::new(0, 0),
                                    Piece::new("carried", "carried").lifted(true),
                                )
                                .slot(Cell::new(1, 0), Slot::free("free", "Let it go here"))
                                .slot(Cell::new(2, 0), Slot::taken("taken", "Taken")),
                        )
                        .into_any_element(),
                ],
            )
            .into_any_element(),
        ];
        div()
            .id("states-screen")
            .size_full()
            .overflow_y_scroll()
            .fill(Fill::Panel, &theme)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_by(Space::Section)
                    .pad(Space::Section)
                    .children(boxes),
            )
    }
}
