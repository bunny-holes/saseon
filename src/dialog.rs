//! A dialog over the window: a frame with any body and commands, and the scrim behind it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, prelude::FluentBuilder as _,
    px,
};

use crate::a11y::static_text;
use crate::button::{Button, ButtonVariants as _};
use crate::draw::{Cut, plate};
use crate::icon::IconName;
#[cfg(doc)]
use crate::keys;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable as _, Size};

mod alert_dialog;

pub use alert_dialog::AlertDialog;
pub use saseon_kit::window_layers::DialogId;

/// The host's way to close the dialog, shared by the button, Escape and the scrim; or to run its default command.
pub(crate) type Command = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// What the window's layers run to take a dialog they hold away.
pub(crate) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// Where the window's layers hold a dialog: its index among the open dialogs, and whether it is the topmost one, which
/// alone is modal and closed by a press on the scrim.
pub(crate) type Layer = (usize, bool);

/// The corner the frame has cut, as the ask dialog's.
const CUT: f32 = 18.;
/// The frame's 1px border, which the plate draws without taking room, so the box keeps this much for it.
const BORDER: f32 = 1.;
/// The ask dialog's shadow.
const SHADOW_DROP: f32 = 24.;
const SHADOW_BLUR: f32 = 48.;
/// How far the scrim keeps the frame from the window's edges.
const MARGIN: f32 = 16.;

/// A dialog over the window: the scrim (the veil) over everything behind, and on it a frame cut at its bottom right
/// corner with a title, an optional line under it, a close button, a body that scrolls, and a row of commands.
///
/// It stands on the behaviour layer's dialog host, GPUI Kit's `Dialog`, which holds its behaviour while saseon draws
/// it: it is modal to assistive technology, and to the keyboard. The host is a focus trap and sets
/// [`keys::DIALOG`], so it takes the keys an `AppKit` dialog does: Tab and Shift-Tab go round the dialog's own controls,
/// Escape ([`keys::Cancel`]) closes it, and Return
/// ([`keys::Confirm`]) runs [`Self::on_confirm`], its default command, wherever the focus is inside it, an
/// [`crate::input::Input`] included, which tells its app with `InputEvent::PressEnter` after the command has run; Space
/// presses the focused button. A press on the scrim
/// closes it as well. It takes the focus when it opens, onto the host or onto [`Self::focus_on_open`].
///
/// An app opens it over the window with [`WindowExt::open_dialog`](crate::WindowExt::open_dialog), as GPUI Kit's: the
/// window's layers hold it, close it when it is closed, and give the focus back to what had it. Drawn in a view instead,
/// as a specimen, it still lies over the whole window, drawn after the view, and the app closes it, gives the focus back
/// and hides what is behind from assistive technology with [`hidden_when`](crate::a11y::hidden_when).
/// Add the body with `.child`.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    title: SharedString,
    note: Option<SharedString>,
    detail: Option<SharedString>,
    width: f32,
    close: Option<(SharedString, Command)>,
    confirm: Option<Command>,
    focus: Option<FocusHandle>,
    scroll: Option<ScrollHandle>,
    body: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    /// The window's layers hold it: the handle its host tracks, whether this is its first frame, and its layer.
    hosted: Option<(FocusHandle, bool, Layer)>,
}

impl Dialog {
    /// A dialog with a stable id and a title, which is its accessible name.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            note: None,
            detail: None,
            width: 420.,
            close: None,
            confirm: None,
            focus: None,
            scroll: None,
            body: Vec::new(),
            actions: Vec::new(),
            hosted: None,
        }
    }

    /// The title, which is its accessible name: what a dialog opened with
    /// [`WindowExt::open_dialog`](crate::WindowExt::open_dialog) is given first.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The dialog as the window's layers draw it, at `layer`: its host tracks `focus`, which the layers gave the focus as
    /// it opened, and takes [`Self::focus_on_open`]'s on its `first` frame; the close button, Escape and the scrim run
    /// what the app gave, then `close`, which takes it away.
    pub(crate) fn hosted(
        mut self,
        focus: FocusHandle,
        first: bool,
        close: Close,
        layer: Layer,
    ) -> Self {
        if let Some((name, then)) = self.close.take() {
            self.close = Some((
                name,
                Rc::new(move |(): &(), window: &mut Window, cx: &mut App| {
                    then(&(), window, cx);
                    close(window, cx);
                }),
            ));
        }
        self.hosted = Some((focus, first, layer));
        self
    }

    /// A short note beside the title in the mono face, such as a version.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// A line under the title in the muted colour, cut short when it is too long: what the dialog is about.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// How wide the frame is, 420px by default. It never passes the window.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Close with a button named `name` in the corner, Escape, or a press on the scrim. Without it the dialog stays
    /// until one of its commands closes it.
    #[must_use]
    pub fn on_close(
        mut self,
        name: impl Into<SharedString>,
        close: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some((name.into(), Rc::new(close)));
        self
    }

    /// Run `confirm` on Return: the dialog's default command, which the app draws as its plate button. Without it Return
    /// does nothing in the dialog.
    #[must_use]
    pub fn on_confirm(mut self, confirm: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.confirm = Some(Rc::new(confirm));
        self
    }

    /// Give the focus to `focus` when the dialog opens instead of to its frame: the field it asks for.
    #[must_use]
    pub fn focus_on_open(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Let `scroll` follow and move the body's scrolling: the app puts it back at the top when the dialog opens again.
    #[must_use]
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }

    /// Add a command to the row at the bottom, from left to right; the row stands at the right.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let first = self.focus.clone();
        let (frame_focus, (index, topmost)) = if let Some((frame, first_frame, layer)) = self.hosted
        {
            if let Some(first) = first.filter(|_| first_frame) {
                first.focus(window, cx);
            }
            (frame, layer)
        } else {
            let frame = window
                .use_keyed_state(
                    ElementId::Name(format!("{id}-frame").into()),
                    cx,
                    |window, cx| {
                        let frame = cx.focus_handle();
                        first.as_ref().unwrap_or(&frame).focus(window, cx);
                        frame
                    },
                )
                .read(cx)
                .clone();
            (frame, (0, true))
        };
        let close = self.close.clone();
        let heading_id = ElementId::Name(format!("{id}-title").into());
        let header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(12.))
            .pl(px(20.))
            .pr(px(if close.is_some() { 12. } else { 20. }))
            .py(px(14.))
            .rule(Side::Bottom, Tone::Hair, &theme)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id(heading_id.clone())
                                    .role(Role::Heading)
                                    .aria_level(2)
                                    .aria_label(self.title.clone())
                                    .debug_selector(move || heading_id.to_string())
                                    .step(Step::Title)
                                    .tone(Tone::Ink, &theme)
                                    .child(self.title.clone()),
                            )
                            .when_some(self.note, |row, note| {
                                row.child(static_text(
                                    ElementId::Name(format!("{id}-note").into()),
                                    note.clone(),
                                    div().step(Step::Mono).tone(Tone::Muted, &theme).child(note),
                                ))
                            }),
                    )
                    .when_some(self.detail, |words, detail| {
                        words.child(static_text(
                            ElementId::Name(format!("{id}-detail").into()),
                            detail.clone(),
                            div()
                                .step(Step::Small)
                                .tone(Tone::Muted, &theme)
                                .truncate()
                                .child(detail),
                        ))
                    }),
            )
            .when_some(close.clone(), |header, (name, close)| {
                header.child(
                    Button::icon_only(
                        ElementId::Name(format!("{id}-close").into()),
                        IconName::Close,
                        name,
                    )
                    .ghost()
                    .with_size(Size::Small)
                    .on_click(move |_, window, cx| close(&(), window, cx)),
                )
            });
        let body = div()
            .id(ElementId::Name(format!("{id}-body").into()))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when_some(self.scroll, |body, scroll| body.track_scroll(&scroll))
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(20.))
            .step(Step::Body)
            .tone(Tone::Ink, &theme)
            .children(self.body);
        let footer = (!self.actions.is_empty()).then(|| {
            div()
                .flex()
                .justify_end()
                .flex_wrap()
                .gap(px(8.))
                .p(px(12.))
                .rule(Side::Top, Tone::Hair, &theme)
                .children(self.actions)
        });
        let selector = id.clone();
        let frame = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .flex_col()
            .w(px(self.width))
            .max_w_full()
            .max_h_full()
            .p(px(BORDER))
            // The box shadow is a rectangle, so it ignores the cut corner.
            .shadow(vec![BoxShadow {
                color: theme.deep_shadow(),
                offset: point(px(0.), px(SHADOW_DROP)),
                blur_radius: px(SHADOW_BLUR),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(plate(
                Cut::bottom_right(CUT),
                Some(theme.panel()),
                Some(theme.ink()),
            ))
            // A press inside the frame is not a press on the scrim.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(header)
            .child(body)
            .children(footer);
        let cancel = close.map(|(_, close)| close);
        let confirm = self.confirm;
        // The behaviour layer's host lays the frame over the window, keeps Tab and Shift-Tab going round the dialog's
        // controls (the window's root keeps the focus inside its trap), sets [`keys::DIALOG`] and names the dialog,
        // modal to assistive technology while it is the topmost one.
        gpui_base::Dialog::new(cx)
            .layer(index, topmost)
            .focus_handle(frame_focus)
            .accessibility_label(self.title)
            // The scrim takes the press itself: it covers what is behind from the pointer, which the host's backdrop
            // does not, so the host never sees the press.
            .close_on_backdrop_press(false)
            .on_cancel({
                let cancel = cancel.clone();
                move |_, window, cx| {
                    if let Some(close) = &cancel {
                        close(&(), window, cx);
                    }
                    false
                }
            })
            .on_ok(move |_, window, cx| {
                if let Some(confirm) = &confirm {
                    confirm(&(), window, cx);
                }
                false
            })
            .backdrop(veil(cancel, cx))
            .popup(frame)
            .p(px(MARGIN))
    }
}

/// The veil over the whole window that a dialog stands on, in its middle, kept `MARGIN` from the edges by its host. It
/// takes every press and the pointer, so nothing behind is reached; a press on it runs `close`, when there is one.
pub(crate) fn veil(close: Option<Command>, cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    div()
        .size_full()
        .occlude()
        .fill(crate::theme::Fill::Veil, &theme)
        .when_some(close, |veil, close| {
            veil.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                close(&(), window, cx);
            })
        })
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Modifiers, Render, TestAppContext, point, size};

    use super::*;
    use crate::a11y::hidden_when;
    use crate::assets::Assets;
    use crate::switch::Switch;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe {
        open: bool,
        kept: bool,
        saved: bool,
        scroll: ScrollHandle,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .relative()
                .size_full()
                .fill(crate::theme::Fill::Ground, &theme)
                .child(hidden_when(
                    self.open,
                    div().id("behind").role(Role::Group).p(px(10.)).child(
                        Button::new("open", "Settings").on_click(cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        })),
                    ),
                ))
                .when(self.open, |root| {
                    root.child(
                        Dialog::new("settings", "Settings")
                            .note("1.2.0")
                            .detail("For this computer")
                            .width(320.)
                            .on_close(
                                "Close",
                                cx.listener(|this, (): &(), _, cx| {
                                    this.open = false;
                                    cx.notify();
                                }),
                            )
                            .track_scroll(&self.scroll)
                            .on_confirm(cx.listener(|this, (): &(), _, cx| {
                                this.saved = true;
                                this.open = false;
                                cx.notify();
                            }))
                            .child(Switch::new("Keep downloads").checked(self.kept).on_change(
                                cx.listener(|this, on: &bool, _, cx| {
                                    this.kept = *on;
                                    cx.notify();
                                }),
                            ))
                            .action(
                                Button::new("cancel", "Cancel")
                                    .ghost()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open = false;
                                        cx.notify();
                                    })),
                            )
                            .action(Button::new("save", "Save").plate().on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.open = false;
                                    cx.notify();
                                },
                            ))),
                    )
                })
        }
    }

    const BOXES: [&str; 6] = [
        "settings",
        "settings-title",
        "settings-close",
        "cancel",
        "save",
        "focus-ring",
    ];

    #[gpui::test]
    fn the_keyboard_stays_in_the_dialog_and_escape_closes_it(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, mut window) = test::open(cx, |_, _| Probe {
            open: false,
            kept: false,
            saved: false,
            scroll: ScrollHandle::new(),
        });
        window.simulate_resize(size(px(480.), px(360.)));
        window.run_until_parked();
        let at = window.debug_bounds("open").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        test::marks();
        // The dialog takes the focus; Tab goes round its four controls and no further.
        let mut stops = Vec::new();
        for _ in 0..5 {
            window.update(|window, cx| window.press("tab", cx));
            window.run_until_parked();
            let focused = test::a11y_tree(&mut window)
                .lines()
                .find(|line| line.ends_with("focused"))
                .map(|line| line.trim().to_owned());
            stops.extend(focused);
        }
        insta::assert_snapshot!("tab_round", stops.join("\n"));
        // Shift-Tab goes round the other way, from the first control to the last, and Tab back.
        window.update(|window, cx| window.press("shift-tab", cx));
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        assert!(
            tree.contains("Button \"Save\"  on_action=Click,Focus  focused"),
            "{tree}"
        );
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        // The app's handle follows the body.
        let body = window.debug_bounds("settings").expect("drawn");
        let tracked = probe.read_with(&window, |p, _| p.scroll.bounds());
        assert!(tracked.size.height > px(0.) && body.contains(&tracked.origin));
        insta::assert_snapshot!(
            "structure_open",
            format!(
                "{}\n{}\n{}",
                test::a11y_tree(&mut window),
                test::marks(),
                test::boxes(&mut window, &BOXES)
            )
        );
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!probe.read_with(&window, |p, _| p.open));
        assert!(!probe.read_with(&window, |p, _| p.saved));
        // Return runs the default command wherever the focus is in the dialog: here on Cancel.
        window.simulate_click(at, Modifiers::none());
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(probe.read_with(&window, |p, _| p.saved));
        assert!(!probe.read_with(&window, |p, _| p.open));
        // A press on the scrim closes it; one in the frame does not.
        window.simulate_click(at, Modifiers::none());
        let frame = window.debug_bounds("settings").expect("drawn");
        window.simulate_click(frame.center(), Modifiers::none());
        assert!(probe.read_with(&window, |p, _| p.open));
        window.simulate_click(point(px(5.), px(5.)), Modifiers::none());
        assert!(!probe.read_with(&window, |p, _| p.open));
    }

    #[test]
    fn the_dialog_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(400.), px(300.)), |_, cx| {
                cx.new(|_| Probe {
                    open: true,
                    kept: true,
                    saved: false,
                    scroll: ScrollHandle::new(),
                })
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
