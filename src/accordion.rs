//! Sections under their titles, each opened by its title.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled as _, Window, div,
    prelude::FluentBuilder as _, svg,
};
use gpui_base as base;
use gpui_base::StyledExt as _;

use crate::draw::{Radius, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::space::Space;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

type Toggle = Rc<dyn Fn(&[usize], &mut Window, &mut App)>;

/// One section of an [`Accordion`]: GPUI Kit's `AccordionItem`. Its title, with an icon when given, opens and closes
/// it; its children are what it holds.
#[derive(Default)]
pub struct AccordionItem {
    icon: Option<SharedString>,
    title: Option<AnyElement>,
    name: SharedString,
    title_style: StyleRefinement,
    content_style: StyleRefinement,
    open: bool,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl AccordionItem {
    /// A closed section with no title yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The glyph before the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// The title, which opens and closes the section, any element as GPUI Kit's. Words name the section for assistive
    /// technology too; a title drawn otherwise is named with [`Self::accessibility_label`].
    #[must_use]
    pub fn title<E: IntoElement + 'static>(mut self, title: E) -> Self {
        if let Some(words) = crate::dialog::plain_text(&title) {
            self.name = words;
        }
        self.title = Some(title.into_any_element());
        self
    }

    /// The name assistive technology reads for the section's title.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.name = label.into();
        self
    }

    /// Refines the title, after its own look, as GPUI Kit's.
    #[must_use]
    pub fn title_style(mut self, style: StyleRefinement) -> Self {
        self.title_style = style;
        self
    }

    /// Refines what the section holds, after its own look, as GPUI Kit's.
    #[must_use]
    pub fn content_style(mut self, style: StyleRefinement) -> Self {
        self.content_style = style;
        self
    }

    /// Whether the section is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Whether the section cannot be opened or closed.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// `when` and `map` while it is built, as GPUI Kit's.
impl gpui::prelude::FluentBuilder for AccordionItem {}

impl ParentElement for AccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// GPUI Kit's `Accordion` in saseon's lines, on the behaviour layer's: sections under their titles, edged with the
/// hair and parted by it unless [`Self::bordered`] is off. A title is a button, one stop in the tab order, that
/// answers the pointer, Return and Space; under the pointer it takes `panel2`, and a chevron at its right says whether
/// its section is open. It holds no state: [`Self::on_toggle_click`] gives the app the sections that should be open
/// after a title is pressed (one at most, unless [`Self::multiple`]), and the app opens them.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _};
/// use saseon::accordion::Accordion;
///
/// # fn view(open: usize) -> impl IntoElement {
/// Accordion::new("faq")
///     .item(|item| item.title("What is it?").open(open == 0).child("A design system."))
///     .item(|item| item.title("Is it free?").open(open == 1).child("Yes."))
///     .on_toggle_click(|open, _, _| { let _ = open; })
/// # }
/// ```
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    multiple: bool,
    bordered: bool,
    disabled: bool,
    size: Size,
    items: Vec<AccordionItem>,
    on_toggle_click: Option<Toggle>,
}

impl Accordion {
    /// An accordion with a stable id and no sections yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            multiple: false,
            bordered: true,
            disabled: false,
            size: Size::Medium,
            items: Vec::new(),
            on_toggle_click: None,
        }
    }

    /// Whether more than one section may be open at once.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Whether it is edged with the hair, as it is unless told.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Whether none of its sections can be opened or closed.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a section, made by `item` from an empty one.
    #[must_use]
    pub fn item(mut self, item: impl FnOnce(AccordionItem) -> AccordionItem) -> Self {
        self.items.push(item(AccordionItem::new()));
        self
    }

    /// Run `toggle` with the indices of the sections that should be open after a title is pressed.
    #[must_use]
    pub fn on_toggle_click(
        mut self,
        toggle: impl Fn(&[usize], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_click = Some(Rc::new(toggle));
        self
    }
}

impl Sizable for Accordion {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let height = match self.size {
            Size::XSmall | Size::Small => 32.,
            Size::Large => 48.,
            Size::Medium | Size::Size(_) => 40.,
        };
        let open: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(ix, item)| item.open.then_some(ix))
            .collect();
        let count = self.items.len();
        let id = self.id;
        let mut accordion = base::Accordion::new(id.clone())
            .debug_selector(|| id.to_string())
            .flex()
            .flex_col()
            .w_full()
            .when(self.bordered, |accordion| {
                accordion
                    .rounded(crate::draw::Radius::Row)
                    .border_1()
                    .border_color(theme.hair())
            });
        for (ix, item) in self.items.into_iter().enumerate() {
            let disabled = self.disabled || item.disabled;
            let trigger_id = ElementId::NamedInteger(format!("{id}-trigger").into(), ix as u64);
            let focus = window
                .use_keyed_state(trigger_id.clone(), cx, |_, cx| {
                    cx.focus_handle().tab_stop(true)
                })
                .read(cx)
                .clone();
            let keyboard = focus_visible(&focus, window);
            let toggle = self.on_toggle_click.clone();
            let (multiple, was_open) = (self.multiple, open.clone());
            let selector = trigger_id.clone();
            let trigger = base::AccordionTrigger::new(trigger_id)
                .open(item.open)
                .disabled(disabled)
                .debug_selector(|| selector.to_string())
                .aria_label(item.name.clone())
                .when(!disabled, |trigger| {
                    trigger
                        .track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |style| style.bg(theme.panel2()))
                })
                .when_some(toggle.filter(|_| !disabled), |trigger, toggle| {
                    trigger.on_change(move |opening, _, window, cx| {
                        let mut now: Vec<usize> = if multiple {
                            was_open.clone()
                        } else {
                            Vec::new()
                        };
                        now.retain(|&open| open != ix);
                        if opening {
                            now.push(ix);
                            now.sort_unstable();
                        }
                        toggle(&now, window, cx);
                    })
                })
                .relative()
                .flex()
                .items_center()
                .gap_by(Space::Near)
                .h(unit(height))
                .pad_x(Space::Inset)
                .step(Step::Strong)
                .tone(if disabled { Tone::Muted } else { Tone::Ink }, &theme)
                .when_some(item.icon, |trigger, icon| {
                    trigger.child(
                        svg()
                            .path(icon)
                            .size(unit(16.))
                            .flex_none()
                            .text_color(theme.muted()),
                    )
                })
                .child(div().flex_1().min_w_0().truncate().children(item.title))
                .child(
                    svg()
                        .path(if item.open {
                            IconName::ChevronUp.path()
                        } else {
                            IconName::ChevronDown.path()
                        })
                        .size(unit(16.))
                        .flex_none()
                        .text_color(theme.muted()),
                )
                .when(keyboard, |trigger| {
                    trigger.child(focus_ring(Radius::Key, theme.ring()))
                })
                .refine_style(&item.title_style);
            let mut panel = base::AccordionPanel::new()
                .open(item.open)
                .pad(Space::Inset)
                .pt(unit(4.))
                .step(Step::Body)
                .tone(Tone::Muted, &theme)
                .refine_style(&item.content_style);
            panel.extend(item.children);
            let section = base::AccordionItem::new()
                .open(item.open)
                .disabled(disabled)
                .flex()
                .flex_col()
                .when(self.bordered && ix + 1 < count, |section| {
                    section.rule(Side::Bottom, Tone::Hair, &theme)
                })
                .header(base::AccordionHeader::new(trigger))
                .panel(panel);
            accordion = accordion.child(section);
        }
        accordion
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::test::TestWindowExt as _;
    use gpui::px;

    struct Probe {
        open: Vec<usize>,
        log: Rc<RefCell<Vec<Vec<usize>>>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = self.log.clone();
            let view = cx.entity().downgrade();
            div().p(px(8.)).size_full().bg(cx.theme().panel()).child(
                Accordion::new("faq")
                    .item(|item| {
                        item.title("What is it?")
                            .icon(IconName::Info)
                            .open(self.open.contains(&0))
                            .child("A design system for GPUI.")
                    })
                    .item(|item| {
                        item.title("Is it free?")
                            .open(self.open.contains(&1))
                            .child("Yes.")
                    })
                    .item(|item| item.title("Locked").disabled(true).child("Never shown."))
                    .on_toggle_click(move |open, _, cx| {
                        log.borrow_mut().push(open.to_vec());
                        let open = open.to_vec();
                        let _ = view.update(cx, |probe, cx| {
                            probe.open = open;
                            cx.notify();
                        });
                    }),
            )
        }
    }

    fn probe() -> Probe {
        Probe {
            open: vec![0],
            log: Rc::default(),
        }
    }

    crate::test::states!(|_, _| probe(), (320., 220.), ["faq", "faq-trigger"]);

    #[gpui::test]
    fn a_title_opens_its_section_and_closes_the_other(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| probe());
        let second = window
            .debug_bounds("faq-trigger-1")
            .expect("drawn")
            .center();
        window.simulate_click(second, Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.open.clone()), vec![1]);
        // Return on a focused title toggles it too.
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        let log = probe.read_with(&window, |p, _| p.log.borrow().clone());
        // One open at a time: the first title opens its section and closes the second.
        assert_eq!(log, vec![vec![1], vec![0]]);
        // A disabled title does nothing.
        let locked = window
            .debug_bounds("faq-trigger-2")
            .expect("drawn")
            .center();
        let before = probe.read_with(&window, |p, _| p.log.borrow().len());
        window.simulate_click(locked, Modifiers::none());
        assert_eq!(
            probe.read_with(&window, |p, _| p.log.borrow().len()),
            before
        );
    }
}

#[cfg(test)]
mod kit_shape {
    use gpui::{Context, Render, StyleRefinement};

    use super::*;
    use gpui::px;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().p(px(8.)).size_full().bg(cx.theme().panel()).child(
                Accordion::new("drawn")
                    .item(|item| {
                        item.title(div().flex().gap(px(4.)).child("Drawn").child("title"))
                            .accessibility_label("Drawn title")
                            .title_style(StyleRefinement::default().h(px(56.)))
                            .content_style(StyleRefinement::default().pl(px(40.)))
                            .open(true)
                            .child("Held under it.")
                    })
                    .item(|item| item.title("Words").child("Named by its words.")),
            )
        }
    }

    crate::test::states!(|_, _| Probe, (320., 200.), ["drawn"]);
}
