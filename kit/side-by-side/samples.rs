//! A section has one keyboard-accessible disclosure. When a matrix no longer
//! fits, keep the controls at their real size and label each example locally.
use super::Comparison;
use crate::ui::{
    Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Role, StatefulInteractiveElement as _, Styled as _, base,
    component::{
        IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
    },
    div,
    prelude::FluentBuilder as _,
    px, relative,
};

const LABEL: f32 = 104.;

#[derive(Clone, Copy)]
pub(super) struct Grid {
    columns: usize,
}

impl Grid {
    pub(super) fn new(width: Pixels) -> Self {
        let columns = if width >= px(552.) {
            0
        } else if width >= px(260.) {
            2
        } else {
            1
        };
        Self { columns }
    }

    fn stacked(self) -> bool {
        self.columns > 0
    }

    pub(super) fn page(self) -> Div {
        div()
            .debug_selector(|| "examples".into())
            .flex()
            .flex_col()
            .w_full()
            .px(px(if self.stacked() { 12. } else { 18. }))
            .pb(px(12.))
    }

    pub(super) fn section<const N: usize>(
        self,
        name: &'static str,
        headings: [&'static str; N],
        view: &Comparison,
        cx: &Context<Comparison>,
        rows: impl IntoIterator<Item = impl IntoElement>,
    ) -> Div {
        let key = (view.selected, name);
        let open = !view.closed.contains(&key);
        let colors = base::Theme::global(cx).tokens.colors;
        let action = if open { "Collapse" } else { "Expand" };
        let trigger = Button::new(format!("toggle-{name}"))
            .ghost()
            .small()
            .compact()
            .icon(if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .label(name)
            .accessibility_label(format!("{action} {name}"))
            .aria_expanded(open)
            .on_click(cx.listener(move |view, _, _, cx| {
                if !view.closed.remove(&key) {
                    view.closed.insert(key);
                }
                cx.notify();
            }));
        let header = div()
            .debug_selector(move || format!("row-{name}"))
            .flex()
            .items_center()
            .flex_none()
            .h(px(46.))
            .border_b_1()
            .border_color(colors.border)
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .child(
                div()
                    .when(N > 0 && !self.stacked(), |title| title.w(px(LABEL)))
                    .flex_none()
                    .flex()
                    .child(
                        div()
                            .debug_selector(move || format!("disclosure-{name}"))
                            .child(trigger),
                    ),
            )
            .when(open && !self.stacked(), |line| {
                line.children(headings.map(cell))
            });
        let section = div().flex().flex_none().flex_col().child(header);
        if open {
            section.children(rows)
        } else {
            section
        }
    }

    /// A single row with a group of related controls, such as a radio group.
    pub(super) fn row(self, name: &'static str, contents: impl IntoElement) -> Div {
        let content = div()
            .flex()
            .min_w_0()
            .items_center()
            .when(!self.stacked(), |inner| inner.flex_1())
            .when(self.stacked(), |inner| inner.w_full())
            .child(contents);
        self.line(name, name, content)
    }

    pub(super) fn matrix<const N: usize>(
        self,
        name: &'static str,
        id: &'static str,
        headings: [&'static str; N],
        cells: [Div; N],
    ) -> Div {
        let mut body = div().flex().min_w_0().items_center();
        if self.stacked() {
            body = body
                .w_full()
                .flex_wrap()
                .children(cells.into_iter().enumerate().map(|(i, item)| {
                    div()
                        .w(relative(1. / self.columns as f32))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .h(px(76.))
                        .items_center()
                        .justify_center()
                        .child(div().text_size(px(12.)).child(headings[i]))
                        .child(item.flex_none().w_full().h(px(50.)))
                }));
        } else {
            body = body.flex_1().children(cells);
        }
        self.line(name, id, body)
    }

    fn line(self, name: &'static str, id: &'static str, content: Div) -> Div {
        let label = || div().font_weight(FontWeight::MEDIUM).child(name);
        let group = div()
            .id(format!("group-{id}"))
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .w_full()
            .min_h(px(47.))
            .when(self.stacked(), |group| {
                group.flex_col().gap(px(8.)).py(px(10.)).child(label())
            })
            .when(!self.stacked(), |group| {
                group.items_center().child(label().w(px(LABEL)).flex_none())
            })
            .child(content);
        div()
            .debug_selector(move || format!("row-{id}"))
            .flex_none()
            .child(group)
    }
}

pub(super) fn cell(child: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .child(child)
}
