//! A group of settings under a title.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, SharedString, StyleRefinement,
    Styled, Window, prelude::FluentBuilder as _,
};
use gpui_base::StyledExt as _;

use super::field::Draw;
use super::{RenderOptions, SettingItem};
use crate::group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _};
use crate::label::Label;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};
use crate::v_flex;

/// Settings under a title, GPUI Kit's `SettingGroup`: drawn as a [`GroupBox`] in the settings' variant or its own,
/// with what it says under its title and a footer under it.
#[derive(Clone, Default)]
pub struct SettingGroup {
    style: StyleRefinement,
    footer: Option<Draw>,
    variant: Option<GroupBoxVariant>,
    pub(super) title: Option<SharedString>,
    description: Option<SharedString>,
    pub(super) items: Vec<SettingItem>,
}

impl Styled for SettingGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl SettingGroup {
    /// A group of no settings, without a title.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Its title, which the sidebar lists under its page.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// What it says under its title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Draws it as `variant`, whatever [`Settings::with_group_variant`](super::Settings::with_group_variant) says.
    #[must_use]
    pub fn variant(mut self, variant: GroupBoxVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// A small muted line under the group, outside its box. It is not searched; it shows while the group does.
    #[must_use]
    pub fn footer<F, E>(mut self, footer: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.footer = Some(Rc::new(move |window, cx| {
            footer(window, cx).into_any_element()
        }));
        self
    }

    /// Puts `item` after its settings.
    #[must_use]
    pub fn item(mut self, item: SettingItem) -> Self {
        self.items.push(item);
        self
    }

    /// Puts `items` after its settings.
    #[must_use]
    pub fn items<I>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = SettingItem>,
    {
        self.items.extend(items);
        self
    }

    /// Whether a search for `query` finds a setting in it.
    pub(super) fn is_match(&self, query: &str, cx: &App) -> bool {
        self.items.iter().any(|item| item.is_match(query, cx))
    }

    pub(super) fn is_resettable(&self, query: &str, cx: &App) -> bool {
        self.items
            .iter()
            .any(|item| item.is_match(query, cx) && item.is_resettable(cx))
    }

    pub(super) fn reset(&self, query: &str, window: &mut Window, cx: &mut App) {
        for item in &self.items {
            if item.is_match(query, cx) {
                item.reset(window, cx);
            }
        }
    }

    /// Draws the settings a search for `query` finds, `marked` tinted.
    pub(super) fn render(
        &self,
        query: &str,
        options: &RenderOptions,
        marked: Option<&ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let found: Vec<(usize, &SettingItem)> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.is_match(query, cx))
            .collect();
        let items: Vec<AnyElement> = found
            .into_iter()
            .map(|(item_ix, item)| {
                let marked = marked.is_some_and(|id| item.item_id() == Some(id));
                item.render_item(&options.with_item_ix(item_ix), marked, window, cx)
            })
            .collect();
        let footer = self.footer.as_ref().map(|footer| footer(window, cx));
        GroupBox::new()
            .id(SharedString::from(format!("group-{}", options.group_ix())))
            .with_variant(self.variant.unwrap_or(options.group_variant()))
            .when_some(self.title.clone(), |this, title| {
                this.accessibility_label(title.clone()).title(
                    v_flex().gap_by(Space::Hair).child(title).when_some(
                        self.description.clone(),
                        |this, description| {
                            this.child(
                                Label::new(description)
                                    .step(Step::Small)
                                    .tone(Tone::Muted, &theme),
                            )
                        },
                    ),
                )
            })
            .gap_by(Space::Inset)
            .children(items)
            .when_some(footer, GroupBox::footer)
            .refine_style(&self.style)
            .into_any_element()
    }
}
