//! A row of controls for one thing, which the arrow keys go along.

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled as _, Window, prelude::FluentBuilder as _, px,
};
use gpui_base as base;

use crate::space::Space;
use crate::styled::StyledExt as _;
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// A control the toolbar or its group sizes when it draws, or anything else it holds as it is.
enum Item {
    Sized(Box<dyn FnOnce(Size) -> AnyElement>),
    Content(AnyElement),
}

impl Item {
    fn sized(child: impl Sizable + IntoElement + 'static) -> Self {
        Self::Sized(Box::new(move |size| {
            child.with_size(size).into_any_element()
        }))
    }

    fn draw(self, size: Size) -> AnyElement {
        match self {
            Self::Sized(draw) => draw(size),
            Self::Content(content) => content,
        }
    }
}

/// GPUI Kit's `ToolbarGroup`: controls of a [`Toolbar`] that belong together, named for assistive technology by
/// [`Self::label`], parted from the next group by a hair line. Its controls take the toolbar's size.
pub struct ToolbarGroup {
    id: ElementId,
    label: Option<SharedString>,
    items: Vec<Item>,
    style: gpui::StyleRefinement,
}

impl ToolbarGroup {
    /// A group with a stable id and no controls yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            items: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// What assistive technology names the group, such as "History".
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Adds a control, which takes the toolbar's size.
    #[must_use]
    pub fn child(mut self, child: impl Sizable + IntoElement + 'static) -> Self {
        self.items.push(Item::sized(child));
        self
    }

    /// Adds controls, which take the toolbar's size.
    #[must_use]
    pub fn children<T: Sizable + IntoElement + 'static>(
        mut self,
        children: impl IntoIterator<Item = T>,
    ) -> Self {
        self.items.extend(children.into_iter().map(Item::sized));
        self
    }

    /// Adds anything else, as it is.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.items.push(Item::Content(content.into_any_element()));
        self
    }
}

/// GPUI Kit's `Toolbar` in saseon's lines, on the behaviour layer's: controls in a row on the panel, edged below with
/// the hair, [`Size::Small`] unless told. The arrow keys go from control to control along it, round from the last to
/// the first, while Tab goes in and out of it; [`Self::disabled`] stops the arrows. Its [`ToolbarGroup`]s are parted by
/// a hair line. Controls added with [`Self::child`] take its size; anything else ([`Self::content`]) stands as it is.
///
/// ```
/// use gpui::IntoElement;
/// use saseon::button::{Button, ButtonVariants as _};
/// use saseon::icon::IconName;
/// use saseon::toolbar::Toolbar;
///
/// # fn view() -> impl IntoElement {
/// Toolbar::new("editor")
///     .child(Button::icon_only("undo", IconName::Undo, "Undo").ghost())
///     .child(Button::icon_only("copy", IconName::Copy, "Copy").ghost())
/// # }
/// ```
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    disabled: bool,
    axis: Axis,
    size: Size,
    items: Vec<Entry>,
    style: gpui::StyleRefinement,
}

enum Entry {
    Item(Item),
    Group(Box<ToolbarGroup>),
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for ToolbarGroup {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl Toolbar {
    /// An empty toolbar with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            axis: Axis::Horizontal,
            size: Size::Small,
            items: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Stops the arrow keys going along it. Its controls are disabled by their owner.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs the toolbar down, Up and Down going along it, rather than across.
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Adds a control, which takes the toolbar's size.
    #[must_use]
    pub fn child(mut self, child: impl Sizable + IntoElement + 'static) -> Self {
        self.items.push(Entry::Item(Item::sized(child)));
        self
    }

    /// Adds controls, which take the toolbar's size.
    #[must_use]
    pub fn children<T: Sizable + IntoElement + 'static>(
        mut self,
        children: impl IntoIterator<Item = T>,
    ) -> Self {
        self.items.extend(
            children
                .into_iter()
                .map(|child| Entry::Item(Item::sized(child))),
        );
        self
    }

    /// Adds a group of controls.
    #[must_use]
    pub fn group(mut self, group: ToolbarGroup) -> Self {
        self.items.push(Entry::Group(Box::new(group)));
        self
    }

    /// Adds anything else, as it is.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.items
            .push(Entry::Item(Item::Content(content.into_any_element())));
        self
    }

    /// Adds other things, as they are.
    #[must_use]
    pub fn contents(mut self, contents: impl IntoIterator<Item = AnyElement>) -> Self {
        self.items.extend(
            contents
                .into_iter()
                .map(|it| Entry::Item(Item::Content(it))),
        );
        self
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(
            elements
                .into_iter()
                .map(|it| Entry::Item(Item::Content(it))),
        );
    }
}

impl Sizable for Toolbar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Toolbar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        let horizontal = self.axis == Axis::Horizontal;
        let selector = self.id.to_string();
        let count = self.items.len();
        base::Toolbar::new(self.id)
            .disabled(self.disabled)
            .axis(self.axis)
            .debug_selector(move || selector)
            .flex()
            .when(!horizontal, gpui::Styled::flex_col)
            .items_center()
            .flex_none()
            .gap_by(Space::Tight)
            .pad(Space::Tight)
            .min_h(px(40.))
            .bg(theme.panel())
            .rule(
                if horizontal {
                    Side::Bottom
                } else {
                    Side::Right
                },
                Tone::Hair,
                &theme,
            )
            .refine_style(&self.style)
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(move |(ix, entry)| match entry {
                        Entry::Item(item) => item.draw(size),
                        Entry::Group(group) => {
                            let selector = group.id.to_string();
                            base::ToolbarGroup::new(group.id)
                                .debug_selector(move || selector)
                                .when_some(group.label, base::ToolbarGroup::label)
                                .when(!horizontal, gpui::Styled::flex_col)
                                .gap_by(Space::Tight)
                                .when(ix + 1 < count, |group| {
                                    if horizontal {
                                        group.pr(px(4.)).rule(Side::Right, Tone::Hair, &theme)
                                    } else {
                                        group.pb(px(4.)).rule(Side::Bottom, Tone::Hair, &theme)
                                    }
                                })
                                .refine_style(&group.style)
                                .children(group.items.into_iter().map(|item| item.draw(size)))
                                .into_any_element()
                        }
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, div};

    use super::*;
    use crate::button::{Button, ButtonVariants as _};
    use crate::icon::IconName;
    use crate::test::TestWindowExt as _;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().bg(cx.theme().ground()).child(
                Toolbar::new("editor")
                    .group(
                        ToolbarGroup::new("history")
                            .label("History")
                            .child(
                                Button::icon_only("undo", IconName::Undo, "Undo")
                                    .ghost()
                                    .on_click(|_, _, _| {}),
                            )
                            .child(
                                Button::icon_only("redo", IconName::Refresh, "Redo")
                                    .ghost()
                                    .on_click(|_, _, _| {}),
                            ),
                    )
                    .child(
                        Button::new("copy")
                            .label("Copy")
                            .ghost()
                            .icon(IconName::Copy)
                            .on_click(|_, _, _| {}),
                    )
                    .content(div().flex_1()),
            )
        }
    }

    crate::test::states!(
        |_, _| Probe,
        (320., 60.),
        ["editor", "history", "undo", "redo", "copy"]
    );

    #[gpui::test]
    fn the_arrows_go_along_and_round(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Probe);
        let focused = |window: &mut gpui::VisualTestContext| {
            crate::test::a11y_tree(window)
                .lines()
                .find(|line| line.ends_with("focused"))
                .map(str::trim)
                .map(str::to_owned)
        };
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(focused(&mut window).is_some_and(|line| line.contains("Undo")));
        window.update(|window, cx| window.press("right", cx));
        window.run_until_parked();
        assert!(focused(&mut window).is_some_and(|line| line.contains("Redo")));
        window.update(|window, cx| window.press("left", cx));
        window.update(|window, cx| window.press("left", cx));
        window.run_until_parked();
        assert!(focused(&mut window).is_some_and(|line| line.contains("Copy")));
    }
}
