//! The draft's `Toast` (`design/src/lib/components/Toast.svelte`): the short answer to what the user just did, as GPUI
//! Kit's `Notification`.

use std::any::TypeId;
use std::borrow::Cow;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, Context, ElementId, EventEmitter, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Render, RenderOnce,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, px, svg,
};
use gpui_base::{StyledExt as _, Toast as BaseToast, ToastTransitionStatus};
use saseon_kit::window_layers::NotificationId;

use crate::button::{Button, ButtonVariants as _};
use crate::draw::{Border, Chamfer, Cut, Lift, Outline, focus_visible};
use crate::icon::IconName;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Fill, MONO, SANS, Theme};
use crate::{Sizable as _, component::Size};

pub use crate::theme::{NotificationDelivery, NotificationSettings};
pub use saseon_kit::system_notification::on_app_notification_response;

/// What a notification says, as GPUI Kit's `NotificationType`: it picks the icon and the fill of its box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NotificationType {
    /// Something to know: the accent's box.
    #[default]
    Info,
    /// What went well: the success fill.
    Success,
    /// What asks for a look: the warning fill.
    Warning,
    /// What failed: the error fill.
    Error,
}

impl NotificationType {
    const fn icon(self) -> IconName {
        match self {
            Self::Info => IconName::Info,
            Self::Success => IconName::Check,
            Self::Warning | Self::Error => IconName::Warn,
        }
    }

    const fn fill(self) -> Fill {
        match self {
            Self::Info => Fill::Accent,
            Self::Success => Fill::Success,
            Self::Warning => Fill::Warning,
            Self::Error => Fill::Error,
        }
    }
}

/// What a notification asks of the window's layers when it is to go: [`Notification::dismiss`] emits it.
pub(crate) struct DismissRequest;

/// What a press on a notification runs.
pub(crate) type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// What runs once a notification has gone.
pub(crate) type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

/// What builds the notification's action button or its content, each time it is drawn.
type Builder<T> = Rc<dyn Fn(&mut Notification, &mut Window, &mut Context<Notification>) -> T>;

/// The draft's toast as GPUI Kit's `Notification`: a short answer to what the user just did, floating over the window
/// for a moment. On the plate, its icon in a box, then a title over a message, or saseon's [`Self::part`]s in a row split
/// by lines, then content and an action button of the app's.
///
/// Built as Kit's is: from `new()`, or `info`, `success`, `warning` and `error` with its message, or from words alone
/// (`window.push_notification("Saved", cx)`), and `(NotificationType, words)`. An app shows it over the window with
/// [`WindowExt::push_notification`](crate::WindowExt::push_notification), where it stands as the theme's
/// [`NotificationSettings`] say, the top right unless told, and goes away by itself after five seconds unless told
/// not to or given an action. A press on it runs [`Self::on_click`] and closes it; its close button, shown under the
/// pointer, closes it; [`Self::on_close`] runs once it has gone. A screen reader is told it as an alert, by its
/// [`Self::accessibility_label`], or its title and message, or its parts.
///
/// Tab reaches it after everything else in the window, and it stays while it has the focus, its close button shown.
/// Space and Return press it, Escape closes it, and the focus goes back to what had it before.
///
/// Drawn in a view instead, as a specimen, it shows its icon, words and parts; its action and content need the window's
/// layers, which hold it as a view of its own.
#[derive(IntoElement, Clone)]
pub struct Notification {
    id: Option<NotificationId>,
    style: StyleRefinement,
    /// Its own cut, in place of the corners of the style.
    cut: Option<Cut>,
    type_: Option<NotificationType>,
    title: Option<SharedString>,
    message: Option<SharedString>,
    icon: Option<SharedString>,
    parts: Vec<SharedString>,
    say: Option<SharedString>,
    placement: Option<gpui::Anchor>,
    delivery: Option<NotificationDelivery>,
    autohide: bool,
    closable: bool,
    action_builder: Option<Builder<Button>>,
    content_builder: Option<Builder<AnyElement>>,
    on_click: Option<OnClick>,
    on_close: Option<OnClose>,
    phase: ToastTransitionStatus,
    /// Whether it fills the width it is given, as it does in the window's stack.
    fills: bool,
    /// Its place in the tab order, which only the window's stack gives it.
    focus: Option<FocusHandle>,
}

impl From<String> for Notification {
    fn from(message: String) -> Self {
        Self::new().message(message)
    }
}

impl From<SharedString> for Notification {
    fn from(message: SharedString) -> Self {
        Self::new().message(message)
    }
}

impl From<&str> for Notification {
    fn from(message: &str) -> Self {
        Self::new().message(SharedString::from(message.to_owned()))
    }
}

impl<'a> From<Cow<'a, str>> for Notification {
    fn from(message: Cow<'a, str>) -> Self {
        Self::new().message(SharedString::from(message.into_owned()))
    }
}

impl<T: Into<SharedString>> From<(NotificationType, T)> for Notification {
    fn from((type_, message): (NotificationType, T)) -> Self {
        Self::new().message(message).with_type(type_)
    }
}

impl Notification {
    /// A notification with nothing in it yet: give it its words.
    pub fn new() -> Self {
        Self {
            id: None,
            style: StyleRefinement::default(),
            cut: None,
            type_: None,
            title: None,
            message: None,
            icon: None,
            parts: Vec::new(),
            say: None,
            placement: None,
            delivery: None,
            autohide: true,
            closable: true,
            action_builder: None,
            content_builder: None,
            on_click: None,
            on_close: None,
            phase: ToastTransitionStatus::Starting,
            fills: false,
            focus: None,
        }
    }

    /// The message, under the title.
    #[must_use]
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Which corners are cut: the bottom right one, 9px, unless told.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// Something to know: `message` with the info icon.
    pub fn info(message: impl Into<SharedString>) -> Self {
        Self::new()
            .message(message)
            .with_type(NotificationType::Info)
    }

    /// What went well: `message` with the success icon.
    pub fn success(message: impl Into<SharedString>) -> Self {
        Self::new()
            .message(message)
            .with_type(NotificationType::Success)
    }

    /// What asks for a look: `message` with the warning icon.
    pub fn warning(message: impl Into<SharedString>) -> Self {
        Self::new()
            .message(message)
            .with_type(NotificationType::Warning)
    }

    /// What failed: `message` with the error icon.
    pub fn error(message: impl Into<SharedString>) -> Self {
        Self::new()
            .message(message)
            .with_type(NotificationType::Error)
    }

    /// Files the notification under the type `T`, as GPUI Kit's: a push of another under it takes this one's place, and
    /// [`WindowExt::remove_notification`](crate::WindowExt::remove_notification) takes it away.
    #[must_use]
    pub fn id<T: Sized + 'static>(mut self) -> Self {
        self.id = Some((TypeId::of::<T>(), std::any::type_name::<T>().into()));
        self
    }

    /// Files the notification under the type `T` and `key`, one of several of that type, as GPUI Kit's.
    #[must_use]
    pub fn id1<T: Sized + 'static>(mut self, key: impl Into<ElementId>) -> Self {
        self.id = Some((TypeId::of::<T>(), key.into()));
        self
    }

    /// The title, in bold over the message.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The icon at its start, in the accent's box, in place of its type's.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// What it says, which picks its icon and the fill of the icon's box.
    #[must_use]
    pub fn with_type(mut self, type_: NotificationType) -> Self {
        self.type_ = Some(type_);
        self
    }

    /// Where it stands, in place of the theme's [`NotificationSettings::placement`]. Each place has a stack of its own.
    #[must_use]
    pub fn placement(mut self, placement: gpui::Anchor) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Where it is delivered, in place of the theme's [`NotificationSettings::delivery`]. Delivered to the system, its
    /// title and message are posted to the notification centre (one with neither is not), where a press brings the
    /// window forward, closes the toast and runs [`Self::on_click`]. macOS shows them only for an app run from its
    /// bundle; Windows needs `App::set_app_identity`.
    #[must_use]
    pub fn delivery(mut self, delivery: NotificationDelivery) -> Self {
        self.delivery = Some(delivery);
        self
    }

    /// Delivered to the system's notification centre alone.
    #[must_use]
    pub fn system(self) -> Self {
        self.delivery(NotificationDelivery::System)
    }

    /// Delivered as a toast and to the system's notification centre.
    #[must_use]
    pub fn in_app_and_system(self) -> Self {
        self.delivery(NotificationDelivery::InAppAndSystem)
    }

    /// Whether it goes away by itself, five seconds after it is pushed, as GPUI Kit's does; it does unless told.
    #[must_use]
    pub fn autohide(mut self, autohide: bool) -> Self {
        self.autohide = autohide;
        self
    }

    /// Show the built-in close button. A custom action can call [`Self::dismiss`].
    #[must_use]
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// What a press on it runs, as it closes.
    #[must_use]
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// What runs once it has gone, however it was closed.
    #[must_use]
    pub fn on_close(mut self, on_close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }

    /// The button at its end, built each time it is drawn; [`Self::dismiss`] closes it from there. A notification with
    /// an action stays until it is closed.
    #[must_use]
    pub fn action<F>(mut self, action: F) -> Self
    where
        F: Fn(&mut Self, &mut Window, &mut Context<Self>) -> Button + 'static,
    {
        self.action_builder = Some(Rc::new(action));
        self.autohide = false;
        self
    }

    /// What it draws under its words, built each time it is drawn.
    #[must_use]
    pub fn content(
        mut self,
        content: impl Fn(&mut Self, &mut Window, &mut Context<Self>) -> AnyElement + 'static,
    ) -> Self {
        self.content_builder = Some(Rc::new(content));
        self
    }

    /// Closes it, from its action or its content.
    pub fn dismiss(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(DismissRequest);
    }

    /// What it says as a sentence, for a screen reader, in place of its title and message, or its parts.
    #[must_use]
    pub fn accessibility_label(mut self, say: impl Into<SharedString>) -> Self {
        self.say = Some(say.into());
        self
    }

    /// Adds a part after the ones before it, split from them by a line, in the mono face: saseon's own toast.
    #[must_use]
    pub fn part(mut self, part: impl Into<SharedString>) -> Self {
        self.parts.push(part.into());
        self
    }

    /// What it is filed under, if it was given one.
    pub(crate) fn notification_id(&self) -> Option<NotificationId> {
        self.id.clone()
    }

    /// Files it under `id`, when it was given none.
    pub(crate) fn filed(mut self, id: NotificationId) -> Self {
        self.id = Some(id);
        self
    }

    /// Whether it goes away by itself.
    pub(crate) fn hides_by_itself(&self) -> bool {
        self.autohide
    }

    /// Where it stands, given the theme's settings.
    pub(crate) fn placement_in(&self, settings: &NotificationSettings) -> gpui::Anchor {
        self.placement.unwrap_or(settings.placement)
    }

    /// Where it is delivered, given the theme's settings.
    pub(crate) fn delivery_in(&self, settings: &NotificationSettings) -> NotificationDelivery {
        self.delivery.unwrap_or(settings.delivery)
    }

    /// The title and body it is posted to the system with: none when it has no words.
    pub(crate) fn system_words(&self) -> Option<(SharedString, SharedString)> {
        match (&self.title, &self.message) {
            (Some(title), message) => Some((title.clone(), message.clone().unwrap_or_default())),
            (None, Some(message)) => Some((message.clone(), SharedString::default())),
            (None, None) => None,
        }
    }

    /// What a press on it runs.
    pub(crate) fn click(&self) -> Option<OnClick> {
        self.on_click.clone()
    }

    /// What runs once it has gone.
    pub(crate) fn closed(&self) -> Option<OnClose> {
        self.on_close.clone()
    }

    /// Moves it to `phase` of its coming and going, in the window's stack: as wide as the stack, so the toasts under it
    /// show only their edge.
    pub(crate) fn set_phase(&mut self, phase: ToastTransitionStatus) {
        self.phase = phase;
        self.fills = true;
    }

    /// Puts it in the window's tab order.
    pub(crate) fn set_focus(&mut self, focus: FocusHandle) {
        self.focus = Some(focus.tab_stop(true));
    }

    /// Its place in the window's tab order, if the window's stack has it.
    pub(crate) fn focus(&self) -> Option<FocusHandle> {
        self.focus.clone()
    }

    /// Whether the focus is on it or in it.
    pub(crate) fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.focus
            .as_ref()
            .is_some_and(|focus| focus.contains_focused(window, cx))
    }

    /// Whether it is on its way out, when nothing presses it any more.
    fn is_leaving(&self) -> bool {
        self.phase == ToastTransitionStatus::Ending
    }

    /// The sentence a screen reader is told.
    fn sentence(&self) -> SharedString {
        if let Some(say) = &self.say {
            return say.clone();
        }
        let words: Vec<&str> = match (&self.title, &self.message) {
            (None, None) => self.parts.iter().map(SharedString::as_ref).collect(),
            (title, message) => title
                .iter()
                .chain(message)
                .map(SharedString::as_ref)
                .collect(),
        };
        words.join(". ").into()
    }

    fn shape(&self, cx: &App) -> Outline {
        let own = self.cut.map(Outline::Cut);
        own.unwrap_or_else(|| Outline::current(cx, Chamfer::Row, true))
    }

    /// The toast, with what only the window's layers give it: its content, its action and its close button.
    fn draw(
        &self,
        content: Option<AnyElement>,
        action: Option<AnyElement>,
        close: Option<AnyElement>,
        shape: Outline,
        theme: &Theme,
    ) -> BaseToast {
        let icon = self
            .icon
            .clone()
            .map(|icon| (icon, Fill::Accent))
            .or_else(|| {
                self.type_
                    .map(|type_| (type_.icon().path().into(), type_.fill()))
            });
        let words =
            (self.title.is_some() || self.message.is_some() || content.is_some()).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(unit(2.))
                    .font_family(SANS)
                    .text_size(unit(TEXT_SIZE))
                    .line_height(unit(TEXT_LINE_HEIGHT))
                    .when_some(self.title.clone(), |words, title| {
                        words.child(
                            div()
                                .debug_selector(|| "toast-title".to_owned())
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                    })
                    .when_some(self.message.clone(), |words, message| {
                        words.child(
                            div()
                                .debug_selector(|| "toast-message".to_owned())
                                .font_weight(FontWeight::NORMAL)
                                .child(message),
                        )
                    })
                    .children(content)
            });
        let mut row = BaseToast::new("toast")
            .transition_status(self.phase)
            .when(self.fills, gpui::Styled::w_full)
            .aria_label(self.sentence())
            .debug_selector(|| "toast".to_owned())
            .group("toast")
            .relative()
            .min_w_0()
            .max_w_full()
            .flex()
            .items_center()
            .gap(unit(GAP))
            .py(unit(BORDER + PADDING_Y))
            .pl(unit(BORDER + PADDING_LEFT))
            .pr(unit(BORDER + PADDING_RIGHT))
            .text_color(theme.onplate())
            .child(shape.shadow(Lift::Float, theme.shadow()))
            .child(shape.plate(
                Some(theme.plate()),
                theme.is_quiet().then(|| Border::Solid(theme.edge())),
            ))
            .children(icon.map(|(icon, fill)| icon_box(icon, fill, theme)))
            .children(words);
        for (index, part) in self.parts.iter().enumerate() {
            if index > 0 {
                row = row.child(rule(theme));
            }
            row = row.child(text(index, part.clone()));
        }
        row.children(action)
            .children(close)
            .refine_style(&self.style)
    }

    /// Its close button, at its top right corner: shown under the pointer, and while the focus is on the notification
    /// or in it, so that Tab goes on to the button.
    fn close_button(shown: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .absolute()
            .top(unit(2.))
            .right(unit(2.))
            .when(!shown, |corner| {
                corner
                    .invisible()
                    .group_hover("toast", gpui::StyleRefinement::visible)
            })
            .child(
                Button::icon_only("toast-close", IconName::Close, "Close")
                    .ghost()
                    .with_size(Size::XSmall)
                    .on_click(cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        this.dismiss(window, cx);
                    })),
            )
            .into_any_element()
    }
}

impl Default for Notification {
    fn default() -> Self {
        Self::new()
    }
}

impl EventEmitter<DismissRequest> for Notification {}

impl Styled for Notification {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The draft's `border` is the plate's own colour, so it only takes this much room.
const BORDER: f32 = 1.;
const ICON_BOX: f32 = 32.;
const ICON: f32 = 18.;
/// The draft's `gap-3`: between the icon box, the parts and the lines.
const GAP: f32 = 12.;
const PADDING_Y: f32 = 8.;
const PADDING_LEFT: f32 = 8.;
const PADDING_RIGHT: f32 = 20.;
const TEXT_SIZE: f32 = 14.;
const TEXT_LINE_HEIGHT: f32 = 21.;
const RULE_HEIGHT: f32 = 16.;
/// The draft's `bg-onplate/30`.
const RULE_OPACITY: f32 = 0.3;

/// Drawn in place, as a specimen: its icon, words and parts.
impl RenderOnce for Notification {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        self.draw(None, None, None, self.shape(cx), &theme)
    }
}

/// Drawn by the window's layers: with its content, its action, its close button and its press.
impl Render for Notification {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let content = self
            .content_builder
            .clone()
            .map(|build| build(self, window, cx));
        let action = self.action_builder.clone().map(|build| {
            build(self, window, cx)
                .with_size(Size::Small)
                .into_any_element()
        });
        let close = self
            .closable
            .then(|| Self::close_button(self.has_focus(window, cx), cx));
        let leaving = self.is_leaving();
        let shape = self.shape(cx);
        let click = self.on_click.clone().filter(|_| !leaving);
        self.draw(content, action, close, shape, &theme)
            .when_some(self.focus.clone(), |toast, focus| {
                let keyboard = focus_visible(&focus, window);
                toast
                    .track_focus(&focus.tab_stop(!leaving))
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            cx.stop_propagation();
                            this.dismiss(window, cx);
                        }
                    }))
                    .when(keyboard, |toast| toast.child(shape.focus(theme.ring())))
            })
            .when_some(click, |toast, click| {
                toast.on_click(cx.listener(move |this, event, window, cx| {
                    this.dismiss(window, cx);
                    click(event, window, cx);
                }))
            })
    }
}

fn icon_box(icon: SharedString, fill: Fill, theme: &Theme) -> impl IntoElement {
    let (back, fore) = theme.fill(fill);
    div()
        .debug_selector(|| "toast-icon".to_owned())
        .size(unit(ICON_BOX))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(back)
        .child(
            svg()
                .path(icon)
                .size(unit(ICON))
                .flex_none()
                .text_color(fore),
        )
}

fn text(index: usize, part: SharedString) -> impl IntoElement {
    div()
        .debug_selector(move || format!("toast-part-{index}"))
        .min_w_0()
        .whitespace_nowrap()
        .text_ellipsis()
        .font_family(MONO)
        .font_weight(FontWeight::NORMAL)
        .text_size(unit(TEXT_SIZE))
        .line_height(unit(TEXT_LINE_HEIGHT))
        .child(part)
}

/// The line between two parts.
fn rule(theme: &Theme) -> impl IntoElement {
    div()
        .debug_selector(|| "toast-rule".to_owned())
        .w(px(1.))
        .h(unit(RULE_HEIGHT))
        .flex_none()
        .bg(theme.onplate().opacity(RULE_OPACITY))
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Pixels, Render, TestAppContext, VisualTestContext, size,
    };
    use serde_json::Value;

    use super::*;
    use crate::assets::Assets;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// Draws the toast every time it is asked to, since a render consumes it.
    struct Probe {
        make: fn() -> Notification,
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

    fn drawn(cx: &mut TestAppContext, make: fn() -> Notification) -> VisualTestContext {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe { make });
        let window: VisualTestContext = window.clone();
        window.run_until_parked();
        window
    }

    fn port_is_automatic() -> Notification {
        Notification::new()
            .icon(IconName::Port)
            .accessibility_label("Port is now automatic.")
            .part("24800")
    }

    fn port_is_automatic_on_auto() -> Notification {
        port_is_automatic().part("Auto")
    }

    /// Makes the toast of one state.
    type Make = fn() -> Notification;

    fn titled_error() -> Notification {
        Notification::error("Check your connection and try again.").title("Request failed")
    }

    fn success_message() -> Notification {
        Notification::success("Payment received.")
    }

    fn words_alone() -> Notification {
        Notification::from("Saved.")
    }

    /// Each state by its name: one part, or two split by a line; GPUI Kit's error with its title, success with its
    /// message, and words with no icon.
    const STATES: [(&str, Make); 5] = [
        ("one_part", port_is_automatic),
        ("two_parts", port_is_automatic_on_auto),
        ("titled_error", titled_error),
        ("success_message", success_message),
        ("words_alone", words_alone),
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
                            "toast",
                            "toast-icon",
                            "toast-part-0",
                            "toast-rule",
                            "toast-part-1",
                            "toast-title",
                            "toast-message"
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
                scene.draw(size(px(320.), px(200.)), |_, cx| cx.new(|_| Probe { make }))
            );
        }
    }

    /// Where a part stands, from the toast's top left, as (x, y, width, height).
    fn part_of(window: &mut VisualTestContext, selector: &'static str) -> [f32; 4] {
        let toast = window.debug_bounds("toast").expect("the toast is drawn");
        let part = window
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        [
            part.origin.x - toast.origin.x,
            part.origin.y - toast.origin.y,
            part.size.width,
            part.size.height,
        ]
        .map(f32::from)
    }

    fn assert_near(actual: [f32; 4], expected: [f32; 4], what: &str) {
        for ((name, actual), expected) in ["x", "y", "width", "height"]
            .into_iter()
            .zip(actual)
            .zip(expected)
        {
            assert!(
                (actual - expected).abs() <= 0.5,
                "{what}'s {name} is {actual}, the draft has {expected}"
            );
        }
    }

    #[gpui::test]
    fn the_toast_is_the_drafts_size(cx: &mut TestAppContext) {
        let mut window = drawn(cx, port_is_automatic);

        let toast: Bounds<Pixels> = window.debug_bounds("toast").expect("the toast is drawn");

        // The test text system measures every letter at 0.6em: 1 + 8 + 32 + 12 + 5 * 8.4 + 20 + 1.
        assert_near(
            [0., 0., toast.size.width.into(), toast.size.height.into()],
            [0., 0., 116., 50.],
            "the toast",
        );
        assert_near(
            part_of(&mut window, "toast-icon"),
            [9., 9., 32., 32.],
            "the icon box",
        );
        let first = part_of(&mut window, "toast-part-0");
        assert!(
            (first[0] - 53.).abs() <= 0.5,
            "the first part's x is {}",
            first[0]
        );
        assert!(
            (first[1] - 14.5).abs() <= 0.5,
            "the first part's y is {}",
            first[1]
        );
        assert!((first[3] - 21.).abs() <= 0.5, "the part is a line of 21px");
    }

    #[gpui::test]
    fn parts_are_split_by_a_line(cx: &mut TestAppContext) {
        let mut window = drawn(cx, || port_is_automatic().part("Auto"));

        let rule = part_of(&mut window, "toast-rule");
        let before = part_of(&mut window, "toast-part-0");
        let after = part_of(&mut window, "toast-part-1");

        assert!(
            (rule[2] - 1.).abs() <= 0.5,
            "the line is {}px wide",
            rule[2]
        );
        assert!(
            (rule[3] - 16.).abs() <= 0.5,
            "the line is {}px high",
            rule[3]
        );
        // A gap of 12px on each side of the line, and the line in the middle of the 50px box.
        assert!((rule[0] - (before[0] + before[2] + 12.)).abs() <= 0.5);
        assert!((after[0] - (rule[0] + rule[2] + 12.)).abs() <= 0.5);
        assert!((rule[1] + rule[3] / 2. - 25.).abs() <= 0.5);
    }

    #[gpui::test]
    fn one_part_has_no_line(cx: &mut TestAppContext) {
        let mut window = drawn(cx, port_is_automatic);

        assert!(window.debug_bounds("toast-rule").is_none());
    }

    #[gpui::test]
    fn the_toast_says_its_sentence(cx: &mut TestAppContext) {
        let mut window = drawn(cx, port_is_automatic);

        window.simulate_accessibility_activation();
        window.run_until_parked();
        let dump = window
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("GPUI dumps the tree");
        let tree: Value = serde_json::from_str(&dump).expect("the dump is JSON");
        let nodes: Vec<&Value> = tree["nodes"]
            .as_object()
            .expect("the dump has nodes")
            .values()
            .collect();

        let said: Vec<&Value> = nodes
            .iter()
            .copied()
            .filter(|node| node["aria"]["role"] == "Alert")
            .collect();
        assert_eq!(said.len(), 1);
        // The icon and the parts are the draft's `aria-hidden`: the sentence is the only thing read.
        assert_eq!(nodes.len(), 2, "the window and the alert, no more");
        assert_eq!(said[0]["aria"]["label"], "Port is now automatic.");
    }

    /// A toast given no sentence of its own.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Notification::new().icon(IconName::Info).part("Saved"))
        }
    }

    /// A toast given no sentence is read by its parts.
    #[gpui::test]
    fn a_toast_without_its_sentence_is_read_by_its_parts(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Unnamed);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        assert!(test::a11y_tree(&mut window).contains("Alert \"Saved\""));
    }
}
