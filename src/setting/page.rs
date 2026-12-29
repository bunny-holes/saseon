//! A page of settings: its header and its groups, which scroll.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};

use super::field::Draw;
use super::{RenderOptions, SettingGroup, SettingsState};
use crate::button::{Button, ButtonVariants as _};
use crate::icon::{Icon, IconName};
use crate::label::Label;
use crate::scroll::{ScrollableElement as _, SmoothScrollHandle};
use crate::space::Space;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable as _, h_flex, v_flex};

/// A page of the settings, GPUI Kit's `SettingPage`: a header with its title and a button that resets what it shows,
/// over its groups, which scroll. The sidebar lists it with its icon, and its titled groups under it.
#[derive(Clone)]
pub struct SettingPage {
    pub(super) icon: Option<Icon>,
    resettable: bool,
    pub(super) default_open: bool,
    pub(super) title: SharedString,
    title_suffix: Option<Draw>,
    description: Option<SharedString>,
    pub(super) groups: Vec<SettingGroup>,
    header_style: StyleRefinement,
}

impl SettingPage {
    /// A page titled `title`, with no groups.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            resettable: true,
            default_open: false,
            title: title.into(),
            title_suffix: None,
            description: None,
            groups: Vec::new(),
            header_style: StyleRefinement::default(),
        }
    }

    /// Its title.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// An element after its title in the header, such as a button to its help.
    #[must_use]
    pub fn title_suffix<F, E>(mut self, suffix: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.title_suffix = Some(Rc::new(move |window, cx| {
            suffix(window, cx).into_any_element()
        }));
        self
    }

    /// Its icon in the sidebar: an [`IconName`] or an [`Icon`].
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What it says under its title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whether the sidebar opens its groups at first; `false` unless set.
    #[must_use]
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Whether its header shows a button that resets what it shows, while a setting differs from its default; `true`
    /// unless set.
    #[must_use]
    pub fn resettable(mut self, resettable: bool) -> Self {
        self.resettable = resettable;
        self
    }

    /// Puts `group` after its groups.
    #[must_use]
    pub fn group(mut self, group: SettingGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Puts `groups` after its groups.
    #[must_use]
    pub fn groups(mut self, groups: impl IntoIterator<Item = SettingGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// The style of its header.
    #[must_use]
    pub fn header_style(mut self, style: &StyleRefinement) -> Self {
        self.header_style = style.clone();
        self
    }

    fn is_resettable(&self, query: &str, cx: &App) -> bool {
        self.resettable
            && self
                .groups
                .iter()
                .any(|group| group.is_resettable(query, cx))
    }

    /// The titled group the sidebar marks while the group at `top` is at the top of the page: it, or the last titled
    /// one before it.
    fn group_at(&self, group_indices: &[usize], top: usize) -> Option<usize> {
        group_indices
            .iter()
            .take(top + 1)
            .rev()
            .copied()
            .find(|&ix| self.groups[ix].title.is_some())
    }

    /// Draws page `ix` with the groups `group_indices` a search for `query` finds, `marked` tinted.
    #[expect(clippy::too_many_arguments, reason = "what a page is drawn from")]
    pub(super) fn render(
        &self,
        ix: usize,
        group_indices: &[usize],
        state: &Entity<SettingsState>,
        query: &SharedString,
        marked: Option<&ElementId>,
        options: &RenderOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let scroll = window.use_keyed_state(
            SharedString::from(format!("setting-page-{ix}")),
            cx,
            |_, _| PageScroll::default(),
        );
        let handle = scroll.read(cx).handle.clone();

        // Go to the group the app or the sidebar went to: a page on show glides there, and one that comes on show opens
        // at it. Else follow the scroll in the sidebar.
        let to_group = state.update(cx, |state, _| state.deferred_scroll_group_ix.take());
        let shown = scroll.read(cx).shown.clone();
        let changed = shown.as_ref() != Some(&(query.clone(), group_indices.to_vec()));
        let visible_ix =
            to_group.and_then(|group_ix| group_indices.iter().position(|&ix| ix == group_ix));
        match visible_ix {
            _ if changed => handle.scroll_to_top_of_item(visible_ix.unwrap_or(0)),
            Some(visible_ix) => handle.glide_to_top_of_item(visible_ix, window, cx),
            None => {}
        }
        let top = handle.target_item().unwrap_or_else(|| handle.top_item());
        let moved = to_group.is_none() && !changed && scroll.read(cx).top != top;
        scroll.update(cx, |scroll, _| {
            scroll.top = top;
            scroll.shown = Some((query.clone(), group_indices.to_vec()));
        });
        if moved && state.read(cx).selected_index.page_ix == ix {
            let group_ix = self.group_at(group_indices, top);
            let selected = state.read(cx).selected_index.group_ix;
            if group_ix != selected {
                state.update(cx, |state, _| state.selected_index.group_ix = group_ix);
                // The sidebar is drawn before the page.
                window.refresh();
            }
        }

        let resettable = self.is_resettable(query, cx);
        let groups: Vec<AnyElement> = group_indices
            .iter()
            .map(|&group_ix| {
                div()
                    .w_full()
                    .pad_x(Space::Inset)
                    .pad_y(Space::Inset)
                    .child(self.groups[group_ix].render(
                        query,
                        &options.with_page_ix(ix).with_group_ix(group_ix),
                        marked,
                        window,
                        cx,
                    ))
                    .into_any_element()
            })
            .collect();
        let suffix = self.title_suffix.as_ref().map(|suffix| suffix(window, cx));

        v_flex()
            .id(ix)
            .size_full()
            .child(
                v_flex()
                    .pad(Space::Inset)
                    .gap_by(Space::Near)
                    .rule(Side::Bottom, Tone::Hair, &theme)
                    .refine_style(&self.header_style)
                    .child(
                        h_flex()
                            .flex_row_dir(cx)
                            .justify_between()
                            .child(
                                h_flex()
                                    .flex_row_dir(cx)
                                    .gap_by(Space::Tight)
                                    .child(Label::new(self.title.clone()).step(Step::Title))
                                    .children(suffix),
                            )
                            // Keep the title and groups in place when the reset button disappears.
                            .when(self.resettable && !resettable, |this| {
                                let side = crate::button::height(crate::component::Size::Small);
                                this.child(div().size(gpui::px(side)))
                            })
                            .when(resettable, |this| {
                                this.child(
                                    Button::icon_only("reset", IconName::Undo, "Reset all")
                                        .ghost()
                                        .small()
                                        .tooltip("Reset all")
                                        .on_click({
                                            let page = self.clone();
                                            let query = query.clone();
                                            move |_, window, cx| {
                                                for group in &page.groups {
                                                    group.reset(&query, window, cx);
                                                }
                                            }
                                        }),
                                )
                            }),
                    )
                    .when_some(self.description.clone(), |this, description| {
                        this.child(
                            Label::new(description)
                                .step(Step::Small)
                                .tone(Tone::Muted, &theme),
                        )
                    }),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        div()
                            .id("groups")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&handle)
                            .children(groups),
                    )
                    .vertical_scrollbar(&handle),
            )
            .into_any_element()
    }
}

/// How a page scrolls, and what it showed when last drawn.
#[derive(Default)]
struct PageScroll {
    handle: SmoothScrollHandle,
    top: usize,
    shown: Option<(SharedString, Vec<usize>)>,
}
