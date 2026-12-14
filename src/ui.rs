//! Small controls drawn the same wherever they are used.

pub mod ask_dialog;
pub mod badge;
pub mod banner;
pub mod button;
pub mod card;
pub mod chip;
pub mod dialog;
mod hover;
pub mod link;
pub mod linked_text;
pub mod message_list;
pub mod option_row;
pub mod placeholder;
pub mod progress;
pub mod segmented;
pub mod slider;
pub mod surface;
pub mod text_field;
pub mod tip;
pub mod title_bar;
pub mod toast;
pub mod toggle;
pub mod window_bar;
pub mod window_frame;

use crate::{assets::Icon, theme::Theme};
use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};

/// A non-interactive status icon with an accessible name and a pointer tip.
#[derive(IntoElement)]
pub struct StatusMark {
    id: ElementId,
    icon: Icon,
    name: SharedString,
}

impl StatusMark {
    /// Label the icon with the current state.
    pub fn new(id: impl Into<ElementId>, icon: Icon, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            name: name.into(),
        }
    }
}

impl RenderOnce for StatusMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let host = div()
            .id(self.id.clone())
            .role(Role::Image)
            .aria_label(self.name.clone())
            .size(px(20.))
            .flex_none()
            .text_color(cx.global::<Theme>().muted)
            // GPUI draws an icon only in the colour set on the icon itself.
            .child(
                svg()
                    .size_full()
                    .path(self.icon.path())
                    .text_color(cx.global::<Theme>().muted),
            );
        #[cfg(feature = "test-support")]
        let host = crate::testing::ControlTrace::watch(host, self.id.to_string(), None, cx);
        tip::with_tip(
            host,
            self.id,
            self.name,
            tip::TipAt::Bottom,
            false,
            window,
            cx,
        )
    }
}
