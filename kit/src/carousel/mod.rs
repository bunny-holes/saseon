// SPDX-FileCopyrightText: 2024-2026 Longbridge <https://longbridge.com>
// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Taken from longbridge/gpui-kit v1.0.0 (9c586e3a), crates/component/src/carousel/mod.rs.
// Changed by saseon: the actions are `gpui_base`'s; the controls are saseon's, so only the frame, its content, its items
// and the state are exported, with `focus_after_pointer_click` for the controls.

//! A carousel's behaviour: the state every part shares, the clipped track its slides snap along, and the keys.

#[expect(
    clippy::module_inception,
    reason = "Kit's file names, kept so the next port is a diff"
)]
mod carousel;
mod scroll_mask;
mod state;

pub use carousel::{Carousel, CarouselContent, CarouselItem, focus_after_pointer_click};
pub use state::{CarouselEvent, CarouselState};

use gpui::{App, KeyBinding};

use gpui_base::actions::{SelectDown, SelectFirst, SelectLast, SelectLeft, SelectRight, SelectUp};

pub(super) const CONTEXT: &str = "Carousel";

/// Binds the arrow keys, Home and End in a carousel.
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("left", SelectLeft, Some(CONTEXT)),
        KeyBinding::new("right", SelectRight, Some(CONTEXT)),
        KeyBinding::new("up", SelectUp, Some(CONTEXT)),
        KeyBinding::new("down", SelectDown, Some(CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(CONTEXT)),
    ]);
}
