//! A setting: its title, what it says, and its field.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_base::{AxisExt as _, LogicalStyledExt as _};

use super::RenderOptions;
use super::field::{AnySettingField, ResetHandler, render_field};
use crate::label::Label;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::{Step, Text};
use crate::theme::{ActiveTheme as _, Fill, Tone};
use crate::{h_flex, v_flex};

/// What draws a row the app draws.
type RenderRow = Rc<dyn Fn(&RenderOptions, &mut Window, &mut App) -> AnyElement + 'static>;

/// A row of the settings, GPUI Kit's `SettingItem`: a setting with its title, what it says and its field, made by
/// [`Self::new`], or an element the app draws across the row, made by [`Self::render`].
#[derive(Clone)]
pub enum SettingItem {
    /// A setting with a title, what it says, and its field.
    #[non_exhaustive]
    Item {
        /// Its id, to reveal it.
        id: Option<ElementId>,
        /// Its title, which names its field too.
        title: SharedString,
        /// What it says under its title.
        description: Option<Text>,
        /// More words a search finds it by.
        keywords: Vec<SharedString>,
        /// Its title beside its field, or over it.
        layout: Axis,
        /// Whether it is dimmed and its field cannot be used.
        disabled: bool,
        /// Its field.
        field: Rc<dyn AnySettingField>,
    },
    /// An element the app draws across the row.
    #[non_exhaustive]
    Element {
        /// Its id, to reveal it.
        id: Option<ElementId>,
        /// Whether it is dimmed; the app's element hears it through [`RenderOptions::is_disabled`].
        disabled: bool,
        /// The words a search finds it by.
        keywords: Vec<SharedString>,
        /// How it is reset, if it can be.
        reset_handler: Option<ResetHandler>,
        /// What draws it.
        render: RenderRow,
    },
}

impl SettingItem {
    /// A setting titled `title`, with `field`.
    pub fn new<F>(title: impl Into<SharedString>, field: F) -> Self
    where
        F: AnySettingField + 'static,
    {
        Self::Item {
            id: None,
            title: title.into(),
            description: None,
            keywords: Vec::new(),
            layout: Axis::Horizontal,
            disabled: false,
            field: Rc::new(field),
        }
    }

    /// A row the app draws with `render`. It shows while nothing is searched, and for a search of its
    /// [`Self::keywords`].
    pub fn render<R, E>(render: R) -> Self
    where
        E: IntoElement,
        R: Fn(&RenderOptions, &mut Window, &mut App) -> E + 'static,
    {
        Self::Element {
            id: None,
            disabled: false,
            keywords: Vec::new(),
            reset_handler: None,
            render: Rc::new(move |options, window, cx| {
                render(options, window, cx).into_any_element()
            }),
        }
    }

    /// How to reset a row the app draws: `is_dirty` says whether it differs from its default, which shows the page's
    /// reset button, and `reset` puts it back. A setting made by [`Self::new`] resets by its field.
    #[must_use]
    pub fn on_reset<D, R>(mut self, is_dirty: D, reset: R) -> Self
    where
        D: Fn(&App) -> bool + 'static,
        R: Fn(&mut Window, &mut App) + 'static,
    {
        if let Self::Element { reset_handler, .. } = &mut self {
            *reset_handler = Some((Rc::new(is_dirty), Rc::new(reset)));
        } else {
            debug_assert!(
                false,
                "a setting resets by its field: SettingField::default_value or on_reset"
            );
        }
        self
    }

    /// An id, unique in the settings, to reveal it by with
    /// [`SettingsState::reveal_item`](super::SettingsState::reveal_item). It keys its element too.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        let id = Some(id.into());
        match &mut self {
            Self::Item { id: own, .. } | Self::Element { id: own, .. } => *own = id,
        }
        self
    }

    /// More words a search finds it by, which it does not show.
    #[must_use]
    pub fn keywords<I, S>(mut self, keywords: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        let keywords = keywords.into_iter().map(Into::into).collect();
        match &mut self {
            Self::Item { keywords: own, .. } | Self::Element { keywords: own, .. } => {
                *own = keywords;
            }
        }
        self
    }

    /// Dims it, and its field cannot be used.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self {
            Self::Item { disabled: own, .. } | Self::Element { disabled: own, .. } => {
                *own = disabled;
            }
        }
        self
    }

    /// What it says under its title: plain text or [`markdown`](crate::text::markdown). Only a setting has one.
    #[must_use]
    pub fn description(mut self, description: impl Into<Text>) -> Self {
        if let Self::Item {
            description: own, ..
        } = &mut self
        {
            *own = Some(description.into());
        }
        self
    }

    /// Its title beside its field ([`Axis::Horizontal`], the default) or over it, the field as wide as the row. Only a
    /// setting has one; a narrow page sets every setting over its field.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        if let Self::Item { layout: own, .. } = &mut self {
            *own = layout;
        }
        self
    }

    pub(super) fn item_id(&self) -> Option<&ElementId> {
        match self {
            Self::Item { id, .. } | Self::Element { id, .. } => id.as_ref(),
        }
    }

    pub(super) fn title(&self) -> Option<&SharedString> {
        match self {
            Self::Item { title, .. } => Some(title),
            Self::Element { .. } => None,
        }
    }

    /// Whether a search for `query` finds it.
    pub(super) fn is_match(&self, query: &str, cx: &App) -> bool {
        let query = query.to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&query);
        match self {
            Self::Item {
                title,
                description,
                keywords,
                ..
            } => {
                has(title)
                    || description
                        .as_ref()
                        .is_some_and(|description| has(&description.get_text(cx)))
                    || keywords.iter().any(|keyword| has(keyword))
            }
            Self::Element { keywords, .. } => {
                query.is_empty() || keywords.iter().any(|keyword| has(keyword))
            }
        }
    }

    pub(super) fn is_resettable(&self, cx: &App) -> bool {
        match self {
            Self::Item { field, .. } => field.is_resettable(cx),
            Self::Element { reset_handler, .. } => reset_handler
                .as_ref()
                .is_some_and(|(is_dirty, _)| is_dirty(cx)),
        }
    }

    pub(super) fn reset(&self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Item { field, .. } => field.reset(window, cx),
            Self::Element { reset_handler, .. } => {
                if let Some((_, reset)) = reset_handler {
                    reset(window, cx);
                }
            }
        }
    }

    /// Draws the row; `marked` tints it, as a revealed row is.
    pub(super) fn render_item(
        &self,
        options: &RenderOptions,
        marked: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let id = self
            .item_id()
            .cloned()
            .unwrap_or_else(|| SharedString::from(format!("item-{}", options.item_ix())).into());
        let content = match self {
            Self::Item {
                title,
                description,
                layout,
                disabled,
                field,
                ..
            } => {
                let layout = if options.layout().is_vertical() {
                    Axis::Vertical
                } else {
                    *layout
                };
                let options = options.with_layout(layout).with_disabled(*disabled);
                let words = v_flex()
                    .gap_by(Space::Hair)
                    .map(|this| {
                        if layout.is_horizontal() {
                            this.flex_1().min_w_0().max_w(gpui::relative(0.6))
                        } else {
                            this.w_full()
                        }
                    })
                    .child(Label::new(title.clone()))
                    .when_some(description.clone(), |this, description| {
                        this.child(
                            div()
                                .w_full()
                                .step(Step::Small)
                                .tone(Tone::Muted, &theme)
                                .child(description),
                        )
                    });
                let row = if layout.is_horizontal() {
                    h_flex().flex_row_dir(cx).justify_between()
                } else {
                    v_flex().items_start()
                };
                row.w_full()
                    .gap_by(Space::Gap)
                    .when(*disabled, |this| this.opacity(0.5))
                    .child(words)
                    .child(
                        div()
                            .id("field")
                            .when(layout.is_vertical(), gpui::Styled::w_full)
                            .child(render_field(title, field, &options, window, cx)),
                    )
                    .into_any_element()
            }
            Self::Element {
                disabled, render, ..
            } => div()
                .w_full()
                .when(*disabled, |this| this.opacity(0.5))
                .child(render(&options.with_disabled(*disabled), window, cx))
                .into_any_element(),
        };
        div()
            .id(id)
            .w_full()
            .when(marked, |this| this.fill(Fill::Selection, &theme))
            .child(content)
            .into_any_element()
    }
}
