//! A chip a person turns on and off: a filter, a star.

use std::time::Duration;

use gpui::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div,
};
use gpui_base::StyledExt as _;

use crate::callback::Callback;
use crate::chip::Chip;
use crate::draw::Cut;
use crate::theme::Tone;
use crate::tooltip::Placement;
use crate::{Disableable, Sizable, component::Size};

/// How a toggle is drawn, as GPUI Kit names it. The line language draws a toggle in its hair line either way, as it
/// draws an outlined button: the variant is kept for an app written for Kit.
#[derive(Default, Copy, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ToggleVariant {
    /// No line of its own, in Kit.
    #[default]
    Ghost,
    /// A line round it, in Kit.
    Outline,
}

/// GPUI Kit's builders for a toggle's variant.
pub trait ToggleVariants: Sized {
    /// Set the variant of the toggle.
    #[must_use]
    fn with_variant(self, variant: ToggleVariant) -> Self;

    /// Set the variant to ghost.
    #[must_use]
    fn ghost(self) -> Self {
        self.with_variant(ToggleVariant::Ghost)
    }

    /// Set the variant to outline.
    #[must_use]
    fn outline(self) -> Self {
        self.with_variant(ToggleVariant::Outline)
    }
}

/// A [`Chip`](crate::chip::Chip) that is on or off: filled with the plate when [`Self::checked`], and saying so to assistive technology.
/// Built as GPUI Kit's `Toggle` is: an id, then [`Self::label`] and [`Self::icon`]. With a label it says the label,
/// after the icon if it has one; with only an icon it is square, and its [`Self::tooltip`] is its name and its tip. The
/// host owns the state: [`Self::on_click`] reports the state a press asks for, and the host gives it again on the next
/// render. Without [`Self::on_click`] it is a disabled specimen. In a [`ToggleGroup`](super::ToggleGroup) it is one of
/// the group's cells.
///
/// Under it is the behaviour layer's `Toggle`: Tab reaches it, Space, Enter and the pointer turn it, and assistive
/// technology reads it as a button that is pressed or not.
#[derive(IntoElement)]
pub struct Toggle {
    pub(super) id: ElementId,
    pub(super) label: Option<SharedString>,
    pub(super) icon: Option<SharedString>,
    pub(super) name: Option<SharedString>,
    pub(super) tip: Option<SharedString>,
    tip_at: Option<Placement>,
    cut: Option<Cut>,
    dot: Option<Tone>,
    count: Option<usize>,
    room: Option<usize>,
    pub(super) checked: bool,
    size: Option<Size>,
    disabled: bool,
    change: Option<Callback<bool>>,
    pub(super) variant: ToggleVariant,
    style: StyleRefinement,
}

impl Toggle {
    /// A toggle with a stable id, off, that says nothing until it is given a [`Self::label`] or an [`Self::icon`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            name: None,
            tip: None,
            tip_at: None,
            cut: None,
            dot: None,
            count: None,
            room: None,
            checked: false,
            size: None,
            disabled: false,
            change: None,
            variant: ToggleVariant::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Wait `delay` before the tooltip shows, as GPUI Kit's toggle takes it. saseon's tooltips keep their own delay,
    /// the platform's, so the toggle keeps that one.
    #[must_use]
    pub fn tooltip_show_delay(self, _delay: Duration) -> Self {
        self
    }

    /// Say `label`. It is also the toggle's accessible name.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draw `icon`: before the label, or alone in a square toggle without one.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Give assistive technology `name` instead of the label or the tip.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Put a square dot in `tone` before the label.
    #[must_use]
    pub fn dot(mut self, tone: Tone) -> Self {
        self.dot = Some(tone);
        self
    }

    /// Show `count` after the label, past a hair line.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Which corners are cut: none unless told; see [`Chip::cut`]. In a [`ToggleGroup`](super::ToggleGroup) the
    /// group draws the cells, square.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// Keep room in the count for `digits` digits; see [`Chip::count_room`].
    #[must_use]
    pub fn count_room(mut self, digits: usize) -> Self {
        self.room = Some(digits);
        self
    }

    /// Show a tooltip under the pointer and the keyboard focus. A toggle with only an icon is named by it too.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Float the tooltip at another side of the toggle than under it.
    #[must_use]
    pub fn tooltip_placement(mut self, at: Placement) -> Self {
        self.tip_at = Some(at);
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

    /// What assistive technology reads for the toggle: its name, else its label, else its tip.
    pub(super) fn spoken(&self) -> SharedString {
        self.name
            .clone()
            .or_else(|| self.label.clone())
            .or_else(|| self.tip.clone())
            .unwrap_or_default()
    }
}

impl ToggleVariants for Toggle {
    fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Style the box the toggle stands in, as a div is styled.
impl Styled for Toggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Draw the toggle at a size, as a [`Chip`](crate::chip::Chip) of that size.
impl Sizable for Toggle {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

/// Dim the toggle and take it out of the tab order, even with a callback.
impl Disableable for Toggle {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let spoken = self.spoken();
        debug_assert!(
            !spoken.is_empty(),
            "a toggle is read by its accessibility_label, its label or its tooltip"
        );
        let mut tag = match (self.label, self.icon) {
            (Some(label), icon) => {
                let tag = Chip::new(self.id, label);
                let tag = match icon {
                    Some(icon) => tag.icon(icon),
                    None => tag,
                };
                match self.name {
                    Some(name) => tag.accessibility_label(name),
                    None => tag,
                }
            }
            (None, Some(icon)) => Chip::icon_only(self.id, icon, spoken),
            (None, None) => Chip::new(self.id, spoken),
        };
        if let Some(tip) = self.tip {
            tag = tag.tooltip(tip);
        }
        if let Some(at) = self.tip_at {
            tag = tag.tooltip_placement(at);
        }
        if let Some(tone) = self.dot {
            tag = tag.dot(tone);
        }
        if let Some(count) = self.count {
            tag = tag.count(count);
        }
        if let Some(room) = self.room {
            tag = tag.count_room(room);
        }
        if let Some(size) = self.size {
            tag = tag.with_size(size);
        }
        let tag = match self.cut {
            Some(cut) => tag.cut(cut),
            None => tag,
        };
        let tag = tag.disabled(self.disabled).chosen(checked);
        let tag = match self.change {
            Some(change) => tag.on_click(move |_, window, cx| change(&!checked, window, cx)),
            None => tag,
        };
        div().flex().refine_style(&self.style).child(tag)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Entity, Render, Role, TestAppContext, VisualTestContext, div, px};

    use super::*;
    use crate::icon::IconName;
    use crate::test::{self, ElementSnapshot, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// A host that holds the toggles' state and gives it back, as an app does.
    struct Host {
        starred: bool,
        changes: usize,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let host = cx.entity();
            div()
                .flex()
                .gap(px(8.))
                .child(
                    Toggle::new("star")
                        .icon(IconName::Star)
                        .tooltip("Star")
                        .checked(self.starred)
                        .on_click(move |checked, _, cx| {
                            host.update(cx, |host, cx| {
                                host.starred = *checked;
                                host.changes += 1;
                                cx.notify();
                            });
                        }),
                )
                .child(Toggle::new("locked").label("Locked").checked(true))
        }
    }

    fn opened(cx: &mut TestAppContext) -> (Entity<Host>, VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, |_, _| Host {
            starred: false,
            changes: 0,
        })
    }

    fn found(window: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
        window.update(|window, _| window.find(id))
    }

    #[gpui::test]
    fn a_toggle_is_a_pressed_button_the_keyboard_turns(cx: &mut TestAppContext) {
        let (host, mut window) = opened(cx);
        let star = found(&mut window, "star");
        assert_eq!(star.role(), Some(Role::Button));
        assert_eq!(
            star.label(),
            Some("Star"),
            "an icon-only toggle is named by its tip"
        );
        assert_eq!(star.checked(), Some(false));
        assert_eq!(star.disabled(), None);
        // Tab reaches it, Space and Enter each turn it, and so does the pointer.
        window.simulate_keystrokes("tab");
        assert_eq!(found(&mut window, "star").focused(), Some(true));
        for (key, on) in [("space", true), ("enter", false)] {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
            assert_eq!(found(&mut window, "star").checked(), Some(on), "{key}");
        }
        window.update(|window, cx| window.click("star", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window, "star").checked(), Some(true));
        assert_eq!(host.read_with(&window, |host, _| host.changes), 3);
    }

    #[gpui::test]
    fn a_toggle_without_a_callback_is_a_disabled_specimen(cx: &mut TestAppContext) {
        let (_host, mut window) = opened(cx);
        let locked = found(&mut window, "locked");
        assert_eq!(locked.label(), Some("Locked"));
        assert_eq!(locked.checked(), Some(true));
        assert_eq!(locked.disabled(), Some(true));
        // Tab goes round the window and never lands on it.
        for _ in 0..3 {
            window.simulate_keystrokes("tab");
            assert_ne!(found(&mut window, "locked").focused(), Some(true));
        }
    }
}
