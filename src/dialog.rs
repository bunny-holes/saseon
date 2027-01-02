//! A dialog over the window: a frame with any body and commands, and the scrim behind it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement as _,
    IntoElement, KeyBinding, MouseButton, NoAction, ParentElement, Pixels, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_base::StyledExt as _;

use crate::a11y::static_text;
use crate::button::{Button, ButtonVariant, ButtonVariants as _};
use crate::draw::{Border, Chamfer, Cut, Lift, Outline};
use crate::icon::IconName;
#[cfg(doc)]
use crate::keys;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Theme, Tone, floats, making_floating};
use crate::window_ext::WindowExt as _;
use crate::{Sizable as _, component::Size};

mod alert_dialog;
mod parts;

/// What Return and Escape send inside a dialog, where GPUI Kit's `dialog` puts them.
pub use crate::keys::{Cancel, Confirm};
pub use alert_dialog::AlertDialog;
pub use parts::{
    DialogAction, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogFooterButton,
    DialogHeader, DialogTitle,
};
pub use saseon_kit::window_layers::DialogId;

/// What the window's layers run to take a dialog they hold away.
pub(crate) type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// Where the window's layers hold a dialog: its index among the open dialogs, and whether it is the topmost one, which
/// alone is modal and closed by a press on the scrim.
pub(crate) type Layer = (usize, bool);

/// What decides whether the dialog closes: true closes it.
type Decision = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool>;
/// What runs once the dialog has closed.
type Closed = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// What draws the dialog's content.
type ContentBuilder = Rc<dyn Fn(DialogContent, &mut Window, &mut App) -> DialogContent>;

/// The frame's 1px border, which the plate draws without taking room, so the box keeps this much for it.
const BORDER: f32 = 1.;
/// How far the scrim keeps the frame from the window's edges.
pub(crate) const MARGIN: f32 = 16.;

/// An alert that opens on Cancel, and the row where Return presses the focused button.
const CANCEL_FIRST: &str = "SaseonCancelFirst";
const CANCEL_FIRST_BUTTONS: &str = "SaseonCancelFirstButtons";
const DIALOG_ACTION: &str = "SaseonDialogAction";

/// A plain Return that no control took. Keep it distinct from an explicit Confirm and from Escape,
/// which may be disabled independently.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = saseon, no_register)]
struct CancelOnReturn;

pub(crate) fn init(cx: &mut App) {
    let action = format!("{CANCEL_FIRST} > {DIALOG_ACTION}");
    cx.bind_keys([
        KeyBinding::new("enter", CancelOnReturn, Some(CANCEL_FIRST)),
        KeyBinding::new("enter", NoAction, Some(CANCEL_FIRST_BUTTONS)),
        KeyBinding::new("enter", Confirm { secondary: false }, Some(&action)),
        KeyBinding::new("space", Confirm { secondary: false }, Some(&action)),
    ]);
}

/// Turning off the host's Escape binding leaves the app's global binding to
/// Cancel. Mask the key for this layer only. An explicit Cancel still works.
fn host_keys(host: impl IntoElement, keyboard: bool) -> AnyElement {
    if keyboard {
        host.into_any_element()
    } else {
        div()
            .absolute()
            .key_context(crate::keys::KEEP_ON_ESCAPE)
            .child(host)
            .into_any_element()
    }
}

/// GPUI Kit's `DialogEntrance`: how a dialog comes onto the window. saseon's dialog is there at once, as with reduced
/// motion: the entrance is kept for GPUI Kit's call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[non_exhaustive]
pub enum DialogEntrance {
    /// Slides down from the window's top as it fades in.
    #[default]
    SlideDown,
    /// Fades in where it stands.
    Fade,
    /// Fades in as it settles from just above.
    FadeSlide,
    /// Appears at once.
    None,
}

/// GPUI Kit's `DialogButtonProps`: the words, look and callbacks of a dialog's OK and Cancel. A [`Dialog`] takes only
/// their callbacks, which Return and Escape run; an [`AlertDialog`] draws its buttons from them too.
#[derive(Clone, Default)]
pub struct DialogButtonProps {
    pub(crate) ok_text: Option<SharedString>,
    pub(crate) ok_variant: Option<ButtonVariant>,
    pub(crate) cancel_text: Option<SharedString>,
    pub(crate) cancel_variant: Option<ButtonVariant>,
    pub(crate) show_cancel: Option<bool>,
    pub(crate) on_ok: Option<Decision>,
    pub(crate) on_cancel: Option<Decision>,
    pub(crate) on_close: Option<Closed>,
}

impl DialogButtonProps {
    /// The OK button's words: "OK" unless told.
    #[must_use]
    pub fn ok_text(mut self, ok_text: impl Into<SharedString>) -> Self {
        self.ok_text = Some(ok_text.into());
        self
    }

    /// The OK button's look: the plate unless told.
    #[must_use]
    pub fn ok_variant(mut self, ok_variant: ButtonVariant) -> Self {
        self.ok_variant = Some(ok_variant);
        self
    }

    /// The Cancel button's words: "Cancel" unless told.
    #[must_use]
    pub fn cancel_text(mut self, cancel_text: impl Into<SharedString>) -> Self {
        self.cancel_text = Some(cancel_text.into());
        self
    }

    /// The Cancel button's look: outlined unless told.
    #[must_use]
    pub fn cancel_variant(mut self, cancel_variant: ButtonVariant) -> Self {
        self.cancel_variant = Some(cancel_variant);
        self
    }

    /// Whether there is a Cancel button.
    #[must_use]
    pub fn show_cancel(mut self, show_cancel: bool) -> Self {
        self.show_cancel = Some(show_cancel);
        self
    }

    /// What OK, or Return, does: true closes the dialog.
    #[must_use]
    pub fn on_ok(
        mut self,
        on_ok: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_ok = Some(Rc::new(on_ok));
        self
    }

    /// What Cancel, Escape or the close button does: true closes the dialog.
    #[must_use]
    pub fn on_cancel(
        mut self,
        on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(on_cancel));
        self
    }

    /// Takes what `other` sets, keeping the rest.
    pub(crate) fn merge(&mut self, other: Self) {
        self.ok_text = other.ok_text.or(self.ok_text.take());
        self.ok_variant = other.ok_variant.or(self.ok_variant);
        self.cancel_text = other.cancel_text.or(self.cancel_text.take());
        self.cancel_variant = other.cancel_variant.or(self.cancel_variant);
        self.show_cancel = other.show_cancel.or(self.show_cancel);
        self.on_ok = other.on_ok.or(self.on_ok.take());
        self.on_cancel = other.on_cancel.or(self.on_cancel.take());
        self.on_close = other.on_close.or(self.on_close.take());
    }

    fn ok(&self) -> Decision {
        self.on_ok
            .clone()
            .unwrap_or_else(|| Rc::new(|_, _, _| true))
    }

    fn cancel(&self) -> Decision {
        self.on_cancel
            .clone()
            .unwrap_or_else(|| Rc::new(|_, _, _| true))
    }

    fn closed(&self) -> Closed {
        self.on_close
            .clone()
            .unwrap_or_else(|| Rc::new(|_, _, _| {}))
    }
}

/// How a [`Dialog`] stands on the window, as GPUI Kit's builders set it.
#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one switch for each of GPUI Kit's builders"
)]
pub(crate) struct DialogProps {
    width: Pixels,
    max_width: Option<Pixels>,
    margin_top: Option<Pixels>,
    centered: bool,
    overlay: bool,
    overlay_closable: bool,
    keyboard: bool,
    close_button: bool,
    entrance: DialogEntrance,
}

impl Default for DialogProps {
    fn default() -> Self {
        Self {
            width: px(420.),
            max_width: None,
            margin_top: None,
            centered: false,
            overlay: true,
            overlay_closable: true,
            keyboard: true,
            close_button: true,
            entrance: DialogEntrance::default(),
        }
    }
}

/// The words of a plain-text element, for the dialog's accessible name; none for an element drawn otherwise.
pub(crate) fn plain_text(value: &dyn std::any::Any) -> Option<SharedString> {
    if let Some(text) = value.downcast_ref::<&'static str>() {
        Some(SharedString::new_static(text))
    } else if let Some(text) = value.downcast_ref::<String>() {
        Some(text.clone().into())
    } else {
        value.downcast_ref::<SharedString>().cloned()
    }
}

/// GPUI Kit's `Dialog` in saseon's lines: the scrim (the veil) over everything behind, and on it a frame cut at its
/// bottom right corner with a title, an optional line under it, a close button, a body that scrolls, and a footer.
///
/// It stands on the behaviour layer's dialog host, which holds its behaviour while saseon draws it: it is modal to
/// assistive technology, and to the keyboard. The host is a focus trap and sets [`keys::DIALOG`], so it takes the keys an
/// `AppKit` dialog does: Tab and Shift-Tab go round the dialog's own controls, Escape ([`keys::Cancel`]) runs
/// [`Self::on_cancel`] and Return ([`keys::Confirm`]) runs [`Self::on_ok`] wherever the focus is inside it, an
/// [`crate::input::Input`] included; each closes the dialog when it returns true, as it does unless told. Space presses
/// the focused button. The close button and a press on the scrim cancel it as well. It takes the focus when it opens,
/// onto the host or onto [`Self::focus_on_open`].
///
/// An app opens it over the window with [`WindowExt::open_dialog`](crate::WindowExt::open_dialog), or gives it a
/// [`Self::trigger`] that opens it, as GPUI Kit's: the window's layers hold it, close it and give the focus back to
/// what had it. Drawn in a view instead, as a specimen, it still lies over the whole window, drawn after the view, and the
/// app closes it, gives the focus back and hides what is behind from assistive technology with
/// [`hidden_when`](crate::a11y::hidden_when). Add the body with `.child` or [`Self::content`].
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    style: StyleRefinement,
    /// Its own cut, in place of the corners of the style.
    cut: Option<Cut>,
    trigger: Option<AnyElement>,
    title: Option<AnyElement>,
    accessible_title: Option<SharedString>,
    pub(crate) accessible_description: Option<SharedString>,
    note: Option<SharedString>,
    detail: Option<SharedString>,
    footer: Option<AnyElement>,
    content: Option<ContentBuilder>,
    props: DialogProps,
    pub(crate) button_props: DialogButtonProps,
    focus: Option<FocusHandle>,
    scroll: Option<ScrollHandle>,
    body: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    /// The window's layers hold it: the handle its host tracks, whether this is its first frame, what takes it away,
    /// and its layer.
    hosted: Option<(FocusHandle, bool, Close, Layer)>,
}

impl Dialog {
    /// A dialog with nothing in it yet.
    pub fn new(_: &mut App) -> Self {
        Self {
            id: "dialog".into(),
            style: StyleRefinement::default(),
            cut: None,
            trigger: None,
            title: None,
            accessible_title: None,
            accessible_description: None,
            note: None,
            detail: None,
            footer: None,
            content: None,
            props: DialogProps::default(),
            button_props: DialogButtonProps::default(),
            focus: None,
            scroll: None,
            body: Vec::new(),
            actions: Vec::new(),
            hosted: None,
        }
    }

    /// A stable id, for a view that draws more than one: "dialog" unless told.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Which corners are cut: the top right one, by [`Chamfer::Plate`], unless told.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// Draw `trigger` in its place instead, which opens the dialog over the window when pressed. Such a dialog draws
    /// its body from [`Self::content`].
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Draw the body from a [`DialogContent`], with [`DialogHeader`], [`DialogFooter`] and the rest.
    #[must_use]
    pub fn content<F>(mut self, builder: F) -> Self
    where
        F: Fn(DialogContent, &mut Window, &mut App) -> DialogContent + 'static,
    {
        self.content = Some(Rc::new(builder));
        self
    }

    /// The title. Plain words (`&str`, `String` or `SharedString`) name the dialog for assistive technology too.
    #[must_use]
    pub fn title(mut self, title: impl IntoElement + 'static) -> Self {
        self.accessible_title = plain_text(&title);
        self.title = Some(title.into_any_element());
        self
    }

    /// The row at the bottom, usually a [`DialogFooter`] of commands, in place of [`Self::action`]'s.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// The callbacks of OK and Cancel, and the words an [`AlertDialog`] draws: only what `button_props` sets.
    #[must_use]
    pub fn button_props(mut self, button_props: DialogButtonProps) -> Self {
        self.button_props.merge(button_props);
        self
    }

    /// What runs once the dialog has closed, after [`Self::on_ok`] or [`Self::on_cancel`].
    #[must_use]
    pub fn on_close(
        mut self,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button_props.on_close = Some(Rc::new(on_close));
        self
    }

    /// What Return does: true closes the dialog, as it does unless told.
    #[must_use]
    pub fn on_ok(
        mut self,
        on_ok: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.button_props = self.button_props.on_ok(on_ok);
        self
    }

    /// What Escape, the close button and a press on the scrim do: true closes the dialog, as it does unless told.
    #[must_use]
    pub fn on_cancel(
        mut self,
        on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.button_props = self.button_props.on_cancel(on_cancel);
        self
    }

    /// Whether the close button is drawn in the corner: it is unless told.
    #[must_use]
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.props.close_button = close_button;
        self
    }

    /// How far below the window's top the frame stands, in place of the middle.
    #[must_use]
    pub fn margin_top(mut self, margin_top: impl Into<Pixels>) -> Self {
        self.props.margin_top = Some(margin_top.into());
        self
    }

    /// Stands the frame in the window's middle, whatever its height: where it stands unless [`Self::margin_top`].
    #[must_use]
    pub fn centered(mut self) -> Self {
        self.props.centered = true;
        self.props.margin_top = None;
        self
    }

    /// How wide the frame is, 420px unless told. It never passes the window.
    #[must_use]
    pub fn w(self, width: impl Into<Pixels>) -> Self {
        self.width(width)
    }

    /// How wide the frame is, 420px unless told. It never passes the window.
    #[must_use]
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.props.width = width.into();
        self
    }

    /// How wide the frame grows at most.
    #[must_use]
    pub fn max_w(mut self, max_width: impl Into<Pixels>) -> Self {
        self.props.max_width = Some(max_width.into());
        self
    }

    /// Whether the scrim veils what is behind; it still takes the pointer when it does not.
    #[must_use]
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.props.overlay = overlay;
        self
    }

    /// Whether a press on the scrim cancels the dialog: it does unless told.
    #[must_use]
    pub fn overlay_closable(mut self, overlay_closable: bool) -> Self {
        self.props.overlay_closable = overlay_closable;
        self
    }

    /// Whether Escape cancels the dialog: it does unless told.
    #[must_use]
    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.props.keyboard = keyboard;
        self
    }

    /// How the dialog comes onto the window. saseon's is there at once: kept for GPUI Kit's call.
    #[must_use]
    pub fn entrance(mut self, entrance: DialogEntrance) -> Self {
        self.props.entrance = entrance;
        self
    }

    /// The dialog as the window's layers draw it, at `layer`: its host tracks `focus`, which the layers gave the focus as
    /// it opened, and takes [`Self::focus_on_open`]'s on its `first` frame; closing it runs `close`, which takes it away.
    pub(crate) fn hosted(
        mut self,
        focus: FocusHandle,
        first: bool,
        close: Close,
        layer: Layer,
    ) -> Self {
        self.hosted = Some((focus, first, close, layer));
        self
    }

    /// A short note beside the title in the mono face, such as a version. saseon's own.
    #[must_use]
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// A line under the title in the muted colour, cut short when it is too long: what the dialog is about. saseon's
    /// own; it describes the dialog to assistive technology too.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        let detail = detail.into();
        self.accessible_description = Some(detail.clone());
        self.detail = Some(detail);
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

    /// Add a command to the row at the bottom, from left to right; the row stands at the right. saseon's own.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// The dialog a trigger opens: its content, style, props and callbacks, opened over the window.
    fn render_trigger(self, trigger: AnyElement) -> AnyElement {
        let content = self.content;
        let style = self.style;
        let props = self.props;
        let button_props = self.button_props;
        gpui_base::DialogTrigger::new(trigger)
            .on_open(move |window, cx| {
                let content = content.clone();
                let style = style.clone();
                let props = props.clone();
                let button_props = button_props.clone();
                window.open_dialog(cx, move |mut dialog, _, _| {
                    *dialog.style() = style.clone();
                    dialog.props = props.clone();
                    dialog.button_props = button_props.clone();
                    dialog.content.clone_from(&content);
                    dialog
                });
            })
            .into_any_element()
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Dialog {
    #[expect(clippy::too_many_lines, reason = "one frame, drawn top to bottom")]
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(trigger) = self.trigger.take() {
            return self.render_trigger(trigger);
        }
        let theme = cx.theme().floating();
        let id = self.id;
        let first = self.focus.clone();
        let (frame_focus, take_away, (index, topmost)) =
            if let Some((frame, first_frame, close, layer)) = self.hosted {
                if let Some(first) = first.filter(|_| first_frame) {
                    first.focus(window, cx);
                }
                (frame, Some(close), layer)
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
                (frame, None, (0, true))
            };
        let (confirm, cancel) = answers(&self.button_props, take_away);
        let props = self.props;
        let close_button = props.close_button;
        let heading_id = ElementId::Name(format!("{id}-title").into());
        let name = self.accessible_title.clone();
        let header = (self.title.is_some() || close_button).then(|| {
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(unit(12.))
                .pl(unit(20.))
                .pr(unit(if close_button { 12. } else { 20. }))
                .py(unit(14.))
                .rule(Side::Bottom, Tone::Hair, &theme)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(unit(2.))
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_baseline()
                                .gap(unit(8.))
                                .when_some(self.title, |row, title| {
                                    row.child(
                                        div()
                                            .id(heading_id.clone())
                                            // Narrower than its line, so a long one wraps.
                                            .min_w_0()
                                            .role(Role::Heading)
                                            .aria_level(2)
                                            .when_some(name.clone(), |heading, name| {
                                                heading.aria_label(name)
                                            })
                                            .debug_selector(move || heading_id.to_string())
                                            .step(Step::Title)
                                            .tone(Tone::Ink, &theme)
                                            .child(title),
                                    )
                                })
                                .when_some(self.note, |row, note| {
                                    row.child(static_text(
                                        ElementId::Name(format!("{id}-note").into()),
                                        note.clone(),
                                        div()
                                            .step(Step::Mono)
                                            .tone(Tone::Muted, &theme)
                                            .child(note),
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
                .when(close_button, |header| {
                    let cancel = cancel.clone();
                    header.child(
                        Button::icon_only(
                            ElementId::Name(format!("{id}-close").into()),
                            IconName::Close,
                            "Close",
                        )
                        .ghost()
                        .with_size(Size::Small)
                        .on_click(move |event, window, cx| cancel(event, window, cx)),
                    )
                })
        });
        let content = self
            .content
            .map(|builder| making_floating(cx, |cx| builder(DialogContent::new(), window, cx)));
        let body = div()
            .id(ElementId::Name(format!("{id}-body").into()))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .when_some(self.scroll, |body, scroll| body.track_scroll(&scroll))
            .flex()
            .flex_col()
            .gap(unit(12.))
            .p(unit(20.))
            .step(Step::Body)
            .tone(Tone::Ink, &theme)
            .children(self.body)
            .children(content);
        let footer = self.footer.or_else(|| {
            (!self.actions.is_empty()).then(|| {
                div()
                    .flex()
                    .justify_end()
                    .flex_wrap()
                    .gap(unit(8.))
                    .children(self.actions)
                    .into_any_element()
            })
        });
        let footer = footer.map(|footer| {
            div()
                .p(unit(12.))
                .rule(Side::Top, Tone::Hair, &theme)
                .child(footer)
        });
        let shape = Outline::current(cx, Chamfer::Plate, true);
        let shape = self.cut.map_or(shape, Outline::Cut);
        let selector = id.clone();
        let frame = div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .flex_col()
            .w(props.width)
            .max_w_full()
            .when_some(props.max_width, gpui::Styled::max_w)
            .max_h_full()
            .p(unit(BORDER))
            .child(shape.shadow(Lift::Dialog, cast(props.overlay, &theme)))
            .child(shape.plate(Some(theme.panel()), Some(Border::Solid(theme.edge()))))
            // A press inside the frame is not a press on the scrim.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .refine_style(&self.style)
            .children(header)
            .child(body)
            .children(footer);
        let scrim = props.overlay_closable.then(|| cancel.clone());
        // The behaviour layer's host lays the frame over the window, keeps Tab and Shift-Tab going round the dialog's
        // controls (the window's root keeps the focus inside its trap), sets [`keys::DIALOG`] and names the dialog,
        // modal to assistive technology while it is the topmost one.
        let host = gpui_base::Dialog::new(cx)
            .layer(index, topmost)
            .focus_handle(frame_focus)
            .when_some(
                self.accessible_title,
                gpui_base::Dialog::accessibility_label,
            )
            .when_some(
                self.accessible_description,
                gpui_base::Dialog::accessibility_description,
            )
            // The scrim takes the press itself: it covers what is behind from the pointer, which the host's backdrop
            // does not, so the host never sees the press.
            .close_on_backdrop_press(false)
            .close_on_escape(props.keyboard)
            .on_cancel(move |event, window, cx| {
                cancel(event, window, cx);
                false
            })
            .on_ok(move |event, window, cx| {
                confirm(event, window, cx);
                false
            })
            .backdrop(veil(scrim, props.overlay, cx))
            .popup(floats(frame))
            .p(unit(MARGIN))
            .when_some(props.margin_top, gpui::Styled::pt);
        host_keys(host, props.keyboard)
    }
}

/// What OK and Cancel run, `(confirm, cancel)`: each asks the app, then, when it says so, closes the dialog with `take_away`
/// (when the window's layers hold it) and tells the app it closed.
pub(crate) fn answers(
    button_props: &DialogButtonProps,
    take_away: Option<Close>,
) -> (Closed, Closed) {
    let closed = button_props.closed();
    let finish = Rc::new(
        move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
            if let Some(take_away) = &take_away {
                take_away(window, cx);
            }
            closed(event, window, cx);
        },
    );
    let decided = |decide: Decision| -> Closed {
        let finish = finish.clone();
        Rc::new(move |event, window, cx| {
            if decide(event, window, cx) {
                finish(event, window, cx);
            }
        })
    };
    (decided(button_props.ok()), decided(button_props.cancel()))
}

/// What a dialog or a sheet casts: more of it where its veil has darkened the page.
pub(crate) fn cast(veiled: bool, theme: &Theme) -> Hsla {
    if veiled {
        theme.deep_shadow()
    } else {
        theme.shadow()
    }
}

/// The veil over the whole window that a dialog stands on, in its middle, kept `MARGIN` from the edges by its host. It
/// takes every press and the pointer, so nothing behind is reached; a press on it runs `close`, when there is one. It is
/// drawn only when `drawn`.
pub(crate) fn veil(close: Option<Closed>, drawn: bool, cx: &App) -> gpui::Div {
    let theme = *cx.theme();
    div()
        .size_full()
        .occlude()
        .when(drawn, |veil| veil.fill(crate::theme::Fill::Veil, &theme))
        .when_some(close, |veil, close| {
            veil.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                close(&ClickEvent::default(), window, cx);
            })
        })
}

/// An answer that does `then` and closes the dialog, for tests that only keep what ran.
#[cfg(test)]
pub(crate) fn closing(
    then: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static {
    move |event, window, cx| {
        then(event, window, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Modifiers, Render, TestAppContext, point, size};

    use super::*;
    use crate::a11y::hidden_when;
    use crate::assets::Assets;
    use crate::switch::Switch;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, ThemeMode};

    /// As GPUI Kit's, an action can carry how a dialog comes in, and a size, read from JSON by their names.
    #[test]
    fn an_entrance_and_a_size_are_read_by_name() {
        let entrance: DialogEntrance =
            serde_json::from_str("\"FadeSlide\"").expect("a variant's name is read");
        assert_eq!(entrance, DialogEntrance::FadeSlide);
        let size: crate::component::Size =
            serde_json::from_str("\"Small\"").expect("a variant's name is read");
        assert_eq!(size, crate::component::Size::Small);
        assert_eq!(
            serde_json::to_string(&DialogEntrance::None).expect("an enum is written"),
            "\"None\""
        );
    }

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
                        Button::new("open").label("Settings").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.open = true;
                                cx.notify();
                            },
                        )),
                    ),
                ))
                .when(self.open, |root| {
                    root.child(
                        Dialog::new(cx)
                            .id("settings")
                            .title("Settings")
                            .note("1.2.0")
                            .detail("For this computer")
                            .width(320.)
                            .on_close(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.open = false;
                                cx.notify();
                            }))
                            .track_scroll(&self.scroll)
                            .on_ok(closing(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.saved = true;
                                cx.notify();
                            })))
                            .child(Switch::new("Keep downloads").checked(self.kept).on_change(
                                cx.listener(|this, on: &bool, _, cx| {
                                    this.kept = *on;
                                    cx.notify();
                                }),
                            ))
                            .action(Button::new("cancel").label("Cancel").ghost().on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.open = false;
                                    cx.notify();
                                }),
                            ))
                            .action(Button::new("save").label("Save").plate().on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.open = false;
                                    cx.notify();
                                }),
                            )),
                    )
                })
        }
    }

    /// A dialog narrower than its title.
    struct Long;

    impl Render for Long {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                Dialog::new(cx)
                    .id("long")
                    .title("Another computer wants to share this keyboard and mouse")
                    .note("1.2.0")
                    .width(320.),
            )
        }
    }

    /// A title longer than its line wraps between the dialog's edge and its close button.
    #[gpui::test]
    fn a_long_title_wraps_inside_the_dialog(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, mut window) = test::open(cx, |_, _| Long);
        window.simulate_resize(size(px(480.), px(360.)));
        window.run_until_parked();
        let mut bounds = |selector: &'static str| {
            window
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{selector} is drawn"))
        };
        let (title, close) = (bounds("long-title"), bounds("long-close"));
        assert!(title.left() >= bounds("long").left(), "{title:?}");
        assert!(title.right() < close.left(), "{title:?} beside {close:?}");
        assert!(
            title.size.height > px(Step::Title.line_height()),
            "{title:?}"
        );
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
