//! The window's layers: the dialogs and notifications over a window, which [`WindowExt`] opens and the behaviour
//! layer's root draws over the app's view, as GPUI Kit's window state does. They are a plugin of that root
//! ([`gpui_base::RootPlugin`]), registered by [`init`](crate::init), so every window [`open_window`](crate::open_window)
//! opens has them. The bookkeeping of the dialogs (which are open, where each takes the focus from and gives it back to)
//! is Kit's, from `saseon-kit`; the notifications are the behaviour layer's toasts, kept by its `ToastManager` and
//! stacked by its `ToastStack` as in Kit; what they draw is saseon's.

use std::any::TypeId;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, App, AppContext as _, ClickEvent, Context, ElementId, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    WeakFocusHandle, Window, deferred, div, px,
};
use gpui_base::StyledExt as _;
use gpui_base::{
    ToastManager, ToastMotion, ToastOptions, ToastStack, ToastStackState, ToastTransitionStatus,
};
use saseon_kit::window_layers::{DialogId, NotificationId, WindowLayers, WindowStates};

use crate::Placement;
use crate::dialog::{AlertDialog, Close, Dialog};
use crate::draw::Lift;
use crate::notification::{DismissRequest, Notification};
use crate::sheet::{Sheet, SheetMotion};
use crate::space::Space;

/// How long a notification that hides by itself stays, as GPUI Kit's.
const AUTOHIDE: Duration = Duration::from_secs(5);
/// How far the notifications stand from each other: the shadow of one ends before the next begins.
const NOTIFICATION_GAP: Space = Space::Inset;
/// How often the toasts' clock is read while one is coming, going or counting down, as in GPUI Kit.
const ADVANCE: Duration = Duration::from_millis(50);

/// How the toasts stack: the behaviour layer's, with saseon's gap, each a full width under the newest, and three seen
/// while the stack is closed.
fn motion() -> ToastMotion {
    ToastMotion {
        // One under another comes out as far as the shadow of that one falls.
        collapsed_peek: px(Lift::Float.px()),
        expanded_gap: px(NOTIFICATION_GAP.px()),
        collapsed_scale_step: 0.,
        ..ToastMotion::sonner()
    }
}

/// The type a notification given no id is filed under, each with a key of its own.
struct Unnamed;
/// The order the toasts are drawn in among what is deferred: after every dialog, whose host draws at 10 and its layer.
const NOTIFICATION_PRIORITY: usize = 1_000;

/// What builds a dialog of type `D` from the new one it is handed.
type Build<D> = Rc<dyn Fn(D, &mut Window, &mut App) -> D>;

/// What builds one open dialog each time the layers are drawn.
#[derive(Clone)]
enum Layer {
    Dialog(Build<Dialog>),
    Alert(Build<AlertDialog>),
    Sheet(Build<Sheet>, Placement, SheetMotion),
}

/// Registers the layers with the behaviour layer's root, for the windows opened after it, and binds the dialogs' own
/// key.
pub(crate) fn init(cx: &mut App) {
    crate::dialog::init(cx);
    gpui_base::Root::register_plugin::<LayersHost>(cx, LayersHost::new);
}

/// What the root updates as it draws: it holds the layers and only reads them, so a view that reads whether a dialog
/// is open is not drawn again each time the root is, as in GPUI Kit.
struct LayersHost {
    layers: Entity<Layers>,
    _observe: Subscription,
    _release: Subscription,
}

impl LayersHost {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let layers = cx.new(|cx| Layers::new(window, cx));
        let observe = cx.observe(&layers, |_, _, cx| cx.notify());
        let window_id = window.window_handle().window_id();
        WindowStates::insert(window_id, layers.downgrade(), cx);
        let release = cx.on_release(move |_, cx| WindowStates::<Layers>::remove(window_id, cx));
        Self {
            layers,
            _observe: observe,
            _release: release,
        }
    }
}

impl Render for LayersHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.layers.clone()
    }
}

impl gpui_base::RootPlugin for LayersHost {
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.has_global::<crate::theme::UseTypography>() {
            window.set_rem_size(cx.global::<gpui_base::Theme>().tokens.typography.md.size);
        }
    }

    fn style(&self, surface: &mut gpui::Stateful<gpui::Div>, _: &mut Window, cx: &mut App) {
        if cx.has_global::<crate::theme::UseTypography>() {
            let typography = &cx.global::<gpui_base::Theme>().tokens.typography;
            let text = &mut surface.style().text;
            text.font_family = Some(typography.sans.clone());
            text.font_size = Some(gpui::rems(1.).into());
        }
        if gpui_base::LayoutDirection::global(cx).is_rtl() {
            surface.style().text.text_align = Some(gpui::TextAlign::Right);
        }
    }

    /// The window's edge round everything, in a window [`open_window`](crate::open_window) took the system frame off.
    fn decorate(
        &self,
        surface: gpui::AnyElement,
        _: &gpui_base::Root,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        crate::window_border::decorate(surface, window, cx)
    }

    fn has_open_layers(&self, cx: &App) -> bool {
        let layers = self.layers.read(cx);
        layers.dialogs.has_active_dialog() || !layers.toasts.is_empty()
    }
}

/// Each anchor has its own focus scope and hover state, even if the stack is
/// laid out as a column and never needs to unfold.
struct Stack {
    anchor: Anchor,
    state: ToastStackState,
    focus: FocusHandle,
    hovered: Rc<std::cell::Cell<bool>>,
}

/// The dialogs and notifications over one window.
struct Layers {
    dialogs: WindowLayers<Layer>,
    /// The toasts shown, the newest last, with where each is in its coming and going.
    toasts: ToastManager<NotificationId, Entity<Notification>>,
    /// What each place's stack keeps between frames: each toast's height, whether the pointer or the focus opened it,
    /// and its focus.
    stacks: Vec<Stack>,
    /// What had the focus before a toast took it, which gives it back as it goes.
    before_toasts: Option<WeakFocusHandle>,
    /// What closes each toast when it asks to.
    asks: Vec<(NotificationId, Subscription)>,
    /// Whether the toasts' clock runs; it stops itself when no toast has time to keep.
    advancing: bool,
    /// The key of the next toast given no id.
    next_unnamed: u64,
    _focus_lost: Subscription,
    /// Draws the row over what a finger chose in the window's text each time that changes.
    _touched_text: Subscription,
}

const ROOT_MISSING: &str = "the window has no layers: call saseon::init before saseon::open_window";

impl Layers {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            dialogs: WindowLayers::new(),
            toasts: ToastManager::new(motion()),
            stacks: Vec::new(),
            before_toasts: None,
            asks: Vec::new(),
            advancing: false,
            next_unnamed: 0,
            _focus_lost: cx.on_focus_lost(window, |this, window, cx| {
                this.dialogs.restore_modal_focus(window, cx);
            }),
            _touched_text: {
                let layers = cx.weak_entity();
                gpui_base::TextSelection::observe_touch_selection(window, cx, move |cx| {
                    // The window may be closing.
                    let _ = layers.update(cx, |_, cx| cx.notify());
                })
            },
        }
    }

    fn update<R>(
        window: &mut Window,
        cx: &mut App,
        f: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) -> R,
    ) -> R {
        let layers = WindowStates::<Self>::get(window, cx).expect(ROOT_MISSING);
        layers.update(cx, |layers, cx| f(layers, window, cx))
    }

    fn read<'a>(window: &Window, cx: &'a App) -> &'a WindowLayers<Layer> {
        &WindowStates::<Self>::get(window, cx)
            .expect(ROOT_MISSING)
            .read(cx)
            .dialogs
    }

    fn open(&mut self, layer: Layer, window: &mut Window, cx: &mut Context<Self>) -> DialogId {
        let id = self.dialogs.open_dialog(layer, window, cx);
        cx.notify();
        id
    }

    fn push(&mut self, note: Notification, window: &mut Window, cx: &mut Context<Self>) {
        let id = note.notification_id().unwrap_or_else(|| {
            self.next_unnamed += 1;
            (
                TypeId::of::<Unnamed>(),
                ElementId::Integer(self.next_unnamed),
            )
        });
        let note = note.filed(id.clone());
        let settings = notification_settings(cx);
        let delivery = note.delivery_in(&settings);
        if delivery.includes_system()
            && let Some((title, body)) = note.system_words()
        {
            let (shown, click) = (id.clone(), note.click());
            saseon_kit::system_notification::post(
                id.clone(),
                title,
                body,
                Rc::new(move |window, cx| {
                    let shown = shown.clone();
                    Layers::update(window, cx, |layers, window, cx| {
                        layers.dismiss(|id| *id == shown, window, cx);
                    });
                    if let Some(click) = &click {
                        click(&ClickEvent::default(), window, cx);
                    }
                }),
                window,
                cx,
            );
        }
        if !delivery.includes_in_app() {
            return;
        }
        let options = ToastOptions {
            timeout: note.hides_by_itself().then_some(AUTOHIDE),
        };
        // One that takes another's place takes the focus from it too.
        let focus = self
            .toasts
            .get(&id)
            .and_then(|replaced| replaced.read(cx).focus())
            .unwrap_or_else(|| cx.focus_handle());
        let note = cx.new(|_| note);
        note.update(cx, |note, _| {
            note.set_phase(ToastTransitionStatus::Starting);
            note.set_focus(focus);
        });
        let asked = id.clone();
        let ask = cx.subscribe_in(
            &note,
            window,
            move |layers, _, _: &DismissRequest, window, cx| {
                let asked = asked.clone();
                layers.dismiss(move |id| *id == asked, window, cx);
            },
        );
        self.asks.retain(|(shown, _)| *shown != id);
        self.asks.push((id.clone(), ask));
        let now = cx.background_executor().now();
        self.toasts.push(id, note, options, now);
        self.advance_from_now(window, cx);
        cx.notify();
    }

    /// Starts each toast `matches` on its way out. Notifies if one was shown.
    fn dismiss(
        &mut self,
        matches: impl Fn(&NotificationId) -> bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        let ids: Vec<NotificationId> = self
            .toasts
            .iter()
            .map(|(id, _, _)| id.clone())
            .filter(|id| matches(id))
            .collect();
        saseon_kit::system_notification::dismiss(window.window_handle().window_id(), &matches, cx);
        let mut changed = false;
        let mut had_focus = false;
        for id in ids {
            if self.toasts.dismiss(&id, now) {
                changed = true;
                if let Some(note) = self.toasts.get(&id) {
                    had_focus |= note.read(cx).has_focus(window, cx);
                    note.update(cx, |note, cx| {
                        note.set_phase(ToastTransitionStatus::Ending);
                        cx.notify();
                    });
                }
            }
        }
        if had_focus {
            match self
                .before_toasts
                .as_ref()
                .and_then(WeakFocusHandle::upgrade)
            {
                Some(before) => window.focus(&before, cx),
                None => window.blur(cx),
            }
        }
        if changed {
            self.advance_from_now(window, cx);
            cx.notify();
        }
    }

    /// Runs the toasts' clock until no toast is coming, going or counting down: it moves each through its phases,
    /// and stops a toast's countdown while the pointer or the focus holds the stack open.
    fn advance_from_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.advancing {
            return;
        }
        self.advancing = true;
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(ADVANCE).await;
                let running = this.update_in(cx, |this, window, cx| {
                    let now = cx.background_executor().now();
                    let expanded = if notification_settings(cx).expanded {
                        this.stacks.iter().any(|stack| {
                            stack.hovered.get() || stack.focus.contains_focused(window, cx)
                        })
                    } else {
                        this.stacks.iter().any(|stack| stack.state.is_expanded())
                    };
                    let changes = this.toasts.advance(now, expanded);
                    for (ids, phase) in [
                        (&changes.presented, ToastTransitionStatus::Present),
                        (&changes.ending, ToastTransitionStatus::Ending),
                    ] {
                        for id in ids {
                            if let Some(note) = this.toasts.get(id) {
                                note.update(cx, |note, cx| {
                                    note.set_phase(phase);
                                    cx.notify();
                                });
                            }
                        }
                    }
                    for (id, note) in changes.removed {
                        this.asks.retain(|(shown, _)| *shown != id);
                        // `on_close` may push or take away notifications itself, so it runs once this is done.
                        if let Some(closed) = note.read(cx).closed() {
                            window.defer(cx, move |window, cx| closed(window, cx));
                        }
                    }
                    if changes.changed {
                        cx.notify();
                    }
                    this.advancing = this.toasts.iter().any(|(_, note, status)| {
                        status != ToastTransitionStatus::Present || note.read(cx).hides_by_itself()
                    });
                    this.advancing
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for Layers {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let dialogs = self.dialogs.dialogs().to_vec();
        let stacks = self.stacks(window, cx);
        let count = dialogs.len();
        div()
            .absolute()
            .inset_0()
            .children(dialogs.into_iter().enumerate().map(|(index, active)| {
                let layer = (index, index + 1 == count);
                let id = active.id();
                let focus = active.focus_handle().clone();
                let first = active.take_first_frame();
                let layers = this.clone();
                let close: Close = Rc::new(move |window, cx| {
                    layers.update(cx, |layers, cx| {
                        if layers.dialogs.close_dialog_by_id(id, window, cx) {
                            cx.notify();
                        }
                    });
                });
                let drawn = match active.builder() {
                    Layer::Dialog(build) => {
                        let dialog = Dialog::new(cx);
                        build(dialog, window, cx)
                            .hosted(focus, first, close, layer)
                            .into_any_element()
                    }
                    Layer::Alert(build) => build(AlertDialog::new(cx), window, cx)
                        .hosted(focus, close, layer)
                        .into_any_element(),
                    Layer::Sheet(build, placement, motion) => {
                        let sheet = Sheet::new(window, cx);
                        build(sheet, window, cx)
                            .hosted(focus, close, *placement, motion.clone())
                            .into_any_element()
                    }
                };
                div()
                    .id(("dialog-instance", id.0))
                    .absolute()
                    .inset_0()
                    .child(drawn)
            }))
            .children(crate::input::touch::over_text(window, cx))
            .children(stacks.into_iter().map(|stack| {
                // Drawn after the dialogs, which the behaviour layer's host defers, so a toast stays over the scrim.
                deferred(stack).with_priority(NOTIFICATION_PRIORITY)
            }))
    }
}

/// The notifications that stand at one place.
type Group = (Anchor, Vec<(NotificationId, Entity<Notification>)>);

impl Layers {
    /// The stack of each place a notification shown stands at, with the newest the theme's settings let show.
    fn stacks(&mut self, window: &Window, cx: &mut Context<Self>) -> Vec<gpui::AnyElement> {
        if self.toasts.is_empty() {
            self.stacks.clear();
            return Vec::new();
        }
        // Drawn again whenever the focus moves, so this is what had it last.
        if !self
            .stacks
            .iter()
            .any(|stack| stack.focus.contains_focused(window, cx))
        {
            self.before_toasts = window.focused(cx).map(|focused| focused.downgrade());
        }
        let settings = notification_settings(cx);
        let mut groups: Vec<Group> = Vec::new();
        for (id, note, _) in self.toasts.visible(settings.max_items) {
            let anchor = note.read(cx).placement_in(&settings);
            match groups.iter_mut().find(|(at, _)| *at == anchor) {
                Some((_, notes)) => notes.push((id.clone(), note.clone())),
                None => groups.push((anchor, vec![(id.clone(), note.clone())])),
            }
        }
        let viewport = window.viewport_size();
        let margins = settings.margins;
        self.stacks
            .retain(|stack| groups.iter().any(|(at, _)| *at == stack.anchor));
        let width = settings
            .width
            .min((viewport.width - margins.left - margins.right).max(px(0.)));
        groups
            .into_iter()
            .map(|(anchor, notes)| {
                let index = self
                    .stacks
                    .iter()
                    .position(|stack| stack.anchor == anchor)
                    .unwrap_or_else(|| {
                        self.stacks.push(Stack {
                            anchor,
                            state: ToastStackState::default(),
                            focus: cx.focus_handle(),
                            hovered: Rc::default(),
                        });
                        self.stacks.len() - 1
                    });
                let host = &self.stacks[index];
                let centre_x = (viewport.width - width) / 2.;
                let place = |style: gpui::StyleRefinement| {
                    let stack = style.absolute().w(width);
                    match anchor {
                        Anchor::TopLeft => stack.top(margins.top).left(margins.left),
                        Anchor::TopCenter => stack.top(margins.top).left(centre_x),
                        Anchor::BottomLeft => stack.bottom(margins.bottom).left(margins.left),
                        Anchor::BottomCenter => stack.bottom(margins.bottom).left(centre_x),
                        Anchor::BottomRight => stack.bottom(margins.bottom).right(margins.right),
                        Anchor::LeftCenter => stack.top(viewport.height / 2.).left(margins.left),
                        Anchor::RightCenter => stack.top(viewport.height / 2.).right(margins.right),
                        Anchor::TopRight => stack.top(margins.top).right(margins.right),
                    }
                };
                if settings.expanded {
                    use gpui::StatefulInteractiveElement as _;
                    let hovered = host.hovered.clone();
                    let room = (viewport.height - margins.top - margins.bottom).max(px(0.));
                    return div()
                        .id(stack_id(anchor))
                        .track_focus(&host.focus)
                        .on_hover(move |over, _, _| hovered.set(*over))
                        .occlude()
                        .flex()
                        .flex_col()
                        .gap(px(NOTIFICATION_GAP.px()))
                        .max_h(room)
                        .overflow_y_scroll()
                        .refine_style(&place(gpui::StyleRefinement::default()))
                        .children(
                            notes
                                .into_iter()
                                .map(|(_, note)| div().flex_none().child(note)),
                        )
                        .into_any_element();
                }
                host.hovered.set(false);
                notes
                    .into_iter()
                    .fold(
                        ToastStack::new(stack_id(anchor), host.state.clone()),
                        |stack, (id, note)| stack.item(format!("{id:?}"), note),
                    )
                    .motion(motion())
                    .placement(anchor)
                    .focus_handle(host.focus.clone())
                    .occlude()
                    .refine_style(&place(gpui::StyleRefinement::default()))
                    .into_any_element()
            })
            .collect()
    }
}

/// The theme's notification settings, or the default ones in an app that set no theme.
fn notification_settings(cx: &App) -> crate::notification::NotificationSettings {
    cx.try_global::<crate::theme::Theme>()
        .map_or_default(|theme| theme.notification)
}

/// The id a place's stack is drawn under, the same while the place has notifications, so none comes in again.
fn stack_id(anchor: Anchor) -> ElementId {
    let index = match anchor {
        Anchor::TopLeft => 0,
        Anchor::TopCenter => 1,
        Anchor::BottomLeft => 3,
        Anchor::BottomCenter => 4,
        Anchor::BottomRight => 5,
        Anchor::LeftCenter => 6,
        Anchor::RightCenter => 7,
        Anchor::TopRight => return "notifications".into(),
    };
    ElementId::NamedInteger("notifications".into(), index)
}

/// Whether a dialog is open over `window`; false for a window with no layers.
pub(crate) fn has_active_dialog(window: &Window, cx: &App) -> bool {
    WindowStates::<Layers>::get(window, cx)
        .is_some_and(|layers| layers.read(cx).dialogs.has_active_dialog())
}

/// Opens dialogs and notifications over a window, as GPUI Kit's `WindowExt` does. The window must have been opened by
/// [`open_window`](crate::open_window) after [`init`](crate::init); each call stops otherwise.
pub trait WindowExt: Sized {
    /// Opens a [`Dialog`] over the window and the dialogs already open, and gives its frame the focus. `build` is
    /// handed one with nothing in it yet and gives it back as it should look: its [`Dialog::title`], its body and its
    /// commands. It runs each time the layer is drawn while the dialog is open, so it creates nothing that should last:
    /// make an input's state before and capture it.
    ///
    /// The close button, Escape and a press on the scrim run [`Dialog::on_cancel`], Return [`Dialog::on_ok`]; each
    /// closes the dialog when it returns true, as it does unless told, then runs [`Dialog::on_close`]. A command closes
    /// it with [`Self::close_dialog`]. When it closes, the focus goes back to what had it.
    fn open_dialog<F>(&mut self, cx: &mut App, build: F) -> DialogId
    where
        F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static;

    /// Opens an [`AlertDialog`] over the window, on the scrim, and gives it the focus. `build` is handed a new one, as
    /// for [`Self::open_dialog`]. Either answer runs its callback, which says whether the dialog closes; a press on the
    /// scrim does not answer it.
    fn open_alert_dialog<F>(&mut self, cx: &mut App, build: F) -> DialogId
    where
        F: Fn(AlertDialog, &mut Window, &mut App) -> AlertDialog + 'static;

    /// Whether a dialog is open over the window.
    fn has_active_dialog(&mut self, cx: &mut App) -> bool;

    /// The identity of the topmost dialog, including a sheet on the same stack.
    fn active_dialog(&self, cx: &App) -> Option<DialogId>;

    /// Opens a [`Sheet`] along the window's right edge, as [`Self::open_sheet_at`] does.
    fn open_sheet<F>(&mut self, cx: &mut App, build: F)
    where
        F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    {
        self.open_sheet_at(Placement::Right, cx, build);
    }

    /// Opens a [`Sheet`] along the window's `placement` edge, over the dialogs open, and gives it the focus. `build`
    /// runs each time the layer is drawn, as for [`Self::open_dialog`]. Its close button, Escape and a press on the
    /// veil close it, and the focus goes back to what had it.
    fn open_sheet_at<F>(&mut self, placement: Placement, cx: &mut App, build: F)
    where
        F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static;

    /// Whether a sheet is open over the window.
    fn has_active_sheet(&mut self, cx: &mut App) -> bool;

    /// Closes the newest sheet and the dialogs opened over it. A [`Sheet::slide`] sheet remains
    /// active until it has left the window.
    fn close_sheet(&mut self, cx: &mut App);

    /// Closes the newest dialog, and gives the focus back to what had it when it opened.
    fn close_dialog(&mut self, cx: &mut App);

    /// Closes the dialog `id`, even with others over it; the focus stays where it is unless it is the newest.
    fn close_dialog_by_id(&mut self, id: DialogId, cx: &mut App);

    /// Closes every dialog, and gives the focus back to what had it when the first opened.
    fn close_all_dialogs(&mut self, cx: &mut App);

    /// Shows `note` at the window's top right, over the ones shown before, in place of one filed under the same
    /// [`Notification::id`]. It goes away after five seconds unless it was told not to ([`Notification::autohide`]).
    fn push_notification(&mut self, note: impl Into<Notification>, cx: &mut App);

    /// Takes away every notification filed under `T`, with [`Notification::id`] or [`Notification::id1`].
    fn remove_notification<T: Sized + 'static>(&mut self, cx: &mut App);

    /// Takes away the notification filed under `T` and `key` with [`Notification::id1`].
    fn remove_notification1<T: Sized + 'static>(&mut self, key: impl Into<ElementId>, cx: &mut App);

    /// The notifications currently shown, in stack order.
    fn notifications(&self, cx: &App) -> Vec<Entity<Notification>>;

    /// Takes away every notification.
    fn clear_notifications(&mut self, cx: &mut App);

    /// The input that has the focus in the window, whichever kind it is, as GPUI Kit's.
    fn focused_input(&mut self, cx: &mut App) -> Option<crate::input::AnyInputState>;

    /// Whether an input has the focus in the window, as GPUI Kit's.
    fn has_focused_input(&mut self, cx: &mut App) -> bool;
}

impl WindowExt for Window {
    fn focused_input(&mut self, cx: &mut App) -> Option<crate::input::AnyInputState> {
        saseon_kit::any_input::focused(self, cx)
    }

    fn has_focused_input(&mut self, cx: &mut App) -> bool {
        self.focused_input(cx).is_some()
    }

    fn open_dialog<F>(&mut self, cx: &mut App, build: F) -> DialogId
    where
        F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    {
        Layers::update(self, cx, |layers, window, cx| {
            layers.open(Layer::Dialog(Rc::new(build)), window, cx)
        })
    }

    fn open_alert_dialog<F>(&mut self, cx: &mut App, build: F) -> DialogId
    where
        F: Fn(AlertDialog, &mut Window, &mut App) -> AlertDialog + 'static,
    {
        Layers::update(self, cx, |layers, window, cx| {
            layers.open(Layer::Alert(Rc::new(build)), window, cx)
        })
    }

    fn has_active_dialog(&mut self, cx: &mut App) -> bool {
        Layers::read(self, cx).has_active_dialog()
    }

    fn active_dialog(&self, cx: &App) -> Option<DialogId> {
        let layers = WindowStates::<Layers>::get(self, cx)?;
        layers
            .read(cx)
            .dialogs
            .dialogs()
            .last()
            .map(saseon_kit::window_layers::ActiveDialog::id)
    }

    fn open_sheet_at<F>(&mut self, placement: Placement, cx: &mut App, build: F)
    where
        F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    {
        Layers::update(self, cx, |layers, window, cx| {
            layers.open(
                Layer::Sheet(Rc::new(build), placement, SheetMotion::default()),
                window,
                cx,
            );
        });
    }

    fn has_active_sheet(&mut self, cx: &mut App) -> bool {
        Layers::read(self, cx)
            .dialogs()
            .iter()
            .any(|layer| matches!(layer.builder(), Layer::Sheet(..)))
    }

    fn close_sheet(&mut self, cx: &mut App) {
        Layers::update(self, cx, |layers, window, cx| {
            let dialogs = layers.dialogs.dialogs();
            let Some((at, motion)) =
                dialogs
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(at, layer)| match layer.builder() {
                        Layer::Sheet(_, _, motion) => Some((at, motion)),
                        Layer::Dialog(_) | Layer::Alert(_) => None,
                    })
            else {
                return;
            };
            // Close everything above it now. A sliding sheet restores focus after its last frame.
            let first = at + usize::from(motion.begin_close(cx));
            let ids: Vec<DialogId> = dialogs[first..]
                .iter()
                .map(saseon_kit::window_layers::ActiveDialog::id)
                .collect();
            for id in ids.into_iter().rev() {
                layers.dialogs.close_dialog_by_id(id, window, cx);
            }
            cx.notify();
        });
    }

    fn close_dialog(&mut self, cx: &mut App) {
        Layers::update(self, cx, |layers, window, cx| {
            if layers.dialogs.close_dialog(window, cx) {
                cx.notify();
            }
        });
    }

    fn close_dialog_by_id(&mut self, id: DialogId, cx: &mut App) {
        Layers::update(self, cx, |layers, window, cx| {
            if layers.dialogs.close_dialog_by_id(id, window, cx) {
                cx.notify();
            }
        });
    }

    fn close_all_dialogs(&mut self, cx: &mut App) {
        Layers::update(self, cx, |layers, window, cx| {
            if layers.dialogs.close_all_dialogs(window, cx) {
                cx.notify();
            }
        });
    }

    fn push_notification(&mut self, note: impl Into<Notification>, cx: &mut App) {
        let note = note.into();
        Layers::update(self, cx, |layers, window, cx| layers.push(note, window, cx));
    }

    fn remove_notification<T: Sized + 'static>(&mut self, cx: &mut App) {
        let kind = TypeId::of::<T>();
        Layers::update(self, cx, |layers, window, cx| {
            layers.dismiss(|id| id.0 == kind, window, cx);
        });
    }

    fn remove_notification1<T: Sized + 'static>(
        &mut self,
        key: impl Into<ElementId>,
        cx: &mut App,
    ) {
        let id = (TypeId::of::<T>(), key.into());
        Layers::update(self, cx, |layers, window, cx| {
            layers.dismiss(|shown| *shown == id, window, cx);
        });
    }

    fn notifications(&self, cx: &App) -> Vec<Entity<Notification>> {
        let Some(layers) = WindowStates::<Layers>::get(self, cx) else {
            return Vec::new();
        };
        layers
            .read(cx)
            .toasts
            .visible(notification_settings(cx).max_items)
            .map(|(_, note, _)| note.clone())
            .collect()
    }

    fn clear_notifications(&mut self, cx: &mut App) {
        Layers::update(self, cx, |layers, window, cx| {
            layers.dismiss(|_| true, window, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{
        ClickEvent, Context, FocusHandle, Render, Role, StatefulInteractiveElement as _,
        TestAppContext, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::button::{Button, ButtonVariant, ButtonVariants as _};
    use crate::icon::IconName;
    use crate::notification::NotificationType;
    use crate::styled::ThemeStyled as _;
    use crate::switch::Switch;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{ActiveTheme as _, Fill, Scheme, Theme, ThemeMode};
    use gpui::prelude::FluentBuilder as _;

    /// The window behind the layers: the ground and a button that opens what the test asks, which it keeps the
    /// focus handle of.
    struct Behind {
        inline: Option<fn(Dialog) -> Dialog>,
        opener: FocusHandle,
        ran: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Behind {
        fn new(cx: &mut Context<Self>) -> Self {
            Self {
                inline: None,
                opener: cx.focus_handle(),
                ran: Rc::default(),
            }
        }
    }

    impl Render for Behind {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            let ran = self.ran.clone();
            div()
                .relative()
                .size_full()
                .fill(Fill::Ground, &theme)
                .child(
                    div().id("behind").role(Role::Group).p(px(10.)).child(
                        Button::new("open")
                            .label("Settings")
                            .track_focus(&self.opener)
                            .on_click(move |_, window, cx| {
                                ran.borrow_mut().push("open");
                                let ran = ran.clone();
                                window.open_dialog(cx, move |dialog, _, _| settings(dialog, &ran));
                            }),
                    ),
                )
                .when_some(self.inline, |root, inline| {
                    root.child(inline(Dialog::new(cx)))
                })
        }
    }

    /// The settings dialog of `dialog.rs`'s test, as an app builds it to open it over the window.
    fn settings(dialog: Dialog, ran: &Rc<RefCell<Vec<&'static str>>>) -> Dialog {
        let (save, confirm) = (ran.clone(), ran.clone());
        dialog
            .title("Settings")
            .note("1.2.0")
            .detail("For this computer")
            .width(320.)
            .on_ok(move |_, _, _| {
                confirm.borrow_mut().push("confirm");
                true
            })
            .child(Switch::new("Keep downloads").on_change(|_, _, _| {}))
            .action(
                Button::new("cancel")
                    .label("Cancel")
                    .ghost()
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            )
            .action(
                Button::new("save")
                    .label("Save")
                    .plate()
                    .on_click(move |_, window, cx| {
                        save.borrow_mut().push("save");
                        window.close_dialog(cx);
                    }),
            )
    }

    fn opened(cx: &mut TestAppContext) -> (Entity<Behind>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        let (behind, window) = test::open(cx, |_, cx| Behind::new(cx));
        window.simulate_resize(size(px(480.), px(360.)));
        window.run_until_parked();
        (behind, window)
    }

    fn focused(window: &mut VisualTestContext) -> Option<String> {
        test::a11y_tree(window)
            .lines()
            .find(|line| line.ends_with("focused"))
            .map(|line| line.trim().to_owned())
    }

    fn press(window: &mut VisualTestContext, keys: &str) {
        window.update(|window, cx| window.press(keys, cx));
        window.run_until_parked();
    }

    /// A dialog opened over the window takes the focus, keeps Tab and Shift-Tab inside, and gives the focus back to
    /// the button that opened it when Escape closes it; its commands close it with `close_dialog`.
    #[gpui::test]
    fn a_dialog_over_the_window_keeps_the_keys_and_gives_the_focus_back(cx: &mut TestAppContext) {
        let (behind, mut window) = opened(cx);
        // The keyboard reaches the button and opens the dialog.
        press(&mut window, "tab");
        assert_eq!(
            focused(&mut window).as_deref(),
            Some("Button \"Settings\"  on_action=Click,Focus  focused")
        );
        test::marks();
        press(&mut window, "space");
        assert!(window.update(WindowExt::has_active_dialog));
        let mut stops = Vec::new();
        for _ in 0..5 {
            press(&mut window, "tab");
            stops.extend(focused(&mut window));
        }
        press(&mut window, "shift-tab");
        stops.extend(focused(&mut window));
        insta::assert_snapshot!("tab_round", stops.join("\n"));
        insta::assert_snapshot!(
            "structure_open",
            format!(
                "{}\n{}\n{}",
                test::a11y_tree(&mut window),
                test::marks(),
                test::boxes(&mut window, &["dialog", "dialog-close", "cancel", "save"])
            )
        );
        // Escape closes it, and the button that opened it has the focus again.
        press(&mut window, "escape");
        assert!(!window.update(WindowExt::has_active_dialog));
        let opener = behind.read_with(&window, |behind, _| behind.opener.clone());
        assert!(window.update(|window, _| opener.is_focused(window)));
        // Return runs the default command wherever the focus is in it, here on Cancel, and the command closes it.
        press(&mut window, "space");
        press(&mut window, "tab");
        press(&mut window, "tab");
        press(&mut window, "tab");
        press(&mut window, "enter");
        assert!(!window.update(WindowExt::has_active_dialog));
        // A press on the scrim closes it; the close button too.
        press(&mut window, "space");
        window.simulate_click(gpui::point(px(5.), px(5.)), gpui::Modifiers::none());
        window.run_until_parked();
        assert!(!window.update(WindowExt::has_active_dialog));
        press(&mut window, "space");
        let close = window.debug_bounds("dialog-close").expect("drawn").center();
        window.simulate_click(close, gpui::Modifiers::none());
        window.run_until_parked();
        assert!(!window.update(WindowExt::has_active_dialog));
        let ran = behind.read_with(&window, |behind, _| behind.ran.borrow().clone());
        assert_eq!(ran, ["open", "open", "confirm", "open", "open"]);
    }

    /// Opened over the window, a dialog draws the same frame as the same dialog an app draws over its view.
    #[test]
    fn a_dialog_over_the_window_draws_as_one_in_the_view() {
        let draw = |hosted: bool| {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
            let opening = ran.clone();
            scene.draw_after(
                size(px(400.), px(300.)),
                move |_, cx| {
                    cx.new(|cx| {
                        let mut behind = Behind::new(cx);
                        if !hosted {
                            behind.inline = Some(|dialog| {
                                settings(dialog, &Rc::default()).on_close(|_, _, _| {})
                            });
                        }
                        behind
                    })
                },
                move |window, cx| {
                    if hosted {
                        window.open_dialog(cx, move |dialog, _, _| settings(dialog, &opening));
                    }
                },
            )
        };
        assert_eq!(draw(true), draw(false));
    }

    /// An alert over the window: on the scrim, with the focus inside, Return answers it and it closes.
    #[gpui::test]
    fn an_alert_over_the_window_answers_and_closes(cx: &mut TestAppContext) {
        let (behind, mut window) = opened(cx);
        let ran = behind.read_with(&window, |behind, _| behind.ran.clone());
        let ask = |window: &mut VisualTestContext, ran: &Rc<RefCell<Vec<&'static str>>>| {
            let (ok, cancel) = (ran.clone(), ran.clone());
            window.update(|window, cx| {
                window.open_alert_dialog(cx, move |alert, _, _| {
                    let (ok, cancel) = (ok.clone(), cancel.clone());
                    alert
                        .icon(IconName::Trash)
                        .title("Remove this one?")
                        .description("This only changes the example.")
                        .ok_text("Remove")
                        .ok_variant(ButtonVariant::Danger)
                        .confirm()
                        .on_ok(move |_: &ClickEvent, _, _| {
                            ok.borrow_mut().push("ok");
                            true
                        })
                        .on_cancel(move |_: &ClickEvent, _, _| {
                            cancel.borrow_mut().push("cancel");
                            true
                        })
                });
            });
            window.run_until_parked();
        };
        test::marks();
        ask(&mut window, &ran);
        insta::assert_snapshot!(
            "alert_open",
            format!(
                "{}\n{}\n{}",
                test::a11y_tree(&mut window),
                test::marks(),
                test::boxes(&mut window, &["ask", "ask-cancel", "ask-yes"])
            )
        );
        // A press beside it does nothing.
        window.simulate_click(gpui::point(px(5.), px(5.)), gpui::Modifiers::none());
        window.run_until_parked();
        assert!(window.update(WindowExt::has_active_dialog));
        press(&mut window, "enter");
        assert!(!window.update(WindowExt::has_active_dialog));
        ask(&mut window, &ran);
        press(&mut window, "tab");
        press(&mut window, "escape");
        assert!(!window.update(WindowExt::has_active_dialog));
        assert_eq!(*ran.borrow(), ["ok", "cancel"]);
    }

    /// The danger alert over the window, in both looks.
    #[test]
    fn the_alert_over_the_window_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(480.), px(300.)),
                |_, cx| cx.new(Behind::new),
                |window, cx| {
                    window.open_alert_dialog(cx, |alert, _, _| {
                        alert
                            .icon(IconName::Trash)
                            .title("Remove this one?")
                            .description("This only changes the example.")
                            .ok_text("Remove")
                            .ok_variant(ButtonVariant::Danger)
                            .confirm()
                            .on_ok(|_: &ClickEvent, _, _| true)
                    });
                },
            );
            insta::assert_snapshot!(format!("alert_scene_{name}"), frame);
        }
    }

    struct Copied;

    fn copied(lines: &'static str) -> Notification {
        Notification::new()
            .icon(IconName::Copy)
            .accessibility_label(format!("Copied {lines} lines"))
            .part("Copied")
            .part(format!("{lines} lines"))
    }

    /// Lets `time` pass in the window, a tick of the toasts' clock at a time, as a running app would.
    fn pass(window: &mut gpui::VisualTestContext, time: Duration) {
        let mut passed = Duration::ZERO;
        while passed < time {
            window.executor().advance_clock(ADVANCE);
            window.run_until_parked();
            passed += ADVANCE;
        }
    }

    /// How long a toast takes to go once it is told to, with a tick to spare.
    fn going() -> Duration {
        motion().exit_duration + ADVANCE
    }

    /// Notifications stand at the top right, the newest first; one under the same id takes the other's place, and they
    /// go away after five seconds unless told not to.
    #[gpui::test]
    fn notifications_stack_at_the_top_right_and_go_away(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.update(|window, cx| {
            window.push_notification(copied("12").id::<Copied>(), cx);
            window.push_notification(
                Notification::new()
                    .icon(IconName::Info)
                    .accessibility_label("Saved")
                    .part("Saved")
                    .autohide(false),
                cx,
            );
            window.push_notification(copied("3").id::<Copied>(), cx);
        });
        pass(&mut window, motion().duration + ADVANCE);
        insta::assert_snapshot!("notifications", test::a11y_tree(&mut window));
        pass(&mut window, AUTOHIDE + going());
        let tree = test::a11y_tree(&mut window);
        assert!(!tree.contains("Copied"), "{tree}");
        assert!(tree.contains("Saved"), "{tree}");
        window.update(|window, cx| {
            window.push_notification(copied("1").id1::<Copied>("one"), cx);
            window.push_notification(copied("2").id1::<Copied>("two"), cx);
            window.remove_notification1::<Copied>("one", cx);
        });
        pass(&mut window, going());
        let tree = test::a11y_tree(&mut window);
        assert!(
            !tree.contains("Copied 1 lines") && tree.contains("Copied 2 lines"),
            "{tree}"
        );
        window.update(WindowExt::remove_notification::<Copied>);
        pass(&mut window, going());
        assert!(!test::a11y_tree(&mut window).contains("Copied"));
        window.update(WindowExt::clear_notifications);
        pass(&mut window, going());
        assert!(!test::a11y_tree(&mut window).contains("Saved"));
    }

    /// GPUI Kit's notifications: words alone, a type with its words, a title over a message; each read by its words,
    /// at its place, as many as the theme lets show.
    #[gpui::test]
    fn kits_notifications_are_read_by_their_words_where_the_theme_puts_them(
        cx: &mut TestAppContext,
    ) {
        let (_, mut window) = opened(cx);
        window.update(|window, cx| {
            window.push_notification("This is a notification.", cx);
            window.push_notification((NotificationType::Success, "Payment received."), cx);
            window.push_notification(
                Notification::error("Check your connection.")
                    .title("Request failed")
                    .placement(Anchor::BottomLeft),
                cx,
            );
        });
        pass(&mut window, motion().duration + ADVANCE);
        insta::assert_snapshot!(
            "kit_notifications",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["toast-title", "toast-message"])
            )
        );
        let failed = window
            .debug_bounds("toast-title")
            .expect("the error's title is drawn");
        assert!(
            f32::from(failed.origin.x) < 100. && f32::from(failed.origin.y) > 200.,
            "the error stands at the bottom left: {failed:?}"
        );
        // One shown at a time: the newest.
        window.update(|_, cx| Theme::update(cx, |theme| theme.notification.max_items = 1));
        window.update(|window, cx| window.push_notification("The newest.", cx));
        pass(&mut window, motion().duration + ADVANCE);
        let tree = test::a11y_tree(&mut window);
        assert!(
            tree.contains("The newest.") && !tree.contains("Payment"),
            "{tree}"
        );
    }

    /// Tab goes on to a notification after everything in the window, then to its close button, and it waits while it has
    /// the focus. Space and Return press it once, Escape closes it from anywhere in it, and what had the focus before has
    /// it again.
    #[gpui::test]
    fn the_keyboard_reaches_a_notification(cx: &mut TestAppContext) {
        let (behind, mut window) = opened(cx);
        let opener = behind.read_with(&window, |behind, _| behind.opener.clone());
        let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        let push = |window: &mut VisualTestContext| {
            let click = ran.clone();
            window.update(|window, cx| {
                window.push_notification(
                    Notification::info("Press me.")
                        .on_click(move |_, _, _| click.borrow_mut().push("click")),
                    cx,
                );
            });
            pass(window, motion().duration + ADVANCE);
        };
        push(&mut window);
        press(&mut window, "tab");
        assert!(window.update(|window, _| opener.is_focused(window)));
        press(&mut window, "tab");
        // It waits, so its place is still in the tree once its time is over.
        pass(&mut window, AUTOHIDE + going());
        insta::assert_snapshot!(
            "notification_focused",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["toast", "toast-close", "focus-ring"])
            )
        );
        press(&mut window, "tab");
        assert_eq!(
            focused(&mut window).as_deref(),
            Some("Button \"Close\"  on_action=Click,Focus  focused")
        );
        press(&mut window, "shift-tab");
        for keys in ["space", "enter"] {
            press(&mut window, keys);
            assert!(window.update(|window, _| opener.is_focused(window)));
            // On its way out it is no stop, so Tab stays in the window.
            press(&mut window, "tab");
            assert!(window.update(|window, _| opener.is_focused(window)));
            pass(&mut window, going());
            assert!(!test::a11y_tree(&mut window).contains("Press me."));
            push(&mut window);
            press(&mut window, "tab");
        }
        press(&mut window, "tab");
        press(&mut window, "escape");
        pass(&mut window, going());
        assert!(!test::a11y_tree(&mut window).contains("Press me."));
        assert!(window.update(|window, _| opener.is_focused(window)));
        assert_eq!(*ran.borrow(), ["click", "click"]);
    }

    /// A notification that takes another's place takes the focus from it, and one pressed twice runs its press once.
    #[gpui::test]
    fn a_notification_keeps_the_focus_of_the_one_it_replaces(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        let push = |window: &mut VisualTestContext, words: &'static str| {
            let click = ran.clone();
            window.update(|window, cx| {
                window.push_notification(
                    Notification::info(words)
                        .id::<Copied>()
                        .on_click(move |_, _, _| click.borrow_mut().push(words)),
                    cx,
                );
            });
            pass(window, motion().duration + ADVANCE);
        };
        push(&mut window, "First.");
        press(&mut window, "tab");
        press(&mut window, "tab");
        push(&mut window, "Second.");
        assert_eq!(
            focused(&mut window).as_deref(),
            Some("Alert \"Second.\"  on_action=Click,Focus  focused")
        );
        let toast = window.debug_bounds("toast").expect("the toast is drawn");
        window.simulate_click(toast.center(), gpui::Modifiers::none());
        window.simulate_click(toast.center(), gpui::Modifiers::none());
        assert_eq!(*ran.borrow(), ["Second."]);
    }

    /// A press on a notification runs `on_click` and closes it; its action closes it with `dismiss`; `on_close` runs
    /// once each has gone.
    #[gpui::test]
    fn a_notification_answers_its_press_and_its_action(cx: &mut TestAppContext) {
        struct Pressed;
        struct Acted;
        let (_, mut window) = opened(cx);
        let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        let (click, closed, acted, gone) = (ran.clone(), ran.clone(), ran.clone(), ran.clone());
        window.update(|window, cx| {
            window.push_notification(
                Notification::info("Press me.")
                    .id::<Pressed>()
                    .on_click(move |_, _, _| click.borrow_mut().push("click"))
                    .on_close(move |_, _| closed.borrow_mut().push("closed")),
                cx,
            );
        });
        pass(&mut window, motion().duration + ADVANCE);
        let toast = window.debug_bounds("toast").expect("the toast is drawn");
        window.simulate_click(toast.center(), gpui::Modifiers::none());
        pass(&mut window, going());
        assert_eq!(*ran.borrow(), ["click", "closed"]);
        window.update(|window, cx| {
            let acted = acted.clone();
            window.push_notification(
                Notification::new()
                    .id::<Acted>()
                    .title("Something went wrong.")
                    .action(move |_, _, cx| {
                        let acted = acted.clone();
                        Button::new("retry").label("Retry").on_click(cx.listener(
                            move |this, _, window, cx| {
                                acted.borrow_mut().push("retry");
                                this.dismiss(window, cx);
                            },
                        ))
                    })
                    .on_close(move |_, _| gone.borrow_mut().push("gone")),
                cx,
            );
        });
        // An action keeps it until it is closed.
        pass(&mut window, AUTOHIDE + going());
        let retry = window.debug_bounds("retry").expect("the action is drawn");
        window.simulate_click(retry.center(), gpui::Modifiers::none());
        pass(&mut window, going());
        assert_eq!(*ran.borrow(), ["click", "closed", "retry", "gone"]);
        assert!(!test::a11y_tree(&mut window).contains("Something"));
    }

    /// What lies under a notification hears nothing of the pointer while it is on the notification.
    #[gpui::test]
    fn a_notification_keeps_the_pointer_from_what_lies_under_it(cx: &mut TestAppContext) {
        struct Under {
            heard: Rc<RefCell<Vec<&'static str>>>,
        }
        impl Render for Under {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let hear = |what: &'static str| {
                    let heard = self.heard.clone();
                    move || heard.borrow_mut().push(what)
                };
                let (moved, pressed, turned) = (hear("moved"), hear("pressed"), hear("turned"));
                div()
                    .id("under")
                    .size_full()
                    .on_mouse_move(move |_, _, _| moved())
                    .on_any_mouse_down(move |_, _, _| pressed())
                    .on_scroll(move |_, _, _| turned())
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let heard = Rc::new(RefCell::new(Vec::new()));
        let under = Under {
            heard: heard.clone(),
        };
        let (_, mut window) = test::open(cx, |_, _| under);
        window.simulate_resize(size(px(480.), px(360.)));
        window.update(|window, cx| {
            window.push_notification(Notification::info("Over it.").autohide(false), cx);
        });
        pass(&mut window, motion().duration + ADVANCE);
        let hears_at = |at: gpui::Point<gpui::Pixels>, window: &mut VisualTestContext| {
            heard.borrow_mut().clear();
            window.simulate_mouse_move(at, None, gpui::Modifiers::none());
            window.simulate_click(at, gpui::Modifiers::none());
            window.simulate_event(gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-10.))),
                ..Default::default()
            });
            heard.borrow().clone()
        };
        let beside = gpui::point(px(40.), px(300.));
        assert_eq!(
            hears_at(beside, &mut window),
            ["moved", "pressed", "turned"]
        );
        let toast = window.debug_bounds("toast").expect("the toast is drawn");
        assert_eq!(hears_at(toast.center(), &mut window), [""; 0]);
    }

    /// Delivered to the system, a notification is posted with its title and message, and no toast is shown.
    #[gpui::test]
    fn a_notification_for_the_system_is_posted_there(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        cx.update(|cx| cx.set_app_identity("dev.saseon.test", "saseon"));
        window.update(|window, cx| {
            window.push_notification(
                Notification::info("Delivered.")
                    .title("Build finished")
                    .system(),
                cx,
            );
        });
        pass(&mut window, motion().duration + ADVANCE);
        let posted = cx.shown_system_notifications();
        assert_eq!(posted.len(), 1);
        assert_eq!(
            (posted[0].title.as_ref(), posted[0].body.as_ref()),
            ("Build finished", "Delivered.")
        );
        assert!(!test::a11y_tree(&mut window).contains("Build finished"));
    }

    /// While the pointer is over the stack, a toast that hides by itself waits: its time runs only while the stack is
    /// closed.
    #[gpui::test]
    fn a_toast_waits_while_the_pointer_is_over_the_stack(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        window.update(|window, cx| window.push_notification(copied("4"), cx));
        pass(&mut window, motion().duration + ADVANCE);
        let toast = window.debug_bounds("toast").expect("the toast is drawn");
        window.simulate_mouse_move(toast.center(), None, gpui::Modifiers::default());
        pass(&mut window, AUTOHIDE + going());
        assert!(test::a11y_tree(&mut window).contains("Copied 4 lines"));
        window.simulate_mouse_move(
            gpui::point(px(4.), px(290.)),
            None,
            gpui::Modifiers::default(),
        );
        pass(&mut window, AUTOHIDE + going());
        assert!(!test::a11y_tree(&mut window).contains("Copied 4 lines"));
    }

    /// Notifications over the window, in the light look.
    #[test]
    fn notifications_over_the_window() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let frame = scene.draw_after(
            size(px(480.), px(300.)),
            |_, cx| cx.new(Behind::new),
            |window, cx| {
                window.push_notification(copied("12"), cx);
                window.push_notification(
                    Notification::new()
                        .icon(IconName::Info)
                        .accessibility_label("Saved")
                        .part("Saved"),
                    cx,
                );
            },
        );
        insta::assert_snapshot!(frame);
    }

    /// Two dialogs: closing the one under the other leaves the focus in the top one, which gives it back where the
    /// first took it from; `close_all_dialogs` closes both.
    #[gpui::test]
    fn dialogs_over_dialogs_give_the_focus_back_in_turn(cx: &mut TestAppContext) {
        let (behind, mut window) = opened(cx);
        let opener = behind.read_with(&window, |behind, _| behind.opener.clone());
        window.update(|window, cx| opener.focus(window, cx));
        let first = window
            .update(|window, cx| window.open_dialog(cx, |dialog, _, _| dialog.title("First")));
        window.run_until_parked();
        window.update(|window, cx| {
            window.open_dialog(cx, |dialog, _, _| dialog.title("Second"));
        });
        window.run_until_parked();
        window.update(|window, cx| window.close_dialog_by_id(first, cx));
        window.run_until_parked();
        assert!(window.update(WindowExt::has_active_dialog));
        assert!(!window.update(|window, _| opener.is_focused(window)));
        window.update(WindowExt::close_dialog);
        window.run_until_parked();
        assert!(window.update(|window, _| opener.is_focused(window)));
        window.update(|window, cx| {
            window.open_dialog(cx, |dialog, _, _| dialog.title("First"));
            window.open_dialog(cx, |dialog, _, _| dialog.title("Second"));
            window.close_all_dialogs(cx);
        });
        window.run_until_parked();
        assert!(!window.update(WindowExt::has_active_dialog));
        assert!(window.update(|window, _| opener.is_focused(window)));
    }
}
