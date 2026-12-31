//! Menus: a list of commands that opens from a button ([`DropdownMenu`]), from a press of the right button or the
//! menu key ([`ContextMenuExt`]), or anywhere an app puts one ([`PopupMenu`]).

use gpui::{App, KeyBinding};

// The same edge clearance as gpui_base::Popup uses for dropdowns.
const WINDOW_MARGIN: gpui::Pixels = gpui::px(8.);

pub(crate) mod context_menu;
mod dropdown_menu;
mod popup_menu;
#[cfg(test)]
mod tests;

pub use context_menu::{ContextMenu, ContextMenuExt, ShowContextMenu};
pub use dropdown_menu::{DropdownMenu, DropdownMenuPopover};
pub use popup_menu::{PopupMenu, PopupMenuItem};

/// Bind Shift-F10 to [`ShowContextMenu`] wherever the focus is, as Windows and GTK do; the menu key itself comes as
/// the same action on the systems that have one.
pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("shift-f10", ShowContextMenu, None)]);
}
