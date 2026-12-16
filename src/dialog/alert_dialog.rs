//! The draft's ask dialog (`design/src/lib/components/AskDialog.svelte`): a question before a risky action.

use std::rc::Rc;

use gpui::FocusHandle;
use gpui::{
    App, BoxShadow, ClickEvent, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, point, prelude::FluentBuilder as _, px, svg,
};

use crate::a11y::{disabled, static_text};
use crate::button::{Button, ButtonVariant, ButtonVariants as _};
use crate::callback::Callback;
use crate::draw::{Cut, plate};
use crate::icon::{IconName, IconNamed};
use crate::keys;
use crate::theme::{ActiveTheme as _, DISPLAY, Danger, SANS, Theme};

/// A question with two answers, as the draft's ask dialog: a glyph in its box beside a title, a line under it when
/// going ahead needs explaining, then Cancel and the go-ahead button. Without [`Self::on_ok`], [`Self::on_cancel`] or
/// [`Self::on_close`] the dialog is a disabled specimen.
///
/// Built as GPUI Kit's `AlertDialog` is, from `new()`: [`Self::icon`], [`Self::title`], [`Self::description`],
/// [`Self::ok_text`], [`Self::cancel_text`], [`Self::ok_variant`]. An app opens it over the window with
/// [`WindowExt::open_alert_dialog`](crate::WindowExt::open_alert_dialog), as Kit's, where either answer closes it and
/// gives the focus back; Kit's `on_ok` and `on_cancel` say whether it closes, saseon's always close it. As in Kit,
/// [`Self::on_close`] runs after either answer, and alone for an answer the app leaves out. Drawn where the app puts
/// it instead, as a specimen, the app closes it in [`Self::on_close`]. It always has its icon and its title.
///
/// The go-ahead button is its default and Cancel its cancel button: while the focus is inside the dialog, Return runs
/// [`Self::on_ok`] and Escape [`Self::on_cancel`] ([`keys::Confirm`] and [`keys::Cancel`] in [`keys::DIALOG`]), with a
/// keyboard `ClickEvent`, and Space presses the focused button.
#[derive(IntoElement)]
pub struct AlertDialog {
    icon: Option<SharedString>,
    title: SharedString,
    description: Option<SharedString>,
    ok_text: SharedString,
    cancel_text: SharedString,
    danger: bool,
    ok: Option<Callback<ClickEvent>>,
    cancel: Option<Callback<ClickEvent>>,
    close: Option<Callback<ClickEvent>>,
    /// The handle the dialog's host tracks and its layer, when the window's layers hold it.
    hosted: Option<(FocusHandle, super::Layer)>,
}

impl AlertDialog {
    /// A dialog that asks nothing yet: give it its icon, its title and its words.
    pub fn new() -> Self {
        Self {
            icon: None,
            title: SharedString::default(),
            description: None,
            ok_text: "OK".into(),
            cancel_text: "Cancel".into(),
            danger: false,
            ok: None,
            cancel: None,
            close: None,
            hosted: None,
        }
    }

    /// The dialog as the window's layers draw it, at `layer`, on the behaviour layer's alert dialog host: the host
    /// tracks `focus`, which the layers gave the focus as it opened, and keeps Tab and Shift-Tab inside; either answer
    /// runs what the app gave, then `close`, which takes it away.
    pub(crate) fn hosted(
        mut self,
        focus: FocusHandle,
        close: super::Close,
        layer: super::Layer,
    ) -> Self {
        let then = self.close.take();
        self.close = Some(Box::new(move |event, window, cx| {
            if let Some(then) = &then {
                then(event, window, cx);
            }
            close(window, cx);
        }));
        self.hosted = Some((focus, layer));
        self
    }

    /// The glyph beside the title.
    #[must_use]
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// The question itself, in the display font. It names the dialog for assistive technology too.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// A line under the title that says what going ahead does, when it needs saying.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The word on the button that goes ahead, such as "Remove": "OK" unless told.
    #[must_use]
    pub fn ok_text(mut self, text: impl Into<SharedString>) -> Self {
        self.ok_text = text.into();
        self
    }

    /// The word on the button that cancels: "Cancel" unless told, as in GPUI Kit.
    #[must_use]
    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.cancel_text = text.into();
        self
    }

    /// How the go-ahead button is drawn. [`ButtonVariant::Danger`] asks before something that destroys: the button is
    /// filled red as a danger button is, and the glyph's box takes the error fill instead of the accent. Any other is
    /// drawn as the line language draws a dialog's go-ahead, filled with the accent.
    #[must_use]
    pub fn ok_variant(mut self, variant: ButtonVariant) -> Self {
        self.danger = variant == ButtonVariant::Danger;
        self
    }

    /// Run `ok` for the affirmative answer: the go-ahead button, or Return. [`Self::on_close`] runs after it.
    #[must_use]
    pub fn on_ok(mut self, ok: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.ok = Some(Box::new(ok));
        self
    }

    /// Run `cancel` for the other answer: Cancel, or Escape. [`Self::on_close`] runs after it.
    #[must_use]
    pub fn on_cancel(
        mut self,
        cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel = Some(Box::new(cancel));
        self
    }

    /// Run `close` when the dialog is answered: after [`Self::on_ok`] or [`Self::on_cancel`], as GPUI Kit's
    /// `on_close` is, and alone for an answer the app leaves out, as Kit closes its dialog then. The app takes the
    /// dialog away here, with whatever it draws behind it. A dialog given one answer needs it: without it, a debug
    /// build stops, since nothing would close the dialog on the other.
    #[must_use]
    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Box::new(close));
        self
    }
}

impl Default for AlertDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// The dialog's two answers and its close, run by its buttons and its keys.
#[derive(Clone)]
struct Answers {
    ok: Option<Rc<Callback<ClickEvent>>>,
    cancel: Option<Rc<Callback<ClickEvent>>>,
    close: Option<Rc<Callback<ClickEvent>>>,
}

impl Answers {
    /// The answer the app gave, if it gave this one, then the close, as GPUI Kit's dialog runs them.
    fn answer(&self, yes: bool, event: &ClickEvent, window: &mut Window, cx: &mut App) {
        let answer = if yes { &self.ok } else { &self.cancel };
        if let Some(answer) = answer {
            answer(event, window, cx);
        }
        if let Some(close) = &self.close {
            close(event, window, cx);
        }
    }
}

const WIDTH: f32 = 400.;
/// The corner the dialog has cut.
const CUT: f32 = 18.;
/// The draft's 1px border, which the plate draws without taking room, so the box keeps this much for it.
const BORDER: f32 = 1.;
/// The draft's `rgb(0 0 0 / .35)` shadow's drop and spread.
const SHADOW_DROP: f32 = 24.;
const SHADOW_BLUR: f32 = 48.;

const BODY_PADDING: f32 = 20.;
const BODY_GAP: f32 = 16.;
const ICON_BOX: f32 = 48.;
const ICON: f32 = 24.;
/// The draft's `pt-0.5` under the icon box's top.
const TEXT_TOP: f32 = 2.;
const TITLE_SIZE: f32 = 20.;
const TITLE_LINE_HEIGHT: f32 = 25.;
const DETAIL_TOP: f32 = 6.;
const DETAIL_SIZE: f32 = 14.;
const DETAIL_LINE_HEIGHT: f32 = 21.;

const FOOTER_PADDING: f32 = 12.;
const FOOTER_GAP: f32 = 8.;

/// The draft's `.cmd`: 36px high, 16px at the sides and a 1px border, 14px text, an icon of 16px.
const COMMAND_HEIGHT: f32 = 36.;
const COMMAND_PADDING: f32 = 16.;
const COMMAND_BORDER: f32 = 1.;
const COMMAND_GAP: f32 = 8.;
const COMMAND_TEXT: f32 = 14.;
const COMMAND_ICON: f32 = 16.;
/// The go-ahead button sits in the dialog's cut corner, so it takes the draft's `cut-br-9`.
const COMMAND_CUT: f32 = 9.;

impl RenderOnce for AlertDialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        debug_assert!(
            self.icon.is_some() && !self.title.is_empty(),
            "an ask dialog is drawn with its icon and its title"
        );
        debug_assert!(
            self.ok.is_some() == self.cancel.is_some() || self.close.is_some(),
            "an ask dialog given one answer is closed by its on_close"
        );
        let icon = self.icon.unwrap_or_else(|| IconName::Info.path().into());
        let (title, detail, yes) = (self.title, self.description, self.ok_text);
        let answer =
            (self.ok.is_some() || self.cancel.is_some() || self.close.is_some()).then(|| Answers {
                ok: self.ok.map(Rc::new),
                cancel: self.cancel.map(Rc::new),
                close: self.close.map(Rc::new),
            });
        let dialog = div()
            .id("ask")
            .debug_selector(|| "ask".to_owned())
            .relative()
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .p(px(BORDER))
            .text_color(theme.ink())
            // The box shadow is a rectangle, so it ignores the cut corner that the draft's shadow follows.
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
            .child(body(
                icon.clone(),
                title.clone(),
                detail,
                self.danger,
                &theme,
            ))
            .child(footer(
                icon,
                (yes, self.cancel_text),
                self.danger,
                &theme,
                answer.clone(),
            ));
        match self.hosted {
            // Over the window, the behaviour layer's alert dialog host holds it: it lays it on the scrim, keeps Tab and
            // Shift-Tab going round its buttons (the window's root keeps the focus inside the trap), sets
            // [`keys::DIALOG`] and names it, modal to assistive technology while it is the topmost one. A press on the
            // scrim does not answer it, as GPUI Kit's does not.
            Some((focus, (index, topmost))) => {
                let cancel = answer.clone();
                gpui_base::AlertDialog::new(cx)
                    .layer(index, topmost)
                    .focus_handle(focus)
                    .accessibility_label(title)
                    .on_ok(move |event, window, cx| {
                        if let Some(answer) = &answer {
                            answer.answer(true, event, window, cx);
                        }
                        false
                    })
                    .on_cancel(move |event, window, cx| {
                        if let Some(cancel) = &cancel {
                            cancel.answer(false, event, window, cx);
                        }
                        false
                    })
                    .backdrop(super::veil(None, cx))
                    .popup(dialog)
                    .p(px(super::MARGIN))
                    .into_any_element()
            }
            // Drawn where the app puts it, it takes the same keys itself.
            None => dialog
                .key_context(keys::DIALOG)
                .when_some(answer, |dialog, answer| {
                    let cancel = answer.clone();
                    dialog
                        .on_action(move |_: &keys::Confirm, window, cx| {
                            answer.answer(true, &ClickEvent::default(), window, cx);
                        })
                        .on_action(move |_: &keys::Cancel, window, cx| {
                            cancel.answer(false, &ClickEvent::default(), window, cx);
                        })
                })
                .role(Role::Dialog)
                .aria_label(title)
                .into_any_element(),
        }
    }
}

fn body(
    icon: SharedString,
    title: SharedString,
    detail: Option<SharedString>,
    danger: bool,
    theme: &Theme,
) -> impl IntoElement {
    // The glyph's box takes the go-ahead's fill, so a question before something that destroys is red in both.
    let (fill, glyph) = if danger {
        (theme.danger(Danger::Fill), theme.onplate())
    } else {
        (theme.accent(), theme.onaccent())
    };
    div()
        .flex()
        .items_start()
        .gap(px(BODY_GAP))
        .p(px(BODY_PADDING))
        .child(
            div()
                .debug_selector(|| "ask-icon".to_owned())
                .size(px(ICON_BOX))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .bg(fill)
                .child(
                    svg()
                        .path(icon)
                        .size(px(ICON))
                        .flex_none()
                        .text_color(glyph),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pt(px(TEXT_TOP))
                .child(heading(title))
                .when_some(detail, |words, detail| words.child(sentence(detail, theme))),
        )
}

fn heading(title: SharedString) -> impl IntoElement {
    div()
        .id("ask-title")
        .role(Role::Heading)
        .aria_level(2)
        .aria_label(title.clone())
        .debug_selector(|| "ask-title".to_owned())
        .font_family(DISPLAY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(TITLE_SIZE))
        .line_height(px(TITLE_LINE_HEIGHT))
        .child(title)
}

/// The detail under the title, read as the static text it is, as the draft's paragraph is.
fn sentence(detail: SharedString, theme: &Theme) -> impl IntoElement {
    let text = div()
        .debug_selector(|| "ask-detail".to_owned())
        .mt(px(DETAIL_TOP))
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(DETAIL_SIZE))
        .line_height(px(DETAIL_LINE_HEIGHT))
        .text_color(theme.muted())
        .child(detail.clone());
    static_text("ask-detail", detail, text)
}

/// The two buttons, Cancel and the go-ahead, each with its words: `(yes, no)`.
fn footer(
    icon: SharedString,
    (yes, no): (SharedString, SharedString),
    danger: bool,
    theme: &Theme,
    answer: Option<Answers>,
) -> impl IntoElement {
    let row = div()
        .flex()
        .justify_end()
        .gap(px(FOOTER_GAP))
        .p(px(FOOTER_PADDING))
        .border_t_1()
        .border_color(theme.hair());
    if let Some(confirm) = answer {
        let cancel = confirm.clone();
        return row
            .child(
                Button::new("ask-cancel", no)
                    .ghost()
                    .icon(IconName::Close)
                    .on_click(move |event, window, cx| cancel.answer(false, event, window, cx)),
            )
            .child(
                Button::new("ask-yes", yes)
                    .with_variant(if danger {
                        ButtonVariant::Danger
                    } else {
                        ButtonVariant::Primary
                    })
                    .icon(icon)
                    .on_click(move |event, window, cx| confirm.answer(true, event, window, cx)),
            );
    }
    row.child(command(
        "ask-cancel",
        IconName::Close.path().into(),
        no,
        theme.ink(),
        None,
    ))
    .child(if danger {
        command(
            "ask-yes",
            icon,
            yes,
            theme.onplate(),
            Some(theme.danger(Danger::Fill)),
        )
    } else {
        command("ask-yes", icon, yes, theme.onaccent(), Some(theme.accent()))
    })
}

/// A button of the draft's `.cmd`. With a `fill` it is the primary one: filled and cut at its corner. Without,
/// it is the ghost one: only its text and icon. It does nothing yet: no press, no focus, no hover, and a screen
/// reader is told it is disabled.
fn command(
    id: &'static str,
    icon: SharedString,
    label: SharedString,
    color: Hsla,
    fill: Option<Hsla>,
) -> impl IntoElement {
    disabled(
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .debug_selector(|| id.to_owned())
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(COMMAND_GAP))
            .h(px(COMMAND_HEIGHT))
            // The draft's 1px border is drawn by the plate, which fills its parent's padding box, so the box keeps the
            // 1px as padding and the plate stands on the whole of it.
            .px(px(COMMAND_BORDER + COMMAND_PADDING))
            .whitespace_nowrap()
            .font_family(SANS)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(COMMAND_TEXT))
            .line_height(px(COMMAND_TEXT))
            .text_color(color)
            .when_some(fill, |button, fill| {
                button.child(plate(
                    Cut::bottom_right(COMMAND_CUT),
                    Some(fill),
                    Some(fill),
                ))
            })
            .child(
                svg()
                    .path(icon)
                    .size(px(COMMAND_ICON))
                    .flex_none()
                    .text_color(color),
            )
            .child(label),
    )
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Element as _, Entity, Pixels, Render, TestAppContext,
        VisualTestContext, size,
    };
    use serde_json::Value;

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, ThemeMode};

    /// Draws the dialog every time it is asked to, since a render consumes it.
    struct Probe {
        make: fn() -> AlertDialog,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .flex()
                .items_start()
                .child((self.make)())
        }
    }

    fn drawn(cx: &mut TestAppContext, make: fn() -> AlertDialog) -> VisualTestContext {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe { make });
        let window: VisualTestContext = window.clone();
        window.run_until_parked();
        window
    }

    fn change_the_port() -> AlertDialog {
        without_detail()
            .description("Connected computers drop for a moment and come back on the new port.")
    }

    fn without_detail() -> AlertDialog {
        AlertDialog::new()
            .icon(IconName::Port)
            .title("Change the port?")
            .ok_text("Change")
    }

    /// Makes the dialog of one state.
    type Make = fn() -> AlertDialog;

    /// Each state by its name: with a line of detail under the title, or the title alone.
    const STATES: [(&str, Make); 2] = [
        ("with_detail", change_the_port),
        ("without_detail", without_detail),
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        for (name, make) in STATES {
            let mut window = drawn(cx, make);
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(
                        &mut window,
                        &[
                            "ask",
                            "ask-icon",
                            "ask-title",
                            "ask-detail",
                            "ask-cancel",
                            "ask-yes"
                        ]
                    )
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, make) in STATES {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(560.), px(400.)), |_, cx| cx.new(|_| Probe { make }))
            );
        }
    }

    fn remove_the_sample() -> AlertDialog {
        AlertDialog::new()
            .icon(IconName::Trash)
            .title("Remove the sample?")
            .description("It goes from the list.")
            .ok_text("Remove")
    }

    /// A question before something that destroys, or the same question asked plainly; as a specimen or with its answer.
    struct DangerProbe {
        danger: bool,
        answers: bool,
    }

    impl Render for DangerProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let dialog = remove_the_sample();
            let dialog = if self.danger {
                dialog.ok_variant(ButtonVariant::Danger)
            } else {
                dialog
            };
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .flex()
                .items_start()
                .child(if self.answers {
                    dialog.on_ok(|_, _, _| {}).on_cancel(|_, _, _| {})
                } else {
                    dialog
                })
        }
    }

    const PARTS: [&str; 6] = [
        "ask",
        "ask-icon",
        "ask-title",
        "ask-detail",
        "ask-cancel",
        "ask-yes",
    ];

    /// A danger question is read and laid out as the plain one: only its colours differ.
    #[gpui::test]
    fn a_danger_question_is_read_and_laid_out_as_any_other(cx: &mut TestAppContext) {
        use std::fmt::Write as _;
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let mut snapshot = String::new();
        for (name, answers) in [("disabled", false), ("answering", true)] {
            let mut drawn = |danger| {
                let (_probe, window) = cx.add_window_view(|_, _| DangerProbe { danger, answers });
                let mut window: VisualTestContext = window.clone();
                window.run_until_parked();
                (
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &PARTS),
                )
            };
            let (tree, boxes) = drawn(true);
            assert_eq!((tree.clone(), boxes.clone()), drawn(false), "{name}");
            writeln!(snapshot, "{name}\n{tree}\n{boxes}").expect("writing to a string");
        }
        insta::assert_snapshot!("structure_danger", snapshot);
    }

    /// Where the go-ahead's middle is, from the scene: the dialog stands at 100,100.
    const YES: gpui::Point<Pixels> = gpui::Point {
        x: px(433.),
        y: px(226.),
    };

    /// The danger question drawn disabled, at rest, with the pointer on its go-ahead and with that held down.
    fn danger_frames(look: ThemeMode) -> Vec<(&'static str, String)> {
        [
            ("disabled", false, None),
            ("rest", true, None),
            ("yes hover", true, Some(false)),
            ("yes held", true, Some(true)),
        ]
        .into_iter()
        .map(|(state, answers, press)| {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(560.), px(400.)),
                |_, cx| {
                    cx.new(|_| DangerProbe {
                        danger: true,
                        answers,
                    })
                },
                move |window, cx| {
                    let Some(held) = press else { return };
                    window.dispatch_event(
                        gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                            position: YES,
                            ..Default::default()
                        }),
                        cx,
                    );
                    if held {
                        window.dispatch_event(
                            gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                                position: YES,
                                button: gpui::MouseButton::Left,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                    }
                },
            );
            (state, frame)
        })
        .collect()
    }

    /// The colour of what the scene draws as `what` at `at` (`x,y`), as large as `size` (`wxh`).
    fn colour_at<'a>(frame: &'a str, what: &str, at: &str, size: &str) -> Option<&'a str> {
        frame.lines().find_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            (words.len() >= 4 && words[0] == what && words[2] == at && words[3] == size)
                .then_some(words[1])
        })
    }

    /// The glyph's box and the go-ahead take the danger fill, and the go-ahead steps under the pointer and held down
    /// as a danger button does, in both looks; disabled, the go-ahead keeps the fill.
    #[test]
    fn a_danger_question_is_red_in_its_glyph_and_its_go_ahead() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let hex = |colour| test::hex(colour);
            let frames = danger_frames(look);
            let mut snapshot = String::new();
            for (state, frame) in &frames {
                assert_eq!(
                    colour_at(frame, "quad", "121,121", "48x48"),
                    Some(hex(theme.danger(Danger::Fill)).as_str()),
                    "{name} {state}: the glyph's box"
                );
                assert_eq!(
                    colour_at(frame, "icon", "133,133", "24x24"),
                    Some(hex(theme.onplate()).as_str()),
                    "{name} {state}: the glyph"
                );
                let (yes, expected) = match *state {
                    "disabled" => (colour_at(frame, "path", "378,208", "109x36"), Danger::Fill),
                    "rest" => (colour_at(frame, "quad", "380,208", "107x36"), Danger::Fill),
                    "yes hover" => (colour_at(frame, "quad", "380,208", "107x36"), Danger::Lit),
                    _ => (colour_at(frame, "quad", "380,208", "107x36"), Danger::Held),
                };
                assert_eq!(
                    yes,
                    Some(hex(theme.danger(expected)).as_str()),
                    "{name} {state}: the go-ahead"
                );
                snapshot.push_str(state);
                snapshot.push('\n');
                snapshot.push_str(frame);
            }
            insta::assert_snapshot!(format!("scene_danger_{name}"), snapshot);
        }
    }

    /// A dialog that keeps its answers, with the keys an app has.
    #[derive(Default)]
    struct Answering {
        answers: Vec<bool>,
    }

    impl Render for Answering {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().child(
                change_the_port()
                    .on_ok(cx.listener(|this, _: &ClickEvent, _, _| this.answers.push(true)))
                    .on_cancel(cx.listener(|this, _: &ClickEvent, _, _| this.answers.push(false))),
            )
        }
    }

    /// With the focus inside the dialog, Return runs its default button and Escape its cancel button, whichever button
    /// has the focus; Space presses the focused one. With the focus outside it, neither key answers.
    #[gpui::test]
    fn return_answers_yes_and_escape_cancels_inside_the_dialog(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        let (probe, mut window) = test::open(cx, |_, _| Answering::default());
        let answers = |window: &mut VisualTestContext| {
            probe.read_with(window, |probe, _| probe.answers.clone())
        };
        window.simulate_keystrokes("enter escape");
        assert_eq!(answers(&mut window), Vec::<bool>::new());
        // The first stop is Cancel.
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("enter");
        assert_eq!(answers(&mut window), [true]);
        window.simulate_keystrokes("escape");
        assert_eq!(answers(&mut window), [true, false]);
        // GPUI's keystroke helper simulates only key-down. A press happens on release.
        window.simulate_keystrokes("space");
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: gpui::Keystroke::parse("space").expect("Space is a key name"),
                }),
                cx,
            );
        });
        assert_eq!(answers(&mut window), [true, false, false]);
    }

    /// A question the app asks while it holds it `open`, as GPUI Kit's habit has an app write one: `gives` says which
    /// answers it takes, `(on_ok, on_cancel)`, and its `on_close` takes it away. What ran is kept in order.
    struct Asked {
        open: bool,
        gives: (bool, bool),
        ran: Vec<&'static str>,
    }

    impl Render for Asked {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (ok, cancel) = self.gives;
            let dialog = change_the_port()
                .when(ok, |dialog| {
                    dialog.on_ok(cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("ok")))
                })
                .when(cancel, |dialog| {
                    dialog.on_cancel(
                        cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("cancel")),
                    )
                })
                .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.ran.push("close");
                    this.open = false;
                    cx.notify();
                }));
            div().id("host").when(self.open, |host| host.child(dialog))
        }
    }

    /// The window an [`Asked`] probe stands in, with the keys an app has and the dialog open.
    fn asked(cx: &mut TestAppContext, gives: (bool, bool)) -> (Entity<Asked>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        let (probe, window) = test::open(cx, |_, _| Asked {
            open: true,
            gives,
            ran: Vec::new(),
        });
        window.run_until_parked();
        (probe, window)
    }

    /// The app opens the probe's question again.
    fn reopen(probe: &Entity<Asked>, window: &mut VisualTestContext) {
        probe.update(window, |probe, cx| {
            probe.open = true;
            cx.notify();
        });
        window.run_until_parked();
        assert!(window.debug_bounds("ask").is_some(), "the app opened it");
    }

    fn press(window: &mut VisualTestContext, selector: &'static str) {
        let at = window
            .debug_bounds(selector)
            .expect("the button is drawn")
            .center();
        window.simulate_click(at, gpui::Modifiers::none());
        window.run_until_parked();
    }

    fn ran(probe: &Entity<Asked>, window: &mut VisualTestContext) -> Vec<&'static str> {
        probe.read_with(window, |probe, _| probe.ran.clone())
    }

    /// Given `on_ok` alone, Cancel and Escape run `on_close` alone, as GPUI Kit's default cancel closes its dialog, and
    /// the app takes the dialog away there; the go-ahead runs `on_ok`, then `on_close`. Given `on_cancel` alone, the
    /// go-ahead runs `on_close` alone.
    #[gpui::test]
    fn an_answer_the_app_leaves_out_runs_on_close_alone(cx: &mut TestAppContext) {
        let (probe, mut window) = asked(cx, (true, false));

        // Escape, with the focus on Cancel.
        window.simulate_keystrokes("tab escape");
        window.run_until_parked();
        assert_eq!(ran(&probe, &mut window), ["close"]);
        assert!(window.debug_bounds("ask").is_none(), "the app closed it");

        reopen(&probe, &mut window);
        press(&mut window, "ask-cancel");
        assert_eq!(ran(&probe, &mut window), ["close", "close"]);

        reopen(&probe, &mut window);
        press(&mut window, "ask-yes");
        assert_eq!(ran(&probe, &mut window), ["close", "close", "ok", "close"]);
        assert!(window.debug_bounds("ask").is_none());

        // Given Cancel's answer alone.
        probe.update(&mut window, |probe, _| {
            probe.gives = (false, true);
            probe.ran.clear();
        });
        reopen(&probe, &mut window);
        press(&mut window, "ask-yes");
        assert_eq!(ran(&probe, &mut window), ["close"]);
        reopen(&probe, &mut window);
        window.simulate_keystrokes("tab escape");
        window.run_until_parked();
        assert_eq!(ran(&probe, &mut window), ["close", "cancel", "close"]);
    }

    /// Given both answers, `on_close` runs after each, in GPUI Kit's order: Return runs `on_ok` then `on_close`, and
    /// Cancel runs `on_cancel` then `on_close`.
    #[gpui::test]
    fn on_close_runs_after_either_answer(cx: &mut TestAppContext) {
        let (probe, mut window) = asked(cx, (true, true));

        window.simulate_keystrokes("tab enter");
        window.run_until_parked();
        assert_eq!(ran(&probe, &mut window), ["ok", "close"]);

        reopen(&probe, &mut window);
        press(&mut window, "ask-cancel");
        assert_eq!(ran(&probe, &mut window), ["ok", "close", "cancel", "close"]);
    }

    /// Two questions an app asks in turn in one place, as Burrow asks over its veil: the first given `on_ok` alone, the
    /// second both answers. Each `on_close` moves to what comes next. What ran is kept in order.
    struct InTurn {
        asking: Option<u8>,
        ran: Vec<&'static str>,
    }

    impl Render for InTurn {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let dialog = match self.asking {
                Some(1) => Some(
                    change_the_port()
                        .on_ok(cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("first ok")))
                        .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ran.push("first close");
                            this.asking = Some(2);
                            cx.notify();
                        })),
                ),
                Some(_) => Some(
                    remove_the_sample()
                        .on_ok(cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("second ok")))
                        .on_cancel(cx.listener(|this, _: &ClickEvent, _, _| {
                            this.ran.push("second cancel");
                        }))
                        .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ran.push("second close");
                            this.asking = None;
                            cx.notify();
                        })),
                ),
                None => None,
            };
            div().id("veil").children(dialog)
        }
    }

    /// The dialog keeps nothing of its own: once the first question is closed by Escape, the next one drawn in the same
    /// place is open from its first frame, read by its own title, and answers.
    #[gpui::test]
    fn the_next_question_in_the_same_place_is_drawn_as_asked(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        let (probe, mut window) = test::open(cx, |_, _| InTurn {
            asking: Some(1),
            ran: Vec::new(),
        });
        window.run_until_parked();

        window.simulate_keystrokes("tab escape");
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.ran.clone()),
            ["first close"]
        );
        assert!(
            window.debug_bounds("ask").is_some(),
            "the second question is drawn"
        );
        let nodes = nodes_of(&mut window);
        assert!(named(&nodes, "Dialog", "Remove the sample?").is_some());
        assert!(named(&nodes, "Dialog", "Change the port?").is_none());

        window.simulate_keystrokes("tab escape");
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.ran.clone()),
            ["first close", "second cancel", "second close"]
        );
        assert!(window.debug_bounds("ask").is_none());
    }

    /// A dialog given one answer and no `on_close` could not be closed on the other, so a debug build stops at it.
    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "an ask dialog given one answer is closed by its on_close")]
    fn one_answer_without_on_close_stops_a_debug_build(cx: &mut TestAppContext) {
        drawn(cx, || change_the_port().on_ok(|_, _, _| {}));
    }

    fn the_dialog(window: &mut VisualTestContext) -> Bounds<Pixels> {
        window.debug_bounds("ask").expect("the dialog is drawn")
    }

    /// Where a part stands, from the dialog's top left, as (x, y, width, height).
    fn part_of(window: &mut VisualTestContext, selector: &'static str) -> [f32; 4] {
        let dialog = the_dialog(window);
        let part = window
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        [
            part.origin.x - dialog.origin.x,
            part.origin.y - dialog.origin.y,
            part.size.width,
            part.size.height,
        ]
        .map(f32::from)
    }

    fn assert_near(actual: f32, expected: f32, what: &str) {
        assert!(
            (actual - expected).abs() <= 0.5,
            "{what} is {actual}, the draft has {expected}"
        );
    }

    /// The tree of the window, as GPUI dumps it for a screen reader's first look.
    fn nodes_of(window: &mut VisualTestContext) -> Vec<Value> {
        window.simulate_accessibility_activation();
        window.run_until_parked();
        let dump = window
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("GPUI dumps the tree");
        let tree: Value = serde_json::from_str(&dump).expect("the dump is JSON");
        tree["nodes"]
            .as_object()
            .expect("the dump has nodes")
            .values()
            .cloned()
            .collect()
    }

    fn named<'a>(nodes: &'a [Value], role: &str, label: &str) -> Option<&'a Value> {
        nodes
            .iter()
            .find(|node| node["aria"]["role"] == role && node["aria"]["label"] == label)
    }

    #[gpui::test]
    fn the_dialog_is_the_drafts_width_and_stands_on_its_parts(cx: &mut TestAppContext) {
        let mut window = drawn(cx, without_detail);

        let dialog = the_dialog(&mut window);

        // The test text system gives the title one line: 1 + 20 + 48 + 20 (the icon is taller than the title) + 1 +
        // 12 + 36 + 12 + 1, with the line under the body.
        assert_near(dialog.size.width.into(), 400., "the dialog's width");
        assert_near(dialog.size.height.into(), 151., "the dialog's height");
        let icon = part_of(&mut window, "ask-icon");
        for (actual, expected) in icon.into_iter().zip([21., 21., 48., 48.]) {
            assert_near(actual, expected, "the icon box");
        }
    }

    #[gpui::test]
    fn the_buttons_stand_at_the_right(cx: &mut TestAppContext) {
        let mut window = drawn(cx, without_detail);

        let cancel = part_of(&mut window, "ask-cancel");
        let yes = part_of(&mut window, "ask-yes");

        // Under 1 + 88 of body and the 1px line, 12px of padding; 387 is 400 less the line and the padding.
        assert_near(yes[0] + yes[2], 387., "the yes button's right edge");
        assert_near(yes[1], 102., "the yes button's top");
        assert_near(yes[3], 36., "the yes button's height");
        assert_near(
            cancel[0] + cancel[2] + 8.,
            yes[0],
            "the gap between the buttons",
        );
        assert_near(cancel[1], yes[1], "the cancel button's top");
        assert_near(cancel[3], 36., "the cancel button's height");
    }

    #[gpui::test]
    fn the_buttons_are_drawn_only(cx: &mut TestAppContext) {
        let mut window = drawn(cx, change_the_port);

        let nodes = nodes_of(&mut window);

        for name in ["Cancel", "Change"] {
            let button = named(&nodes, "Button", name)
                .unwrap_or_else(|| panic!("the tree has a button named {name}"));
            assert_eq!(button["aria"]["role"], "Button");
        }
        assert!(named(&nodes, "Dialog", "Change the port?").is_some());
        assert!(named(&nodes, "Heading", "Change the port?").is_some());
    }

    fn in_korean() -> AlertDialog {
        without_detail().ok_text("바꾸기").cancel_text("취소")
    }

    #[gpui::test]
    fn the_buttons_take_the_words_the_app_gives(cx: &mut TestAppContext) {
        let mut window = drawn(cx, in_korean);

        let nodes = nodes_of(&mut window);

        for name in ["취소", "바꾸기"] {
            assert!(
                named(&nodes, "Button", name).is_some(),
                "the tree has a button named {name}"
            );
        }
        assert!(named(&nodes, "Button", "Cancel").is_none());
    }

    /// GPUI's dump leaves out the disabled flag, so it is read from the node each button writes.
    #[test]
    fn both_buttons_tell_assistive_technology_they_are_disabled() {
        for (id, name, fill) in [
            ("ask-cancel", "Cancel", None),
            (
                "ask-yes",
                "Change",
                Some(Theme::new(&Scheme::SASEON, ThemeMode::Light).accent()),
            ),
        ] {
            let mut node = accesskit::Node::new(Role::Button);

            command(
                id,
                IconName::Port.path().into(),
                name.into(),
                Theme::new(&Scheme::SASEON, ThemeMode::Light).ink(),
                fill,
            )
            .into_element()
            .write_a11y_info(&mut node);

            assert_eq!(node.label(), Some(name));
            assert!(node.is_disabled(), "{name} does nothing yet");
        }
    }

    /// The test text system measures every letter at 0.6em, which folds the detail onto three lines. The platform's
    /// own text system and the bundled fonts give the draft's two.
    #[cfg(target_os = "macos")]
    #[test]
    fn with_the_real_fonts_the_port_question_is_the_drafts_size() {
        let mut app = gpui::TestAppContext::build_with_text_system(
            gpui::TestDispatcher::new(0),
            None,
            std::sync::Arc::new(gpui_platform_apple::AppleTextSystem::new()),
        );
        app.update(crate::init);
        app.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = app.add_window_view(|_, _| Probe {
            make: change_the_port,
        });
        window.run_until_parked();

        let dialog = the_dialog(window);
        assert_near(dialog.size.width.into(), 400., "the dialog's width");
        assert_near(dialog.size.height.into(), 178., "the dialog's height");
        let [_, detail_top, _, detail_height] = part_of(window, "ask-detail");
        assert_near(detail_top, 54., "the detail's top");
        assert_near(detail_height, 42., "the detail's height");
        let cancel = part_of(window, "ask-cancel");
        let yes = part_of(window, "ask-yes");
        // GPUI rounds a measured text width to a whole pixel, where the draft keeps its fraction.
        for (actual, expected, what) in [
            (cancel[0], 169.53, "Cancel's x"),
            (cancel[2], 101.94, "Cancel's width"),
            (yes[0], 279.47, "the yes button's x"),
            (yes[2], 107.53, "the yes button's width"),
        ] {
            assert!(
                (actual - expected).abs() <= 1.,
                "{what} is {actual}, the draft has {expected}"
            );
        }
        assert_near(yes[1], 129., "the yes button's top");
    }

    #[gpui::test]
    fn with_no_detail_the_title_stands_alone(cx: &mut TestAppContext) {
        let mut window = drawn(cx, without_detail);

        assert!(window.debug_bounds("ask-title").is_some());
        assert!(window.debug_bounds("ask-detail").is_none());
    }

    #[gpui::test]
    fn a_detail_is_drawn_under_the_title(cx: &mut TestAppContext) {
        let mut window = drawn(cx, change_the_port);

        let title = part_of(&mut window, "ask-title");
        let detail = part_of(&mut window, "ask-detail");

        assert_near(title[0], 85., "the title's x");
        assert_near(title[2], 294., "the title's width");
        assert_near(detail[0], 85., "the detail's x");
        // 25px of title and 6px of space under it.
        assert_near(detail[1], title[1] + 25. + 6., "the detail's top");
    }
}
