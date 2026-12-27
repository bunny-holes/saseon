//! The draft's ask dialog (`design/src/lib/components/AskDialog.svelte`): a question before a risky action.

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, point,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base::StyledExt as _;

use super::{
    Close, Closed, ContentBuilder, DialogButtonProps, DialogContent, DialogEntrance, DialogProps,
    Layer, answers, plain_text, veil,
};
use crate::a11y::{disabled, static_text};
use crate::button::{Button, ButtonVariant, ButtonVariants as _};
use crate::draw::{Chamfer, Cut, cut, plate};
use crate::icon::IconName;
use crate::keys;
use crate::theme::{ActiveTheme as _, DISPLAY, Danger, SANS, Theme};
use crate::window_ext::WindowExt as _;
use crate::{Disableable as _, Sizable as _, component::Size};

/// GPUI Kit's `AlertDialog` in the draft's lines: a question with its answers, a glyph in its box beside a title, a line
/// under it when going ahead needs explaining, then the go-ahead button, with Cancel before it after [`Self::confirm`].
///
/// Built as GPUI Kit's is, from `new(cx)`: [`Self::icon`], [`Self::title`], [`Self::description`], [`Self::ok_text`],
/// [`Self::ok_variant`], [`Self::confirm`] and the rest. An app opens it over the window with
/// [`WindowExt::open_alert_dialog`](crate::WindowExt::open_alert_dialog), or gives it a [`Self::trigger`] that opens it,
/// and draws that one's body from [`Self::content`]. [`Self::on_ok`] and [`Self::on_cancel`] say whether it closes, as
/// they do unless told, and [`Self::on_close`] runs once it has. A press on the scrim never answers it.
///
/// The go-ahead button is its default and Cancel its cancel button: while the focus is inside the dialog, Return runs
/// [`Self::on_ok`] and Escape [`Self::on_cancel`] ([`keys::Confirm`] and [`keys::Cancel`] in [`keys::DIALOG`]), with a
/// keyboard `ClickEvent`, and Space presses the focused button. Drawn where the app puts it instead, it is a specimen:
/// with none of the three callbacks its buttons are disabled, and with any it answers in place, closing nothing.
#[derive(IntoElement)]
pub struct AlertDialog {
    style: StyleRefinement,
    cut: Cut,
    trigger: Option<AnyElement>,
    content: Option<ContentBuilder>,
    footer: Option<AnyElement>,
    icon: Option<Glyph>,
    title: Option<AnyElement>,
    accessible_title: Option<SharedString>,
    description: Option<AnyElement>,
    accessible_description: Option<SharedString>,
    children: Vec<AnyElement>,
    props: DialogProps,
    button_props: DialogButtonProps,
    /// The handle the dialog's host tracks, what takes it away and its layer, when the window's layers hold it.
    hosted: Option<(FocusHandle, Close, Layer)>,
}

/// The glyph beside the title: one of saseon's icons, drawn in the box and on the go-ahead, or any element, drawn in
/// the box alone.
enum Glyph {
    Named(SharedString),
    Drawn(AnyElement),
}

impl AlertDialog {
    /// A dialog that asks nothing yet, with an OK button and no Cancel: give it its title and its words.
    pub fn new(_: &mut App) -> Self {
        Self {
            style: StyleRefinement::default(),
            cut: cut(Chamfer::Plate),
            trigger: None,
            content: None,
            footer: None,
            icon: None,
            title: None,
            accessible_title: None,
            description: None,
            accessible_description: None,
            children: Vec::new(),
            props: DialogProps {
                width: px(WIDTH),
                overlay_closable: false,
                close_button: false,
                ..DialogProps::default()
            },
            button_props: DialogButtonProps::default(),
            hosted: None,
        }
    }

    /// The dialog as the window's layers draw it, at `layer`, on the behaviour layer's alert dialog host: the host
    /// tracks `focus`, which the layers gave the focus as it opened, and keeps Tab and Shift-Tab inside; an answer that
    /// closes it runs `close`, which takes it away.
    pub(crate) fn hosted(mut self, focus: FocusHandle, close: Close, layer: Layer) -> Self {
        self.hosted = Some((focus, close, layer));
        self
    }

    /// Asks with two answers: a Cancel button before the go-ahead.
    #[must_use]
    pub fn confirm(mut self) -> Self {
        self.button_props.show_cancel = Some(true);
        self
    }

    /// Which corners are cut: the bottom right one, 18px, unless told.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// Draw `trigger` in its place instead, which opens the dialog over the window when pressed. Such a dialog draws
    /// its body from [`Self::content`].
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Draw the body from a [`DialogContent`], with `DialogHeader`, `DialogFooter`, `DialogClose`, `DialogAction` and
    /// the rest, in place of the glyph, the title and the buttons.
    #[must_use]
    pub fn content<F>(mut self, builder: F) -> Self
    where
        F: Fn(DialogContent, &mut Window, &mut App) -> DialogContent + 'static,
    {
        self.content = Some(std::rc::Rc::new(builder));
        self
    }

    /// The row at the bottom, usually a `DialogFooter`, in place of OK and Cancel.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// The glyph beside the title. One of saseon's icons ([`IconName`]) is drawn in its box in the go-ahead's fill and
    /// on the go-ahead too; any other element is drawn in the box as it is.
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement + 'static) -> Self {
        let named = (&icon as &dyn std::any::Any)
            .downcast_ref::<IconName>()
            .map(|name| SharedString::from(name.path()));
        self.icon = Some(match named {
            Some(path) => Glyph::Named(path),
            None => Glyph::Drawn(icon.into_any_element()),
        });
        self
    }

    /// The question itself, in the display font. Plain words (`&str`, `String` or `SharedString`) name the dialog for
    /// assistive technology too.
    #[must_use]
    pub fn title(mut self, title: impl IntoElement + 'static) -> Self {
        self.accessible_title = plain_text(&title);
        self.title = Some(title.into_any_element());
        self
    }

    /// A line under the title that says what going ahead does. Plain words describe the dialog to assistive technology
    /// too.
    #[must_use]
    pub fn description(mut self, description: impl IntoElement + 'static) -> Self {
        self.accessible_description = plain_text(&description);
        self.description = Some(description.into_any_element());
        self
    }

    /// The words, looks and callbacks of OK and Cancel in one value: only what `button_props` sets.
    #[must_use]
    pub fn button_props(mut self, button_props: DialogButtonProps) -> Self {
        self.button_props.merge(button_props);
        self
    }

    /// The word on the button that goes ahead, such as "Remove": "OK" unless told.
    #[must_use]
    pub fn ok_text(mut self, text: impl Into<SharedString>) -> Self {
        self.button_props.ok_text = Some(text.into());
        self
    }

    /// How the go-ahead button is drawn: [`ButtonVariant::Primary`] unless told. [`ButtonVariant::Danger`] asks
    /// before something that destroys: the button is filled red as a danger button is, and the glyph's box takes the
    /// error fill instead of the accent.
    #[must_use]
    pub fn ok_variant(mut self, variant: ButtonVariant) -> Self {
        self.button_props.ok_variant = Some(variant);
        self
    }

    /// The word on the button that cancels: "Cancel" unless told.
    #[must_use]
    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.button_props.cancel_text = Some(text.into());
        self
    }

    /// How the Cancel button is drawn: [`ButtonVariant::Ghost`] unless told.
    #[must_use]
    pub fn cancel_variant(mut self, variant: ButtonVariant) -> Self {
        self.button_props.cancel_variant = Some(variant);
        self
    }

    /// How wide the dialog is, 400px unless told. It never passes the window.
    #[must_use]
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.props.width = width.into();
        self
    }

    /// Whether there is a Cancel button: there is not unless told, or [`Self::confirm`].
    #[must_use]
    pub fn show_cancel(mut self, show_cancel: bool) -> Self {
        self.button_props.show_cancel = Some(show_cancel);
        self
    }

    /// A press on the scrim never answers an alert dialog: kept for GPUI Kit's call.
    #[deprecated(
        since = "0.7.0",
        note = "an alert dialog never closes from a press on the scrim"
    )]
    #[must_use]
    pub fn overlay_closable(self, _: bool) -> Self {
        self
    }

    /// Whether a close button is drawn in the corner, which cancels: it is not unless told.
    #[must_use]
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.props.close_button = close_button;
        self
    }

    /// Whether Escape cancels the dialog: it does unless told.
    #[must_use]
    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.props.keyboard = keyboard;
        self
    }

    /// How far below the window's top the dialog stands, in place of the middle.
    #[must_use]
    pub fn margin_top(mut self, margin_top: impl Into<Pixels>) -> Self {
        self.props.margin_top = Some(margin_top.into());
        self
    }

    /// Stands the dialog in the window's middle, whatever its height: where it stands unless [`Self::margin_top`].
    #[must_use]
    pub fn centered(mut self) -> Self {
        self.props.centered = true;
        self.props.margin_top = None;
        self
    }

    /// How the dialog comes onto the window. saseon's is there at once: kept for GPUI Kit's call.
    #[must_use]
    pub fn entrance(mut self, entrance: DialogEntrance) -> Self {
        self.props.entrance = entrance;
        self
    }

    /// What runs once the dialog has closed, after [`Self::on_ok`] or [`Self::on_cancel`].
    #[must_use]
    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button_props.on_close = Some(std::rc::Rc::new(close));
        self
    }

    /// What the go-ahead button, or Return, does: true closes the dialog, as it does unless told.
    #[must_use]
    pub fn on_ok(
        mut self,
        ok: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.button_props = self.button_props.on_ok(ok);
        self
    }

    /// What Cancel, or Escape, does: true closes the dialog, as it does unless told.
    #[must_use]
    pub fn on_cancel(
        mut self,
        cancel: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.button_props = self.button_props.on_cancel(cancel);
        self
    }

    /// The dialog a trigger opens: its content, style, props and callbacks, opened over the window.
    fn render_trigger(self, trigger: AnyElement) -> AnyElement {
        let (content, style, props, button_props) =
            (self.content, self.style, self.props, self.button_props);
        gpui_base::AlertDialogTrigger::new(trigger)
            .on_open(move |window, cx| {
                let (content, style, props, button_props) = (
                    content.clone(),
                    style.clone(),
                    props.clone(),
                    button_props.clone(),
                );
                window.open_alert_dialog(cx, move |mut alert, _, _| {
                    alert.style = style.clone();
                    alert.props = props.clone();
                    alert.button_props = button_props.clone();
                    alert.content.clone_from(&content);
                    alert
                });
            })
            .into_any_element()
    }
}

impl ParentElement for AlertDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for AlertDialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const WIDTH: f32 = 400.;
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

/// Where the close button stands: clear of the cut corner, as a dialog's does.
const CLOSE_TOP: f32 = 14.;
const CLOSE_RIGHT: f32 = 12.;

const FOOTER_PADDING: f32 = 12.;
const FOOTER_GAP: f32 = 8.;

/// The draft's `.cmd`: 36px high, 16px at the sides and a 1px border, 14px text, an icon of 16px.
const COMMAND_HEIGHT: f32 = 36.;
const COMMAND_PADDING: f32 = 16.;
const COMMAND_BORDER: f32 = 1.;
const COMMAND_GAP: f32 = 8.;
const COMMAND_TEXT: f32 = 14.;
const COMMAND_ICON: f32 = 16.;

/// What the go-ahead and Cancel run, `(confirm, cancel)`, when the dialog answers at all.
type Answers = Option<(Closed, Closed)>;

impl RenderOnce for AlertDialog {
    #[expect(clippy::too_many_lines, reason = "one dialog, drawn top to bottom")]
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(trigger) = self.trigger.take() {
            return self.render_trigger(trigger);
        }
        let theme = *cx.theme();
        let props = self.props;
        let buttons = self.button_props;
        let danger = buttons.ok_variant == Some(ButtonVariant::Danger);
        let (host, take_away) = match self.hosted {
            Some((focus, close, layer)) => (Some((focus, layer)), Some(close)),
            None => (None, None),
        };
        let live = host.is_some()
            || buttons.on_ok.is_some()
            || buttons.on_cancel.is_some()
            || buttons.on_close.is_some();
        let answer: Answers = live.then(|| answers(&buttons, take_away));
        let named = match &self.icon {
            Some(Glyph::Named(path)) => Some(path.clone()),
            _ => None,
        };
        let content = self.content.map(|build| {
            div()
                .p(px(BODY_PADDING))
                .child(build(DialogContent::new(), window, cx))
        });
        let words = content.is_none().then(|| {
            body(
                self.icon,
                self.title,
                self.accessible_title.clone(),
                self.description,
                self.accessible_description.clone(),
                self.children,
                danger,
                &theme,
            )
        });
        let footer = match self.footer {
            Some(footer) => Some(rule(&theme).child(footer)),
            None if words.is_some() => {
                Some(commands(named, &buttons, danger, &theme, answer.clone()))
            }
            None => None,
        };
        let dialog = div()
            .id("ask")
            .debug_selector(|| "ask".to_owned())
            .relative()
            .w(props.width)
            .max_w_full()
            .when_some(props.max_width, gpui::Styled::max_w)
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
            .child(plate(self.cut, Some(theme.panel()), Some(theme.ink())))
            .refine_style(&self.style)
            .children(words)
            .children(content)
            .children(footer)
            .when(props.close_button, |dialog| {
                let cancel = answer.as_ref().map(|(_, cancel)| cancel.clone());
                dialog.child(
                    div()
                        .absolute()
                        .top(px(CLOSE_TOP))
                        .right(px(CLOSE_RIGHT))
                        .child(
                            Button::icon_only("ask-close", IconName::Close, "Close")
                                .ghost()
                                .with_size(Size::Small)
                                .disabled(cancel.is_none())
                                .when_some(cancel, |button, cancel| {
                                    button.on_click(move |event, window, cx| {
                                        cancel(event, window, cx);
                                    })
                                }),
                        ),
                )
            });
        match host {
            // Over the window, the behaviour layer's alert dialog host holds it: it lays it on the scrim, keeps Tab and
            // Shift-Tab going round its buttons (the window's root keeps the focus inside the trap), sets
            // [`keys::DIALOG`] and names it, modal to assistive technology while it is the topmost one. A press on the
            // scrim does not answer it, as GPUI Kit's does not.
            Some((focus, (index, topmost))) => {
                let (confirm, cancel) = answer.expect("a dialog the window's layers hold answers");
                gpui_base::AlertDialog::new(cx)
                    .layer(index, topmost)
                    .focus_handle(focus)
                    .when_some(
                        self.accessible_title,
                        gpui_base::AlertDialog::accessibility_label,
                    )
                    .when_some(
                        self.accessible_description,
                        gpui_base::AlertDialog::accessibility_description,
                    )
                    .close_on_escape(props.keyboard)
                    .on_ok(move |event, window, cx| {
                        confirm(event, window, cx);
                        false
                    })
                    .on_cancel(move |event, window, cx| {
                        cancel(event, window, cx);
                        false
                    })
                    .backdrop(veil(None, props.overlay, cx))
                    .popup(dialog)
                    .p(px(super::MARGIN))
                    .when_some(props.margin_top, gpui::Styled::pt)
                    .into_any_element()
            }
            // Drawn where the app puts it, it takes the same keys itself.
            None => dialog
                .key_context(keys::DIALOG)
                .when_some(answer, |dialog, (confirm, cancel)| {
                    dialog
                        .on_action(move |_: &keys::Confirm, window, cx| {
                            confirm(&ClickEvent::default(), window, cx);
                        })
                        .when(props.keyboard, |dialog| {
                            dialog.on_action(move |_: &keys::Cancel, window, cx| {
                                cancel(&ClickEvent::default(), window, cx);
                            })
                        })
                })
                .role(Role::Dialog)
                .when_some(self.accessible_title, |dialog, name| {
                    dialog.aria_label(name)
                })
                .into_any_element(),
        }
    }
}

/// The glyph in its box beside the title and the line under it, then what the app added below.
#[expect(
    clippy::too_many_arguments,
    reason = "each part of the question, as GPUI Kit's builders give it"
)]
fn body(
    icon: Option<Glyph>,
    title: Option<AnyElement>,
    name: Option<SharedString>,
    detail: Option<AnyElement>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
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
        .when_some(icon, |row, icon| {
            row.child(
                div()
                    .debug_selector(|| "ask-icon".to_owned())
                    .size(px(ICON_BOX))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(fill)
                    .text_color(glyph)
                    .child(match icon {
                        Glyph::Named(path) => svg()
                            .path(path)
                            .size(px(ICON))
                            .flex_none()
                            .text_color(glyph)
                            .into_any_element(),
                        Glyph::Drawn(element) => element,
                    }),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pt(px(TEXT_TOP))
                .when_some(title, |words, title| words.child(heading(title, name)))
                .when_some(detail, |words, detail| {
                    words.child(sentence(detail, description, theme))
                })
                .children(children),
        )
}

fn heading(title: AnyElement, name: Option<SharedString>) -> impl IntoElement {
    div()
        .id("ask-title")
        .role(Role::Heading)
        .aria_level(2)
        .when_some(name, gpui::StatefulInteractiveElement::aria_label)
        .debug_selector(|| "ask-title".to_owned())
        .font_family(DISPLAY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(TITLE_SIZE))
        .line_height(px(TITLE_LINE_HEIGHT))
        .child(title)
}

/// The detail under the title, read as the static text it is, as the draft's paragraph is, when it is plain words.
fn sentence(detail: AnyElement, words: Option<SharedString>, theme: &Theme) -> AnyElement {
    let text = div()
        .debug_selector(|| "ask-detail".to_owned())
        .mt(px(DETAIL_TOP))
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(DETAIL_SIZE))
        .line_height(px(DETAIL_LINE_HEIGHT))
        .text_color(theme.muted())
        .child(detail);
    match words {
        Some(words) => static_text("ask-detail", words, text).into_any_element(),
        None => text.into_any_element(),
    }
}

/// The row at the bottom, under its rule.
fn rule(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .justify_end()
        .gap(px(FOOTER_GAP))
        .p(px(FOOTER_PADDING))
        .border_t_1()
        .border_color(theme.hair())
}

/// The go-ahead, with Cancel before it when asked for, each with its words; disabled without an answer.
fn commands(
    icon: Option<SharedString>,
    buttons: &DialogButtonProps,
    danger: bool,
    theme: &Theme,
    answer: Answers,
) -> gpui::Div {
    let yes = buttons.ok_text.clone().unwrap_or_else(|| "OK".into());
    let no = buttons
        .cancel_text
        .clone()
        .unwrap_or_else(|| "Cancel".into());
    let show_cancel = buttons.show_cancel.unwrap_or(false);
    let row = rule(theme);
    if let Some((confirm, cancel)) = answer {
        return row
            .when(show_cancel, |row| {
                row.child(
                    Button::new("ask-cancel")
                        .label(no)
                        .with_variant(buttons.cancel_variant.unwrap_or(ButtonVariant::Ghost))
                        .icon(IconName::Close)
                        .on_click(move |event, window, cx| cancel(event, window, cx)),
                )
            })
            .child(
                Button::new("ask-yes")
                    .label(yes)
                    .with_variant(buttons.ok_variant.unwrap_or(ButtonVariant::Primary))
                    .when_some(icon, Button::icon)
                    .on_click(move |event, window, cx| confirm(event, window, cx)),
            );
    }
    row.when(show_cancel, |row| {
        row.child(command(
            "ask-cancel",
            Some(IconName::Close.path().into()),
            no,
            theme.ink(),
            None,
        ))
    })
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
    icon: Option<SharedString>,
    label: SharedString,
    color: Hsla,
    fill: Option<Hsla>,
) -> impl IntoElement {
    disabled(
        div()
            .id(ElementId::from(id))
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
                button.child(plate(cut(Chamfer::Key), Some(fill), Some(fill)))
            })
            .when_some(icon, |button, icon| {
                button.child(
                    svg()
                        .path(icon)
                        .size(px(COMMAND_ICON))
                        .flex_none()
                        .text_color(color),
                )
            })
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
    use crate::dialog::closing;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, ThemeMode};

    /// Draws the dialog every time it is asked to, since a render consumes it.
    struct Probe {
        make: fn(&mut App) -> AlertDialog,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .flex()
                .items_start()
                .child((self.make)(cx))
        }
    }

    fn drawn(cx: &mut TestAppContext, make: fn(&mut App) -> AlertDialog) -> VisualTestContext {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe { make });
        let window: VisualTestContext = window.clone();
        window.run_until_parked();
        window
    }

    fn change_the_port(cx: &mut App) -> AlertDialog {
        without_detail(cx)
            .description("Connected computers drop for a moment and come back on the new port.")
    }

    fn without_detail(cx: &mut App) -> AlertDialog {
        AlertDialog::new(cx)
            .confirm()
            .icon(IconName::Port)
            .title("Change the port?")
            .ok_text("Change")
    }

    /// Makes the dialog of one state.
    type Make = fn(&mut App) -> AlertDialog;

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

    fn remove_the_sample(cx: &mut App) -> AlertDialog {
        AlertDialog::new(cx)
            .confirm()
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
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let dialog = remove_the_sample(cx);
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
                    dialog.on_ok(|_, _, _| true).on_cancel(|_, _, _| true)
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

    /// The colour of what the scene draws as `what` at `at` (`x,y`), as large as `size` (`wxh`): the last, which lies
    /// over the others, and no plate's line.
    fn colour_at<'a>(frame: &'a str, what: &str, at: &str, size: &str) -> Option<&'a str> {
        frame.lines().rev().find_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            (words.len() >= 4
                && words[0] == what
                && words[2] == at
                && words[3] == size
                && words.get(4) != Some(&"edges"))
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
                    "rest" => (colour_at(frame, "path", "380,208", "107x36"), Danger::Fill),
                    "yes hover" => (colour_at(frame, "path", "380,208", "107x36"), Danger::Lit),
                    _ => (colour_at(frame, "path", "380,208", "107x36"), Danger::Held),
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
                change_the_port(cx)
                    .on_ok(closing(cx.listener(|this, _: &ClickEvent, _, _| {
                        this.answers.push(true);
                    })))
                    .on_cancel(closing(
                        cx.listener(|this, _: &ClickEvent, _, _| this.answers.push(false)),
                    )),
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
            let dialog = change_the_port(cx)
                .when(ok, |dialog| {
                    dialog.on_ok(closing(
                        cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("ok")),
                    ))
                })
                .when(cancel, |dialog| {
                    dialog.on_cancel(closing(
                        cx.listener(|this, _: &ClickEvent, _, _| this.ran.push("cancel")),
                    ))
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
                    change_the_port(cx)
                        .on_ok(closing(cx.listener(|this, _: &ClickEvent, _, _| {
                            this.ran.push("first ok");
                        })))
                        .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ran.push("first close");
                            this.asking = Some(2);
                            cx.notify();
                        })),
                ),
                Some(_) => Some(
                    remove_the_sample(cx)
                        .on_ok(closing(cx.listener(|this, _: &ClickEvent, _, _| {
                            this.ran.push("second ok");
                        })))
                        .on_cancel(closing(cx.listener(|this, _: &ClickEvent, _, _| {
                            this.ran.push("second cancel");
                        })))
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

    fn in_korean(cx: &mut App) -> AlertDialog {
        without_detail(cx).ok_text("바꾸기").cancel_text("취소")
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
                Some(IconName::Port.path().into()),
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
