//! A small labelled thing a person can act on among others like it: a filter, a folder, an action on a card. One a
//! person turns on and off is a [`crate::button::Toggle`], drawn the same.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, svg,
};
use gpui_base as base;

use crate::button::height;
use crate::callback::Callback;
use crate::draw::{Chamfer, Cut, Face, Faces, Fade, cut, focus_ring, focus_visible};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, MONO, SANS, Tone};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Disableable, Sizable, component::Size};

/// The side of the status dot, in pixels: square, as every mark of the line language.
const DOT: f32 = 6.;

/// A small labelled thing among others like it: 28px high, a hair line round it, the label, and as asked an icon before
/// it, a status dot and a count after a hair line. It is a command; a [`crate::button::Toggle`] is the same thing
/// turned on and off, filled with the plate when on. Supply [`Self::on_click`] to enable it: then it takes part in tab
/// order and answers the pointer, Enter and Space.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    icon: Option<SharedString>,
    icon_only: bool,
    dot: Option<Tone>,
    count: Option<usize>,
    room: usize,
    tone: Option<Tone>,
    chosen: Option<bool>,
    size: Size,
    tip: Option<SharedString>,
    tip_at: Placement,
    /// None until told: a chosen one is then a plate, cut as any, and one that is only a line square.
    cut: Option<Cut>,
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
            size: Size::Small,
            tip: None,
            tip_at: Placement::Bottom,
            cut: None,
            disabled: false,
            action: None,
        }
    }

    /// A square chip that shows only `icon`, and a count when it has one. `name` is its accessible name and its tooltip.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: impl Into<crate::icon::Icon>,
        name: impl Into<SharedString>,
    ) -> Self {
        let mut chip = Self::new(id, name);
        chip.icon = Some(crate::icon::glyph(icon));
        chip.icon_only = true;
        chip.tip = Some(chip.label.clone());
        chip
    }

    /// Draw `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Give assistive technology `name` instead of the label, when the label alone does not say what the chip is for.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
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

    /// Make the chip a toggle, on when `chosen`: filled with the plate. [`crate::button::Toggle`] does this.
    #[must_use]
    pub(crate) fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = Some(chosen);
        self
    }

    /// Show a tooltip under the pointer and the keyboard focus.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Float the tooltip at another side of the chip than under it.
    #[must_use]
    pub fn tooltip_placement(mut self, at: Placement) -> Self {
        self.tip_at = at;
        self
    }

    /// Which corners are cut. Unless told, a toggle that is on has its top right corner cut, by [`Chamfer::Key`], as any
    /// plate has, and the rest are square. Its fill, its line and its focus ring go along the cut.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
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

/// Draw the chip at a size: 28px by default, 36px where a finger presses it.
impl Sizable for Chip {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Dim the chip and take it out of the tab order, even with an action.
impl Disableable for Chip {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// What a chip is drawn on: the behaviour layer's `Button` for a command, its `Toggle` for a chip that is on or off. Each
/// takes the focus, the action and being disabled its own way.
trait Host: Styled + ParentElement + StatefulInteractiveElement + IntoElement + 'static {
    /// Takes the keyboard focus with `focus`, in the Tab order.
    fn focused_by(self, focus: &FocusHandle) -> Self;
    /// Runs `action` on the pointer, Enter and Space.
    fn acting(self, action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    /// Says to assistive technology that it does nothing.
    fn off(self) -> AnyElement;
}

/// A command: the behaviour layer's `Button`, which takes the focus, the Tab order, Enter, Space and the pointer, and
/// tells assistive technology it is a button and whether it is disabled.
impl Host for base::Button {
    fn focused_by(self, focus: &FocusHandle) -> Self {
        self.track_focus(focus)
    }

    fn acting(self, action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(action)
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

/// A chip that is on or off: the behaviour layer's `Toggle`, which takes the focus, the Tab order, Enter, Space and the
/// pointer, and tells assistive technology whether it is pressed and whether it is disabled.
impl Host for base::Toggle {
    fn focused_by(self, focus: &FocusHandle) -> Self {
        self.track_focus(focus)
    }

    fn acting(self, action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(move |_, event, window, cx| action(event, window, cx))
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name = self.name.clone().unwrap_or_else(|| self.label.clone());
        let id = self.id.clone();
        match self.chosen {
            Some(on) => self.draw(
                base::Toggle::new(id).pressed(on).accessibility_label(name),
                window,
                cx,
            ),
            None => self.draw(base::Button::new(id).accessibility_label(name), window, cx),
        }
    }
}

impl Chip {
    /// Draws the chip on `chip`, which already has its id, role and name.
    fn draw(self, chip: impl Host, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let id = self.id;
        let action = self.action.filter(|_| !self.disabled);
        let focus = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let chosen = self.chosen == Some(true);
        let toned = self.tone.is_some();
        let tone = self.tone.unwrap_or(Tone::Ink);
        // A plate among quiet edges is a tint. A choice that stands alone is told by its colour.
        let (plate, onplate) = if theme.is_quiet() {
            (theme.accent(), theme.onaccent())
        } else {
            (theme.plate(), theme.onplate())
        };
        let (back, fore, line) = if chosen {
            (plate, onplate, plate)
        } else {
            let fore = theme.tone(tone);
            (
                theme.panel(),
                fore,
                if self.tone.is_some() {
                    fore
                } else {
                    theme.hair()
                },
            )
        };
        // A chip in a tone keeps its line under the pointer; a plain one darkens it to ink.
        let (back_over, line_over) = if chosen {
            (theme.hover(plate), theme.hover(plate))
        } else {
            (theme.panel2(), if toned { line } else { theme.edge() })
        };
        // What a fill and a border would paint on a rectangle, plates paint where a corner is cut.
        let radius = crate::draw::field_radius(cx);
        let shape = self.cut.unwrap_or_else(|| {
            if chosen && radius <= gpui::px(0.) {
                cut(Chamfer::Key)
            } else {
                Cut::default()
            }
        });
        let is_cut = shape != Cut::default();
        let group = SharedString::from(format!("chip-{id}"));
        let plates = is_cut.then(|| {
            let face = |fill, line| Face {
                fill: Some(fill),
                line: Some(line),
            };
            Faces {
                rest: face(back, line),
                hover: face(back_over, line_over),
                held: face(back_over, line_over),
            }
            .plates(shape, &group, action.is_some(), false)
        });
        let height = height(self.size);
        let small = height < 36.;
        let selector = id.clone();
        let chip = chip
            .debug_selector(move || selector.to_string())
            .group(group)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .h(sized(self.size, height))
            .border_1()
            .when(!is_cut, |chip| chip.rounded(radius))
            .border_color(if is_cut {
                gpui::transparent_black()
            } else {
                line
            })
            .when(!is_cut, |chip| chip.bg(back))
            .text_color(fore)
            .children(plates)
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(unit(if small { 12. } else { 14. }))
            .line_height(unit(14.))
            .whitespace_nowrap()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(unit(6.))
                    .h_full()
                    .map(|part| {
                        if self.icon_only {
                            part.w(sized(self.size, height - 2.))
                        } else {
                            part.px(unit(if small { 9. } else { 13. }))
                        }
                    })
                    .when_some(self.dot, |part, dot| {
                        part.child(div().flex_none().size(unit(DOT)).bg(if chosen {
                            onplate
                        } else {
                            theme.tone(dot)
                        }))
                    })
                    .when_some(self.icon, |part, icon| {
                        part.child(svg().path(icon).size(unit(16.)).text_color(fore))
                    })
                    .when(!self.icon_only, |part| part.child(self.label.clone())),
            )
            .when_some(self.count, |chip, count| {
                chip.child(
                    div()
                        .flex()
                        .items_center()
                        .h_full()
                        .px(unit(if small { 7. } else { 10. }))
                        .border_l_1()
                        .border_color(line)
                        .font_family(MONO)
                        .font_weight(FontWeight::NORMAL)
                        // Every mono letter is as wide as a figure, so spaces keep the room.
                        .child(format!("{count:>room$}", room = self.room)),
                )
            });
        #[cfg(feature = "test-support")]
        let chip = crate::test::ControlTrace::watch(chip, id.to_string(), Some(focus.clone()), cx);
        let Some(action) = action else {
            return chip.opacity(Fade::Disabled.share()).off();
        };
        let keyboard = focus_visible(&focus, window);
        let chip = chip
            .focused_by(&focus)
            .cursor_pointer()
            .hover(move |style| {
                if is_cut {
                    style
                } else {
                    style.bg(back_over).border_color(line_over)
                }
            })
            .when(keyboard, |chip| chip.child(focus_ring(shape, theme.ring())))
            .acting({
                #[cfg(feature = "test-support")]
                let trace = id.clone();
                move |event, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    action(event, window, cx);
                }
            });
        match self.tip {
            Some(tip) => {
                with_tooltip(chip, id, tip, self.tip_at, keyboard, window, cx).into_any_element()
            }
            None => chip.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, Role,
        TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::button::Toggle;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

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
                    Toggle::new("star")
                        .icon(if self.starred {
                            IconName::StarFilled
                        } else {
                            IconName::Star
                        })
                        .tooltip("Star")
                        .checked(self.starred)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.starred = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Chip::icon_only("folders", IconName::Folder, "Folders")
                        .accessibility_label("In three folders")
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
                    Toggle::new("kept")
                        .label("Kept")
                        .checked(true)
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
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
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_idle",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        let at = window.debug_bounds("star").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert!(probe.read_with(&window, |p, _| p.starred));
        // The keyboard: Tab goes on from the star to the folders and the retry, Enter and Space press.
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.retried), 2);
        // What the behaviour layer records of a command: its role, its name, the focus, and a specimen disabled (#59).
        let retry = window.update(|window, _| window.find("retry"));
        assert_eq!(retry.role(), Some(Role::Button));
        assert_eq!(retry.label(), Some("Retry"));
        assert_eq!(retry.focused(), Some(true));
        assert_eq!(retry.disabled(), None);
        let folders = window.update(|window, _| window.find("folders"));
        assert_eq!(folders.label(), Some("In three folders"));
        assert_eq!(folders.focused(), Some(false));
        let off = window.update(|window, _| window.find("off"));
        assert_eq!(off.role(), Some(Role::Button));
        assert_eq!(off.disabled(), Some(true));
        window.update(Window::focus_prev);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
    }

    #[test]
    fn the_chips_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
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
