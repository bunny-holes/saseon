// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/root.rs, with the notification ids of
// crates/component/src/notification.rs.
// Changed by saseon: kept the bookkeeping of `WindowState` for dialogs and notifications, as `WindowLayers`, generic
// over what a dialog and a notification are and without its entity or its rendering: saseon's window layers hold it,
// build the dialogs and draw them. `WindowStates` is generic over the entity it finds. Removed the sheet, the focused
// input, the tooltip, menu and touch selection overlays, the text selection scopes, and the exit transitions with
// what waits for them (`closing`, `exit_enabled`, `pending_focus_restore`, `defer_close_dialog`): saseon's dialogs
// close in one frame. A dialog's initial focus stays on its container, which saseon's dialogs track, and a dialog the
// builder gives a field to focus takes it on its first frame (`take_first_frame`). Closing gives the focus back to what
// had it when it is still drawn, and otherwise to the dialog below or to nothing, as Kit's deferred close does.
// Notifications are a list with ids and a stamp for each push, so a timer can expire the one it was set for; Kit's
// stacks, transitions and system delivery are not taken. Wrote the docs again.

//! The bookkeeping of GPUI Kit's window state: the dialogs open over a window, newest last, with where each takes the
//! focus from and gives it back to, and the notifications shown over it.

use std::any::TypeId;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, ElementId, Entity, FocusHandle, Global, WeakEntity, WeakFocusHandle, Window, WindowId,
};

/// One dialog opened over a window, for as long as it is open, wherever it stands among the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DialogId(pub usize);

/// What a notification is found by: a type, and a key among the notifications of that type.
pub type NotificationId = (TypeId, ElementId);

/// A dialog open over the window.
pub struct ActiveDialog<D> {
    id: DialogId,
    focus_handle: FocusHandle,
    /// What had the focus when the dialog opened.
    previous_focused_handle: Option<WeakFocusHandle>,
    builder: D,
    /// Set until the dialog's first frame is built.
    first_frame: Rc<Cell<bool>>,
}

impl<D> ActiveDialog<D> {
    /// The dialog's id, as opening it returned.
    pub fn id(&self) -> DialogId {
        self.id
    }

    /// The handle the dialog's container tracks: it has the focus when the dialog opens.
    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    /// What builds the dialog, each time the layer is built.
    pub fn builder(&self) -> &D {
        &self.builder
    }

    /// Whether this is the dialog's first frame; it is not from the next call on.
    pub fn take_first_frame(&self) -> bool {
        self.first_frame.replace(false)
    }
}

impl<D: Clone> Clone for ActiveDialog<D> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            focus_handle: self.focus_handle.clone(),
            previous_focused_handle: self.previous_focused_handle.clone(),
            builder: self.builder.clone(),
            first_frame: self.first_frame.clone(),
        }
    }
}

/// A notification shown over the window.
struct ActiveNotification<N> {
    id: NotificationId,
    stamp: u64,
    note: N,
}

/// The dialogs and notifications over one window. The entity that holds it notifies when a method says it changed.
pub struct WindowLayers<D, N> {
    dialogs: Vec<ActiveDialog<D>>,
    notifications: Vec<ActiveNotification<N>>,
    next_dialog_id: usize,
    next_stamp: u64,
}

impl<D, N> Default for WindowLayers<D, N> {
    fn default() -> Self {
        Self {
            dialogs: Vec::new(),
            notifications: Vec::new(),
            next_dialog_id: 0,
            next_stamp: 0,
        }
    }
}

/// The type a notification given no id is filed under, each with a key of its own.
struct Unnamed;

impl<D, N> WindowLayers<D, N> {
    /// Nothing over the window.
    pub fn new() -> Self {
        Self::default()
    }

    /// The open dialogs, the newest last, which stands over the rest.
    pub fn dialogs(&self) -> &[ActiveDialog<D>] {
        &self.dialogs
    }

    /// Whether a dialog is open.
    pub fn has_active_dialog(&self) -> bool {
        !self.dialogs.is_empty()
    }

    /// Whether anything is over the window: a dialog or a notification.
    pub fn has_open_layers(&self) -> bool {
        !self.dialogs.is_empty() || !self.notifications.is_empty()
    }

    /// Opens a dialog that `builder` builds, over the others. Its container takes the focus; what had it gets it back
    /// when the dialog closes. Any selected text is let go, so none is left selected under the dialog.
    pub fn open_dialog(&mut self, builder: D, window: &mut Window, cx: &mut App) -> DialogId {
        let previous_focused_handle = window.focused(cx).map(|handle| handle.downgrade());
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        let id = DialogId(self.next_dialog_id);
        self.next_dialog_id += 1;
        self.dialogs.push(ActiveDialog {
            id,
            focus_handle,
            previous_focused_handle,
            builder,
            first_frame: Rc::new(Cell::new(true)),
        });
        gpui_base::TextSelection::clear(window, cx);
        id
    }

    /// Closes the newest dialog and gives the focus back. Says whether a dialog was open.
    pub fn close_dialog(&mut self, window: &mut Window, cx: &mut App) -> bool {
        let Some(dialog) = self.dialogs.pop() else {
            return false;
        };
        self.give_focus_back(dialog.previous_focused_handle, window, cx);
        gpui_base::TextSelection::clear(window, cx);
        true
    }

    /// Closes the dialog `id`, even with others over it. The newest closes as [`Self::close_dialog`] does; one under
    /// others leaves the focus where it is, and the dialog just over it gives the focus back where it would have. Says
    /// whether it was open.
    pub fn close_dialog_by_id(&mut self, id: DialogId, window: &mut Window, cx: &mut App) -> bool {
        let Some(ix) = self.dialogs.iter().position(|dialog| dialog.id == id) else {
            return false;
        };
        if ix + 1 == self.dialogs.len() {
            return self.close_dialog(window, cx);
        }
        let dialog = self.dialogs.remove(ix);
        self.dialogs[ix].previous_focused_handle = dialog.previous_focused_handle;
        gpui_base::TextSelection::clear(window, cx);
        true
    }

    /// Closes every dialog and gives the focus back where the first took it from. Says whether one was open.
    pub fn close_all_dialogs(&mut self, window: &mut Window, cx: &mut App) -> bool {
        if self.dialogs.is_empty() {
            return false;
        }
        let first = self.dialogs.remove(0);
        self.dialogs.clear();
        self.give_focus_back(first.previous_focused_handle, window, cx);
        gpui_base::TextSelection::clear(window, cx);
        true
    }

    /// Gives the focus to `previous` when it is still drawn, else to the dialog now on top, else to nothing: a control
    /// a dialog removed takes no keys.
    fn give_focus_back(
        &self,
        previous: Option<WeakFocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let previous = previous
            .and_then(|handle| handle.upgrade())
            .filter(|handle| handle.is_rendered(window));
        if let Some(handle) = previous.or_else(|| self.modal_focus_container().cloned()) {
            window.focus(&handle, cx);
        } else {
            window.blur(cx);
        }
    }

    /// The container that must keep the focus: the newest dialog's.
    pub fn modal_focus_container(&self) -> Option<&FocusHandle> {
        self.dialogs.last().map(|dialog| &dialog.focus_handle)
    }

    /// Keeps the focus inside the newest dialog when what had it leaves the tree: on the nearest still drawn ancestor
    /// inside the dialog, or on the dialog, so its keys (Escape among them) still reach it. Call it when the window's
    /// focus is lost.
    pub fn restore_modal_focus(&self, window: &mut Window, cx: &mut App) {
        let Some(container) = self.modal_focus_container() else {
            return;
        };
        let target = window
            .focus_lost_restore_target(cx)
            .filter(|target| container.contains(target, window))
            .unwrap_or_else(|| container.clone());
        window.focus(&target, cx);
        // GPUI draws nothing again for focus a focus-lost listener moved.
        window.defer(cx, |window, _| window.refresh());
    }

    /// Shows `note` over the others, in place of the one with the same id. Without an id it is one of its own. Gives
    /// the id it is filed under and the stamp of this push, for [`Self::expire_notification`].
    pub fn push_notification(
        &mut self,
        id: Option<NotificationId>,
        note: N,
    ) -> (NotificationId, u64) {
        let stamp = self.next_stamp;
        self.next_stamp += 1;
        let id = id.unwrap_or_else(|| (TypeId::of::<Unnamed>(), ElementId::Integer(stamp)));
        self.notifications.retain(|shown| shown.id != id);
        self.notifications.push(ActiveNotification {
            id: id.clone(),
            stamp,
            note,
        });
        (id, stamp)
    }

    /// Takes away the notification `id` if it is still the one that push `stamp` showed. Says whether it did.
    pub fn expire_notification(&mut self, id: &NotificationId, stamp: u64) -> bool {
        let before = self.notifications.len();
        self.notifications
            .retain(|shown| !(shown.id == *id && shown.stamp == stamp));
        self.notifications.len() != before
    }

    /// Takes away every notification filed under the type `kind`, whatever its key. Says whether one was shown.
    pub fn remove_notifications_of(&mut self, kind: TypeId) -> bool {
        let before = self.notifications.len();
        self.notifications.retain(|shown| shown.id.0 != kind);
        self.notifications.len() != before
    }

    /// Takes away the notification `id`. Says whether it was shown.
    pub fn remove_notification(&mut self, id: &NotificationId) -> bool {
        let before = self.notifications.len();
        self.notifications.retain(|shown| shown.id != *id);
        self.notifications.len() != before
    }

    /// Takes away every notification. Says whether one was shown.
    pub fn clear_notifications(&mut self) -> bool {
        let had = !self.notifications.is_empty();
        self.notifications.clear();
        had
    }

    /// The notifications shown, the newest last.
    pub fn notifications(&self) -> impl DoubleEndedIterator<Item = &N> {
        self.notifications.iter().map(|shown| &shown.note)
    }
}

/// The entity of type `T` each open window keeps its layers in, found by the window.
pub struct WindowStates<T: 'static>(HashMap<WindowId, WeakEntity<T>>);

impl<T: 'static> Global for WindowStates<T> {}

impl<T: 'static> WindowStates<T> {
    /// Files `state` as the one of `window`.
    pub fn insert(window: WindowId, state: WeakEntity<T>, cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self(HashMap::new()));
        }
        cx.global_mut::<Self>().0.insert(window, state);
    }

    /// Forgets the state of `window`, which is closing.
    pub fn remove(window: WindowId, cx: &mut App) {
        if cx.has_global::<Self>() {
            cx.global_mut::<Self>().0.remove(&window);
        }
    }

    /// The state of `window`, if one was filed and is still alive.
    pub fn get(window: &Window, cx: &App) -> Option<Entity<T>> {
        cx.try_global::<Self>()?
            .0
            .get(&window.window_handle().window_id())?
            .upgrade()
    }
}
