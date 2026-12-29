//! A virtual list: a list that lays out and draws only the rows in view, for lists of thousands.
//!
//! The behaviour layer's, re-exported as GPUI Kit does: [`v_virtual_list`] (rows) and [`h_virtual_list`] (columns)
//! take the view that owns the rows, an id, the size of every item and a function that makes the items of a range. Only
//! the items the viewport shows are made. A [`VirtualListScrollHandle`] given with
//! [`VirtualList::track_scroll`] scrolls it to an item or to the end, and a scrollbar from [`crate::scroll`] reads it.
//! It draws nothing of its own: the rows are drawn with saseon's tokens by the app.
//!
//! ```
//! use std::rc::Rc;
//!
//! use saseon::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, size};
//! use saseon::virtual_list::{VirtualListScrollHandle, v_virtual_list};
//!
//! struct Rows {
//!     sizes: Rc<Vec<saseon::Size<saseon::Pixels>>>,
//!     scroll: VirtualListScrollHandle,
//! }
//!
//! impl Render for Rows {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         v_virtual_list(cx.entity(), "rows", self.sizes.clone(), |_, range, _, _| {
//!             range.map(|row| div().h(px(24.)).child(format!("Row {row}"))).collect()
//!         })
//!         .track_scroll(&self.scroll)
//!         .size_full()
//!     }
//! }
//! # let _ = size(px(0.), px(24.));
//! ```

pub use gpui_base::{VirtualList, VirtualListScrollHandle, h_virtual_list, v_virtual_list};

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render,
        ScrollStrategy, Size, Styled as _, Window, div, px, size,
    };

    use super::{VirtualListScrollHandle, v_virtual_list};
    use crate::{ActiveTheme as _, styled::ThemeStyled as _, text::Step};

    struct Probe {
        sizes: Rc<Vec<Size<Pixels>>>,
        scroll: VirtualListScrollHandle,
    }

    impl Probe {
        fn new(to: Option<usize>) -> Self {
            let scroll = VirtualListScrollHandle::new();
            if let Some(row) = to {
                scroll.scroll_to_item(row, ScrollStrategy::Center);
            }
            Self {
                sizes: Rc::new(vec![size(px(184.), px(24.)); 1000]),
                scroll,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme();
            let (ink, panel) = (theme.ink(), theme.panel());
            div().size_full().p(px(8.)).bg(theme.ground()).child(
                div()
                    .debug_selector(|| "list".into())
                    .size_full()
                    .bg(panel)
                    .child(
                        v_virtual_list(
                            cx.entity(),
                            "rows",
                            self.sizes.clone(),
                            move |_, range, _, _| {
                                range
                                    .map(|row| {
                                        div()
                                            .debug_selector(move || format!("row-{row}"))
                                            .h(px(24.))
                                            .px(px(8.))
                                            .step(Step::Body)
                                            .text_color(ink)
                                            .child(format!("Row {row}"))
                                    })
                                    .collect()
                            },
                        )
                        .track_scroll(&self.scroll)
                        .size_full(),
                    ),
            )
        }
    }

    crate::test::states!(
        |_, _| Probe::new(None),
        (200., 120.),
        ["list", "row-0", "row-3"]
    );

    /// Asked to centre row 500. The scene is drawn at its size at once and centres it; the tree's window lays out
    /// first at 1920 by 1080, where the scroll is taken, and keeps that offset when it shrinks, so rows 478 on show.
    mod scrolled {
        use super::Probe;

        crate::test::states!(
            |_, _| Probe::new(Some(500)),
            (200., 120.),
            ["list", "row-478", "row-483"]
        );
    }
}
