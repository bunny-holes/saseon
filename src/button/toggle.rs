//! A tag a person turns on and off: a filter, a star.

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::callback::Callback;
use crate::icon::IconName;
use crate::tag::Tag;
use crate::theme::Tone;
use crate::tooltip::Placement;
use crate::{Disableable, Sizable, Size};

/// A [`Tag`] that is on or off: filled with the plate when [`Self::checked`], and saying so to assistive technology.
/// The host owns the state: [`Self::on_click`] reports the state a press asks for, and the host gives it again on the
/// next render. Without [`Self::on_click`] it is a disabled specimen.
#[derive(IntoElement)]
pub struct Toggle {
    tag: Tag,
    checked: bool,
    change: Option<Callback<bool>>,
}

impl Toggle {
    /// A toggle with a stable id that says `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            tag: Tag::new(id, label),
            checked: false,
            change: None,
        }
    }

    /// A square toggle that shows only `icon`. `name` is its accessible name and its tooltip.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: IconName,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            tag: Tag::icon_only(id, icon, name),
            checked: false,
            change: None,
        }
    }

    /// Draw `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.tag = self.tag.icon(icon);
        self
    }

    /// Give assistive technology `name` instead of the label.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.tag = self.tag.name(name);
        self
    }

    /// Put a square dot in `tone` before the label.
    #[must_use]
    pub fn dot(mut self, tone: Tone) -> Self {
        self.tag = self.tag.dot(tone);
        self
    }

    /// Show `count` after the label, past a hair line.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.tag = self.tag.count(count);
        self
    }

    /// Keep room in the count for `digits` digits; see [`Tag::count_room`].
    #[must_use]
    pub fn count_room(mut self, digits: usize) -> Self {
        self.tag = self.tag.count_room(digits);
        self
    }

    /// Show a tooltip under the pointer and the keyboard focus.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tag = self.tag.tooltip(tip);
        self
    }

    /// Float the tooltip at another side of the toggle than under it.
    #[must_use]
    pub fn tooltip_placement(mut self, at: Placement) -> Self {
        self.tag = self.tag.tooltip_placement(at);
        self
    }

    /// Whether the toggle is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Report the state a press asks for: the opposite of [`Self::checked`].
    #[must_use]
    pub fn on_click(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }
}

/// Draw the toggle at a size, as a [`Tag`] of that size.
impl Sizable for Toggle {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.tag = self.tag.with_size(size);
        self
    }
}

/// Dim the toggle and take it out of the tab order, even with a callback.
impl Disableable for Toggle {
    fn disabled(mut self, disabled: bool) -> Self {
        self.tag = self.tag.disabled(disabled);
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let tag = self.tag.chosen(checked);
        match self.change {
            Some(change) => tag.on_click(move |_, window, cx| change(&!checked, window, cx)),
            None => tag,
        }
    }
}
