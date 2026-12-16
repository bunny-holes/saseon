//! Commands with the primary, outlined and ghost treatments of the web buttons, and the danger treatment of a command
//! that destroys: [`Button`], drawn as [`ButtonVariants`] says, pressed or, for what is hard to take back, held
//! ([`Button::on_hold`]). A [`Toggle`] stays on or off, and a [`ToggleGroup`] is a row of choices of which one is on, as
//! GPUI Kit's `button` module has them.

mod hold;
mod toggle;
pub(crate) mod toggle_group;

pub use toggle::Toggle;
pub use toggle_group::ToggleGroup;

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _,
    Styled, Window, WindowControlArea, prelude::FluentBuilder as _, px, svg,
};

use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, Danger, SANS, Theme};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Disableable, Selectable, Sizable, Size};
use gpui_base as base;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Visible,
    IconOnly,
}

struct Interaction {
    focus: FocusHandle,
    armed: Option<SharedString>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Line,
    Primary,
    Plate,
    Ghost,
}

/// The height of a control drawn at `size`, and the side of one that shows only its icon: 36px at the default, the
/// draft's `.cmd`; 28px small, a command among other small things, such as on a card or in a player; 24px extra small,
/// an icon button inside a small field or a dense row. saseon has no larger control: `Large` is drawn as the default.
pub const fn height(size: Size) -> f32 {
    match size {
        Size::Medium | Size::Large => 36.,
        Size::Small => 28.,
        Size::XSmall => 24.,
    }
}

/// The room on each side of a button's label at `size`.
const fn padding(size: Size) -> f32 {
    match size {
        Size::Medium | Size::Large => 16.,
        Size::Small => 10.,
        Size::XSmall => 8.,
    }
}

/// The size of a button's label at `size`: 14px at the default, 12px smaller. Its icon is 16px at every size.
const fn text(size: Size) -> f32 {
    match size {
        Size::Medium | Size::Large => 14.,
        Size::Small | Size::XSmall => 12.,
    }
}

/// How a button is drawn, as GPUI Kit's `ButtonVariant` names it. A button is one of them, the last it was given, and
/// [`Button::outline`] draws it with its line in place of its fill.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ButtonVariant {
    /// The line round it, as the line language draws a command: outlined with or without [`Button::outline`].
    #[default]
    Default,
    /// Filled with the accent.
    Primary,
    /// Filled with the plate: the one command of a view that goes ahead. saseon's own.
    Plate,
    /// The line only under the pointer or the keyboard focus.
    Ghost,
    /// A command that destroys: one that removes, deletes or ends something. Filled red, or outlined red with
    /// [`Button::outline`].
    Danger,
    /// A command that destroys, drawn as a ghost: red words and no line until the pointer or the keyboard is on it.
    /// saseon's own: GPUI Kit's ghost takes no colour, and its danger is filled or outlined.
    DangerGhost,
}

/// A control drawn in one of the [`ButtonVariant`]s, by GPUI Kit's names, and saseon's plate and ghost that destroys.
pub trait ButtonVariants: Sized {
    /// Draws it as `variant`, in place of the one it had.
    #[must_use]
    fn with_variant(self, variant: ButtonVariant) -> Self;

    /// Fills it with the accent.
    #[must_use]
    fn primary(self) -> Self {
        self.with_variant(ButtonVariant::Primary)
    }

    /// Fills it with the plate: the one command of a view that goes ahead, as the line language draws it. Under the
    /// pointer the plate lightens toward the panel.
    #[must_use]
    fn plate(self) -> Self {
        self.with_variant(ButtonVariant::Plate)
    }

    /// Shows the line only on hover or keyboard focus.
    #[must_use]
    fn ghost(self) -> Self {
        self.with_variant(ButtonVariant::Ghost)
    }

    /// Marks a command that destroys: one that removes, deletes or ends something. Filled red; with
    /// [`Button::outline`], outlined red.
    #[must_use]
    fn danger(self) -> Self {
        self.with_variant(ButtonVariant::Danger)
    }

    /// Marks a command that destroys, drawn as a ghost: red words, and the line only on hover or keyboard focus.
    #[must_use]
    fn danger_ghost(self) -> Self {
        self.with_variant(ButtonVariant::DangerGhost)
    }
}

/// What a button runs: on a press, or once it has been held for a time.
enum Action {
    Click(Callback<ClickEvent>),
    Hold(Duration, hold::Action),
}

/// How a button takes focus: its own handle or the host's, whether Tab stops at it, and whether it takes focus at mount.
struct Focusing {
    shared: Option<FocusHandle>,
    tab_stop: bool,
    autofocus: bool,
}

/// A labelled command. Supply an action with [`Self::on_click`], or [`Self::on_hold`], to enable it.
/// Enabled buttons respond to the pointer, Enter and Space and take part in tab order.
///
/// Under it is the behaviour layer's `Button`, which takes the pointer, Enter and Space, the focus and the Tab order, and
/// tells assistive technology its role, its name and whether it is disabled. saseon draws it, names it by its words (or
/// [`Self::accessibility_label`]), and adds what the layer has not: the variants, the sizes, the danger steps,
/// [`Self::guarded`] and [`Self::on_hold`].
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    variant: ButtonVariant,
    outline: bool,
    size: Size,
    icon: Option<IconName>,
    display: Label,
    tip: Option<SharedString>,
    tip_at: Placement,
    selected: Option<bool>,
    expanded: Option<bool>,
    focus: Focusing,
    confirm: Option<SharedString>,
    area: Option<WindowControlArea>,
    disabled: bool,
    action: Option<Action>,
}

impl Button {
    /// An outlined button with a stable id and a visible, accessible name.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            name: None,
            variant: ButtonVariant::Default,
            outline: false,
            size: Size::Medium,
            icon: None,
            display: Label::Visible,
            tip: None,
            tip_at: Placement::Bottom,
            selected: None,
            expanded: None,
            focus: Focusing {
                shared: None,
                tab_stop: true,
                autofocus: false,
            },
            confirm: None,
            area: None,
            disabled: false,
            action: None,
        }
    }

    /// A square button. Its name is both its accessible label and its default tip.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: IconName,
        name: impl Into<SharedString>,
    ) -> Self {
        let mut button = Self::new(id, name).icon(icon);
        button.display = Label::IconOnly;
        button.tip = Some(button.label.clone());
        button
    }

    /// Supply the pointer and keyboard hint independently of the accessible name.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Float the tooltip at another side of the button than under it: over it at the bottom of a window, beside it in
    /// a column.
    #[must_use]
    pub fn tooltip_placement(mut self, at: Placement) -> Self {
        self.tip_at = at;
        self
    }

    /// Give assistive technology `name` instead of the visible label, when the label alone does not say what the
    /// button does: a count, a sign, or the same word on every row ("Remove" on each, named "Remove Ann").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Report whether the content this button discloses is visible.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Share the host's focus handle, for example inside a dialog, or so the host can move focus to the button.
    /// The button keeps its place in the Tab order whatever the handle was made with.
    #[must_use]
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus.shared = Some(focus.clone());
        self
    }

    /// Whether Tab stops at the button: `true` unless set. Leave out only a button whose work a key on what holds it
    /// does too, as a field's clear button, whose work Escape in the field does.
    #[must_use]
    pub fn tab_stop(mut self, stop: bool) -> Self {
        self.focus.tab_stop = stop;
        self
    }

    /// Focus once when the enabled button first mounts.
    #[must_use]
    pub fn autofocus(mut self) -> Self {
        self.focus.autofocus = true;
        self
    }

    /// Require a second activation with a visible confirmation label.
    /// Escape, clicking elsewhere or losing focus cancels. Use a distinct id per target.
    #[must_use]
    pub fn guarded(mut self, confirm: impl Into<SharedString>) -> Self {
        self.confirm = Some(confirm.into());
        self
    }

    /// Draw its line in place of its fill, as GPUI Kit's `outline` does: a [`ButtonVariant::Danger`] is outlined red, at
    /// rest on the panel. The default is outlined already; the line language has no outlined accent, plate or ghost,
    /// so it leaves them as they are.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Register a platform hit area. The host supplies the action.
    #[must_use]
    pub fn window_control(mut self, area: WindowControlArea) -> Self {
        self.area = Some(area);
        self
    }

    /// Draw an icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Run an action once on activation. It takes the place of [`Self::on_hold`]: a button has one action, the last it
    /// is given.
    #[must_use]
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Action::Click(Box::new(action)));
        self
    }

    /// Run `action` only once the button has been held down for `time`, for a command that is hard to take back. The
    /// pointer, a finger or Space or Return on the focused button holds it; let go before `time` is up and nothing
    /// runs.
    ///
    /// A ring stands in for the pointer on it, as the line language draws a hold (the draft's `HoldCursor`): a circle of
    /// the panel with an ink line and dot, and an arc of the accent that fills it clockwise from the top over `time`.
    /// Held by the keys, the ring stands in the middle of the button, and the button looks held down as under the
    /// pointer. Let go early, the pointer's ring empties and the keys' goes; the hold ends too when the pointer or the
    /// finger leaves the button, when the focus leaves it while the keys hold it, or when the window goes to the back.
    /// Done, the ring goes until the pointer moves again. Under reduced motion
    /// ([`follow_system_reduce_motion`](crate::motion::follow_system_reduce_motion)) it still asks for the hold, but the
    /// arc is full at once, as the draft's has no transition there. A finger holds it from when the system takes the
    /// touch for a long press. GPUI cannot hide the pointer, so the arrow stays under the ring.
    ///
    /// Assistive technology reads its [`Self::tooltip`] after its name: say there what holding does ("Hold to stop").
    /// While it is held, its value is how far the hold has come, from 0 to 100. It offers no press of its own, as a
    /// press cannot be held. It takes the place of [`Self::on_click`], as the last action given does, and asks no second
    /// press: [`Self::guarded`] is left out.
    #[must_use]
    pub fn on_hold(
        mut self,
        time: Duration,
        action: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Action::Hold(time, Rc::new(action)));
        self
    }
}

/// Draws the button at a size: 36px high at the default, 28px small, 24px extra small (see [`height`]).
impl Sizable for Button {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Highlight this choice and expose selection (checked for radio and check controls).
impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.selected == Some(true)
    }
}

/// Dim the button and suppress focus, hover and activation even if it has an action.
impl Disableable for Button {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Outlined unless told: filled with the accent or the plate, or a ghost. A command that destroys, one that removes,
/// deletes or ends something, is [`ButtonVariant::Danger`], filled, outlined ([`Button::outline`]) or a ghost
/// ([`ButtonVariant::DangerGhost`]). At rest its words, its icon and its line are red (error 800 in light, 400 in dark,
/// which read on the panel, `panel2` and the ground), and a filled one takes the error fill. Under the pointer an
/// outlined one or a ghost fills, and a filled one takes a step toward the panel; held down, any takes a step toward the
/// ink. A choice ([`Selectable::selected`]) fills only while it is on: off, it steps to `panel2`
/// under the pointer and to the ground held down, and stays red. Disabled, it has no red: an outlined one is the
/// default's disabled look, a filled one the plate's, a ghost a ghost's. With [`Button::guarded`] it is red at rest
/// and armed as any guard is.
impl ButtonVariants for Button {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Button {
    /// How the button is drawn when it is not a choice that is on, and whether it is drawn as a command that destroys.
    fn kind(&self) -> (Kind, bool) {
        match self.variant {
            ButtonVariant::Default => (Kind::Line, false),
            ButtonVariant::Primary => (Kind::Primary, false),
            ButtonVariant::Plate => (Kind::Plate, false),
            ButtonVariant::Ghost => (Kind::Ghost, false),
            ButtonVariant::Danger if self.outline => (Kind::Line, true),
            ButtonVariant::Danger => (Kind::Plate, true),
            ButtonVariant::DangerGhost => (Kind::Ghost, true),
        }
    }
}

/// What a danger button is painted with in one state: its fill (none for a ghost at rest), its line, and its words and
/// icon.
#[derive(Clone, Copy)]
struct Paint {
    fill: Option<Hsla>,
    line: Hsla,
    words: Hsla,
}

impl Paint {
    fn on<S: Styled>(self, style: S) -> S {
        let style = style.border_color(self.line).text_color(self.words);
        match self.fill {
            Some(fill) => style.bg(fill),
            None => style,
        }
    }
}

/// How a danger button is painted at rest, under the pointer and held down.
#[derive(Clone, Copy)]
struct Steps {
    rest: Paint,
    hover: Paint,
    held: Paint,
}

impl Steps {
    /// A filled danger button (primary, plate, a choice that is on) and an armed guard stay filled: a step toward the
    /// panel under the pointer, toward the ink held down, as the plate steps. An outlined one fills under the pointer,
    /// unless it is a choice that is off: a fill would say it is on, so it steps off the panel instead (`panel2`, then
    /// the ground) and keeps its words and line red.
    fn danger(theme: &Theme, kind: Kind, armed: bool, off: bool) -> Self {
        let tone = theme.danger(Danger::Tone);
        let fill = theme.danger(Danger::Fill);
        let held = theme.danger(Danger::Held);
        let filled = |fill, line| Paint {
            fill: Some(fill),
            line,
            words: theme.onplate,
        };
        let outlined = |fill, line| Paint {
            fill,
            line,
            words: tone,
        };
        if armed {
            return Self {
                rest: filled(fill, fill),
                hover: filled(fill, theme.ink),
                held: filled(held, held),
            };
        }
        if matches!(kind, Kind::Primary | Kind::Plate) && !off {
            return Self {
                rest: filled(fill, fill),
                hover: filled(theme.danger(Danger::Lit), theme.ink),
                held: filled(held, held),
            };
        }
        let rest = if matches!(kind, Kind::Ghost) {
            outlined(None, theme.panel.opacity(0.))
        } else {
            outlined(Some(theme.panel), tone)
        };
        if off {
            Self {
                rest,
                hover: outlined(Some(theme.panel2), tone),
                held: outlined(Some(theme.ground), tone),
            }
        } else {
            Self {
                rest,
                hover: filled(fill, theme.ink),
                held: filled(held, held),
            }
        }
    }
}

/// How a button is painted held down: a danger button by its steps, any other on the plate.
fn held_down<S: Styled>(style: S, steps: Option<Steps>, theme: &Theme) -> S {
    match steps {
        Some(steps) => steps.held.on(style),
        None => style
            .bg(theme.plate)
            .border_color(theme.plate)
            .text_color(theme.onplate),
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let (kind, is_danger) = self.kind();
        let id = self.id;
        let holds = matches!(self.action, Some(Action::Hold(..)));
        let action = self.action.filter(|_| !self.disabled);
        let tab_stop = self.focus.tab_stop;
        let state = window.use_keyed_state(id.clone(), cx, |window, cx| {
            let focus = self
                .focus
                .shared
                .clone()
                .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
            if self.focus.autofocus && action.is_some() {
                focus.focus(window, cx);
            }
            Interaction { focus, armed: None }
        });
        // GPUI takes a handle's own flag for the Tab order, and a shared one was made by the host: the button says.
        let focus = self
            .focus
            .shared
            .unwrap_or_else(|| state.read(cx).focus.clone())
            .tab_stop(tab_stop);
        let armed = state.update(cx, |state, _| {
            if self.confirm.is_none()
                || !matches!(action, Some(Action::Click(_)))
                || !focus.is_focused(window)
                || state.armed.as_ref() != Some(&self.label)
            {
                state.armed = None;
            }
            state.armed.is_some()
        });
        // A button that holds keeps the hold under way and where the pointer is on it.
        let holding = holds.then(|| hold::Hold::of(&id, window, cx));
        if let Some(holding) = &holding {
            hold::settle(holding, action.is_some(), focus.is_focused(window), cx);
        }
        let held = holding
            .as_ref()
            .and_then(|holding| hold::under_way(holding, cx));
        // GPUI draws a button held down only under the pointer: held by the keys or a finger, the button says so itself.
        let held_by_hand = held.is_some_and(|(by, _)| by != hold::By::Pointer);
        let kind = if self.selected == Some(true) {
            Kind::Primary
        } else {
            kind
        };
        let danger = theme.danger(Danger::Fill);
        let close = self.area == Some(WindowControlArea::Close);
        // A danger button says so at rest too, unless it is disabled. A choice that is off keeps from filling.
        let steps = (is_danger && action.is_some())
            .then(|| Steps::danger(&theme, kind, armed, self.selected == Some(false)));
        // While the keyboard is on it, a button's line is its words' colour where it is filled with danger, so it shows
        // on the fill, and the danger tone where it is not; the ink on any other.
        let edge = match steps {
            Some(steps) => steps.rest.words,
            None if armed => theme.onplate,
            None => theme.ink,
        };
        let label = self
            .confirm
            .as_ref()
            .filter(|_| armed)
            .unwrap_or(&self.label)
            .clone();
        let name = if armed {
            label.clone()
        } else {
            self.name.clone().unwrap_or_else(|| label.clone())
        };
        // A button that holds is read with its tip after its name, unless the tip is its name: what holding it does.
        let hint = self.tip.clone().filter(|tip| holds && *tip != name);
        // GPUI draws an icon only in the colour set on the icon itself, so the icon takes the colour the label has in each
        // state: at rest, under the pointer and while pressed.
        let group = SharedString::from(format!("button-{id}"));
        let (icon_color, icon_hover, icon_held) = if let Some(steps) = steps {
            (steps.rest.words, steps.hover.words, steps.held.words)
        } else {
            let rest = if armed || matches!(kind, Kind::Plate) {
                theme.onplate
            } else if matches!(kind, Kind::Primary) {
                theme.onaccent
            } else {
                theme.ink
            };
            let hover = if close || armed || matches!(kind, Kind::Primary | Kind::Plate) {
                theme.onplate
            } else {
                rest
            };
            (rest, hover, theme.onplate)
        };
        let (icon_color, icon_hover) = if held_by_hand {
            (icon_held, icon_held)
        } else {
            (icon_color, icon_hover)
        };
        let icon_group = group.clone();
        let icon_id = ElementId::Name(format!("{id}-icon").into());
        let selector = id.clone();
        // The behaviour layer's button takes the pointer, Enter and Space, the focus and the Tab order, and tells assistive
        // technology its role, its name and whether it is disabled. Its words are not its name, so it is always given one.
        let button = base::Button::new(id.clone())
            .debug_selector(move || selector.to_string())
            .accessibility_label(name)
            .when_some(hint, gpui::StatefulInteractiveElement::aria_description)
            // How far a hold has come, as the behaviour layer's progress tells it: 0 to 100.
            .when_some(held, |button, (_, share)| {
                button
                    .aria_numeric_value(f64::from((share * 100.).round()))
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
            })
            .when_some(
                self.selected,
                gpui::StatefulInteractiveElement::aria_selected,
            )
            .when_some(
                self.expanded,
                gpui::StatefulInteractiveElement::aria_expanded,
            )
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(px(height(self.size)))
            .map(|b| {
                if self.display == Label::IconOnly && !armed {
                    b.w(px(height(self.size)))
                } else {
                    b.px(px(padding(self.size)))
                }
            })
            .border_1()
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(text(self.size)))
            .line_height(px(text(self.size)))
            .whitespace_nowrap()
            .text_color(theme.ink)
            .when_some(
                if armed {
                    Some(IconName::Warn)
                } else {
                    self.icon
                },
                |row, icon| {
                    row.child(
                        svg()
                            .path(icon.path())
                            .id(icon_id)
                            .size(px(16.))
                            .text_color(icon_color)
                            .group_hover(icon_group.clone(), move |style| {
                                style.text_color(icon_hover)
                            })
                            .group_active(icon_group, move |style| style.text_color(icon_held)),
                    )
                },
            )
            .when(self.display == Label::Visible || armed, |b| b.child(label));
        let button = if let Some(steps) = steps {
            steps.rest.on(button)
        } else {
            match kind {
                Kind::Line => button.border_color(theme.ink).bg(theme.panel),
                Kind::Primary => button
                    .border_color(theme.accent)
                    .bg(theme.accent)
                    .text_color(theme.onaccent),
                Kind::Plate => button
                    .border_color(theme.plate)
                    .bg(theme.plate)
                    .text_color(theme.onplate),
                Kind::Ghost => button.border_color(theme.panel.opacity(0.)),
            }
        };
        let button = button.when(held_by_hand, |b| held_down(b, steps, &theme));
        #[cfg(feature = "test-support")]
        let trace_id = id.clone();
        #[cfg(feature = "test-support")]
        let button =
            crate::test::ControlTrace::watch(button, id.to_string(), Some(focus.clone()), cx);
        let Some(action) = action else {
            return button.disabled(true).opacity(0.45).into_any_element();
        };
        let keyboard = focus_visible(&focus, window);
        let button = button.when(keyboard, |b| {
            b.relative()
                .child(focus_ring(Cut::bottom_right(0.), theme.ring))
        });
        let ring = holding
            .as_ref()
            .and_then(|holding| hold::ring(holding, &id, window, cx));
        let name = SharedString::from(id.to_string());
        let button = if let Some(text) = self.tip.filter(|_| !armed) {
            with_tooltip(button, id, text, self.tip_at, keyboard, window, cx)
        } else {
            button
        };
        let button = button
            .group(group)
            .track_focus(&focus)
            .tab_stop(tab_stop)
            .when_some(self.area, gpui::InteractiveElement::window_control_area)
            .when(armed, |b| {
                let outside = state.clone();
                let escape = state.clone();
                b.bg(danger)
                    .border_color(danger)
                    .text_color(theme.onplate)
                    .on_mouse_down_out(move |_, _, cx| {
                        outside.update(cx, |s, cx| {
                            s.armed = None;
                            cx.notify();
                        });
                    })
                    .on_key_down(move |event, _, cx| {
                        if event.keystroke.key == "escape" {
                            escape.update(cx, |s, cx| {
                                s.armed = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
            })
            .hover(move |style| {
                if held_by_hand {
                    held_down(style, steps, &theme)
                } else if let Some(steps) = steps {
                    steps.hover.on(style)
                } else if close || armed {
                    style
                        .bg(danger)
                        .text_color(theme.onplate)
                        .border_color(theme.ink)
                } else {
                    match kind {
                        Kind::Line => style.bg(theme.panel2),
                        Kind::Ghost => style.border_color(theme.ink),
                        Kind::Primary => style
                            .bg(theme.hover(theme.plate))
                            .border_color(theme.ink)
                            .text_color(theme.onplate),
                        Kind::Plate => style
                            .bg(theme.hover(theme.plate))
                            .border_color(theme.hover(theme.plate)),
                    }
                }
            })
            .focus_visible(move |style| style.underline().border_color(edge))
            .active(move |style| held_down(style, steps, &theme));
        let (time, run) = match action {
            Action::Hold(time, run) => (time, run),
            Action::Click(action) => {
                return button
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        if self.confirm.is_some() {
                            if event.click_count() > 1 {
                                return;
                            }
                            focus.focus(window, cx);
                            let confirmed = state.update(cx, |s, cx| {
                                cx.notify();
                                if armed && s.armed.take().is_some() {
                                    true
                                } else {
                                    s.armed = Some(self.label.clone());
                                    false
                                }
                            });
                            if !confirmed {
                                return;
                            }
                        }
                        #[cfg(feature = "test-support")]
                        crate::test::ControlTrace::activated(&trace_id, window, cx);
                        action(event, window, cx);
                    })
                    .into_any_element();
            }
        };
        // The ring stands in for the pointer, so the pointer takes no hand.
        let holding = holding.expect("a button that holds made its hold's state above");
        hold::listen(button, &holding, time, run, name)
            .children(ring)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, ThemeMode};
    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };
    use gpui::{Role, div};
    use std::collections::BTreeSet;

    #[derive(Default)]
    struct Probe(usize);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(Button::new("primary", "Apply").primary().on_click(count()))
                .child(Button::new("line", "Edit").on_click(count()))
                .child(
                    Button::new("ghost", "Undo")
                        .ghost()
                        .icon(IconName::Undo)
                        .on_click(count()),
                )
                .child(
                    Button::new("disabled", "Locked")
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn only_enabled_buttons_activate(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let ids = ["primary", "line", "ghost", "disabled"];
        for (step, id) in ids.iter().enumerate() {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            insta::assert_snapshot!(
                format!("structure_{id}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &ids)
                )
            );
            window.simulate_click(at, Modifiers::none());
            assert_eq!(
                probe.read_with(&window, |probe, _| probe.0),
                (step + 1).min(3)
            );
        }
        window.update(Window::focus_next);
        window.run_until_parked();
        for key in ["enter", "space"] {
            // GPUI's keystroke helper simulates only key-down. Activation happens on release.
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                window.dispatch_event(
                    PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse(key)
                            .expect("Enter and Space are key names"),
                    }),
                    cx,
                );
            });
        }
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 5);
    }

    /// What the behaviour layer records of each button: its role and name, whether it has the focus and whether it is
    /// disabled (#59).
    #[gpui::test]
    fn the_behaviour_layer_reads_each_button(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, cx) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let find = |window: &mut VisualTestContext, id: &'static str| {
            window.update(|window, _| window.find(id))
        };
        let line = find(&mut window, "line");
        assert_eq!(line.role(), Some(Role::Button));
        assert_eq!(line.label(), Some("Edit"), "its words name it");
        assert_eq!(line.disabled(), None);
        assert_eq!(line.focused(), Some(false));
        let locked = find(&mut window, "disabled");
        assert_eq!(locked.disabled(), Some(true));
        assert_eq!(locked.focused(), None, "it takes no focus");
        // Tab goes through the three that can be used and passes the disabled one by.
        for id in ["primary", "line", "ghost", "primary"] {
            window.update(Window::focus_next);
            window.run_until_parked();
            assert_eq!(find(&mut window, id).focused(), Some(true), "{id}");
        }
    }

    struct Roles;

    impl Render for Roles {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(4.))
                .child(
                    Button::new("chosen", "Library")
                        .selected(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("menu", "More")
                        .expanded(false)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn a_button_tells_its_role_and_state(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_roles, cx) = cx.add_window_view(|_, _| Roles);
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let chosen = window.update(|window, _| window.find("chosen"));
        assert_eq!(chosen.role(), Some(Role::Button));
        assert_eq!(chosen.selected(), Some(true));
        let menu = window.update(|window, _| window.find("menu"));
        assert_eq!(menu.expanded(), Some(false));
    }

    /// A host that shares a plain focus handle with its button, as a view does to focus the button later.
    struct SharedProbe(FocusHandle);

    impl Render for SharedProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(4.))
                .child(Button::new("first", "First").on_click(|_, _, _| {}))
                .child(
                    Button::new("shared", "Shared")
                        .track_focus(&self.0)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn a_shared_focus_keeps_the_button_in_the_tab_order(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, cx| SharedProbe(cx.focus_handle()));
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        window.run_until_parked();
        let shared = probe.read_with(&window, |probe, _| probe.0.clone());
        assert!(window.update(|window, _| shared.is_focused(window)));
        window.update(Window::focus_next);
        assert!(!window.update(|window, _| shared.is_focused(window)));
    }

    #[derive(Default)]
    struct GuardProbe {
        count: usize,
        disabled: bool,
    }

    impl Render for GuardProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(
                    Button::new("remove", "Remove")
                        .guarded("Confirm")
                        .disabled(self.disabled)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Button::icon_only("close", IconName::Close, "Close")
                        .ghost()
                        .window_control(WindowControlArea::Close)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn guard_requires_a_separate_activation_and_cancels_on_blur_or_disable(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (view, window) = cx.add_window_view(|_, _| GuardProbe::default());
        window.run_until_parked();
        let position = point(px(18.), px(18.));
        let activate = |window: &mut VisualTestContext| {
            window.simulate_click(position, Modifiers::none());
            window.run_until_parked();
        };
        activate(window);
        assert!(test::a11y_tree(window).contains("Confirm"));
        window.simulate_event(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        window.simulate_event(gpui::MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        window.update(Window::focus_next);
        window.run_until_parked();
        assert!(!test::a11y_tree(window).contains("Confirm"));
        activate(window);
        for disabled in [true, false] {
            view.update_in(window, |view, _, cx| {
                view.disabled = disabled;
                cx.notify();
            });
            window.run_until_parked();
        }
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 1);
    }

    /// A button has one variant, the last it is given, as in GPUI Kit, and `outline()` is a modifier wherever it stands.
    /// The CHANGELOG's silent changes rest on this: an old chain is the variant it ends in.
    #[test]
    fn the_last_variant_given_is_the_one_a_button_has() {
        let button = || Button::new("delete", "Delete");
        let danger = (Kind::Plate, true);

        // `.danger()` alone is filled, where it was outlined; outlined is `.outline()`, before or after it.
        assert_eq!(button().danger().kind(), danger);
        assert_eq!(button().danger().outline().kind(), (Kind::Line, true));
        assert_eq!(button().outline().danger().kind(), (Kind::Line, true));

        // `.ghost().danger()` is the one danger variant, filled, where it was a red ghost: that is `.danger_ghost()`.
        assert_eq!(button().ghost().danger().variant, ButtonVariant::Danger);
        assert_eq!(button().ghost().danger().kind(), danger);
        assert_eq!(button().danger_ghost().kind(), (Kind::Ghost, true));

        // A variant given after `.danger()` takes the red away.
        assert_eq!(button().danger().primary().kind(), (Kind::Primary, false));
        assert_eq!(button().danger().plate().kind(), (Kind::Plate, false));
        assert_eq!(button().danger().ghost().kind(), (Kind::Ghost, false));

        // One given before it is gone: `.primary().danger()` and `.plate().danger()` are `.danger()`.
        assert_eq!(button().primary().danger().kind(), danger);
        assert_eq!(button().plate().danger().kind(), danger);

        // `outline()` changes no other variant.
        assert_eq!(button().outline().kind(), (Kind::Line, false));
        assert_eq!(button().primary().outline().kind(), (Kind::Primary, false));
        assert_eq!(button().plate().outline().kind(), (Kind::Plate, false));
        assert_eq!(button().ghost().outline().kind(), (Kind::Ghost, false));
        assert_eq!(
            button().danger_ghost().outline().kind(),
            (Kind::Ghost, true)
        );
    }

    #[test]
    fn armed_and_close_hover_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(160.), px(100.)),
                |_, cx| cx.new(|_| GuardProbe::default()),
                |window, cx| {
                    let position = point(px(15.), px(15.));
                    window.dispatch_event(
                        PlatformInput::MouseDown(MouseDownEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseUp(gpui::MouseUpEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(18.), px(62.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("guard_{name}"), frame);
        }
    }

    /// A guard armed from the keyboard, Tab then Space: its line takes the colour of its words, so it shows on the fill
    /// as the ink does not in dark.
    #[test]
    fn a_guard_armed_by_the_keyboard_keeps_its_line_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let frame = scene.draw_after(
                size(px(160.), px(100.)),
                |_, cx| cx.new(|_| GuardProbe::default()),
                |window, cx| {
                    window.focus_next(cx);
                    let space = gpui::Keystroke::parse("space").expect("a key GPUI knows");
                    window.dispatch_keystroke(space.clone(), cx);
                    window.dispatch_event(
                        PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: space }),
                        cx,
                    );
                },
            );
            // The armed button's fill and its top line: the quads at its corner, as tall as it and one pixel tall.
            let at_corner = |height: &str| {
                frame.lines().find_map(|line| {
                    let words: Vec<&str> = line.split_whitespace().collect();
                    (words.len() >= 4
                        && words[0] == "quad"
                        && words[2] == "0,0"
                        && words[3].ends_with(height))
                    .then(|| words[1].to_owned())
                })
            };
            let fill = theme.danger(Danger::Fill);
            assert_eq!(
                at_corner("x36"),
                Some(test::hex(fill)),
                "{name}: armed\n{frame}"
            );
            assert_eq!(
                at_corner("x1"),
                Some(test::hex(theme.onplate)),
                "{name}: the line takes the words' colour\n{frame}"
            );
            assert!(test::contrast(theme.onplate, fill) >= 3., "{name}");
            insta::assert_snapshot!(format!("guard_keyboard_{name}"), frame);
        }
    }

    #[test]
    fn button_states_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, y) in [
                ("idle", 170.),
                ("primary", 15.),
                ("line", 55.),
                ("ghost", 95.),
                ("disabled", 135.),
                ("pressed", 15.),
            ] {
                let frame = scene.draw_after(
                    size(px(140.), px(180.)),
                    |_, cx| cx.new(|_| Probe::default()),
                    |window, cx| {
                        let position = point(px(10.), px(y));
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position,
                                ..Default::default()
                            }),
                            cx,
                        );
                        if state == "pressed" {
                            window.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }

    /// A plate button, a small one with its own name, and a small icon button with its tip over it.
    #[derive(Default)]
    struct SizeProbe(usize);

    impl Render for SizeProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .child(Button::new("plate", "Keep").plate().on_click(count()))
                .child(
                    Button::new("small", "3")
                        .small()
                        .icon(IconName::Folder)
                        .accessibility_label("In three folders")
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("small-icon", IconName::Play, "Play")
                        .small()
                        .ghost()
                        .tooltip_placement(Placement::Top)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn plate_and_small_buttons_keep_their_names_and_sizes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| SizeProbe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let ids = ["plate", "small", "small-icon", "tip"];
        let mut last = None;
        for id in ["plate", "small", "small-icon"] {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
            last = Some(at);
        }
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 3);
        // The press put the small icon button's tip away; it comes again with the pointer, over the button.
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_none(), "pressed, no tip");
        window.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        window.simulate_mouse_move(
            last.expect("the small icon button was clicked"),
            None,
            Modifiers::none(),
        );
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_sizes",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &ids)
            )
        );
        assert_eq!(
            window
                .debug_bounds("small")
                .map(|b| f32::from(b.size.height)),
            Some(28.)
        );
        assert_eq!(
            window
                .debug_bounds("small-icon")
                .map(|b| (f32::from(b.size.width), f32::from(b.size.height))),
            Some((28., 28.))
        );
        let (icon, tip) = (
            window.debug_bounds("small-icon").expect("drawn"),
            window.debug_bounds("tip").expect("the tip shows"),
        );
        assert!(
            tip.bottom() <= icon.top(),
            "the tip floats over: {tip:?} {icon:?}"
        );
        // Enter on the focused plate button activates it.
        window.update(Window::focus_next);
        window.run_until_parked();
        window.simulate_keystrokes("enter");
        window.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: gpui::Keystroke::parse("enter").expect("Enter is a key name"),
                }),
                cx,
            );
        });
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 4);
    }

    /// Commands that destroy, a row each, 40px apart: labelled, icon only, ghost, primary, plate, guarded, a choice off
    /// and one on, and one disabled.
    #[derive(Default)]
    struct DangerProbe(usize);

    impl Render for DangerProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            let choice = |id, on| {
                Button::new(id, "Replace")
                    .icon(IconName::Trash)
                    .selected(on)
                    .danger()
                    .outline()
            };
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("remove", "Remove")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("trash", IconName::Trash, "Remove")
                        .danger()
                        .outline()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("ghost-trash", IconName::Trash, "Delete")
                        .danger_ghost()
                        .on_click(count()),
                )
                .child(Button::new("end", "End").danger().on_click(count()))
                .child(
                    // The variant given last is the one, as in GPUI Kit.
                    Button::new("clear", "Clear")
                        .plate()
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::new("guarded", "Forget")
                        .danger()
                        .outline()
                        .guarded("Confirm")
                        .on_click(count()),
                )
                .child(choice("replace-off", false).on_click(count()))
                .child(choice("replace-on", true).on_click(count()))
                .child(
                    Button::new("dimmed", "Remove")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    const DANGER_IDS: [&str; 9] = [
        "remove",
        "trash",
        "ghost-trash",
        "end",
        "clear",
        "guarded",
        "replace-off",
        "replace-on",
        "dimmed",
    ];

    /// Where the row of `id` starts in the danger probe.
    fn danger_row(id: &str) -> f32 {
        let place = DANGER_IDS
            .iter()
            .position(|each| *each == id)
            .expect("a button of the probe");
        #[expect(clippy::cast_precision_loss, reason = "nine rows")]
        let place = place as f32;
        place * 40.
    }

    /// Commands that destroy and cannot be used, a row each, 40px apart: filled, outlined and a ghost, each disabled,
    /// and a filled one with nothing to do. They have no red: each is drawn as its kind is, the filled one on the
    /// plate.
    struct DangerOffProbe;

    impl Render for DangerOffProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("off-filled", "Delete")
                        .icon(IconName::Trash)
                        .danger()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("off-outlined", "Delete")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::icon_only("off-ghost", IconName::Trash, "Delete")
                        .danger_ghost()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(Button::new("inert-filled", "Delete").danger())
        }
    }

    const DANGER_OFF_IDS: [&str; 4] = ["off-filled", "off-outlined", "off-ghost", "inert-filled"];

    #[gpui::test]
    fn a_danger_button_that_cannot_be_used_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, cx) = cx.add_window_view(|_, _| DangerOffProbe);
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_danger_off",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &DANGER_OFF_IDS)
            )
        );
    }

    #[gpui::test]
    fn a_danger_button_acts_and_is_read_as_any_other(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| DangerProbe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_danger",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &DANGER_IDS)
            )
        );
        for id in DANGER_IDS.into_iter().filter(|id| *id != "guarded") {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
        }
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.0),
            7,
            "all but the disabled one"
        );
        // Guarded, it asks first.
        let at = window
            .debug_bounds("guarded")
            .expect("the guarded button is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(test::a11y_tree(&mut window).contains("Confirm"));
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 7);
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 8);
    }

    /// What a scene test does to the danger probe before it draws.
    #[derive(Clone, Copy)]
    enum Input {
        /// The pointer off every button.
        Idle,
        /// The pointer on a button.
        Hover(&'static str),
        /// A button pressed and held.
        Hold(&'static str),
        /// A button pressed and let go, and the pointer off it again: a guard armed by the pointer.
        Arm(&'static str),
        /// Tab so many times; with `true`, Space then, which arms a guard.
        Keys(usize, bool),
    }

    /// The point in the middle of the row of `id`'s left part, which every button of its row covers.
    fn danger_point(id: &str) -> gpui::Point<gpui::Pixels> {
        point(px(10.), px(danger_row(id) + 18.))
    }

    fn mouse(window: &mut Window, cx: &mut App, at: gpui::Point<gpui::Pixels>, down: Option<bool>) {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                ..Default::default()
            }),
            cx,
        );
        if let Some(down) = down {
            let event = if down {
                PlatformInput::MouseDown(MouseDownEvent {
                    position: at,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                })
            } else {
                PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position: at,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                })
            };
            window.dispatch_event(event, cx);
        }
    }

    impl Input {
        fn apply(self, window: &mut Window, cx: &mut App) {
            let away = point(px(155.), px(358.));
            match self {
                Self::Idle => mouse(window, cx, away, None),
                Self::Hover(id) => mouse(window, cx, danger_point(id), None),
                Self::Hold(id) => mouse(window, cx, danger_point(id), Some(true)),
                Self::Arm(id) => {
                    mouse(window, cx, danger_point(id), Some(true));
                    mouse(window, cx, danger_point(id), Some(false));
                    mouse(window, cx, away, None);
                }
                Self::Keys(tabs, space) => {
                    for _ in 0..tabs {
                        window.focus_next(cx);
                    }
                    let key = if space { "space" } else { "shift" };
                    let keystroke = gpui::Keystroke::parse(key).expect("a key GPUI knows");
                    // A key, so the focus shows as the keyboard's; Space presses on its way up.
                    window.dispatch_keystroke(keystroke.clone(), cx);
                    window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
                }
            }
        }
    }

    /// Each state the danger probe is drawn in. The keyboard's stops are the rows in order, the disabled one left out.
    const DANGER_STATES: [(&str, Input); 20] = [
        ("idle", Input::Idle),
        ("remove hover", Input::Hover("remove")),
        ("trash hover", Input::Hover("trash")),
        ("ghost hover", Input::Hover("ghost-trash")),
        ("end hover", Input::Hover("end")),
        ("clear hover", Input::Hover("clear")),
        ("replace-off hover", Input::Hover("replace-off")),
        ("replace-on hover", Input::Hover("replace-on")),
        ("dimmed hover", Input::Hover("dimmed")),
        ("remove held", Input::Hold("remove")),
        ("end held", Input::Hold("end")),
        ("clear held", Input::Hold("clear")),
        ("replace-off held", Input::Hold("replace-off")),
        ("replace-on held", Input::Hold("replace-on")),
        ("remove keyboard", Input::Keys(1, false)),
        ("end keyboard", Input::Keys(4, false)),
        ("replace-off keyboard", Input::Keys(7, false)),
        ("replace-on keyboard", Input::Keys(8, false)),
        ("guarded armed by the keyboard", Input::Keys(6, true)),
        ("guarded armed", Input::Arm("guarded")),
    ];

    /// The danger probe drawn in each state, in `look`.
    fn danger_frames(look: ThemeMode) -> Vec<(&'static str, String)> {
        DANGER_STATES
            .into_iter()
            .map(|(state, input)| {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
                let frame = scene.draw_after(
                    size(px(160.), px(360.)),
                    |_, cx| cx.new(|_| DangerProbe::default()),
                    move |window, cx| input.apply(window, cx),
                );
                (state, frame)
            })
            .collect()
    }

    /// How a row of the danger probe is painted in a scene: the button's fill and its top line, where it has them, and
    /// the colours of its words and icon.
    #[derive(Debug, PartialEq)]
    struct Painted {
        fill: Option<String>,
        line: Option<String>,
        words: BTreeSet<String>,
    }

    fn painted(frame: &str, id: &str) -> Painted {
        painted_row(frame, danger_row(id))
    }

    /// How the row that starts at `top` is painted.
    fn painted_row(frame: &str, top: f32) -> Painted {
        // Each line of the scene: what, colour, x,y, wxh.
        let drawn: Vec<(&str, &str, f32, f32, f32)> = frame
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let (what, colour) = (words.next()?, words.next()?);
                let (x, y) = words.next()?.split_once(',')?;
                let (_, h) = words.next()?.split_once('x')?;
                Some((
                    what,
                    colour,
                    x.parse().ok()?,
                    y.parse().ok()?,
                    h.parse().ok()?,
                ))
            })
            .collect();
        let quad = |height: f32| {
            drawn
                .iter()
                .find(|(what, _, x, y, h)| {
                    *what == "quad"
                        && x.abs() < 0.5
                        && (y - top).abs() < 0.5
                        && (h - height).abs() < 0.5
                })
                .map(|(_, colour, ..)| (*colour).to_owned())
        };
        Painted {
            fill: quad(36.),
            line: quad(1.),
            words: drawn
                .iter()
                .filter(|(what, _, _, y, _)| {
                    matches!(*what, "icon" | "text") && (top..top + 36.).contains(y)
                })
                .map(|(_, colour, ..)| (*colour).to_owned())
                .collect(),
        }
    }

    fn paint(fill: Option<&str>, line: Option<&str>, words: &str) -> Painted {
        Painted {
            fill: fill.map(str::to_owned),
            line: line.map(str::to_owned),
            words: BTreeSet::from([words.to_owned()]),
        }
    }

    #[test]
    fn a_danger_button_is_red_at_rest_steps_when_used_and_plain_when_disabled() {
        for look in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let hex = |colour| test::hex(colour);
            let (tone, fill, lit, held) = (
                hex(theme.danger(Danger::Tone)),
                hex(theme.danger(Danger::Fill)),
                hex(theme.danger(Danger::Lit)),
                hex(theme.danger(Danger::Held)),
            );
            let (panel, panel2, ground, ink, onplate) = (
                hex(theme.panel),
                hex(theme.panel2),
                hex(theme.ground),
                hex(theme.ink),
                hex(theme.onplate),
            );
            let frames: std::collections::BTreeMap<_, _> =
                danger_frames(look).into_iter().collect();
            let at = |state: &str, id: &str| painted(&frames[state], id);
            let outlined = paint(Some(&panel), Some(&tone), &tone);
            let filled = paint(Some(&fill), Some(&fill), &onplate);
            for id in ["remove", "trash", "guarded", "replace-off"] {
                assert_eq!(at("idle", id), outlined, "{look:?} {id} at rest");
            }
            assert_eq!(
                at("idle", "ghost-trash"),
                paint(None, None, &tone),
                "{look:?} ghost at rest"
            );
            for id in ["end", "clear", "replace-on"] {
                assert_eq!(at("idle", id), filled, "{look:?} {id} at rest");
            }
            // Outlined, it fills under the pointer and darkens toward the ink held down.
            for (state, id) in [
                ("remove hover", "remove"),
                ("trash hover", "trash"),
                ("ghost hover", "ghost-trash"),
            ] {
                assert_eq!(
                    at(state, id),
                    paint(Some(&fill), Some(&ink), &onplate),
                    "{look:?} {state}"
                );
            }
            assert_eq!(
                at("remove held", "remove"),
                paint(Some(&held), Some(&held), &onplate)
            );
            // Filled, it takes a step under the pointer and another held down: three fills.
            for id in ["end", "clear", "replace-on"] {
                assert_eq!(
                    at(&format!("{id} hover"), id),
                    paint(Some(&lit), Some(&ink), &onplate),
                    "{look:?} {id} under the pointer"
                );
                assert_eq!(
                    at(&format!("{id} held"), id),
                    paint(Some(&held), Some(&held), &onplate),
                    "{look:?} {id} held"
                );
            }
            assert_eq!(
                BTreeSet::from([&fill, &lit, &held]).len(),
                3,
                "{look:?}: three steps"
            );
            // A choice that is off never fills: it steps off the panel instead, red.
            assert_eq!(
                at("replace-off hover", "replace-off"),
                paint(Some(&panel2), Some(&tone), &tone)
            );
            assert_eq!(
                at("replace-off held", "replace-off"),
                paint(Some(&ground), Some(&tone), &tone)
            );
            // Off and on differ in every state.
            for (off_state, on_state) in [
                ("idle", "idle"),
                ("replace-off hover", "replace-on hover"),
                ("replace-off held", "replace-on held"),
                ("replace-off keyboard", "replace-on keyboard"),
            ] {
                let (off, on) = (at(off_state, "replace-off"), at(on_state, "replace-on"));
                assert!(
                    off.fill != on.fill && off.words != on.words,
                    "{look:?} {off_state}: {off:?} against {on_state}: {on:?}"
                );
            }
            // With the keyboard on it: red where it is outlined, its words' colour on a fill, so the line shows.
            assert_eq!(at("remove keyboard", "remove"), outlined);
            assert_eq!(at("replace-off keyboard", "replace-off"), outlined);
            let keyboard_filled = paint(Some(&fill), Some(&onplate), &onplate);
            assert_eq!(at("end keyboard", "end"), keyboard_filled);
            assert_eq!(at("replace-on keyboard", "replace-on"), keyboard_filled);
            let armed = at("guarded armed by the keyboard", "guarded");
            assert_eq!(armed.fill.as_ref(), Some(&fill));
            assert_eq!(
                armed.line.as_ref(),
                Some(&onplate),
                "{look:?}: the armed line shows"
            );
            assert!(test::contrast(theme.onplate, theme.danger(Danger::Fill)) >= 3.);
            assert_eq!(at("guarded armed", "guarded").fill.as_ref(), Some(&fill));
            // Disabled, no red at rest or under the pointer.
            for state in ["idle", "dimmed hover"] {
                let dimmed = at(state, "dimmed");
                let colours = dimmed
                    .fill
                    .iter()
                    .chain(dimmed.line.iter())
                    .chain(dimmed.words.iter());
                for colour in colours {
                    for red in [&tone, &fill, &lit, &held] {
                        assert!(
                            !colour.starts_with(red.as_str()),
                            "{look:?} {state}: {dimmed:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn danger_buttons_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut frames = String::new();
            for (state, frame) in danger_frames(look) {
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_danger_{name}"), frames);
        }
    }

    /// The probe of danger buttons that cannot be used, drawn in `look`.
    fn danger_off_frame(look: ThemeMode) -> String {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
        scene.draw(size(px(160.), px(160.)), |_, cx| cx.new(|_| DangerOffProbe))
    }

    #[test]
    fn danger_buttons_that_cannot_be_used_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            insta::assert_snapshot!(format!("scene_danger_off_{name}"), danger_off_frame(look));
        }
    }

    /// A filled danger button that cannot be used is the plate, whatever variant it had before: GPUI Kit's one variant
    /// leaves no accent under it. An outlined one keeps its line and a ghost stays bare, none of them red.
    #[test]
    fn a_danger_button_that_cannot_be_used_is_drawn_as_its_kind_without_red() {
        for look in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let hex = |colour| test::hex(colour);
            let frame = danger_off_frame(look);
            let row = |at: usize| {
                #[expect(clippy::cast_precision_loss, reason = "four rows")]
                let top = at as f32 * 40.;
                painted_row(&frame, top)
            };
            let starts = |colour: &Option<String>, with: Hsla| {
                colour
                    .as_ref()
                    .is_some_and(|colour| colour.starts_with(&hex(with)))
            };
            for (at, id) in [(0, "off-filled"), (3, "inert-filled")] {
                let filled = row(at);
                assert!(
                    starts(&filled.fill, theme.plate),
                    "{look:?} {id}: {filled:?}"
                );
                assert!(!starts(&filled.fill, theme.accent), "{look:?} {id}");
            }
            let outlined = row(1);
            assert!(starts(&outlined.line, theme.ink), "{look:?}: {outlined:?}");
            assert_eq!(row(2).fill, None, "{look:?}: the ghost has no fill");
            let reds = [Danger::Tone, Danger::Fill, Danger::Lit, Danger::Held]
                .map(|red| hex(theme.danger(red)));
            for at in 0..4 {
                let drawn = row(at);
                for colour in drawn
                    .fill
                    .iter()
                    .chain(drawn.line.iter())
                    .chain(drawn.words.iter())
                {
                    assert!(
                        reds.iter().all(|red| !colour.starts_with(red.as_str())),
                        "{look:?} row {at}: {drawn:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn plate_and_small_buttons_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, y) in [("idle", 130.), ("plate hover", 26.), ("small hover", 62.)] {
                let frame = scene.draw_after(
                    size(px(140.), px(140.)),
                    |_, cx| cx.new(|_| SizeProbe::default()),
                    |window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position: point(px(14.), px(y)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_sizes_{name}"), frames);
        }
    }
}
