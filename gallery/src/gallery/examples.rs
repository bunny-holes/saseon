//! Live examples. Every action stays within the gallery.
use saseon::{
    App, ClickEvent, Context, Div, FocusHandle, IntoElement, ParentElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use saseon::{
    Disableable as _, Selectable as _,
    a11y::static_text,
    button::{Button, ButtonVariants as _, Toggle},
    checkbox::Checkbox,
    draw::{Cut, hatch},
    icon::{Icon, IconName},
    label::Label,
    radio::{Radio, RadioGroup},
    theme::{Theme, ThemeMode},
    title_bar::TitleBar,
    window_border::WindowBorder,
};

use super::{GAP, Gallery, card};

/// The desk the window preview stands on, hatched. The window stands this far inside it, and fills it maximized.
const DESK: f32 = 150.;
const DESK_MARGIN: f32 = 16.;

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

fn note(id: &'static str, text: &'static str, theme: &Theme) -> impl IntoElement {
    static_text(
        id,
        text,
        div()
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(theme.muted())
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

/// What a choice reports, its new value, written into the examples.
fn change_to<T: Copy + 'static>(
    cx: &Context<Gallery>,
    update: impl Fn(&mut Examples, T) + 'static,
) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    cx.listener(move |gallery, value: &T, _, cx| {
        update(&mut gallery.examples, *value);
        cx.notify();
    })
}

impl Examples {
    pub(super) const fn new() -> Self {
        Self {
            preview: Preview::Normal,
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

    pub(super) fn cards(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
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

    fn window(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
        let show = |mode| change(cx, move |s| s.preview = mode);
        let large = self.preview == Preview::Large;
        let next = if large {
            Preview::Normal
        } else {
            Preview::Large
        };
        let preview = if matches!(self.preview, Preview::Closed | Preview::Minimized) {
            let label = if self.preview == Preview::Closed {
                "Reopen preview"
            } else {
                "Restore preview"
            };
            row().h(px(DESK)).justify_center().child(
                Button::new("reopen")
                    .label(label)
                    .icon(IconName::Restore)
                    .on_click(show(Preview::Normal)),
            )
        } else {
            // saseon's frame and title strip, as the gallery's own window draws them, standing for a window: its keys
            // act on the preview, not on the gallery, and maximized it has no cut, as a window that fills its screen.
            let bar = TitleBar::new()
                .on_close_window(show(Preview::Closed))
                .preview(show(Preview::Minimized), show(next))
                .maximized(large)
                .labels("Close", "Minimize", "Maximize", "Restore")
                .child(
                    Icon::new(IconName::Pulse)
                        .id("preview-status")
                        .accessibility_label("Preview active"),
                )
                .child(static_text(
                    "preview-name",
                    "Sample",
                    Label::title("Sample"),
                ));
            let inset = px(if large { 0. } else { DESK_MARGIN });
            div()
                .relative()
                .h(px(DESK))
                .child(hatch(Cut::bottom_right(0.), theme.hair(), theme.ground()))
                .child(
                    div()
                        .absolute()
                        .top(inset)
                        .left(inset)
                        .right(inset)
                        .bottom(inset)
                        .child(
                            WindowBorder::new()
                                .maximized(large)
                                .child(bar)
                                .child(div().flex_1()),
                        ),
                )
        };
        column().child(preview).child(note(
            "preview-help",
            "Window controls affect this preview only.",
            theme,
        ))
    }

    fn tools(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
        let tools = [
            ("select", IconName::Cursor, "Select"),
            ("target", IconName::Crosshair, "Target"),
            ("link", IconName::Link, "Link"),
            ("layout", IconName::Layout, "Layout"),
        ];
        column()
            .child(
                row()
                    .children(tools.map(|(id, icon, name)| {
                        Button::icon_only(id, icon, name)
                            .ghost()
                            .selected(self.tool == name)
                            .on_click(change(cx, move |s| s.tool = name))
                    }))
                    .child(
                        Button::icon_only("locked-tool", IconName::Lock, "Locked").disabled(true),
                    ),
            )
            .child(
                row()
                    .child(note("tool-caption", "Active tool", theme))
                    .child(static_text("tool-name", self.tool, Label::title(self.tool))),
            )
            .child(note(
                "tools-help",
                "Hover or press Tab for a name. Use Enter or Space to select.",
                theme,
            ))
    }

    fn choices(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
        column()
            .child(
                RadioGroup::horizontal("columns")
                    .accessibility_label("Columns")
                    .child(Radio::new("one").label("One"))
                    .child(Radio::new("two").label("Two"))
                    .child(Radio::new("three").label("Three"))
                    .selected_index(Some(self.choices.columns - 1))
                    .on_click(change_to(cx, |s, at| s.choices.columns = at + 1)),
            )
            .child(div().flex().gap(px(6.)).children(
                (0..self.choices.columns).map(|_| div().flex_1().h(px(18.)).bg(theme.accent())),
            ))
            .child(
                row()
                    .child(
                        Toggle::new("pin")
                            .label("Pin")
                            .checked(self.choices.pinned)
                            .on_click(change_to(cx, |s, on| s.choices.pinned = on)),
                    )
                    .child(
                        Checkbox::new("check")
                            .label("Wrap lines")
                            .checked(self.choices.checked)
                            .on_click(change_to(cx, |s, on| s.choices.checked = on)),
                    ),
            )
    }

    fn disclosure(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
        let expanded = self.details.is_some();
        column()
            .child(
                row().child(
                    Button::new("details")
                        .label(if expanded {
                            "Hide details"
                        } else {
                            "Show details"
                        })
                        .icon(IconName::Info)
                        .aria_expanded(expanded)
                        .tooltip("Toggle details")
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
                            Button::new("done")
                                .label("Done")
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
                        .child(
                            Button::new("refocus")
                                .label("Focus Done")
                                .ghost()
                                .on_click({
                                    let focus = focus.clone();
                                    move |_, window, cx| focus.focus(window, cx)
                                }),
                        ),
                )
            })
    }

    fn guard(&self, theme: &Theme, cx: &Context<Gallery>) -> Div {
        if self.removed {
            return column()
                .child(note("removed", "Sample removed.", theme))
                .child(
                    row().child(
                        Button::new("undo")
                            .label("Undo")
                            .icon(IconName::Undo)
                            .on_click(change(cx, |s| s.removed = false)),
                    ),
                );
        }
        column()
            .child(
                row().child(
                    Button::new("remove")
                        .label("Remove sample")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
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

fn appearance(theme: &Theme) -> Div {
    column()
        .child(
            row()
                .child(
                    RadioGroup::horizontal("look")
                        .accessibility_label("Look")
                        .child(Radio::new("day").label("Light"))
                        .child(Radio::new("night").label("Dark"))
                        .selected_index(Some(usize::from(theme.mode() == ThemeMode::Dark)))
                        .on_click(|at, window, cx| {
                            let mode = if *at == 0 {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            };
                            Theme::change(mode, Some(window), cx);
                        }),
                )
                .child(
                    Button::new("follow")
                        .label("System")
                        .ghost()
                        .icon(IconName::Undo)
                        .on_click(|_, window, cx| Theme::change(None, Some(window), cx)),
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
    use super::super::Page;
    use super::*;
    use crate::WINDOW;
    use saseon::ActiveTheme as _;
    use saseon::assets::Assets;
    use saseon::test::{self, SceneTest};
    use saseon::theme::Scheme;
    use saseon::{AppContext as _, Modifiers, TestAppContext, VisualTestContext, point, size};

    fn gallery() -> Gallery {
        Gallery {
            platform: "MACOS",
            page: Page::Examples,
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
            test::a11y_tree(window),
            test::boxes(
                window,
                &[
                    "pages-tab-0",
                    "pages-tab-1",
                    "window-bar-minimize",
                    "window-bar-zoom",
                    "window-bar-close",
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

    #[saseon::test]
    fn examples_respond_and_can_be_undone(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (view, window) = cx.add_window_view(|_, _| gallery());
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        insta::assert_snapshot!("examples", structure(window));
        for id in ["window-bar-minimize", "window-bar-close"] {
            click(window, id);
            click(window, "reopen");
        }
        for id in [
            "window-bar-zoom",
            "target",
            "three",
            "pin",
            "check",
            "details",
        ] {
            click(window, id);
        }
        let focus = view.read_with(window, |g, _| {
            let s = &g.examples;
            assert!(s.preview == Preview::Large);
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
        assert!(!test::a11y_tree(window).contains("Confirm removal"));
        for id in ["remove", "pin", "remove"] {
            click(window, id);
        }
        assert!(!view.read_with(window, |g, _| g.examples.removed));
        click(window, "remove");
        assert!(view.read_with(window, |g, _| g.examples.removed));
        click(window, "undo");
        assert!(!view.read_with(window, |g, _| g.examples.removed));
        click(window, "night");
        assert_eq!(window.update(|_, cx| cx.theme().mode()), ThemeMode::Dark);
        click(window, "pages-tab-0");
        assert!(window.debug_bounds("target").is_none());
        click(window, "pages-tab-1");
        assert!(window.debug_bounds("target").is_some());
    }

    /// The column choices are a radio group: the arrows choose the next or the previous one, round from either end.
    #[saseon::test]
    fn arrows_move_along_the_column_choices(cx: &mut TestAppContext) {
        cx.update(|cx| {
            saseon::init(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            saseon::app::install(cx, saseon::app::Commands::new("saseon"));
        });
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (view, window) = cx.add_window_view(|_, _| gallery());
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        click(window, "two");
        let columns = |window: &mut VisualTestContext| {
            view.read_with(window, |g, _| g.examples.choices.columns)
        };
        assert_eq!(columns(window), 2);
        for (keys, expected) in [
            ("right", 3),
            ("right", 1),
            ("left", 3),
            ("up", 2),
            ("down", 3),
        ] {
            window.simulate_keystrokes(keys);
            window.run_until_parked();
            assert_eq!(columns(window), expected, "{keys}");
        }
    }

    #[saseon::test]
    fn tips_follow_pointer_and_keyboard_not_click_focus(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|_, _| gallery());
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        let at = window
            .debug_bounds("target")
            .expect("icon is visible")
            .center();
        // The card of controls further down draws a tip of its own.
        let tip = |window: &mut VisualTestContext| {
            window
                .debug_bounds("tip")
                .is_some_and(|tip| (tip.center().y - at.y).abs() < px(80.))
        };
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.run_until_parked();
        assert!(tip(window));
        click(window, "target");
        window.simulate_mouse_move(point(px(2.), px(100.)), None, Modifiers::none());
        window.run_until_parked();
        assert!(!tip(window));
        window.simulate_keystrokes("tab");
        window.update(Window::focus_next);
        window.run_until_parked();
        assert!(tip(window));
        assert!(window.debug_bounds("focus-ring").is_some());
    }

    #[test]
    fn examples_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
            scene.app().update(|cx| {
                saseon::init(cx);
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
                            saseon::PlatformInput::MouseMove(saseon::MouseMoveEvent {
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
