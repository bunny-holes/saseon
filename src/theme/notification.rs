//! GPUI Kit's notification settings, kept in the [`Theme`](crate::theme::Theme) as Kit keeps them: where the notifications
//! stand, how many show and how wide they are. No colour is here.

use gpui::{Anchor, Edges, Pixels, px};

/// Where a notification is presented: as a toast in the window, in the system's notification centre, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum NotificationDelivery {
    /// Only the toast in the window.
    #[default]
    InApp,
    /// Only the system's notification centre; no toast is shown.
    System,
    /// The toast and the system's notification centre.
    InAppAndSystem,
}

impl NotificationDelivery {
    /// Whether it shows a toast in the window.
    pub fn includes_in_app(&self) -> bool {
        matches!(self, Self::InApp | Self::InAppAndSystem)
    }

    /// Whether it posts to the system's notification centre.
    pub fn includes_system(&self) -> bool {
        matches!(self, Self::System | Self::InAppAndSystem)
    }
}

/// How the notifications over a window stand, as GPUI Kit's `NotificationSettings`: a field of the theme, so
/// `Theme::update(cx, |theme| theme.notification.placement = Anchor::BottomRight)` moves them.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct NotificationSettings {
    /// The corner or side they stand at: the top right unless told. A notification can stand elsewhere with its own
    /// `placement`.
    pub placement: Anchor,
    /// How far they stand from the window's edges: 16px.
    pub margins: Edges<Pixels>,
    /// How many show at once, the newest kept: 10.
    pub max_items: usize,
    /// Always lay out each visible toast in full. Only focus and hover pause its timer.
    pub expanded: bool,
    /// How wide each is: 360px.
    pub width: Pixels,
    /// Where they are delivered: in the window unless told. A notification can say otherwise with its own `delivery`.
    pub delivery: NotificationDelivery,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            placement: Anchor::TopRight,
            margins: Edges::all(px(16.)),
            max_items: 10,
            expanded: false,
            width: px(360.),
            delivery: NotificationDelivery::default(),
        }
    }
}
