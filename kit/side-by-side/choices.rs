//! Each size starts in both states. The disabled controls stay put as references.
use super::{Comparison, Grid, samples::cell};
use crate::ui::{
    Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    component::{
        Disableable as _, Sizable as _, Size,
        checkbox::Checkbox,
        radio::{Radio, RadioGroup},
        switch::Switch,
    },
    div, px,
};

const SIZES: [(&str, Size); 4] = [
    ("XSmall", Size::XSmall),
    ("Small", Size::Small),
    ("Medium", Size::Medium),
    ("Large", Size::Large),
];

pub(super) struct Choices {
    checks: [[bool; 2]; 4],
    switches: [[bool; 2]; 4],
    options: [bool; 3],
    labels: [bool; 2],
    radios: [usize; 6],
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            checks: [[false, true]; 4],
            switches: [[false, true]; 4],
            options: [true, false, true],
            labels: [false, true],
            radios: [1; 6],
        }
    }
}

fn matrix(
    grid: Grid,
    view: &Comparison,
    cx: &Context<Comparison>,
    values: &[[bool; 2]; 4],
    control: impl Fn(usize, usize, Size, bool, bool, String) -> crate::ui::AnyElement,
) -> Div {
    let columns = ["Option A", "Option B", "Disabled off", "Disabled on"];
    let rows = SIZES.into_iter().enumerate().map(|(i, (label, size))| {
        let [a, b] = values[i];
        let cells = std::array::from_fn(|j| {
            let name = format!("{label} / {}", columns[j]);
            cell(control(i, j, size, [a, b, false, true][j], j >= 2, name))
                .debug_selector(move || format!("choice-{i}-{j}"))
        });
        grid.matrix(label, label, columns, cells)
    });
    grid.page()
        .child(grid.section("Size", columns, view, cx, rows))
}

pub(super) fn checkboxes(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let choices = &view.choices;
    let page = matrix(
        grid,
        view,
        cx,
        &choices.checks,
        |i, j, size, checked, disabled, name| {
            let control = Checkbox::new(name.clone())
                .accessibility_label(name)
                .with_size(size)
                .checked(checked)
                .disabled(disabled);
            if disabled {
                return control.into_any_element();
            }
            control
                .on_change(cx.listener(move |view, value: &bool, _, cx| {
                    view.choices.checks[i][j] = *value;
                    cx.notify();
                }))
                .into_any_element()
        },
    );
    let count = choices.options.iter().filter(|v| **v).count();
    let all = count == choices.options.len();
    let parent = Checkbox::new("all")
        .label("Select all")
        .checked(all)
        .indeterminate(count > 0 && !all)
        .on_change(cx.listener(|view, value: &bool, _, cx| {
            view.choices.options.fill(*value);
            cx.notify();
        }));
    let children = div().flex().flex_wrap().gap(px(16.)).children(
        ["One", "Two", "Three"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                Checkbox::new(label)
                    .label(label)
                    .checked(choices.options[i])
                    .on_change(cx.listener(move |view, value: &bool, _, cx| {
                        view.choices.options[i] = *value;
                        cx.notify();
                    }))
            }),
    );
    let mixed = Checkbox::new("mixed")
        .label("Mixed")
        .indeterminate(true)
        .disabled(true);
    let page = page.child(grid.section(
        "Group",
        [],
        view,
        cx,
        [
            grid.row("Parent", parent),
            grid.row("Children", children),
            grid.row("Disabled", mixed),
        ],
    ));
    (format!("Group  ·  {count} of 3 selected"), page)
}

pub(super) fn switches(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let choices = &view.choices;
    let page = matrix(
        grid,
        view,
        cx,
        &choices.switches,
        |i, j, size, checked, disabled, name| {
            let control = Switch::new(name.clone())
                .accessibility_label(name)
                .with_size(size)
                .checked(checked)
                .disabled(disabled);
            if disabled {
                return control.into_any_element();
            }
            control
                .on_change(cx.listener(move |view, value: &bool, _, cx| {
                    view.choices.switches[i][j] = *value;
                    cx.notify();
                }))
                .into_any_element()
        },
    );
    let rows = ["Option A", "Option B"]
        .into_iter()
        .enumerate()
        .map(|(i, label)| {
            grid.row(
                label,
                Switch::new(label)
                    .label("Enable")
                    .accessibility_label(format!("Enable {label}"))
                    .checked(choices.labels[i])
                    .on_change(cx.listener(move |view, value: &bool, _, cx| {
                        view.choices.labels[i] = *value;
                        cx.notify();
                    })),
            )
        });
    let page = page.child(grid.section("Labels", [], view, cx, rows));
    let on = choices
        .switches
        .iter()
        .flatten()
        .chain(&choices.labels)
        .filter(|v| **v)
        .count();
    (format!("{on} of 10 switched on"), page)
}

pub(super) fn radios(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let group = |i: usize, name: &'static str, size: Size, vertical: bool| {
        let group = if vertical {
            RadioGroup::vertical(name)
        } else {
            RadioGroup::horizontal(name)
        };
        group
            .selected_index(Some(view.choices.radios[i]))
            .children(
                ["One", "Two", "Three", "Disabled"]
                    .into_iter()
                    .enumerate()
                    .map(|(j, label)| {
                        let id = format!("{name} / {label}");
                        Radio::new(id.clone())
                            .label(label)
                            .accessibility_label(id)
                            .with_size(size)
                            .disabled(j == 3)
                    }),
            )
            .on_change(cx.listener(move |view, selected: &usize, _, cx| {
                view.choices.radios[i] = *selected;
                cx.notify();
            }))
    };
    let sizes = SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| grid.row(name, group(i, name, size, false)));
    let page = grid
        .page()
        .child(grid.section("Size", [], view, cx, sizes))
        .child(
            grid.section(
                "Groups",
                [],
                view,
                cx,
                [
                    grid.row("Vertical", group(4, "Vertical", Size::Medium, true))
                        .py(px(12.)),
                    grid.row(
                        "Disabled",
                        group(5, "Disabled", Size::Medium, false).disabled(true),
                    ),
                ],
            ),
        );
    ("6 groups".into(), page)
}

#[cfg(test)]
pub(super) fn exercise(label: &str, window: &mut crate::ui::VisualTestContext) {
    use crate::ui::{Modifiers, point};
    let click = |window: &mut crate::ui::VisualTestContext, row, x| {
        let bounds = window.debug_bounds(row).unwrap();
        window.simulate_click(
            point(bounds.origin.x + px(x), bounds.center().y),
            Modifiers::none(),
        );
        window.run_until_parked();
    };
    let toggle = |window: &mut crate::ui::VisualTestContext, selector| {
        let at = window.debug_bounds(selector).unwrap().center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    };
    match label {
        "Checkboxes" => {
            toggle(window, "choice-2-0");
            click(window, "row-Parent", 112.);
        }
        "Radios" => {
            click(window, "row-Medium", 112.);
            click(window, "row-Disabled", 112.);
        }
        "Switches" => toggle(window, "choice-1-1"),
        _ => unreachable!(),
    }
}

#[cfg(test)]
impl Choices {
    pub(super) fn verify(&self) {
        assert_eq!(self.checks[2], [true, true]);
        assert_eq!(self.options, [true; 3]);
        assert_eq!(self.radios[2], 0);
        assert_eq!(self.radios[5], 1);
        assert_eq!(self.switches[1], [false, false]);
    }
}
