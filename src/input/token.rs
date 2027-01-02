//! The chip an input draws for a token in its text: a mention, a reference, a tag.

use gpui::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base::input::InlineTokenContext;
use gpui_base::{Selectable, StyledExt as _};

use crate::Disableable;
use crate::theme::ActiveTheme as _;
use crate::theme::unit;

/// GPUI Kit's `InputToken` in saseon's lines: a token's label in a hair-line box, one line of the text tall, filled
/// with the selection while it is selected and faded while the input is disabled. An input draws its tokens with it
/// unless told otherwise ([`super::Input::token`]); [`InputToken::label`] draws one outside an input.
#[derive(IntoElement)]
pub struct InputToken {
    label: SharedString,
    selected: bool,
    disabled: bool,
    icon: Option<SharedString>,
    style: StyleRefinement,
}

impl InputToken {
    /// The token an input draws for `context`: its label, whether it is selected or disabled, one line tall and no
    /// wider than the row.
    pub fn new(context: &InlineTokenContext) -> Self {
        Self::label(context.token().label().clone())
            .selected(context.is_selected())
            .disabled(context.is_disabled())
            .h(context.line_height())
            .max_w(context.available_width())
    }

    /// A token that shows `label` outside an input, drawn as an input draws its tokens: one line of the text round
    /// it tall and as wide as its label, which `max_w` cuts short.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            disabled: false,
            icon: None,
            style: StyleRefinement::default(),
        }
    }

    /// An icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }
}

impl Selectable for InputToken {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Disableable for InputToken {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for InputToken {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputToken {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .id("input-token")
            .flex()
            .items_center()
            .gap(unit(4.))
            .px(unit(4.))
            .h(window.line_height())
            .rounded(unit(4.))
            .border_1()
            .border_color(theme.hair())
            .bg(if self.selected {
                theme.selection()
            } else {
                theme.panel()
            })
            .text_color(theme.ink())
            .when(self.disabled, |token| token.opacity(0.5))
            .when_some(self.icon, |token, icon| {
                token.child(
                    svg()
                        .flex_none()
                        .size(unit(12.))
                        .path(icon)
                        .text_color(theme.muted()),
                )
            })
            .child(div().min_w_0().text_ellipsis().child(self.label))
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use gpui_base::Selectable as _;

    use super::InputToken;
    use crate::Disableable as _;
    use crate::icon::IconName;

    #[test]
    fn builds_as_kits_token() {
        let token = InputToken::label("saseon")
            .icon(IconName::Search)
            .selected(true)
            .disabled(true);
        assert_eq!(token.label.as_ref(), "saseon");
        assert!(token.is_selected());
        assert!(token.disabled);
        assert!(token.icon.is_some());
    }
}
