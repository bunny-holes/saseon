//! Commands with the primary, outlined and ghost treatments of the web buttons, and the danger treatment of a command
//! that destroys.

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, WindowControlArea, div,
    prelude::FluentBuilder as _, px, svg,
};

use super::tip::{TipAt, with_tip};
use crate::a11y::disabled;
use crate::assets::Icon;
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::theme::{Role as ColorRole, SANS, Shade, Theme};

/// How a button participates in a choice or command.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonRole {
    /// An ordinary command.
    Button,
    /// A button with a persistent pressed state.
    Toggle,
    /// One choice in a mutually exclusive group.
    Radio,
    /// A page in a tab strip.
    Tab,
    /// A checked or unchecked option.
    Check,
}

impl ButtonRole {
    fn role(self) -> Role {
        match self {
            Self::Button | Self::Toggle => Role::Button,
            Self::Radio => Role::RadioButton,
            Self::Tab => Role::Tab,
            Self::Check => Role::CheckBox,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Visible,
    IconOnly,
}

struct Interaction {
    focus: FocusHandle,
    armed: Option<SharedString>,
}

#[derive(Clone, Copy)]
enum Kind {
    Line,
    Primary,
    Plate,
    Ghost,
}

/// How big a button is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonSize {
    /// The draft's `.cmd`: 36px high, 14px text, a 16px icon.
    #[default]
    Regular,
    /// 28px high, 12px text, a 16px icon: a command among other small things, such as on a card or in a player.
    Small,
    /// 24px high, 12px text, a 16px icon: an icon button inside a small field or a dense row.
    Tiny,
}

impl ButtonSize {
    /// The height of a button of this size, and the side of one that shows only its icon.
    pub const fn height(self) -> f32 {
        match self {
            Self::Regular => 36.,
            Self::Small => 28.,
            Self::Tiny => 24.,
        }
    }

    const fn padding(self) -> f32 {
        match self {
            Self::Regular => 16.,
            Self::Small => 10.,
            Self::Tiny => 8.,
        }
    }

    const fn text(self) -> f32 {
        match self {
            Self::Regular => 14.,
            Self::Small | Self::Tiny => 12.,
        }
    }
}

/// How a button takes focus: its own handle or the host's, whether Tab stops at it, and whether it takes focus at mount.
struct Focusing {
    shared: Option<FocusHandle>,
    tab_stop: bool,
    autofocus: bool,
}

/// A labelled command. Supply an action with [`Self::on_click`] to enable it.
/// Enabled buttons respond to the pointer, Enter and Space and take part in tab order.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    kind: Kind,
    size: ButtonSize,
    icon: Option<Icon>,
    display: Label,
    tip: Option<SharedString>,
    tip_at: TipAt,
    role: ButtonRole,
    selected: Option<bool>,
    pressed: Option<bool>,
    expanded: Option<bool>,
    focus: Focusing,
    confirm: Option<SharedString>,
    danger: bool,
    danger_on_hover: bool,
    area: Option<WindowControlArea>,
    disabled: bool,
    action: Option<Callback<ClickEvent>>,
}

impl Button {
    /// An outlined button with a stable id and a visible, accessible name.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            name: None,
            kind: Kind::Line,
            size: ButtonSize::Regular,
            icon: None,
            display: Label::Visible,
            tip: None,
            tip_at: TipAt::Bottom,
            role: ButtonRole::Button,
            selected: None,
            pressed: None,
            expanded: None,
            focus: Focusing {
                shared: None,
                tab_stop: true,
                autofocus: false,
            },
            confirm: None,
            danger: false,
            danger_on_hover: false,
            area: None,
            disabled: false,
            action: None,
        }
    }

    /// A square button. Its name is both its accessible label and its default tip.
    pub fn icon_only(id: impl Into<ElementId>, icon: Icon, name: impl Into<SharedString>) -> Self {
        let mut button = Self::new(id, name).icon(icon);
        button.display = Label::IconOnly;
        button.tip = Some(button.label.clone());
        button
    }

    /// Supply the pointer and keyboard hint independently of the accessible name.
    #[must_use]
    pub fn tip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Float the tip at another side of the button than under it: over it at the bottom of a window, beside it in a
    /// column.
    #[must_use]
    pub fn tip_at(mut self, at: TipAt) -> Self {
        self.tip_at = at;
        self
    }

    /// Give assistive technology `name` instead of the visible label, when the label alone does not say what the
    /// button does: a count, a sign, or the same word on every row ("Remove" on each, named "Remove Ann").
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Draw the button at `size`.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Draw the button small: 28px high. The same as `.size(ButtonSize::Small)`.
    #[must_use]
    pub fn small(self) -> Self {
        self.size(ButtonSize::Small)
    }

    /// Set the accessible role. The host owns group navigation and state.
    #[must_use]
    pub fn role(mut self, role: ButtonRole) -> Self {
        self.role = role;
        self
    }

    /// Highlight this choice and expose selection (checked for radio and check controls).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Expose a persistent toggle state, distinct from the transient pointer press.
    #[must_use]
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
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

    /// Mark a command that destroys: one that removes, deletes or ends something. At rest its words, its icon and its
    /// line take the error tone (`Theme::error`), and a filled button (primary, plate) the error fill; under the pointer
    /// and held down it fills with the error colour. Disabled, it is its kind's own disabled look, with no red. With
    /// [`Self::guarded`] it is red at rest and armed as any guard is.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Use the error treatment on hover, without assigning a native window hit area. At rest the button stays as its
    /// kind draws it; [`Self::danger`] says so at rest too.
    #[must_use]
    pub fn danger_on_hover(mut self) -> Self {
        self.danger_on_hover = true;
        self
    }

    /// Register a platform hit area. The host supplies the action.
    #[must_use]
    pub fn window_control(mut self, area: WindowControlArea) -> Self {
        self.area = Some(area);
        self
    }

    /// Fill the button with the accent.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    /// Fill the button with the plate: the one command of a view that goes ahead, as the line language draws it. Under
    /// the pointer the plate lightens toward the panel.
    #[must_use]
    pub fn plate(mut self) -> Self {
        self.kind = Kind::Plate;
        self
    }

    /// Show the outline only on hover or keyboard focus.
    #[must_use]
    pub fn ghost(mut self) -> Self {
        self.kind = Kind::Ghost;
        self
    }

    /// Draw an icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Dim the button and suppress focus, hover and activation even if it has an action.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Run an action once on activation.
    #[must_use]
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}

/// The error fill, with `onplate` on it: a danger button held down, a danger button, a close key and `danger_on_hover`
/// under the pointer, a guard while armed, and a filled danger button at rest.
pub(crate) fn danger_fill(theme: &Theme) -> Hsla {
    theme.pair(ColorRole::Error, Shade::S800, Shade::S200)
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let id = self.id;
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
                || action.is_none()
                || !focus.is_focused(window)
                || state.armed.as_ref() != Some(&self.label)
            {
                state.armed = None;
            }
            state.armed.is_some()
        });
        let toggle = matches!(
            self.role,
            ButtonRole::Radio | ButtonRole::Check | ButtonRole::Toggle
        );
        let pressed = self.pressed.or(self.selected.filter(|_| toggle));
        let kind = if pressed.or(self.selected) == Some(true) {
            Kind::Primary
        } else {
            self.kind
        };
        let danger = danger_fill(&theme);
        // A danger button says so at rest too, unless it is disabled.
        let warns = self.danger && action.is_some();
        let close = warns || self.danger_on_hover || self.area == Some(WindowControlArea::Close);
        let filled = matches!(kind, Kind::Primary | Kind::Plate);
        // The line a danger button keeps while the keyboard is on it, as it has at rest.
        let edge = match (warns, filled) {
            (false, _) => theme.ink,
            (true, false) => theme.error,
            (true, true) => danger,
        };
        let label = self
            .confirm
            .as_ref()
            .filter(|_| armed)
            .unwrap_or(&self.label)
            .clone();
        // GPUI draws an icon only in the colour set on the icon itself, so the icon takes the colour the label has in each
        // state: at rest, under the pointer and while pressed.
        let group = SharedString::from(format!("button-{id}"));
        let icon_color = if armed || matches!(kind, Kind::Plate) || (warns && filled) {
            theme.onplate
        } else if warns {
            theme.error
        } else if matches!(kind, Kind::Primary) {
            theme.onaccent
        } else {
            theme.ink
        };
        let icon_hover = if close || armed || matches!(kind, Kind::Primary | Kind::Plate) {
            theme.onplate
        } else {
            icon_color
        };
        let icon_group = group.clone();
        let icon_id = ElementId::Name(format!("{id}-icon").into());
        let selector = id.clone();
        let button = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(self.role.role())
            .aria_label(if armed {
                label.clone()
            } else {
                self.name.clone().unwrap_or_else(|| label.clone())
            })
            .when_some(
                self.selected.filter(|_| !toggle),
                gpui::StatefulInteractiveElement::aria_selected,
            )
            .when_some(pressed, |b, v| {
                b.aria_toggled(if v {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
            })
            .when_some(
                self.expanded,
                gpui::StatefulInteractiveElement::aria_expanded,
            )
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h(px(self.size.height()))
            .map(|b| {
                if self.display == Label::IconOnly && !armed {
                    b.w(px(self.size.height()))
                } else {
                    b.px(px(self.size.padding()))
                }
            })
            .border_1()
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(self.size.text()))
            .line_height(px(self.size.text()))
            .whitespace_nowrap()
            .text_color(theme.ink)
            .when_some(
                if armed { Some(Icon::Warn) } else { self.icon },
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
                            .group_active(icon_group, move |style| style.text_color(theme.onplate)),
                    )
                },
            )
            .when(self.display == Label::Visible || armed, |b| b.child(label));
        let button = match kind {
            Kind::Primary | Kind::Plate if warns => button
                .border_color(danger)
                .bg(danger)
                .text_color(theme.onplate),
            Kind::Line if warns => button
                .border_color(theme.error)
                .bg(theme.panel)
                .text_color(theme.error),
            Kind::Ghost if warns => button
                .border_color(theme.panel.opacity(0.))
                .text_color(theme.error),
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
        };
        #[cfg(feature = "test-support")]
        let trace_id = id.clone();
        #[cfg(feature = "test-support")]
        let button =
            crate::testing::ControlTrace::watch(button, id.to_string(), Some(focus.clone()), cx);
        let Some(action) = action else {
            return disabled(button.opacity(0.45)).into_any_element();
        };
        let keyboard = focus_visible(&focus, window);
        let button = button.when(keyboard, |b| {
            b.relative()
                .child(focus_ring(Cut::bottom_right(0.), theme.ink))
        });
        let button = if let Some(text) = self.tip.filter(|_| !armed) {
            with_tip(button, id, text, self.tip_at, keyboard, window, cx)
        } else {
            button
        };
        button
            .group(group)
            .track_focus(&focus)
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
            .tab_stop(tab_stop)
            .cursor_pointer()
            .hover(move |style| {
                if close || armed {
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
            .active(move |style| {
                let held = if warns { danger } else { theme.plate };
                style.bg(held).border_color(held).text_color(theme.onplate)
            })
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
                crate::testing::ControlTrace::activated(&trace_id, window, cx);
                action(event, window, cx);
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};
    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };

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
                        .icon(Icon::Undo)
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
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
                    testing::a11y_tree(&mut window),
                    testing::boxes(&mut window, &ids)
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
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
                    Button::icon_only("close", Icon::Close, "Close")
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (view, window) = cx.add_window_view(|_, _| GuardProbe::default());
        window.run_until_parked();
        let position = point(px(18.), px(18.));
        let activate = |window: &mut VisualTestContext| {
            window.simulate_click(position, Modifiers::none());
            window.run_until_parked();
        };
        activate(window);
        assert!(testing::a11y_tree(window).contains("Confirm"));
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
        assert!(!testing::a11y_tree(window).contains("Confirm"));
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

    #[test]
    fn armed_and_close_hover_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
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

    #[test]
    fn button_states_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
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
                        .icon(Icon::Folder)
                        .name("In three folders")
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("small-icon", Icon::Play, "Play")
                        .small()
                        .ghost()
                        .tip_at(TipAt::Top)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn plate_and_small_buttons_keep_their_names_and_sizes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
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
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &ids)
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

    /// Commands that destroy: labelled, icon only, ghost, filled, guarded, and one disabled.
    #[derive(Default)]
    struct DangerProbe(usize);

    impl Render for DangerProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("remove", "Remove")
                        .icon(Icon::Trash)
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("trash", Icon::Trash, "Remove")
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("ghost-trash", Icon::Trash, "Delete")
                        .ghost()
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::new("end", "End")
                        .primary()
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::new("guarded", "Forget")
                        .danger()
                        .guarded("Confirm")
                        .on_click(count()),
                )
                .child(
                    Button::new("dimmed", "Remove")
                        .icon(Icon::Trash)
                        .danger()
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    const DANGER_IDS: [&str; 6] = ["remove", "trash", "ghost-trash", "end", "guarded", "dimmed"];

    /// Where each button of the danger probe stands: 36px high, 4px apart.
    fn danger_row(id: &str) -> f32 {
        let place = DANGER_IDS
            .iter()
            .position(|each| *each == id)
            .expect("a button of the probe");
        #[expect(clippy::cast_precision_loss, reason = "six rows")]
        let place = place as f32;
        place * 40.
    }

    #[gpui::test]
    fn a_danger_button_acts_and_is_read_as_any_other(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| DangerProbe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_danger",
            format!(
                "{}\n{}",
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &DANGER_IDS)
            )
        );
        for id in ["remove", "trash", "ghost-trash", "end", "dimmed"] {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
        }
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.0),
            4,
            "all but the disabled one"
        );
        // Guarded, it asks first.
        let at = window
            .debug_bounds("guarded")
            .expect("the guarded button is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(testing::a11y_tree(&mut window).contains("Confirm"));
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 4);
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 5);
    }

    /// What a scene test does before it draws.
    type Input = Box<dyn FnOnce(&mut Window, &mut App)>;

    /// The scene of the danger probe after `input`.
    fn danger_scene(look: Look, input: impl FnOnce(&mut Window, &mut App)) -> String {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
        scene.draw_after(
            size(px(160.), px(240.)),
            |_, cx| cx.new(|_| DangerProbe::default()),
            input,
        )
    }

    fn pointer_at(y: f32) -> impl FnOnce(&mut Window, &mut App) {
        move |window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: point(px(10.), px(y)),
                    ..Default::default()
                }),
                cx,
            );
        }
    }

    fn press_at(y: f32) -> impl FnOnce(&mut Window, &mut App) {
        move |window, cx| {
            pointer_at(y)(window, cx);
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position: point(px(10.), px(y)),
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
        }
    }

    /// The colours drawn in the row of `id` of the danger probe's scene: the quads, icons and text that start in it.
    fn colours_of(frame: &str, id: &str) -> Vec<String> {
        let top = danger_row(id);
        frame
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let (kind, colour, at) = (words.next()?, words.next()?, words.next()?);
                let y: f32 = at.split(',').nth(1)?.parse().ok()?;
                (matches!(kind, "quad" | "icon" | "text") && (top..top + 36.).contains(&y))
                    .then(|| colour.to_owned())
            })
            .collect()
    }

    #[test]
    fn a_danger_button_is_red_at_rest_filled_under_the_pointer_and_plain_when_disabled() {
        for look in [Look::Light, Look::Dark] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let (error, fill, ink, onplate) = (
                testing::hex(theme.error),
                testing::hex(danger_fill(&theme)),
                testing::hex(theme.ink),
                testing::hex(theme.onplate),
            );
            let rest = danger_scene(look, pointer_at(235.));
            for id in ["remove", "trash", "ghost-trash", "guarded"] {
                let colours = colours_of(&rest, id);
                assert!(colours.contains(&error), "{id} at rest: {colours:?}");
                assert!(!colours.contains(&ink), "{id} at rest: {colours:?}");
            }
            let filled = colours_of(&rest, "end");
            assert!(
                filled.contains(&fill) && filled.contains(&onplate),
                "a filled one at rest: {filled:?}"
            );
            let dimmed = colours_of(&rest, "dimmed");
            assert!(
                dimmed
                    .iter()
                    .all(|c| !c.starts_with(&error) && !c.starts_with(&fill)),
                "disabled, no red: {dimmed:?}"
            );
            for id in ["remove", "trash", "ghost-trash"] {
                let y = danger_row(id) + 18.;
                for (state, frame) in [
                    ("under the pointer", danger_scene(look, pointer_at(y))),
                    ("held", danger_scene(look, press_at(y))),
                ] {
                    let colours = colours_of(&frame, id);
                    assert!(
                        colours.contains(&fill) && colours.contains(&onplate),
                        "{id} {state}: {colours:?}"
                    );
                }
            }
            let dimmed = colours_of(
                &danger_scene(look, pointer_at(danger_row("dimmed") + 18.)),
                "dimmed",
            );
            assert!(
                dimmed
                    .iter()
                    .all(|c| !c.starts_with(&error) && !c.starts_with(&fill)),
                "disabled under the pointer, no red: {dimmed:?}"
            );
        }
    }

    #[test]
    fn danger_buttons_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut frames = String::new();
            let row = |id| danger_row(id) + 18.;
            let states: [(&str, Input); 9] = [
                ("idle", Box::new(pointer_at(235.))),
                ("remove hover", Box::new(pointer_at(row("remove")))),
                ("remove pressed", Box::new(press_at(row("remove")))),
                ("trash hover", Box::new(pointer_at(row("trash")))),
                ("ghost hover", Box::new(pointer_at(row("ghost-trash")))),
                ("filled hover", Box::new(pointer_at(row("end")))),
                ("dimmed hover", Box::new(pointer_at(row("dimmed")))),
                (
                    "remove keyboard",
                    Box::new(|window: &mut Window, cx: &mut App| {
                        window.focus_next(cx);
                        // A key, so the focus shows as the keyboard's.
                        window.dispatch_keystroke(
                            gpui::Keystroke::parse("shift").expect("a key GPUI knows"),
                            cx,
                        );
                    }),
                ),
                (
                    "guarded armed",
                    Box::new(|window: &mut Window, cx: &mut App| {
                        let y = danger_row("guarded") + 18.;
                        press_at(y)(window, cx);
                        window.dispatch_event(
                            PlatformInput::MouseUp(gpui::MouseUpEvent {
                                position: point(px(10.), px(y)),
                                button: MouseButton::Left,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                        pointer_at(235.)(window, cx);
                    }),
                ),
            ];
            for (state, input) in states {
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&danger_scene(look, input));
            }
            insta::assert_snapshot!(format!("scene_danger_{name}"), frames);
        }
    }

    #[test]
    fn plate_and_small_buttons_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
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
