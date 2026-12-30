// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/notification.rs: `SystemNotificationRegistry`,
// `push_system` and the tag of a notification's id.
// Changed by saseon: a module of its own; an entry keeps what answers a press (closing the toast, then the
// notification's `on_click`) as one callback, where Kit kept the list and the callback; the id is the window layers'
// `NotificationId`; documented for `missing_docs`.

//! A notification posted to the system's notification centre, and the press on it brought back to its window, as GPUI
//! Kit does it.

use std::any::TypeId;
use std::rc::Rc;

use gpui::{
    AnyWindowHandle, App, Global, SharedString, SystemNotification, SystemNotificationResponse,
    Window, WindowId,
};

use crate::window_layers::NotificationId;

/// Keeps the library's tags apart from those an app posts itself.
const TAG_PREFIX: &str = "saseon/notification/";
/// How many posted notifications are remembered, the oldest forgotten first.
const MAX_ENTRIES: usize = 100;

/// What a press on a posted notification runs in its window.
pub type OnResponse = Rc<dyn Fn(&mut Window, &mut App)>;

struct Entry {
    window: AnyWindowHandle,
    id: NotificationId,
    on_response: OnResponse,
}

/// The notifications posted, by their tag, the oldest first.
#[derive(Default)]
struct Registry {
    entries: Vec<(SharedString, Entry)>,
}

impl Global for Registry {}

/// The tag a notification is posted under: the same id gives the same tag, so posting again replaces it.
fn tag(id: &NotificationId) -> SharedString {
    format!("{TAG_PREFIX}{id:?}").into()
}

/// Takes the system's answers to the posted notifications: call once, as the app starts. GPUI keeps one such handler,
/// so an app does not set its own after this.
pub fn init(cx: &mut App) {
    cx.on_system_notification_response(handle_response);
}

type ResponseHandler = dyn Fn(SystemNotificationResponse, &mut App);
struct AppResponse(Rc<ResponseHandler>);
impl Global for AppResponse {}

/// Register the handler for system notifications posted directly by the application.
/// Responses to notifications sent by a window still go to that window.
pub fn on_app_notification_response(
    cx: &mut App,
    handler: impl Fn(SystemNotificationResponse, &mut App) + 'static,
) {
    cx.set_global(AppResponse(Rc::new(handler)));
}

/// Posts `title` and `body` under `id` from `window`; a press on it brings the app and the window forward and runs
/// `on_response` there.
pub fn post(
    id: NotificationId,
    title: SharedString,
    body: SharedString,
    on_response: OnResponse,
    window: &Window,
    cx: &mut App,
) {
    let tag = tag(&id);
    let entries = &mut cx.default_global::<Registry>().entries;
    entries.retain(|(existing, _)| *existing != tag);
    entries.push((
        tag.clone(),
        Entry {
            window: window.window_handle(),
            id,
            on_response,
        },
    ));
    if entries.len() > MAX_ENTRIES {
        let overflow = entries.len() - MAX_ENTRIES;
        entries.drain(..overflow);
    }
    cx.show_system_notification(SystemNotification {
        tag,
        title,
        body,
        actions: Vec::new(),
    });
}

/// Takes back what `window` posted under an id that `matches`.
pub fn dismiss(window_id: WindowId, matches: impl Fn(&NotificationId) -> bool, cx: &mut App) {
    let entries = &mut cx.default_global::<Registry>().entries;
    let mut tags = Vec::new();
    entries.retain(|(tag, entry)| {
        if entry.window.window_id() == window_id && matches(&entry.id) {
            tags.push(tag.clone());
            false
        } else {
            true
        }
    });
    for tag in tags {
        cx.dismiss_system_notification(&tag).detach();
    }
}

/// Whether `id` is filed under the type `kind`.
pub fn of_type(id: &NotificationId, kind: TypeId) -> bool {
    id.0 == kind
}

fn handle_response(response: SystemNotificationResponse, cx: &mut App) {
    if !response.tag.starts_with(TAG_PREFIX) {
        if let Some(callback) = cx
            .try_global::<AppResponse>()
            .map(|handler| handler.0.clone())
        {
            callback(response, cx);
        }
        return;
    }
    // Some systems keep a pressed notification; take it back.
    cx.dismiss_system_notification(&response.tag).detach();
    cx.activate(true);
    let entries = &mut cx.default_global::<Registry>().entries;
    let Some(index) = entries.iter().position(|(tag, _)| *tag == response.tag) else {
        return;
    };
    let (_, entry) = entries.remove(index);
    // The window may be closed already: the app still comes forward.
    let _ = entry.window.update(cx, |_, window, cx| {
        window.activate_window();
        (entry.on_response)(window, cx);
    });
}
