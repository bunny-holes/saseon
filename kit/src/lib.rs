// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Written by saseon; not taken from GPUI Kit.

//! The code saseon takes from [GPUI Kit](https://github.com/longbridge/gpui-kit), under Kit's own licence, Apache-2.0:
//! what is not design (no colour, size or look), which saseon takes rather than writes again (bunny-holes/saseon#56).
//! Each file says the Kit release, commit and path it came from, and what saseon changed.
//!
//! An app never names this crate: `saseon` re-exports what it uses, under the paths Kit gives it (`saseon::Sizable`,
//! `saseon::live_region::LiveRegion`, `saseon::test::TestWindowExt`), or builds on it, as saseon's
//! `message_scroller::MessageScrollerState` holds a [`message_scroller::MessageScrollerList`] and its window layers a
//! [`window_layers::WindowLayers`].

#![forbid(unsafe_code)]

pub mod any_input;
/// A carousel's behaviour: its state, its frame, its track and its keys.
#[cfg(feature = "carousel")]
pub mod carousel;
/// The charts: line, area, bar, pie, radar, candlestick and Sankey, drawn on the plot.
#[cfg(feature = "chart")]
pub mod chart;
pub mod child_element;
pub mod description_list;
#[cfg(feature = "diff")]
pub mod diff;
#[cfg(all(
    feature = "driver",
    any(unix, windows),
    not(any(target_os = "ios", target_os = "android"))
))]
pub mod driver;
pub mod gutter_style;
#[cfg(feature = "diff")]
pub mod highlighter;
pub mod input;
pub mod kbd;
pub mod label;
pub mod list_rows;
pub mod live_region;
pub mod message_scroller;
#[cfg(feature = "chart")]
pub mod plot;
pub mod scroll;
pub mod searchable_list;
pub mod shimmer;
mod sizing;
#[cfg(feature = "speech")]
pub mod speech;
pub mod system_notification;
pub mod table_column;
#[cfg(feature = "test-support")]
pub mod test;
pub mod touch_selection;
pub mod window_border;
pub mod window_layers;

pub use sizing::{DROPDOWN_LIST_PADDING, Sizable, Size, StyleSized};

#[cfg(feature = "chart")]
use plot::ActiveTheme;
