//! The draft's `Option` (`design/src/lib/components/Option.svelte`): an icon, a title and a switch on one line. It is
//! called `OptionRow` here because `Option` is Rust's.

use gpui::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::assets::Icon;
use crate::callback::Callback;
use crate::theme::{SANS, Theme};
use crate::ui::toggle::Toggle;

const HEIGHT: f32 = 22.;
const ICON: f32 = 20.;
const TITLE_SIZE: f32 = 15.;
/// The draft's `leading-snug`, 1.375.
const TITLE_LINE_HEIGHT: f32 = TITLE_SIZE * 1.375;
/// The draft's `opacity-55` on a disabled option. Its switch dims on its own as well, so that one is under 0.4 of
/// this.
const DISABLED_OPACITY: f32 = 0.55;

/// A line with an icon, a title and the draft's Toggle at the right. The icon is ink while the switch is on and muted
/// while it is off. Its switch is interactive when given a change handler.
#[derive(IntoElement)]
pub struct OptionRow {
    icon: Icon,
    title: SharedString,
    checked: bool,
    disabled: bool,
    change: Option<Callback<bool>>,
}

impl OptionRow {
    /// The title is also the name of the switch.
    pub fn new(icon: Icon, title: impl Into<SharedString>) -> Self {
        Self {
            icon,
            title: title.into(),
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

    /// The draft dims the whole line, and its switch with it.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Report a change requested through the switch.
    #[must_use]
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}

impl RenderOnce for OptionRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let icon_color = if self.checked { theme.ink } else { theme.muted };
        let mut toggle = Toggle::new(self.title.clone())
            .checked(self.checked)
            .disabled(self.disabled);
        toggle.change = self.change;
        div()
            .debug_selector(|| "option-row".to_owned())
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(HEIGHT))
            .when(self.disabled, |row| row.opacity(DISABLED_OPACITY))
            .child(
                svg()
                    .debug_selector(|| "option-icon".to_owned())
                    .path(self.icon.path())
                    .size(px(ICON))
                    .flex_none()
                    .text_color(icon_color),
            )
            .child(
                div()
                    .debug_selector(|| "option-title".to_owned())
                    .flex_1()
                    .font_family(SANS)
                    .text_size(px(TITLE_SIZE))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(TITLE_LINE_HEIGHT))
                    .text_color(theme.ink)
                    .child(self.title.clone()),
            )
            .child(toggle)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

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
                    OptionRow::new(Icon::Clipboard, "Share the clipboard")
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
                    testing::boxes(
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
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(400.), px(140.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }
}
