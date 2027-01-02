//! A row of controls for one thing, which the arrow keys go along.

use gpui::{
    AnyElement, App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled as _, Window, prelude::FluentBuilder as _,
};
use gpui_base as base;

use crate::space::Space;
use crate::styled::StyledExt as _;
use crate::styled::{Side, ThemeStyled as _};
use crate::theme::unit;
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
/// [`Self::label`], parted from the next group by a hair line. Its controls take the toolbar's size. Given to
/// [`Toolbar::child`] it is a group of the toolbar, as given to [`Toolbar::group`]; drawn alone, its controls are
/// [`Size::Small`] unless sized.
#[derive(IntoElement)]
pub struct ToolbarGroup {
    id: ElementId,
    label: Option<SharedString>,
    size: Size,
    items: Vec<Item>,
    style: gpui::StyleRefinement,
}

impl ToolbarGroup {
    /// A group with a stable id and no controls yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            size: Size::Small,
            items: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// The group drawn in a toolbar running along `horizontal` or down, ruled off from the next unless `last`.
    fn draw(
        self,
        size: Size,
        horizontal: bool,
        last: bool,
        theme: &crate::theme::Theme,
    ) -> AnyElement {
        let selector = self.id.clone();
        base::ToolbarGroup::new(self.id)
            .debug_selector(|| selector.to_string())
            .when_some(self.label, base::ToolbarGroup::label)
            .when(!horizontal, gpui::Styled::flex_col)
            .gap_by(Space::Tight)
            .when(!last, |group| {
                if horizontal {
                    group.pr(unit(4.)).rule(Side::Right, Tone::Hair, theme)
                } else {
                    group.pb(unit(4.)).rule(Side::Bottom, Tone::Hair, theme)
                }
            })
            .refine_style(&self.style)
            .children(self.items.into_iter().map(|item| item.draw(size)))
            .into_any_element()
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
/// use saseon::IntoElement;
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
    label: Option<SharedString>,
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

impl Entry {
    /// A child given to the toolbar: a group if it is one, else a control that takes the toolbar's size.
    fn of(child: impl Sizable + IntoElement + 'static) -> Self {
        let mut child = Some(child);
        if let Some(group) = (&mut child as &mut dyn std::any::Any)
            .downcast_mut::<Option<ToolbarGroup>>()
            .and_then(Option::take)
        {
            return Self::Group(Box::new(group));
        }
        match child {
            Some(child) => Self::Item(Item::sized(child)),
            None => Self::Item(Item::Content(gpui::Empty.into_any_element())),
        }
    }
}
/// The size of its controls when it is drawn alone; in a toolbar they take the toolbar's.
impl Sizable for ToolbarGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// A group drawn alone, as GPUI Kit's: its controls in a row, with no rule after them.
impl RenderOnce for ToolbarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let size = self.size;
        self.draw(size, true, true, &theme)
    }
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
            label: None,
            disabled: false,
            axis: Axis::Horizontal,
            size: Size::Small,
            items: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Name the toolbar for assistive technology. The name is never drawn.
    #[must_use]
    pub fn aria_label(mut self, name: impl Into<SharedString>) -> Self {
        self.label = Some(name.into());
        self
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

    /// Adds a control, which takes the toolbar's size, or a [`ToolbarGroup`], as GPUI Kit's.
    #[must_use]
    pub fn child(mut self, child: impl Sizable + IntoElement + 'static) -> Self {
        self.items.push(Entry::of(child));
        self
    }

    /// Adds controls, which take the toolbar's size, or groups.
    #[must_use]
    pub fn children<T: Sizable + IntoElement + 'static>(
        mut self,
        children: impl IntoIterator<Item = T>,
    ) -> Self {
        self.items.extend(children.into_iter().map(Entry::of));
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
        let selector = self.id.clone();
        let count = self.items.len();
        base::Toolbar::new(self.id)
            .disabled(self.disabled)
            .axis(self.axis)
            .when_some(self.label, gpui::StatefulInteractiveElement::aria_label)
            .debug_selector(|| selector.to_string())
            .flex()
            .when(!horizontal, gpui::Styled::flex_col)
            .items_center()
            .flex_none()
            .gap_by(Space::Tight)
            .pad(Space::Tight)
            .min_h(unit(40.))
            .bg(theme.panel())
            .rounded(crate::draw::Radius::Row)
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
                            group.draw(size, horizontal, ix + 1 == count, &theme)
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

    /// GPUI Kit's shape: the toolbar's groups given as children, and a group drawn alone.
    struct Kit {
        as_child: bool,
    }

    impl Render for Kit {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let history = || {
                ToolbarGroup::new("history")
                    .label("History")
                    .child(Button::icon_only("undo", IconName::Undo, "Undo").ghost())
                    .child(Button::icon_only("redo", IconName::Refresh, "Redo").ghost())
            };
            let copy = Button::new("copy").label("Copy").ghost();
            let toolbar = Toolbar::new("editor");
            let toolbar = if self.as_child {
                toolbar.child(history()).child(copy)
            } else {
                toolbar.group(history()).child(copy)
            };
            div()
                .size_full()
                .bg(cx.theme().ground())
                .child(toolbar)
                .child(
                    ToolbarGroup::new("alone")
                        .label("Alone")
                        .child(Button::new("cut").label("Cut").ghost()),
                )
        }
    }

    #[gpui::test]
    fn a_vertical_toolbar_keeps_its_own_accessible_name(cx: &mut TestAppContext) {
        struct Tools;
        impl Render for Tools {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Toolbar::new("tools")
                    .axis(Axis::Vertical)
                    .aria_label("Document actions")
                    .content(Button::icon_only("undo", IconName::Undo, "Undo"))
            }
        }
        let (_, mut window) = crate::test::open(cx, |_, _| Tools);
        let tree = crate::test::a11y_tree(&mut window);
        assert!(
            tree.lines()
                .any(|line| line.contains("Toolbar") && line.contains("Document actions")),
            "{tree}"
        );
    }

    #[gpui::test]
    fn a_group_given_as_a_child_is_drawn_as_a_group(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let selectors = ["editor", "history", "undo", "redo", "copy", "alone", "cut"];
        let mut seen = Vec::new();
        for as_child in [false, true] {
            let (_, mut window) = crate::test::open(cx, move |_, _| Kit { as_child });
            seen.push(format!(
                "{}\n{}",
                crate::test::a11y_tree(&mut window),
                crate::test::boxes(&mut window, &selectors)
            ));
        }
        assert_eq!(seen[0], seen[1]);
        assert!(seen[0].contains("Group \"Alone\""), "{}", seen[0]);
        insta::assert_snapshot!(seen[0]);
    }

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
