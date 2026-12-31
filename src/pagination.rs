//! Pages of something long, and a way between them.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div,
};
use gpui_base as base;
use gpui_base::{PaginationItem, PaginationState};

use crate::Selectable as _;
use crate::a11y::static_text;
use crate::button::{Button, ButtonVariants as _};
use crate::icon::IconName;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Disableable as _, Sizable, component::Size};

type PageClick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// GPUI Kit's `Pagination` in saseon's lines, on the behaviour layer's: Previous, the pages (the first, the last, the
/// ones round the current one and an ellipsis for each run left out, [`Self::visible_pages`] at most), then Next, each a
/// ghost [`Button`] and the current page a selected one. [`Self::on_click`] gives the app the page to go to; it holds
/// no state, so the app sets [`Self::current_page`] again. [`Self::compact`] leaves the pages out and draws Previous and
/// Next as their chevrons. Assistive technology reads it as a navigation named "Pagination".
///
/// ```
/// use saseon::IntoElement;
/// use saseon::pagination::Pagination;
///
/// # fn view(page: usize) -> impl IntoElement {
/// Pagination::new("results").current_page(page).total_pages(12).on_click(|page, _, _| { let _ = page; })
/// # }
/// ```
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    size: Size,
    current_page: usize,
    total_pages: usize,
    disabled: bool,
    compact: bool,
    visible_pages: usize,
    on_click: Option<PageClick>,
}

impl Pagination {
    /// The first of one page, with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: Size::Medium,
            current_page: 1,
            total_pages: 1,
            disabled: false,
            compact: false,
            visible_pages: 5,
            on_click: None,
        }
    }

    /// The page shown, counted from 1.
    #[must_use]
    pub fn current_page(mut self, page: usize) -> Self {
        self.current_page = page.max(1);
        self
    }

    /// How many pages there are.
    #[must_use]
    pub fn total_pages(mut self, pages: usize) -> Self {
        self.total_pages = pages.max(1);
        self
    }

    /// Run `click` with the page to go to, from a page, Previous or Next.
    #[must_use]
    pub fn on_click(mut self, click: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(click));
        self
    }

    /// Leaves the pages out: Previous and Next alone, as their chevrons.
    #[must_use]
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// How many pages show at most, five or more.
    #[must_use]
    pub fn visible_pages(mut self, max: usize) -> Self {
        self.visible_pages = max;
        self
    }
}

impl crate::Disableable for Pagination {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Sizable for Pagination {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let click = self.on_click.clone();
        let state = PaginationState::new(self.current_page, self.total_pages)
            .visible_pages(self.visible_pages)
            .disabled(self.disabled || click.is_none())
            .on_change(move |page, window, cx| {
                if let Some(click) = &click {
                    click(&page, window, cx);
                }
            });
        let id = self.id;
        let size = self.size;
        let child_id =
            |part: SharedString| ElementId::NamedChild(std::sync::Arc::new(id.clone()), part);
        let go = |page: Option<usize>| {
            let state = state.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                if let Some(page) = page {
                    state.request_page(page, window, cx);
                }
            }
        };
        let (previous, next) = (state.previous_page(), state.next_page());
        let nav = |id: ElementId, label: &'static str, icon: IconName, page: Option<usize>| {
            let button = if self.compact {
                Button::icon_only(id, icon, label)
            } else {
                Button::new(id).label(label).icon(icon)
            };
            button
                .ghost()
                .with_size(size)
                .disabled(page.is_none())
                .on_click(go(page))
        };
        let mut row = base::Pagination::new(id.clone(), state.clone())
            .debug_selector({
                let id = id.clone();
                move || id.to_string()
            })
            .flex()
            .flex_wrap()
            .items_center()
            .gap_by(Space::Tight)
            .child(nav(
                child_id("previous".into()),
                "Previous",
                IconName::ChevronLeft,
                previous,
            ));
        if !self.compact {
            for item in state.items() {
                row = match item {
                    PaginationItem::Page(page) => row.child(
                        Button::new(child_id(page.to_string().into()))
                            .label(page.to_string())
                            .ghost()
                            .with_size(size)
                            .selected(page == state.current_page())
                            .disabled(state.is_disabled())
                            .accessibility_label(format!("Page {page}"))
                            .on_click(go(Some(page))),
                    ),
                    PaginationItem::Ellipsis(skipped) => row.child(static_text(
                        child_id(format!("{}-{}", skipped.start, skipped.end).into()),
                        "More pages",
                        div()
                            .pad_x(Space::Tight)
                            .tone(Tone::Muted, &theme)
                            .child("…"),
                    )),
                };
            }
        }
        row.child(nav(
            child_id("next".into()),
            "Next",
            IconName::ChevronRight,
            next,
        ))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, Render, TestAppContext, px};

    use super::*;

    struct Probe {
        page: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().downgrade();
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(8.))
                .size_full()
                .bg(cx.theme().panel())
                .child(
                    Pagination::new("results")
                        .current_page(self.page)
                        .total_pages(12)
                        .on_click(move |page, _, cx| {
                            let page = *page;
                            let _ = view.update(cx, |probe, cx| {
                                probe.page = page;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Pagination::new("short")
                        .current_page(1)
                        .total_pages(3)
                        .compact()
                        .on_click(|_, _, _| {}),
                )
        }
    }

    crate::test::states!(|_, _| Probe { page: 6 }, (720., 110.), ["results", "short"]);

    #[gpui::test]
    fn a_page_and_next_go_there(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |_, _| Probe { page: 6 });
        window.simulate_resize(gpui::size(px(720.), px(110.)));
        window.run_until_parked();
        let seven = window.debug_bounds("results-7").expect("drawn");
        window.simulate_click(seven.center(), Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.page), 7);
        let next = window.debug_bounds("results-next").expect("drawn");
        window.simulate_click(next.center(), Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |p, _| p.page), 8);
    }
}
