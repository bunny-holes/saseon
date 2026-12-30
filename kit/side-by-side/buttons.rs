//! The same button cases are compiled against each library.
use super::{Comparison, Grid, samples::cell};
use crate::ui::{
    Context, Div, InteractiveElement as _, ParentElement as _,
    component::{
        Disableable as _, IconName, Selectable as _, Sizable as _, Size,
        button::{Button, ButtonVariant, ButtonVariants as _},
    },
    px,
};

#[derive(Default)]
pub(super) struct Buttons {
    pub(super) clicks: usize,
    pub(super) last: String,
}

fn sample(id: String, cx: &Context<Comparison>) -> Button {
    Button::new(id.clone())
        .tooltip(id.clone())
        .accessibility_label(id.clone())
        .on_click(cx.listener(move |view, _, _, cx| {
            view.buttons.last.clone_from(&id);
            view.buttons.clicks += 1;
            cx.notify();
        }))
}

pub(super) fn render(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    use ButtonVariant::*;
    let variants = [
        ("Default", Default),
        ("Primary", Primary),
        ("Secondary", Secondary),
        ("Danger", Danger),
        ("Info", Info),
        ("Success", Success),
        ("Warning", Warning),
        ("Ghost", Ghost),
        ("Link", Link),
        ("Text", Text),
    ];
    let states = ["Rest", "Outline", "Selected", "Disabled"];
    let rows = variants.into_iter().map(|(name, variant)| {
        let button = |state| {
            sample(format!("{name} / {state}"), cx)
                .with_variant(variant)
                .label("Button")
        };
        grid.matrix(
            name,
            name,
            states,
            [
                cell(button(states[0]))
                    .debug_selector(move || format!("{}-rest", name.to_lowercase())),
                cell(button(states[1]).outline()),
                cell(button(states[2]).selected(true)),
                cell(button(states[3]).disabled(true))
                    .debug_selector(move || format!("{}-disabled", name.to_lowercase())),
            ],
        )
    });
    let sizes = [
        ("XSmall", Size::XSmall),
        ("Small", Size::Small),
        ("Medium", Size::Medium),
        ("Large", Size::Large),
        ("42 px", Size::Size(px(42.))),
    ];
    let extras = ["Compact", "Icon", "With icon", "Caret", "Loading"];
    let extra = |index: usize| sample(extras[index].to_owned(), cx).primary();
    let size_labels = sizes.map(|(name, _)| name);
    let size_row = grid.matrix(
        "Primary",
        "button-sizes",
        size_labels,
        sizes.map(|(name, size)| {
            cell(
                sample(format!("Size / {name}"), cx)
                    .primary()
                    .label("Go")
                    .with_size(size),
            )
        }),
    );
    let extra_row = grid.matrix(
        "Primary",
        "button-content",
        extras,
        [
            cell(extra(0).label("Go").compact()),
            cell(extra(1).icon(IconName::Check)),
            cell(extra(2).icon(IconName::Check).label("Go")),
            cell(extra(3).label("Go").dropdown_caret(true)),
            cell(extra(4).label("Go").loading(true)),
        ],
    );
    let page = grid
        .page()
        .child(grid.section("Variant", states, view, cx, rows))
        .child(grid.section("Size", size_labels, view, cx, [size_row]))
        .child(grid.section("Content", extras, view, cx, [extra_row]));
    let count = variants.len() * states.len() + sizes.len() + extras.len();
    let status = match view.buttons.clicks {
        0 => format!("{count} samples"),
        1 => format!("{}  ·  1 click", view.buttons.last),
        n => format!("{}  ·  {n} clicks", view.buttons.last),
    };
    (status, page)
}
