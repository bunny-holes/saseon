//! The view behind a GPUI window, by the address `raw-window-handle` gives.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSView};

/// The view whose address is `view`: the content of one of the app's windows, or one that stands in it. It is found by
/// its address, which needs no `unsafe` and keeps a view that is gone from being read.
pub(crate) fn view_at(view: usize, on_main: MainThreadMarker) -> Option<Retained<NSView>> {
    NSApplication::sharedApplication(on_main)
        .windows()
        .iter()
        .find_map(|window| {
            let content = window.contentView()?;
            std::iter::once(content.clone())
                .chain(content.subviews().iter())
                .find(|candidate| std::ptr::from_ref::<NSView>(candidate) as usize == view)
        })
}
