//! The draft's `Toggle` (`design/src/lib/components/Toggle.svelte`): a switch, 42 by 22.

use gpui::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::a11y::disabled;
use crate::callback::Callback;
use crate::theme::Theme;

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

/// A controlled switch. Without a change handler it stays a read-only specimen.
#[derive(IntoElement)]
pub struct Toggle {
    label: SharedString,
    checked: bool,
    disabled: bool,
    pub(super) change: Option<Callback<bool>>,
}

impl Toggle {
    /// `label` is what a screen reader says: the switch has no text of its own.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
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

    /// The draft's dimmed switch.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Report the requested state. The host supplies it on the next render.
    #[must_use]
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let checked = self.checked;
        #[cfg(feature = "test-support")]
        let name = self.label.clone();
        let control = switch(self.label, checked, self.disabled, &theme);
        #[cfg(feature = "test-support")]
        let control = crate::testing::ControlTrace::watch(control, name.to_string(), None, cx);
        let Some(change) = self.change.filter(|_| !self.disabled) else {
            return disabled(control).into_any_element();
        };
        control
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
                crate::testing::ControlTrace::activated(&name, window, cx);
                change(&!checked, window, cx);
            })
            .into_any_element()
    }
}

fn switch(
    label: SharedString,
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
        .id(label.clone())
        .debug_selector(|| "toggle".to_owned())
        .role(Role::Switch)
        .aria_label(label)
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
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

    #[test]
    fn a_toggle_is_a_switch_named_by_its_label_and_reported_disabled() {
        for checked in [false, true] {
            let mut node = accesskit::Node::new(Role::Switch);

            disabled(switch(
                "Share the clipboard".into(),
                checked,
                false,
                &Theme::new(&Scheme::SASEON, Look::Light),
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
                Toggle::new("Probe")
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        for (name, checked, disabled) in STATES {
            let (_probe, window) = cx.add_window_view(|_, _| Probe { checked, disabled });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    testing::a11y_tree(&mut window),
                    testing::boxes(&mut window, &["toggle", "toggle-knob"])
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
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(160.), px(130.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }

    fn drawn(cx: &mut TestAppContext, checked: bool) -> (Bounds<Pixels>, Bounds<Pixels>) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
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
