//! A small labelled thing a person can pick or act on among others like it: a filter, a tag, an action on a card.

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};

use super::button::ButtonSize;
use super::tip::{TipAt, with_tip};
use crate::a11y::disabled;
use crate::assets::Icon;
use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::theme::{MONO, SANS, Theme, Tone};

/// The side of the status dot, in pixels: square, as every mark of the line language.
const DOT: f32 = 6.;

/// A small labelled thing among others like it: 28px high, a hair line round it, the label, and as asked an icon before
/// it, a status dot, a count after a hair line, and a chosen state that fills it with the plate. With
/// [`Self::chosen`] it is a toggle and says whether it is on; without, a command. Supply [`Self::on_click`] to enable
/// it: then it takes part in tab order and answers the pointer, Enter and Space.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    icon: Option<Icon>,
    icon_only: bool,
    dot: Option<Tone>,
    count: Option<usize>,
    room: usize,
    tone: Option<Tone>,
    chosen: Option<bool>,
    size: ButtonSize,
    tip: Option<SharedString>,
    tip_at: TipAt,
    disabled: bool,
    action: Option<Callback<ClickEvent>>,
}

impl Chip {
    /// A chip with a stable id that says `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            name: None,
            icon: None,
            icon_only: false,
            dot: None,
            count: None,
            room: 0,
            tone: None,
            chosen: None,
            size: ButtonSize::Small,
            tip: None,
            tip_at: TipAt::Bottom,
            disabled: false,
            action: None,
        }
    }

    /// A square chip that shows only `icon`, and a count when it has one. `name` is its accessible name and its tip.
    pub fn icon_only(id: impl Into<ElementId>, icon: Icon, name: impl Into<SharedString>) -> Self {
        let mut chip = Self::new(id, name);
        chip.icon = Some(icon);
        chip.icon_only = true;
        chip.tip = Some(chip.label.clone());
        chip
    }

    /// Draw `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Give assistive technology `name` instead of the label, when the label alone does not say what the chip is for.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Put a square dot in `tone` before the label: the state of what the chip stands for.
    #[must_use]
    pub fn dot(mut self, tone: Tone) -> Self {
        self.dot = Some(tone);
        self
    }

    /// Show `count` after the label, past a hair line.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Keep room in the count for `digits` digits, so the chip keeps its width as the count grows (9 to 10) and
    /// shrinks: the count is set in mono figures, right-aligned in that room. A count with more digits takes more.
    #[must_use]
    pub fn count_room(mut self, digits: usize) -> Self {
        self.room = digits;
        self
    }

    /// Draw the line and the label in `tone` instead of ink: an action that fails, an item that waits.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Make the chip a toggle, on when `chosen`: filled with the plate.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = Some(chosen);
        self
    }

    /// Draw the chip at `size`: 28px by default, 36px where a finger presses it.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Show a tip under the pointer and the keyboard focus.
    #[must_use]
    pub fn tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Float the tip at another side of the chip than under it.
    #[must_use]
    pub fn tip_at(mut self, at: TipAt) -> Self {
        self.tip_at = at;
        self
    }

    /// Dim the chip and take it out of the tab order, even with an action.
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

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let id = self.id;
        let action = self.action.filter(|_| !self.disabled);
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let chosen = self.chosen == Some(true);
        let toned = self.tone.is_some();
        let tone = self.tone.unwrap_or(Tone::Ink);
        let (back, fore, line) = if chosen {
            (theme.plate, theme.onplate, theme.plate)
        } else {
            let fore = theme.tone(tone);
            (
                theme.panel,
                fore,
                if self.tone.is_some() {
                    fore
                } else {
                    theme.hair
                },
            )
        };
        let height = self.size.height();
        let small = height < 36.;
        let selector = id.clone();
        let chip = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::Button)
            .aria_label(self.name.clone().unwrap_or_else(|| self.label.clone()))
            .when_some(self.chosen, |chip, on| {
                chip.aria_toggled(if on {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
            })
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .h(px(height))
            .border_1()
            .border_color(line)
            .bg(back)
            .text_color(fore)
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(14.))
            .whitespace_nowrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .h_full()
                    .map(|part| {
                        if self.icon_only {
                            part.w(px(height - 2.))
                        } else {
                            part.px(px(if small { 9. } else { 13. }))
                        }
                    })
                    .when_some(self.dot, |part, dot| {
                        part.child(div().flex_none().size(px(DOT)).bg(if chosen {
                            theme.onplate
                        } else {
                            theme.tone(dot)
                        }))
                    })
                    .when_some(self.icon, |part, icon| {
                        part.child(svg().path(icon.path()).size(px(16.)).text_color(fore))
                    })
                    .when(!self.icon_only, |part| part.child(self.label.clone())),
            )
            .when_some(self.count, |chip, count| {
                chip.child(
                    div()
                        .flex()
                        .items_center()
                        .h_full()
                        .px(px(if small { 7. } else { 10. }))
                        .border_l_1()
                        .border_color(line)
                        .font_family(MONO)
                        .font_weight(FontWeight::NORMAL)
                        // Every mono letter is as wide as a figure, so spaces keep the room.
                        .child(format!("{count:>room$}", room = self.room)),
                )
            });
        #[cfg(feature = "test-support")]
        let chip =
            crate::testing::ControlTrace::watch(chip, id.to_string(), Some(focus.clone()), cx);
        let Some(action) = action else {
            return disabled(chip.opacity(0.45)).into_any_element();
        };
        let keyboard = focus_visible(&focus, window);
        let chip = chip
            .track_focus(&focus)
            .cursor_pointer()
            .hover(move |style| {
                if chosen {
                    style
                        .bg(theme.hover(theme.plate))
                        .border_color(theme.hover(theme.plate))
                } else {
                    // A chip in a tone keeps its line; a plain one darkens it to ink.
                    style
                        .bg(theme.panel2)
                        .border_color(if toned { line } else { theme.ink })
                }
            })
            .when(keyboard, |chip| {
                chip.child(focus_ring(Cut::default(), theme.ink))
            })
            .on_click({
                #[cfg(feature = "test-support")]
                let trace = id.clone();
                move |event, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::testing::ControlTrace::activated(&trace, window, cx);
                    action(event, window, cx);
                }
            });
        match self.tip {
            Some(tip) => {
                with_tip(chip, id, tip, self.tip_at, keyboard, window, cx).into_any_element()
            }
            None => chip.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, TestAppContext,
        VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

    #[derive(Default)]
    struct Probe {
        starred: bool,
        retried: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_wrap()
                .content_start()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .w(px(300.))
                .child(
                    Chip::icon_only(
                        "star",
                        if self.starred {
                            Icon::StarFilled
                        } else {
                            Icon::Star
                        },
                        "Star",
                    )
                    .chosen(self.starred)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.starred = !this.starred;
                        cx.notify();
                    })),
                )
                .child(
                    Chip::icon_only("folders", Icon::Folder, "Folders")
                        .name("In three folders")
                        .count(3)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Chip::new("retry", "Retry")
                        .tone(Tone::Error)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.retried += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Chip::new("live", "Live")
                        .dot(Tone::Success)
                        .count(12)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Chip::new("kept", "Kept")
                        .chosen(true)
                        .dot(Tone::Warning)
                        .on_click(|_, _, _| {}),
                )
                .child(Chip::new("off", "Off"))
        }
    }

    /// Two counts, one and three digits long, each with room for three.
    struct Room;

    impl Render for Room {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(Chip::new("one", "Queue").count(3).count_room(3))
                .child(Chip::new("three", "Queue").count(120).count_room(3))
                .child(Chip::new("bare", "Queue").count(3))
        }
    }

    #[gpui::test]
    fn a_count_with_room_keeps_the_chip_as_wide(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (_, window) = cx.add_window_view(|_, _| Room);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let width = |window: &mut VisualTestContext, id| {
            window
                .debug_bounds(id)
                .expect("the chip is drawn")
                .size
                .width
        };
        assert_eq!(width(&mut window, "one"), width(&mut window, "three"));
        assert!(width(&mut window, "bare") < width(&mut window, "one"));
    }

    const BOXES: [&str; 7] = ["star", "folders", "retry", "live", "kept", "off", "tip"];

    #[gpui::test]
    fn the_pointer_enter_and_space_press_a_chip(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_idle",
            format!(
                "{}\n{}",
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &BOXES)
            )
        );
        let at = window.debug_bounds("star").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert!(probe.read_with(&window, |p, _| p.starred));
        // The keyboard: Tab goes on from the star to the folders and the retry, Enter and Space press.
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        testing::press(&mut window, "enter space");
        assert_eq!(probe.read_with(&window, |p, _| p.retried), 2);
        window.update(Window::focus_prev);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &BOXES)
            )
        );
    }

    #[test]
    fn the_chips_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(300.), px(90.)),
                |_, cx| {
                    cx.new(|_| Probe {
                        starred: true,
                        retried: 0,
                    })
                },
                |window, cx| {
                    // Under the pointer: the retry chip.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(130.), px(20.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
