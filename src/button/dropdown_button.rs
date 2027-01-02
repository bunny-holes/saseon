//! A button with a second, joined to it, that opens a menu of what else it can do.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Anchor, App, Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::StyledExt as _;

use super::button_group::SEAM;
use super::{Button, ButtonVariant, ButtonVariants};
use crate::button::Ends;
use crate::draw::Stroke;
use crate::icon::IconName;
use crate::menu::{DropdownMenu as _, PopupMenu};
use crate::{Disableable, Selectable, Sizable, component::Size};

type Builder = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

/// GPUI Kit's `DropdownButton` in saseon's lines: a [`Button`] that does the usual thing ([`Self::button`]) joined to a
/// square one with a chevron that opens a menu of the rest ([`Self::dropdown_menu`]), their lines shared. Both take the
/// split's variant, size, outline and disabled state; the chevron is read by [`Self::menu_accessibility_label`],
/// "More options" unless told, and says whether its menu is open.
///
/// ```
/// use saseon::{IntoElement, actions};
/// use saseon::button::{Button, DropdownButton};
///
/// actions!(app, [SaveAs, SaveAll]);
///
/// # fn view() -> impl IntoElement {
/// DropdownButton::new("save")
///     .button(Button::new("save-button").label("Save").on_click(|_, _, _| {}))
///     .dropdown_menu(|menu, _, _| menu.menu("Save as", Box::new(SaveAs)).menu("Save all", Box::new(SaveAll)))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DropdownButton {
    id: ElementId,
    style: gpui::StyleRefinement,
    button: Option<Button>,
    menu: Option<Builder>,
    anchor: Anchor,
    menu_name: Option<SharedString>,
    variant: Option<ButtonVariant>,
    size: Option<Size>,
    outline: bool,
    disabled: bool,
    selected: bool,
}

impl DropdownButton {
    /// A split button with a stable id, its halves given by [`Self::button`] and [`Self::dropdown_menu`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: gpui::StyleRefinement::default(),
            button: None,
            menu: None,
            anchor: Anchor::TopRight,
            menu_name: None,
            variant: None,
            size: None,
            outline: false,
            disabled: false,
            selected: false,
        }
    }

    /// The button that does the usual thing.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// The menu the chevron opens, made by `f` each time, under the split's right edge.
    #[must_use]
    pub fn dropdown_menu(
        self,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        self.dropdown_menu_with_anchor(Anchor::TopRight, f)
    }

    /// The menu the chevron opens, with its `anchor` corner at the split.
    #[must_use]
    pub fn dropdown_menu_with_anchor(
        mut self,
        anchor: impl Into<Anchor>,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        self.anchor = anchor.into();
        self.menu = Some(Rc::new(f));
        self
    }

    /// The chevron's name for assistive technology: "More options" unless told.
    #[must_use]
    pub fn menu_accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.menu_name = Some(name.into());
        self
    }

    /// Draw both halves outlined.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
}

impl Disableable for DropdownButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Sizable for DropdownButton {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl ButtonVariants for DropdownButton {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }
}

impl Selectable for DropdownButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl DropdownButton {
    /// `button` as the split draws it.
    fn half(&self, mut button: Button) -> Button {
        if let Some(variant) = self.variant {
            button.variant = variant;
        }
        if let Some(size) = self.size {
            button.size = size;
        }
        button.outline |= self.outline;
        button.disabled |= self.disabled;
        if self.selected {
            button.selected = Some(true);
        }
        button
    }
}

impl gpui::Styled for DropdownButton {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DropdownButton {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        debug_assert!(
            self.button.is_some() || self.menu.is_some(),
            "a DropdownButton needs a `button`, a `dropdown_menu`, or both"
        );
        let main = self.button.take().map(|button| self.half(button));
        let first = main.is_some();
        // The two are one box, rounded at its ends. Filled, a seam parts them.
        let plate = main.as_ref().is_some_and(Button::fills);
        let split = self.menu.is_some();
        let main = main.map(|mut button| {
            button.ends = Some(Ends {
                horizontal: true,
                first: true,
                last: !split,
            });
            button
        });
        let selector = self.id.clone();
        let caret = self.menu.take().map(|menu| {
            let name = self
                .menu_name
                .clone()
                .unwrap_or_else(|| "More options".into());
            let mut chevron = self.half(Button::icon_only(
                ElementId::NamedChild(Arc::new(self.id.clone()), "menu".into()),
                IconName::ChevronDown,
                name,
            ));
            chevron.ends = Some(Ends {
                horizontal: true,
                first: !first,
                last: true,
            });
            chevron.dropdown_menu_with_anchor(self.anchor, move |popup, window, cx| {
                menu(popup, window, cx)
            })
        });
        div()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .flex()
            .refine_style(&self.style)
            .children(main)
            .when_some(caret, |split, caret| {
                // The chevron lies over the button's line, so the line is shared, or a seam from a filled one.
                let seam = px(if plate { SEAM } else { -Stroke::Hair.px() });
                split.child(div().when(first, |joined| joined.ml(seam)).child(caret))
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Render, TestAppContext, actions};

    use super::*;
    use crate::test::TestWindowExt as _;
    use crate::theme::ActiveTheme as _;

    actions!(dropdown_button_test, [SaveAs]);

    #[derive(Default)]
    struct Probe {
        saved: usize,
        saved_as: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .bg(cx.theme().panel())
                .on_action(cx.listener(|probe, _: &SaveAs, _, _| probe.saved_as += 1))
                .child(
                    DropdownButton::new("save")
                        .button(
                            Button::new("save-button")
                                .label("Save")
                                .on_click(cx.listener(|probe, _, _, _| probe.saved += 1)),
                        )
                        .dropdown_menu(|menu, _, _| menu.menu("Save as", Box::new(SaveAs))),
                )
                .child(
                    DropdownButton::new("publish")
                        .primary()
                        .button(
                            Button::new("publish-button")
                                .label("Publish")
                                .on_click(|_, _, _| {}),
                        )
                        .dropdown_menu(|menu, _, _| menu.menu("Schedule", Box::new(SaveAs))),
                )
        }
    }

    crate::test::states!(|_, _| Probe::default(), (240., 100.), ["save", "publish"]);

    #[gpui::test]
    fn the_button_does_its_thing_and_the_chevron_opens_the_rest(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| Probe::default());
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.saved), 1);
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("down", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.saved_as), 1);
    }
}
