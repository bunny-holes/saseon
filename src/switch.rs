//! The draft's `Toggle` (`design/src/lib/components/Toggle.svelte`): a switch, 42 by 22. With a label it is the draft's
//! `Option` (`design/src/lib/components/Option.svelte`): an icon, the label and the switch on one line.

use gpui::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

use crate::a11y::disabled;
use crate::callback::Callback;
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, SANS, Theme};

const WIDTH: f32 = 42.;
const HEIGHT: f32 = 22.;
const KNOB: f32 = 12.;
/// How far the knob stands from the inside of the line, at the top and, while off, at the left. The draft's `translate-x`
/// of 4px; on, it is 25px.
const KNOB_TOP: f32 = 4.;
const KNOB_LEFT_OFF: f32 = 4.;
const KNOB_LEFT_ON: f32 = 25.;
/// The draft's `disabled:opacity-40`.
const DISABLED_OPACITY: f32 = 0.4;

/// The line of a switch with a label: the draft's `Option`.
const ROW_HEIGHT: f32 = 22.;
const ROW_ICON: f32 = 20.;
const ROW_TITLE_SIZE: f32 = 15.;
/// The draft's `leading-snug`, 1.375.
const ROW_TITLE_LINE_HEIGHT: f32 = ROW_TITLE_SIZE * 1.375;
/// The draft's `opacity-55` on a disabled option. Its switch dims on its own as well, so that one is under 0.4 of
/// this.
const ROW_DISABLED_OPACITY: f32 = 0.55;

/// A controlled switch. Without [`Self::on_change`] it stays a read-only specimen.
///
/// Alone it shows no text: a screen reader says its [`accessibility_label`](Self::accessibility_label), or its id when
/// it has none, as `Switch::new("Share the clipboard")` is named. With a [`label`](Self::label) it is a line: an
/// [`icon`](Self::icon) if it has one, then the label, which also names it, and the switch at the right. The icon is ink
/// while the switch is on and muted while it is off, and the whole line dims with the switch.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    name: Option<SharedString>,
    label: Option<SharedString>,
    icon: Option<IconName>,
    checked: bool,
    disabled: bool,
    change: Option<Callback<bool>>,
}

impl Switch {
    /// A switch with a stable id, off.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            label: None,
            icon: None,
            checked: false,
            disabled: false,
            change: None,
        }
    }

    /// Whether the switch is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Shows `label` before the switch, on one line with it, and names the switch by it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws `icon` before the label. A switch with no label shows none.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Gives assistive technology `name` for the switch, in place of its label or its id.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Another name for [`Self::on_change`], as GPUI Kit has it. The last callback given by either name is the one.
    #[must_use]
    pub fn on_click(self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(change)
    }

    /// Reports the state asked for, the opposite of [`Self::checked`]. The host supplies it on the next render.
    #[must_use]
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }

    /// What a screen reader says the switch is.
    fn name(&self) -> SharedString {
        self.name
            .clone()
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| self.id.to_string().into())
    }
}

/// The draft's dimmed switch.
impl crate::Disableable for Switch {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Switch {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let checked = self.checked;
        let name = self.name();
        #[cfg(feature = "test-support")]
        let trace = name.clone();
        let row = self.label.take().map(|label| (label, self.icon.take()));
        let control = switch(self.id, name, checked, self.disabled, &theme);
        #[cfg(feature = "test-support")]
        let control = crate::test::ControlTrace::watch(control, trace.to_string(), None, cx);
        let control = match self.change.filter(|_| !self.disabled) {
            None => disabled(control).into_any_element(),
            Some(change) => control
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .hover(|style| {
                    style.border_color(theme.ink).bg(if checked {
                        theme.hover(theme.accent)
                    } else {
                        theme.panel2
                    })
                })
                .focus_visible(|style| style.border_color(theme.ink).shadow_sm())
                .active(|style| style.opacity(0.75))
                .on_click(move |_, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    change(&!checked, window, cx);
                })
                .into_any_element(),
        };
        let Some((label, icon)) = row else {
            return control;
        };
        div()
            .debug_selector(|| "option-row".to_owned())
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(ROW_HEIGHT))
            .when(self.disabled, |row| row.opacity(ROW_DISABLED_OPACITY))
            .when_some(icon, |row, icon| {
                row.child(
                    svg()
                        .debug_selector(|| "option-icon".to_owned())
                        .path(icon.path())
                        .size(px(ROW_ICON))
                        .flex_none()
                        .text_color(if checked { theme.ink } else { theme.muted }),
                )
            })
            .child(
                div()
                    .debug_selector(|| "option-title".to_owned())
                    .flex_1()
                    .font_family(SANS)
                    .text_size(px(ROW_TITLE_SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(ROW_TITLE_LINE_HEIGHT))
                    .text_color(theme.ink)
                    .child(label),
            )
            .child(control)
            .into_any_element()
    }
}

fn switch(
    id: ElementId,
    name: SharedString,
    checked: bool,
    dimmed: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let knob = div()
        .debug_selector(|| "toggle-knob".to_owned())
        .absolute()
        .top(px(KNOB_TOP))
        .size(px(KNOB));
    let (line, fill, knob) = if checked {
        (
            theme.ink,
            theme.accent,
            knob.left(px(KNOB_LEFT_ON)).bg(theme.onaccent),
        )
    } else {
        (
            theme.hair,
            theme.panel,
            knob.left(px(KNOB_LEFT_OFF))
                .border_1()
                .border_color(theme.hair),
        )
    };
    div()
        .id(id)
        .debug_selector(|| "toggle".to_owned())
        .role(Role::Switch)
        .aria_label(name)
        .aria_toggled(if checked {
            accesskit::Toggled::True
        } else {
            accesskit::Toggled::False
        })
        .relative()
        .flex_none()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .border_1()
        .border_color(line)
        .bg(fill)
        .when(dimmed, |switch| switch.opacity(DISABLED_OPACITY))
        .child(knob)
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Element, Pixels, Render, TestAppContext,
        VisualTestContext, size,
    };

    use super::*;
    use crate::Disableable as _;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, ThemeMode};

    #[test]
    fn a_toggle_is_a_switch_named_by_its_label_and_reported_disabled() {
        for checked in [false, true] {
            let mut node = accesskit::Node::new(Role::Switch);

            disabled(switch(
                "Share the clipboard".into(),
                "Share the clipboard".into(),
                checked,
                false,
                &Theme::new(&Scheme::SASEON, ThemeMode::Light),
            ))
            .into_element()
            .write_a11y_info(&mut node);

            assert_eq!(node.label(), Some("Share the clipboard"));
            assert_eq!(
                node.toggled(),
                Some(if checked {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
            );
            assert!(node.is_disabled(), "it does nothing yet");
        }
    }

    struct Probe {
        checked: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                Switch::new("Probe")
                    .checked(self.checked)
                    .disabled(self.disabled),
            )
        }
    }

    /// Each state by its name: whether it is on, and whether it is dimmed.
    const STATES: [(&str, bool, bool); 4] = [
        ("off", false, false),
        ("on", true, false),
        ("off_dimmed", false, true),
        ("on_dimmed", true, true),
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (name, checked, disabled) in STATES {
            let (_probe, window) = cx.add_window_view(|_, _| Probe { checked, disabled });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &["toggle", "toggle-knob"])
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, checked, disabled) in STATES {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(160.), px(130.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }

    fn drawn(cx: &mut TestAppContext, checked: bool) -> (Bounds<Pixels>, Bounds<Pixels>) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe {
            checked,
            disabled: false,
        });
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();
        (
            window.debug_bounds("toggle").expect("the toggle is drawn"),
            window
                .debug_bounds("toggle-knob")
                .expect("the knob is drawn"),
        )
    }

    #[gpui::test]
    fn the_knob_stands_four_pixels_inside_the_line_when_off_and_twenty_five_when_on(
        cx: &mut TestAppContext,
    ) {
        // The line is 1px, so from the outside edge the knob is at 5 when off and 26 when on.
        for (checked, left) in [(false, 5.), (true, 26.)] {
            let (toggle, knob) = drawn(cx, checked);

            assert_eq!(toggle.size, gpui::size(px(42.), px(22.)));
            assert_eq!(knob.size, gpui::size(px(12.), px(12.)));
            assert_eq!(
                knob.origin - toggle.origin,
                gpui::point(px(left), px(5.)),
                "checked: {checked}"
            );
        }
    }
}

#[cfg(test)]
mod label_tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::Disableable as _;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, ThemeMode};

    struct Probe {
        checked: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .w(px(280.))
                .child(
                    Switch::new("Share the clipboard")
                        .label("Share the clipboard")
                        .icon(IconName::Clipboard)
                        .checked(self.checked)
                        .disabled(self.disabled),
                )
        }
    }

    /// Each state by its name: whether it is on, and whether it is dimmed.
    const STATES: [(&str, bool, bool); 3] = [
        ("off", false, false),
        ("on", true, false),
        ("dimmed", true, true),
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (name, checked, disabled) in STATES {
            let (_probe, window) = cx.add_window_view(|_, _| Probe { checked, disabled });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(
                        &mut window,
                        &["option-row", "option-icon", "option-title", "toggle"]
                    )
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, checked, disabled) in STATES {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(400.), px(140.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }
}
