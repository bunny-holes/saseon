//! The way down to where a person is: each place on the way, the one they are in last.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, svg,
};

use crate::a11y::static_text;
use crate::icon::IconName;
use crate::link::Link;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One place on a [`Breadcrumb`]'s way: GPUI Kit's `BreadcrumbItem`. With [`Self::on_click`] it is a link that goes
/// there; without, or [`Self::disabled`], its words alone, muted.
#[derive(Clone)]
pub struct BreadcrumbItem {
    label: SharedString,
    disabled: bool,
    on_click: Option<Click>,
}

impl BreadcrumbItem {
    /// A place named `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            on_click: None,
        }
    }

    /// Whether it cannot be gone to: drawn as words alone.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Run `handler` when the place is chosen, by the pointer or Enter.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl From<&'static str> for BreadcrumbItem {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}

impl From<String> for BreadcrumbItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

impl From<SharedString> for BreadcrumbItem {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// GPUI Kit's `Breadcrumb` in saseon's lines: the places on the way in a row, a muted chevron between each two, in the
/// body's size. The places before the last that can be gone to are [`Link`]s, muted until the pointer is on them; the
/// last is where the person is, in the ink. Assistive technology reads it as a navigation named "Breadcrumb".
///
/// ```
/// use saseon::IntoElement;
/// use saseon::breadcrumb::{Breadcrumb, BreadcrumbItem};
///
/// # fn view() -> impl IntoElement {
/// Breadcrumb::new()
///     .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
///     .child("Settings")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    /// A way with no places yet, with the id `breadcrumb`.
    pub fn new() -> Self {
        Self {
            id: "breadcrumb".into(),
            items: Vec::new(),
        }
    }

    /// Its id, which its links' ids are made from: give each breadcrumb in a window its own.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Adds a place at the end of the way.
    #[must_use]
    pub fn child(mut self, item: impl Into<BreadcrumbItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds places at the end of the way, in order.
    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let last = self.items.len().saturating_sub(1);
        let id = self.id;
        div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .role(Role::Navigation)
            .aria_label("Breadcrumb")
            .flex()
            .flex_wrap()
            .items_center()
            .gap_by(Space::Tight)
            .step(Step::Body)
            .children(self.items.into_iter().enumerate().map(move |(ix, item)| {
                let place = match item.on_click.filter(|_| !item.disabled && ix != last) {
                    Some(click) => Link::new(ElementId::NamedChild(
                        std::sync::Arc::new(id.clone()),
                        item.label.clone(),
                    ))
                    .label(item.label)
                    .quiet()
                    .on_click(move |event, window, cx| click(event, window, cx))
                    .into_any_element(),
                    None => static_text(
                        ElementId::Name(format!("{id}: {}", item.label).into()),
                        item.label.clone(),
                        div()
                            .tone(if ix == last { Tone::Ink } else { Tone::Muted }, &theme)
                            .child(item.label),
                    )
                    .into_any_element(),
                };
                div()
                    .flex()
                    .items_center()
                    .gap_by(Space::Tight)
                    .when(ix > 0, |row| {
                        row.child(
                            svg()
                                .path(IconName::ChevronRight.path())
                                .size(unit(12.))
                                .flex_none()
                                .text_color(theme.muted()),
                        )
                    })
                    .child(place)
            }))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render};

    use super::*;
    use gpui::px;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().p(px(8.)).size_full().bg(cx.theme().panel()).child(
                Breadcrumb::new()
                    .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
                    .child(BreadcrumbItem::new("Library").disabled(true))
                    .child("Settings"),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (320., 40.), ["breadcrumb"]);
}
