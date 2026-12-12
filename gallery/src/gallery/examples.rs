//! Live examples. Every action stays within the gallery.
use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, IntoElement, ParentElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use saseon::{
    a11y::static_text,
    assets::Icon,
    draw::{Cut, hatch},
    text::title,
    theme::{Look, Theme, hold_look},
    ui::{
        StatusMark,
        button::{Button, ButtonRole},
        title_bar::TitleBar,
    },
};

use super::{GAP, Gallery, card};

pub(super) const PREVIEW_OPACITY: f32 = 0.72;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preview {
    Normal,
    Large,
    Minimized,
    Closed,
}

struct Choices {
    columns: usize,
    pinned: bool,
    checked: bool,
}

pub(super) struct Examples {
    preview: Preview,
    ruled: bool,
    opacity: f32,
    tool: &'static str,
    choices: Choices,
    details: Option<(FocusHandle, Option<FocusHandle>)>,
    removed: bool,
}

fn row() -> Div {
    div().flex().flex_wrap().items_center().gap(px(8.))
}

fn column() -> Div {
    div().flex().flex_col().gap(px(14.))
}

fn note(id: &'static str, text: &'static str, theme: Theme) -> impl IntoElement {
    static_text(
        id,
        text,
        div()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.muted)
            .child(text),
    )
}

fn change(
    cx: &Context<Gallery>,
    update: impl Fn(&mut Examples) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |gallery, _, _, cx| {
        update(&mut gallery.examples);
        cx.notify();
    })
}

impl Examples {
    pub(super) const fn new() -> Self {
        Self {
            preview: Preview::Normal,
            ruled: true,
            opacity: 1.,
            tool: "Select",
            choices: Choices {
                columns: 2,
                pinned: false,
                checked: true,
            },
            details: None,
            removed: false,
        }
    }

    pub(super) fn cards(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        div()
            .flex_none()
            .flex()
            .flex_wrap()
            .gap(px(GAP))
            .child(card("WINDOW PREVIEW", self.window(theme, cx), theme))
            .child(card("ICON BUTTONS", self.tools(theme, cx), theme))
            .child(card("SELECTION", self.choices(theme, cx), theme))
            .child(card(
                "DISCLOSURE & FOCUS",
                self.disclosure(theme, cx),
                theme,
            ))
            .child(card("GUARDED ACTION", self.guard(theme, cx), theme))
            .child(card("APPEARANCE", appearance(theme), theme))
    }

    fn window(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        let show = |mode| change(cx, move |s| s.preview = mode);
        let large = self.preview == Preview::Large;
        let (zoom, label, next) = if large {
            (Icon::Restore, "Restore", Preview::Normal)
        } else {
            (Icon::Maximize, "Maximize", Preview::Large)
        };
        // A native hit area here would give the operating system a handle on the gallery itself.
        let preview = if matches!(self.preview, Preview::Closed | Preview::Minimized) {
            let label = if self.preview == Preview::Closed {
                "Reopen preview"
            } else {
                "Restore preview"
            };
            row().h(px(74.)).justify_center().child(
                Button::new("reopen", label)
                    .icon(Icon::Restore)
                    .on_click(show(Preview::Normal)),
            )
        } else {
            let strip = TitleBar::new(theme)
                .rule(self.ruled)
                .surface_opacity(self.opacity)
                .build();
            #[cfg(any(test, feature = "trace"))]
            let strip = saseon::testing::ControlTrace::watch(strip, "preview", None, cx);
            div()
                .relative()
                .flex()
                .flex_col()
                .h(px(74.))
                .justify_center()
                .child(hatch(Cut::bottom_right(0.), theme.hair, theme.ground))
                .child(
                    strip
                        .h(px(if large { 74. } else { 48. }))
                        .px(px(8.))
                        .justify_between()
                        .child(
                            row()
                                .child(StatusMark::new(
                                    "preview-status",
                                    Icon::Pulse,
                                    "Preview active",
                                ))
                                .child(static_text("preview-name", "Sample", title("Sample"))),
                        )
                        .child(
                            div()
                                .flex()
                                .child(
                                    Button::icon_only("minimize", Icon::Minimize, "Minimize")
                                        .ghost()
                                        .on_click(show(Preview::Minimized)),
                                )
                                .child(
                                    Button::icon_only("zoom", zoom, label)
                                        .ghost()
                                        .on_click(show(next)),
                                )
                                .child(
                                    Button::icon_only("close", Icon::Close, "Close")
                                        .ghost()
                                        .danger_on_hover()
                                        .on_click(show(Preview::Closed)),
                                ),
                        ),
                )
        };
        column()
            .child(preview)
            .child(
                row()
                    .child(
                        Button::new("rule", "Bottom rule")
                            .role(ButtonRole::Toggle)
                            .pressed(self.ruled)
                            .on_click(change(cx, |s| s.ruled = !s.ruled)),
                    )
                    .child(
                        Button::new(
                            "opacity",
                            if self.opacity < 1. {
                                "Fill 72%"
                            } else {
                                "Fill 100%"
                            },
                        )
                        .role(ButtonRole::Toggle)
                        .pressed(self.opacity < 1.)
                        .on_click(change(cx, |s| {
                            s.opacity = if s.opacity < 1. { 1. } else { PREVIEW_OPACITY }
                        })),
                    ),
            )
            .child(note(
                "preview-help",
                "Window controls affect this preview only.",
                theme,
            ))
    }

    fn tools(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        let tools = [
            ("select", Icon::Cursor, "Select"),
            ("target", Icon::Crosshair, "Target"),
            ("link", Icon::Link, "Link"),
            ("layout", Icon::Layout, "Layout"),
        ];
        column()
            .child(
                row()
                    .children(tools.map(|(id, icon, name)| {
                        Button::icon_only(id, icon, name)
                            .ghost()
                            .role(ButtonRole::Radio)
                            .selected(self.tool == name)
                            .on_click(change(cx, move |s| s.tool = name))
                    }))
                    .child(Button::icon_only("locked-tool", Icon::Lock, "Locked").disabled(true)),
            )
            .child(
                row()
                    .child(note("tool-caption", "Active tool", theme))
                    .child(static_text("tool-name", self.tool, title(self.tool))),
            )
            .child(note(
                "tools-help",
                "Hover or press Tab for a name. Use Enter or Space to select.",
                theme,
            ))
    }

    fn choices(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        column()
            .child(row().children(
                [("one", "One", 1), ("two", "Two", 2), ("three", "Three", 3)].map(
                    |(id, name, n)| {
                        Button::new(id, name)
                            .role(ButtonRole::Radio)
                            .selected(self.choices.columns == n)
                            .on_click(change(cx, move |s| s.choices.columns = n))
                    },
                ),
            ))
            .child(div().flex().gap(px(6.)).children(
                (0..self.choices.columns).map(|_| div().flex_1().h(px(18.)).bg(theme.accent)),
            ))
            .child(
                row()
                    .child(
                        Button::new("pin", "Pin")
                            .role(ButtonRole::Toggle)
                            .pressed(self.choices.pinned)
                            .on_click(change(cx, |s| s.choices.pinned = !s.choices.pinned)),
                    )
                    .child(
                        Button::new(
                            "check",
                            if self.choices.checked {
                                "Checked"
                            } else {
                                "Unchecked"
                            },
                        )
                        .role(ButtonRole::Check)
                        .selected(self.choices.checked)
                        .on_click(change(cx, |s| s.choices.checked = !s.choices.checked)),
                    ),
            )
    }

    fn disclosure(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        let expanded = self.details.is_some();
        column()
            .child(
                row().child(
                    Button::new(
                        "details",
                        if expanded {
                            "Hide details"
                        } else {
                            "Show details"
                        },
                    )
                    .icon(Icon::Info)
                    .expanded(expanded)
                    .tip("Toggle details")
                    .on_click(cx.listener(|gallery, _, window, cx| {
                        let details = &mut gallery.examples.details;
                        *details = if details.is_some() {
                            None
                        } else {
                            Some((cx.focus_handle().tab_stop(true), window.focused(cx)))
                        };
                        cx.notify();
                    })),
                ),
            )
            .child(note(
                "details-help",
                "Opening moves focus to Done. Press Enter to return.",
                theme,
            ))
            .when_some(self.details.as_ref(), |box_, (focus, _)| {
                box_.child(
                    row()
                        .child(
                            Button::new("done", "Done")
                                .primary()
                                .track_focus(focus)
                                .autofocus()
                                .on_click(cx.listener(|gallery, _, window, cx| {
                                    if let Some((_, Some(trigger))) =
                                        gallery.examples.details.take()
                                    {
                                        trigger.focus(window, cx);
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(Button::new("refocus", "Focus Done").ghost().on_click({
                            let focus = focus.clone();
                            move |_, window, cx| focus.focus(window, cx)
                        })),
                )
            })
    }

    fn guard(&self, theme: Theme, cx: &Context<Gallery>) -> Div {
        if self.removed {
            return column()
                .child(note("removed", "Sample removed.", theme))
                .child(
                    row().child(
                        Button::new("undo", "Undo")
                            .icon(Icon::Undo)
                            .on_click(change(cx, |s| s.removed = false)),
                    ),
                );
        }
        column()
            .child(
                row().child(
                    Button::new("remove", "Remove sample")
                        .icon(Icon::Trash)
                        .guarded("Confirm removal")
                        .on_click(change(cx, |s| s.removed = true)),
                ),
            )
            .child(note(
                "remove-help",
                "Press once to arm, again to remove. Escape or click elsewhere to cancel.",
                theme,
            ))
    }
}

fn appearance(theme: Theme) -> Div {
    column()
        .child(
            row()
                .child(
                    Button::new("day", "Light")
                        .role(ButtonRole::Radio)
                        .selected(theme.look == Look::Light)
                        .on_click(|_, window, cx| hold_look(Some(Look::Light), window, cx)),
                )
                .child(
                    Button::new("night", "Dark")
                        .role(ButtonRole::Radio)
                        .selected(theme.look == Look::Dark)
                        .on_click(|_, window, cx| hold_look(Some(Look::Dark), window, cx)),
                )
                .child(
                    Button::new("follow", "System")
                        .ghost()
                        .icon(Icon::Undo)
                        .on_click(|_, window, cx| hold_look(None, window, cx)),
                ),
        )
        .child(note(
            "look-help",
            "Compare hover, focus and selection in both looks.",
            theme,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WINDOW;
    use gpui::{AppContext as _, Modifiers, TestAppContext, VisualTestContext, point, size};
    use saseon::assets::{self, Assets};
    use saseon::testing::{self, SceneTest};
    use saseon::theme::Scheme;

    fn gallery() -> Gallery {
        Gallery {
            platform: "MACOS",
            ..Gallery::new()
        }
    }

    fn click(window: &mut VisualTestContext, id: &'static str) {
        let at = window
            .debug_bounds(id)
            .expect("example control is visible")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    fn structure(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            testing::a11y_tree(window),
            testing::boxes(
                window,
                &[
                    "examples-tab",
                    "library-tab",
                    "minimize",
                    "zoom",
                    "close",
                    "rule",
                    "opacity",
                    "target",
                    "two",
                    "pin",
                    "check",
                    "details",
                    "remove",
                    "night",
                ]
            )
        )
    }

    #[gpui::test]
    fn examples_respond_and_can_be_undone(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (view, window) = cx.add_window_view(|_, _| gallery());
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        insta::assert_snapshot!("examples", structure(window));
        for id in ["minimize", "close"] {
            click(window, id);
            click(window, "reopen");
        }
        for id in [
            "zoom", "rule", "opacity", "target", "three", "pin", "check", "details",
        ] {
            click(window, id);
        }
        let focus = view.read_with(window, |g, _| {
            let s = &g.examples;
            assert!(s.preview == Preview::Large && !s.ruled && s.opacity < 1.);
            assert_eq!(s.tool, "Target");
            assert_eq!(s.choices.columns, 3);
            assert!(s.choices.pinned && !s.choices.checked);
            s.details
                .as_ref()
                .expect("the details have opened")
                .0
                .clone()
        });
        assert!(window.update(|w, _| focus.is_focused(w)));
        click(window, "refocus");
        assert!(window.update(|w, _| focus.is_focused(w)));
        insta::assert_snapshot!("changed", structure(window));
        click(window, "done");
        assert!(view.read_with(window, |g, _| g.examples.details.is_none()));
        click(window, "remove");
        insta::assert_snapshot!("confirm", structure(window));
        window.simulate_keystrokes("escape");
        window.run_until_parked();
        assert!(!testing::a11y_tree(window).contains("Confirm removal"));
        for id in ["remove", "pin", "remove"] {
            click(window, id);
        }
        assert!(!view.read_with(window, |g, _| g.examples.removed));
        click(window, "remove");
        assert!(view.read_with(window, |g, _| g.examples.removed));
        click(window, "undo");
        assert!(!view.read_with(window, |g, _| g.examples.removed));
        click(window, "night");
        assert_eq!(window.update(|_, cx| cx.global::<Theme>().look), Look::Dark);
        click(window, "library-tab");
        assert!(window.debug_bounds("look-light").is_some());
        click(window, "examples-tab");
        assert!(window.debug_bounds("target").is_some());
    }

    #[gpui::test]
    fn tips_follow_pointer_and_keyboard_not_click_focus(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (_, window) = cx.add_window_view(|_, _| gallery());
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        let at = window
            .debug_bounds("target")
            .expect("icon is visible")
            .center();
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_some());
        click(window, "target");
        window.simulate_mouse_move(point(px(2.), px(100.)), None, Modifiers::none());
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_none());
        window.simulate_keystrokes("tab");
        window.update(Window::focus_next);
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_some());
        assert!(window.debug_bounds("focus-ring").is_some());
    }

    #[test]
    fn examples_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| {
                assets::load_fonts(cx);
                cx.set_global(Theme::new(&Scheme::SASEON, look));
                cx.set_reduce_motion(true);
            });
            for changed in [false, true] {
                let frame = scene.draw_after(
                    size(px(WINDOW.0), px(WINDOW.1)),
                    |_, cx| {
                        cx.new(|_| {
                            let mut g = gallery();
                            if changed {
                                g.examples.preview = Preview::Large;
                                g.examples.opacity = PREVIEW_OPACITY;
                                g.examples.ruled = false;
                                g.examples.removed = true;
                                g.examples.choices.columns = 3;
                                g.examples.choices.pinned = true;
                                g.examples.choices.checked = false;
                            }
                            g
                        })
                    },
                    |window, cx| {
                        window.dispatch_event(
                            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                                position: if changed {
                                    point(px(420.), px(180.))
                                } else {
                                    point(px(2.), px(100.))
                                },
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                let state = if changed { "changed" } else { "idle" };
                insta::assert_snapshot!(format!("{state}_{name}"), frame);
            }
        }
    }
}
