//! Interactive samples for action and navigation components across both libraries.
use super::{Comparison, Grid, samples::cell};
use crate::ui::{
    Anchor, Axis, Context, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, ScrollHandle, SharedString, Styled as _, Window,
    assets::IconName as Symbol,
    base,
    component::{
        Disableable as _, Icon, Placement, Selectable as _, Sizable as _, Size,
        breadcrumb::{Breadcrumb, BreadcrumbItem},
        button::{
            Button, ButtonGroup, ButtonVariant, ButtonVariants as _, DropdownButton, Toggle,
            ToggleGroup, ToggleVariant, ToggleVariants as _,
        },
        clipboard::Clipboard,
        link::Link,
        menu::PopupMenuItem,
        pagination::Pagination,
        stepper::{Stepper, StepperItem},
        tab::{Tab, TabBar},
        tag::{Tag, TagVariant},
        toolbar::{Toolbar, ToolbarGroup},
    },
    div, px,
};

const FOUR_SIZES: [(&str, Size); 4] = [
    ("XSmall", Size::XSmall),
    ("Small", Size::Small),
    ("Medium", Size::Medium),
    ("Large", Size::Large),
];

const THREE_SIZES: [(&str, Size); 3] = [
    ("Small", Size::Small),
    ("Medium", Size::Medium),
    ("Large", Size::Large),
];

const ALIGNMENTS: [&str; 3] = ["Left", "Center", "Right"];
const FORMATS: [&str; 3] = ["Bold", "Italic", "Underline"];
const RANGES: [&str; 3] = ["Day", "Week", "Month"];
const MAIN_TABS: [&str; 3] = ["Account", "Billing", "Team"];
const TAG_STATUSES: [(&str, TagVariant); 4] = [
    ("Draft", TagVariant::Secondary),
    ("Review", TagVariant::Warning),
    ("Shipped", TagVariant::Success),
    ("Blocked", TagVariant::Danger),
];
const BREADCRUMB_TRAIL: [&str; 4] = ["Workspace", "Packages", "saseon", "Actions"];
const STEPPER_HORIZONTAL: [&str; 4] = ["Account", "Plan", "Pay", "Done"];

pub(super) struct State {
    // Toggle
    toggle_variants: [[bool; 2]; 2],
    toggle_sizes: [bool; 4],
    toggle_content: [bool; 3],

    // Toggle Group
    toggle_group_single: usize,
    toggle_group_multi: [bool; 3],
    toggle_group_segmented: usize,
    toggle_group_icons: usize,
    toggle_group_sizes: [usize; 3],

    // Button Group
    button_group_single: usize,
    button_group_multi: Vec<usize>,
    button_group_outline: usize,
    button_group_compact: usize,
    button_group_vertical: usize,
    button_group_sizes: [usize; 3],

    // Dropdown Button
    dropdown_action: String,
    dropdown_count: usize,
    dropdown_format: usize,
    dropdown_target: usize,

    // Toolbar
    toolbar_history: usize,
    toolbar_styles: [bool; 3],
    toolbar_align: usize,
    toolbar_last: String,

    // Tabs
    tab_default: usize,
    tab_panel_clicks: [usize; 3],
    tab_variants: [usize; 5],
    tab_icons: usize,
    tab_disabled: usize,
    tab_scroll: usize,
    tab_scroll_handle: ScrollHandle,
    tab_sizes: [usize; 4],

    // Tag
    tag_status: usize,

    // Link
    link_clicks: usize,
    link_last: String,

    // Clipboard
    clipboard_last: String,
    clipboard_count: usize,
    clipboard_seq: usize,

    // Breadcrumb
    breadcrumb_depth: usize,
    breadcrumb_last: String,

    // Pagination
    pagination_full: usize,
    pagination_compact: usize,
    pagination_sizes: [usize; 3],

    // Stepper
    stepper_horizontal: usize,
    stepper_centered: usize,
    stepper_vertical: usize,
    stepper_sizes: [usize; 4],
}

impl Default for State {
    fn default() -> Self {
        Self {
            toggle_variants: [[false, true], [false, true]],
            toggle_sizes: [true, false, true, false],
            toggle_content: [true, false, true],

            toggle_group_single: 1,
            toggle_group_multi: [true, false, true],
            toggle_group_segmented: 0,
            toggle_group_icons: 0,
            toggle_group_sizes: [0, 1, 2],

            button_group_single: 0,
            button_group_multi: vec![0, 2],
            button_group_outline: 1,
            button_group_compact: 1,
            button_group_vertical: 0,
            button_group_sizes: [0, 1, 2],

            dropdown_action: "Save".into(),
            dropdown_count: 0,
            dropdown_format: 0,
            dropdown_target: 0,

            toolbar_history: 2,
            toolbar_styles: [true, false, false],
            toolbar_align: 0,
            toolbar_last: "Ready".into(),

            tab_default: 0,
            tab_panel_clicks: [0; 3],
            tab_variants: [0, 1, 0, 1, 0],
            tab_icons: 0,
            tab_disabled: 0,
            tab_scroll: 0,
            tab_scroll_handle: ScrollHandle::default(),
            tab_sizes: [0; 4],

            tag_status: 1,

            link_clicks: 0,
            link_last: String::new(),

            clipboard_last: String::new(),
            clipboard_count: 0,
            clipboard_seq: 1,

            breadcrumb_depth: BREADCRUMB_TRAIL.len(),
            breadcrumb_last: BREADCRUMB_TRAIL[BREADCRUMB_TRAIL.len() - 1].into(),

            pagination_full: 2,
            pagination_compact: 2,
            pagination_sizes: [2, 2, 1],

            stepper_horizontal: 1,
            stepper_centered: 2,
            stepper_vertical: 1,
            stepper_sizes: [1, 1, 1, 1],
        }
    }
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    _window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "toggle" => toggle(view, cx, grid),
        "toggle-group" => toggle_group(view, cx, grid),
        "button-group" => button_group(view, cx, grid),
        "dropdown-button" => dropdown_button(view, cx, grid),
        "toolbar" => toolbar(view, cx, grid),
        "tabs" => tabs(view, cx, grid),
        "tag" => tag(view, cx, grid),
        "link" => link(view, cx, grid),
        "clipboard" => clipboard(view, cx, grid),
        "breadcrumb" => breadcrumb(view, cx, grid),
        "pagination" => pagination(view, cx, grid),
        "stepper" => stepper(view, cx, grid),
        _ => unreachable!("unknown action page: {slug}"),
    }
}

fn named_toggle(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Toggle {
    let name = name.into();
    let control = Toggle::new(id).tooltip(name.clone());
    library!(control.accessibility_label(name), control)
}

fn named_tab_bar(id: impl Into<ElementId>, name: &'static str) -> TabBar {
    let bar = TabBar::new(id);
    library!(bar.accessibility_label(name), {
        let _ = name;
        bar
    })
}

fn icon_tab(icon: Symbol, name: &'static str) -> Tab {
    let tab = Tab::new().icon(icon);
    library!(
        tab.accessibility_label(name).tooltip(name),
        tab.aria_label(name)
    )
}

fn named_tag(variant: TagVariant, text: &'static str, a11y: impl Into<SharedString>) -> Tag {
    let a11y = a11y.into();
    let tag = Tag::new().with_variant(variant).child(text);
    library!(tag.accessibility_label(a11y), {
        let _ = a11y;
        tag
    })
}

fn text_link(id: impl Into<ElementId>, text: &'static str) -> Link {
    library!(Link::new(id).label(text), Link::new(id).child(text))
}

fn link_tooltip(control: Link, tip: &'static str) -> Link {
    library!(control.tooltip(tip), {
        let _ = tip;
        control
    })
}

fn step_item(label: &'static str) -> StepperItem {
    let item = StepperItem::new().child(label);
    library!(item.accessibility_label(label), item)
}

fn wide_block(child: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .py(px(10.))
        .gap(px(8.))
        .child(child)
}

fn toggle(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let columns = ["Off", "On", "Disabled off", "Disabled on"];
    let variants = [
        ("Ghost", ToggleVariant::Ghost),
        ("Outline", ToggleVariant::Outline),
    ];
    let variant_rows = variants
        .into_iter()
        .enumerate()
        .map(|(i, (name, variant))| {
            let [a, b] = state.toggle_variants[i];
            let cells = std::array::from_fn(|j| {
                let id = format!("toggle-{i}-{j}");
                let checked = [a, b, false, true][j];
                let disabled = j >= 2;
                let mut control = named_toggle(id.clone(), format!("{name} / {}", columns[j]))
                    .with_variant(variant)
                    .label("Pin")
                    .checked(checked)
                    .disabled(disabled);
                if !disabled {
                    control = control.on_click(cx.listener(move |view, on: &bool, _, cx| {
                        view.actions.toggle_variants[i][j] = *on;
                        cx.notify();
                    }));
                }
                cell(control).debug_selector(move || format!("cell-{id}"))
            });
            grid.matrix(name, name, columns, cells)
        });

    let size_labels = FOUR_SIZES.map(|(name, _)| name);
    let size_row = grid.matrix(
        "Outline",
        "toggle-sizes",
        size_labels,
        std::array::from_fn(|i| {
            let (name, size) = FOUR_SIZES[i];
            let id = format!("toggle-size-{i}");
            let control = named_toggle(id.clone(), format!("Size / {name}"))
                .outline()
                .with_size(size)
                .label("Pin")
                .checked(state.toggle_sizes[i])
                .on_click(cx.listener(move |view, on: &bool, _, cx| {
                    view.actions.toggle_sizes[i] = *on;
                    cx.notify();
                }));
            cell(control).debug_selector(move || format!("cell-{id}"))
        }),
    );

    let content_labels = ["Icon", "With icon", "Label"];
    let content_row = grid.matrix(
        "Ghost",
        "toggle-content",
        content_labels,
        [
            cell(
                named_toggle("toggle-icon-only", "Star")
                    .ghost()
                    .icon(Symbol::Star)
                    .checked(state.toggle_content[0])
                    .on_click(cx.listener(|view, on: &bool, _, cx| {
                        view.actions.toggle_content[0] = *on;
                        cx.notify();
                    })),
            )
            .debug_selector(|| "cell-toggle-icon-only".into()),
            cell(
                named_toggle("toggle-icon-label", "Bookmark")
                    .outline()
                    .icon(Symbol::Bookmark)
                    .label("Save")
                    .checked(state.toggle_content[1])
                    .on_click(cx.listener(|view, on: &bool, _, cx| {
                        view.actions.toggle_content[1] = *on;
                        cx.notify();
                    })),
            ),
            cell(
                named_toggle("toggle-label-only", "Mute")
                    .ghost()
                    .label("Mute")
                    .checked(state.toggle_content[2])
                    .on_click(cx.listener(|view, on: &bool, _, cx| {
                        view.actions.toggle_content[2] = *on;
                        cx.notify();
                    })),
            ),
        ],
    );

    let on = state
        .toggle_variants
        .iter()
        .flatten()
        .chain(&state.toggle_sizes)
        .chain(&state.toggle_content)
        .filter(|v| **v)
        .count();
    let page = grid
        .page()
        .child(grid.section("Variant", columns, view, cx, variant_rows))
        .child(grid.section("Size", size_labels, view, cx, [size_row]))
        .child(grid.section("Content", content_labels, view, cx, [content_row]));
    (format!("{on} of 11 active"), page)
}

fn toggle_group(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;

    let single = ToggleGroup::new("tg-single")
        .single()
        .outline()
        .accessibility_label("Alignment")
        .children(ALIGNMENTS.into_iter().enumerate().map(|(i, label)| {
            Toggle::new(("tg-single", i))
                .label(label)
                .checked(state.toggle_group_single == i)
        }))
        .on_click(cx.listener(|view, cells: &Vec<bool>, _, cx| {
            if let Some(pos) = cells.iter().position(|on| *on) {
                view.actions.toggle_group_single = pos;
                cx.notify();
            }
        }));

    let multi_icons = [Symbol::Bold, Symbol::Italic, Symbol::Underline];
    let multi = ToggleGroup::new("tg-multi")
        .outline()
        .accessibility_label("Text formatting")
        .children(FORMATS.into_iter().enumerate().map(|(i, label)| {
            named_toggle(("tg-multi", i), label)
                .icon(multi_icons[i])
                .checked(state.toggle_group_multi[i])
        }))
        .on_click(cx.listener(|view, cells: &Vec<bool>, _, cx| {
            for (slot, &on) in view.actions.toggle_group_multi.iter_mut().zip(cells) {
                *slot = on;
            }
            cx.notify();
        }));

    let segmented = ToggleGroup::new("tg-segmented")
        .segmented()
        .single()
        .outline()
        .accessibility_label("Date range")
        .children(RANGES.into_iter().enumerate().map(|(i, label)| {
            Toggle::new(("tg-segmented", i))
                .label(label)
                .checked(state.toggle_group_segmented == i)
        }))
        .on_click(cx.listener(|view, cells: &Vec<bool>, _, cx| {
            if let Some(pos) = cells.iter().position(|on| *on) {
                view.actions.toggle_group_segmented = pos;
                cx.notify();
            }
        }));

    let view_modes = [
        ("List view", Symbol::List),
        ("Grid view", Symbol::LayoutGrid),
        ("Column view", Symbol::Columns2),
    ];
    let icons = ToggleGroup::new("tg-icons")
        .segmented()
        .single()
        .outline()
        .accessibility_label("Layout view")
        .children(view_modes.into_iter().enumerate().map(|(i, (name, icon))| {
            named_toggle(("tg-icons", i), name)
                .icon(icon)
                .checked(state.toggle_group_icons == i)
        }))
        .on_click(cx.listener(|view, cells: &Vec<bool>, _, cx| {
            if let Some(pos) = cells.iter().position(|on| *on) {
                view.actions.toggle_group_icons = pos;
                cx.notify();
            }
        }));

    let disabled = ToggleGroup::new("tg-disabled")
        .segmented()
        .single()
        .outline()
        .disabled(true)
        .accessibility_label("Disabled options")
        .child(Toggle::new("tg-dis-a").label("Off"))
        .child(Toggle::new("tg-dis-b").label("On").checked(true));

    let size_rows = THREE_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| {
            let group = ToggleGroup::new(format!("tg-size-{name}"))
                .segmented()
                .single()
                .outline()
                .with_size(size)
                .accessibility_label(format!("{name} range"))
                .children(RANGES.into_iter().enumerate().map(|(j, label)| {
                    Toggle::new(format!("tg-size-{i}-{j}"))
                        .label(label)
                        .checked(state.toggle_group_sizes[i] == j)
                }))
                .on_click(cx.listener(move |view, cells: &Vec<bool>, _, cx| {
                    if let Some(pos) = cells.iter().position(|on| *on) {
                        view.actions.toggle_group_sizes[i] = pos;
                        cx.notify();
                    }
                }));
            grid.row(name, group)
        });

    let multi_count = state.toggle_group_multi.iter().filter(|v| **v).count();
    let status = format!(
        "{}  ·  {multi_count} formats  ·  {}",
        ALIGNMENTS[state.toggle_group_single], RANGES[state.toggle_group_segmented]
    );
    let page = grid
        .page()
        .child(grid.section(
            "Mode",
            [],
            view,
            cx,
            [
                grid.row("Single", single),
                grid.row("Multiple", multi),
                grid.row("Segmented", segmented),
                grid.row("Icons", icons),
                grid.row("Disabled", disabled),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

fn button_group(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;

    let single = ButtonGroup::new("bg-single")
        .children(RANGES.into_iter().enumerate().map(|(i, label)| {
            Button::new(format!("bg-single-{i}"))
                .label(label)
                .selected(state.button_group_single == i)
        }))
        .on_click(cx.listener(|view, pressed: &Vec<usize>, _, cx| {
            if let Some(&first) = pressed.first() {
                view.actions.button_group_single = first;
                cx.notify();
            }
        }));

    let multi_icons = [Symbol::Bold, Symbol::Italic, Symbol::Underline];
    let multi = ButtonGroup::new("bg-multi")
        .multiple(true)
        .outline()
        .children(FORMATS.into_iter().enumerate().map(|(i, label)| {
            Button::new(format!("bg-multi-{i}"))
                .icon(multi_icons[i])
                .tooltip(label)
                .accessibility_label(label)
                .selected(state.button_group_multi.contains(&i))
        }))
        .on_click(cx.listener(|view, pressed: &Vec<usize>, _, cx| {
            view.actions.button_group_multi.clone_from(pressed);
            cx.notify();
        }));

    let outline = ButtonGroup::new("bg-outline")
        .outline()
        .with_variant(ButtonVariant::Primary)
        .children(
            ["List", "Grid", "Board"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    Button::new(format!("bg-outline-{i}"))
                        .label(label)
                        .selected(state.button_group_outline == i)
                }),
        )
        .on_click(cx.listener(|view, pressed: &Vec<usize>, _, cx| {
            if let Some(&first) = pressed.first() {
                view.actions.button_group_outline = first;
                cx.notify();
            }
        }));

    let compact = ButtonGroup::new("bg-compact")
        .compact()
        .outline()
        .children(
            ["1x", "2x", "4x"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    Button::new(format!("bg-compact-{i}"))
                        .label(label)
                        .selected(state.button_group_compact == i)
                }),
        )
        .on_click(cx.listener(|view, pressed: &Vec<usize>, _, cx| {
            if let Some(&first) = pressed.first() {
                view.actions.button_group_compact = first;
                cx.notify();
            }
        }));

    let vertical = ButtonGroup::new("bg-vertical")
        .layout(Axis::Vertical)
        .outline()
        .children(
            ["Top", "Middle", "Bottom"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    Button::new(format!("bg-vertical-{i}"))
                        .label(label)
                        .selected(state.button_group_vertical == i)
                }),
        )
        .on_click(cx.listener(|view, pressed: &Vec<usize>, _, cx| {
            if let Some(&first) = pressed.first() {
                view.actions.button_group_vertical = first;
                cx.notify();
            }
        }));

    let disabled = ButtonGroup::new("bg-disabled")
        .disabled(true)
        .child(Button::new("bg-dis-0").label("Off"))
        .child(Button::new("bg-dis-1").label("On").selected(true));

    let size_rows = THREE_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| {
            let group = ButtonGroup::new(format!("bg-size-{name}"))
                .outline()
                .with_size(size)
                .children(RANGES.into_iter().enumerate().map(|(j, label)| {
                    Button::new(format!("bg-size-{i}-{j}"))
                        .label(label)
                        .selected(state.button_group_sizes[i] == j)
                }))
                .on_click(cx.listener(move |view, pressed: &Vec<usize>, _, cx| {
                    if let Some(&first) = pressed.first() {
                        view.actions.button_group_sizes[i] = first;
                        cx.notify();
                    }
                }));
            grid.row(name, group)
        });

    let status = format!(
        "Range: {}  ·  {} styles",
        RANGES[state.button_group_single],
        state.button_group_multi.len()
    );
    let page = grid
        .page()
        .child(grid.section(
            "Selection",
            [],
            view,
            cx,
            [
                grid.row("Single", single),
                grid.row("Multiple", multi),
                grid.row("Outline", outline),
                grid.row("Compact", compact),
                grid.row("Vertical", vertical).py(px(8.)),
                grid.row("Disabled", disabled),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

fn dropdown_button(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let entity = cx.weak_entity();
    let format_names = ["Markdown", "HTML", "Plain text"];
    let target_names = ["Draft", "Review", "Public"];
    let current_format = state.dropdown_format;
    let current_target = state.dropdown_target;

    let default_dd = DropdownButton::new("dd-default")
        .button(
            Button::new("dd-default-btn")
                .label("Save")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.dropdown_action = "Save".into();
                    view.actions.dropdown_count += 1;
                    cx.notify();
                })),
        )
        .menu_accessibility_label("More save actions")
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                for label in ["Save as", "Save all"] {
                    let entity = entity.clone();
                    menu = menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.actions.dropdown_action = label.into();
                            view.actions.dropdown_count += 1;
                            cx.notify();
                        });
                    }));
                }
                menu = menu.separator();
                for (i, label) in format_names.into_iter().enumerate() {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(label)
                            .checked(current_format == i)
                            .on_click(move |_, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.actions.dropdown_format = i;
                                    view.actions.dropdown_action = format!("Format: {label}");
                                    view.actions.dropdown_count += 1;
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    let primary_dd = DropdownButton::new("dd-primary")
        .primary()
        .button(
            Button::new("dd-primary-btn")
                .label("Publish")
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.actions.dropdown_action =
                        format!("Publish ({})", target_names[view.actions.dropdown_target]);
                    view.actions.dropdown_count += 1;
                    cx.notify();
                })),
        )
        .menu_accessibility_label("Publish options")
        .dropdown_menu_with_anchor(Anchor::TopRight, {
            let entity = entity.clone();
            move |mut menu, _, _| {
                for (i, label) in target_names.into_iter().enumerate() {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(label)
                            .checked(current_target == i)
                            .on_click(move |_, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.actions.dropdown_target = i;
                                    view.actions.dropdown_action = format!("Target: {label}");
                                    view.actions.dropdown_count += 1;
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    let outline_dd = DropdownButton::new("dd-outline")
        .primary()
        .outline()
        .button(
            Button::new("dd-outline-btn")
                .icon(Symbol::Download)
                .label("Export")
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.actions.dropdown_action =
                        format!("Export {}", format_names[view.actions.dropdown_format]);
                    view.actions.dropdown_count += 1;
                    cx.notify();
                })),
        )
        .menu_accessibility_label("Export options")
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                for label in ["Export CSV", "Export JSON"] {
                    let entity = entity.clone();
                    menu = menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.actions.dropdown_action = label.into();
                            view.actions.dropdown_count += 1;
                            cx.notify();
                        });
                    }));
                }
                menu
            }
        });

    let danger_dd = DropdownButton::new("dd-danger")
        .danger()
        .outline()
        .button(
            Button::new("dd-danger-btn")
                .label("Archive")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.dropdown_action = "Archive".into();
                    view.actions.dropdown_count += 1;
                    cx.notify();
                })),
        )
        .menu_accessibility_label("More destructive actions")
        .dropdown_menu({
            let entity = entity.clone();
            move |menu, _, _| {
                let archive_entity = entity.clone();
                let delete_entity = entity.clone();
                menu.item(
                    PopupMenuItem::new("Move to archive").on_click(move |_, _, cx| {
                        let _ = archive_entity.update(cx, |view, cx| {
                            view.actions.dropdown_action = "Move to archive".into();
                            view.actions.dropdown_count += 1;
                            cx.notify();
                        });
                    }),
                )
                .separator()
                .item(
                    PopupMenuItem::new("Delete")
                        .danger()
                        .on_click(move |_, _, cx| {
                            let _ = delete_entity.update(cx, |view, cx| {
                                view.actions.dropdown_action = "Delete".into();
                                view.actions.dropdown_count += 1;
                                cx.notify();
                            });
                        }),
                )
            }
        });

    let disabled_dd = DropdownButton::new("dd-disabled")
        .disabled(true)
        .button(Button::new("dd-disabled-btn").label("Locked"))
        .menu_accessibility_label("Locked options")
        .dropdown_menu(|menu, _, _| menu.item(PopupMenuItem::new("Unavailable").disabled(true)));

    let size_rows = THREE_SIZES.into_iter().map(|(name, size)| {
        let entity = entity.clone();
        let control = DropdownButton::new(format!("dd-size-{name}"))
            .outline()
            .with_size(size)
            .button(
                Button::new(format!("dd-size-btn-{name}"))
                    .label("Run")
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.actions.dropdown_action = format!("Run ({name})");
                        view.actions.dropdown_count += 1;
                        cx.notify();
                    })),
            )
            .menu_accessibility_label(format!("{name} run options"))
            .dropdown_menu(move |menu, _, _| {
                let entity = entity.clone();
                menu.item(PopupMenuItem::new("Run once").on_click(move |_, _, cx| {
                    let _ = entity.update(cx, |view, cx| {
                        view.actions.dropdown_action = format!("Run once ({name})");
                        view.actions.dropdown_count += 1;
                        cx.notify();
                    });
                }))
            });
        grid.row(name, control)
    });

    let status = match state.dropdown_count {
        0 => format!("Ready  ·  {}", format_names[state.dropdown_format]),
        1 => format!("{}  ·  1 action", state.dropdown_action),
        n => format!("{}  ·  {n} actions", state.dropdown_action),
    };
    let page = grid
        .page()
        .child(grid.section(
            "Variant",
            [],
            view,
            cx,
            [
                grid.row("Default", default_dd),
                grid.row("Primary", primary_dd),
                grid.row("Outline", outline_dd),
                grid.row("Danger", danger_dd),
                grid.row("Disabled", disabled_dd),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

fn toolbar_icon_btn(id: impl Into<ElementId>, icon: Symbol, name: &'static str) -> Button {
    Button::new(id)
        .ghost()
        .icon(icon)
        .tooltip_placement(Placement::Bottom)
        .tooltip(name)
        .accessibility_label(name)
}

fn toolbar(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;

    let history_group = ToolbarGroup::new("tb-history")
        .label("History")
        .child(
            toolbar_icon_btn("tb-undo", Symbol::Undo, "Undo")
                .disabled(state.toolbar_history == 0)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.toolbar_history = view.actions.toolbar_history.saturating_sub(1);
                    view.actions.toolbar_last = "Undo".into();
                    cx.notify();
                })),
        )
        .child(
            toolbar_icon_btn("tb-redo", Symbol::Redo, "Redo")
                .disabled(state.toolbar_history >= 5)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.toolbar_history = (view.actions.toolbar_history + 1).min(5);
                    view.actions.toolbar_last = "Redo".into();
                    cx.notify();
                })),
        );

    let style_icons = [Symbol::Bold, Symbol::Italic, Symbol::Underline];
    let format_group = ToolbarGroup::new("tb-format").label("Formatting").children(
        FORMATS.into_iter().enumerate().map(|(i, name)| {
            named_toggle(format!("tb-style-{i}"), name)
                .ghost()
                .icon(style_icons[i])
                .checked(state.toolbar_styles[i])
                .on_click(cx.listener(move |view, on: &bool, _, cx| {
                    view.actions.toolbar_styles[i] = *on;
                    view.actions.toolbar_last =
                        format!("{name} {}", if *on { "on" } else { "off" });
                    cx.notify();
                }))
        }),
    );

    let align_icons = [
        Symbol::TextAlignStart,
        Symbol::TextAlignCenter,
        Symbol::TextAlignEnd,
    ];
    let align_group = ToolbarGroup::new("tb-align").label("Alignment").children(
        ALIGNMENTS.into_iter().enumerate().map(|(i, name)| {
            toolbar_icon_btn(format!("tb-align-{i}"), align_icons[i], name)
                .selected(state.toolbar_align == i)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.actions.toolbar_align = i;
                    view.actions.toolbar_last = format!("Align {name}");
                    cx.notify();
                }))
        }),
    );

    let editor = Toolbar::new("tb-editor")
        .child(history_group)
        .child(format_group)
        .child(align_group);

    let size_spec = [
        ("XSmall", Size::XSmall),
        ("Small", Size::Small),
        ("Medium", Size::Medium),
    ];
    let size_rows = size_spec.into_iter().map(|(name, size)| {
        let bar = Toolbar::new(format!("tb-size-{name}"))
            .with_size(size)
            .child(
                toolbar_icon_btn(format!("tb-{name}-cut"), Symbol::Scissors, "Cut").on_click(
                    cx.listener(move |view, _, _, cx| {
                        view.actions.toolbar_last = format!("Cut ({name})");
                        cx.notify();
                    }),
                ),
            )
            .child(
                toolbar_icon_btn(format!("tb-{name}-copy"), Symbol::Copy, "Copy").on_click(
                    cx.listener(move |view, _, _, cx| {
                        view.actions.toolbar_last = format!("Copy ({name})");
                        cx.notify();
                    }),
                ),
            )
            .child(
                toolbar_icon_btn(format!("tb-{name}-search"), Symbol::Search, "Find").on_click(
                    cx.listener(move |view, _, _, cx| {
                        view.actions.toolbar_last = format!("Find ({name})");
                        cx.notify();
                    }),
                ),
            );
        grid.row(name, bar)
    });

    let disabled_bar = Toolbar::new("tb-disabled")
        .disabled(true)
        .child(toolbar_icon_btn("tb-dis-undo", Symbol::Undo, "Undo").disabled(true))
        .child(toolbar_icon_btn("tb-dis-redo", Symbol::Redo, "Redo").disabled(true));

    let status = format!(
        "{}  ·  Step {}  ·  {}",
        state.toolbar_last, state.toolbar_history, ALIGNMENTS[state.toolbar_align]
    );
    let page = grid
        .page()
        .child(grid.section("Editor", [], view, cx, [wide_block(editor)]))
        .child(grid.section("Size", [], view, cx, size_rows))
        .child(grid.section("State", [], view, cx, [grid.row("Disabled", disabled_bar)]));
    (status, page)
}

fn tabs(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let active = state.tab_default;
    let colors = base::Theme::global(cx).tokens.colors;

    let main_bar = named_tab_bar("tabs-main", "Workspace sections")
        .selected_index(active)
        .children(MAIN_TABS)
        .on_click(cx.listener(|view, index: &usize, _, cx| {
            view.actions.tab_default = *index;
            cx.notify();
        }));

    let panel_copy = [
        "Profile name, email, and preferences.",
        "Plan details, invoices, and payment method.",
        "Members, roles, and pending invites.",
    ][active];
    let panel_action = ["Update profile", "View invoice", "Invite member"][active];
    let panel = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .w_full()
        .p(px(12.))
        .border_1()
        .border_color(colors.border)
        .child(div().text_size(px(13.)).child(panel_copy))
        .child(
            Button::new(format!("tab-panel-action-{active}"))
                .small()
                .outline()
                .label(format!(
                    "{panel_action} ({})",
                    state.tab_panel_clicks[active]
                ))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.actions.tab_panel_clicks[active] += 1;
                    cx.notify();
                })),
        );

    let variant_row = |idx: usize, name: &'static str, make: fn(TabBar) -> TabBar| {
        let bar = make(
            named_tab_bar(format!("tabs-var-{idx}"), name)
                .selected_index(state.tab_variants[idx])
                .children(["One", "Two", "Three"])
                .on_click(cx.listener(move |view, index: &usize, _, cx| {
                    view.actions.tab_variants[idx] = *index;
                    cx.notify();
                })),
        );
        grid.row(name, bar)
    };

    let icons_bar = named_tab_bar("tabs-icons", "Icon views")
        .segmented()
        .selected_index(state.tab_icons)
        .child(icon_tab(Symbol::House, "Home"))
        .child(icon_tab(Symbol::Search, "Search"))
        .child(icon_tab(Symbol::Settings, "Settings"))
        .on_click(cx.listener(|view, index: &usize, _, cx| {
            view.actions.tab_icons = *index;
            cx.notify();
        }));

    let disabled_bar = named_tab_bar("tabs-disabled", "Status tabs")
        .underline()
        .selected_index(state.tab_disabled)
        .child(Tab::new().label("Open"))
        .child(Tab::new().label("Review"))
        .child(Tab::new().label("Locked").disabled(true))
        .on_click(cx.listener(|view, index: &usize, _, cx| {
            view.actions.tab_disabled = *index;
            cx.notify();
        }));

    let scroll_bar = named_tab_bar("tabs-scroll", "Scrollable tabs")
        .underline()
        .track_scroll(&state.tab_scroll_handle)
        .max_width(px(260.))
        .selected_index(state.tab_scroll)
        .children((1..=8).map(|n| format!("Tab {n}")))
        .on_click(cx.listener(|view, index: &usize, _, cx| {
            view.actions.tab_scroll = *index;
            cx.notify();
        }));

    let size_rows = FOUR_SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let bar = named_tab_bar(format!("tabs-size-{i}"), name)
            .pill()
            .with_size(size)
            .selected_index(state.tab_sizes[i])
            .children(["Day", "Week", "Month"])
            .on_click(cx.listener(move |view, index: &usize, _, cx| {
                view.actions.tab_sizes[i] = *index;
                cx.notify();
            }));
        grid.row(name, bar)
    });

    let status = format!(
        "{}  ·  Scroll: Tab {}",
        MAIN_TABS[active],
        state.tab_scroll + 1
    );
    let page = grid
        .page()
        .child(
            grid.section(
                "Interactive",
                [],
                view,
                cx,
                [wide_block(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(main_bar)
                        .child(panel),
                )],
            ),
        )
        .child(grid.section(
            "Variants",
            [],
            view,
            cx,
            [
                variant_row(0, "Underline", TabBar::underline),
                variant_row(1, "Pill", TabBar::pill),
                variant_row(2, "Outline", TabBar::outline),
                variant_row(3, "Segmented", TabBar::segmented),
                variant_row(4, "Folder", TabBar::folder),
            ],
        ))
        .child(grid.section(
            "Features",
            [],
            view,
            cx,
            [
                grid.row("Icons", icons_bar),
                grid.row("Disabled", disabled_bar),
                grid.row("Scrollable", scroll_bar),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

fn tag(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let variants = [
        ("Primary", TagVariant::Primary),
        ("Secondary", TagVariant::Secondary),
        ("Danger", TagVariant::Danger),
        ("Success", TagVariant::Success),
        ("Warning", TagVariant::Warning),
        ("Info", TagVariant::Info),
    ];
    let headings = ["Filled", "Outline"];
    let variant_rows = variants.into_iter().map(|(name, variant)| {
        grid.matrix(
            name,
            name,
            headings,
            [
                cell(named_tag(variant, name, format!("{name} filled"))),
                cell(named_tag(variant, name, format!("{name} outline")).outline()),
            ],
        )
    });

    let size_headings = ["Small", "Medium"];
    let size_rows = [
        ("Primary", TagVariant::Primary),
        ("Secondary", TagVariant::Secondary),
    ]
    .into_iter()
    .map(|(name, variant)| {
        let id = if matches!(variant, TagVariant::Primary) {
            "tag-size-primary"
        } else {
            "tag-size-secondary"
        };
        grid.matrix(
            name,
            id,
            size_headings,
            [
                cell(named_tag(variant, "Small", format!("{name} small")).small()),
                cell(
                    named_tag(variant, "Medium", format!("{name} medium")).with_size(Size::Medium),
                ),
            ],
        )
    });

    let shape_headings = ["Default", "Rounded", "Pill"];
    let shape_row = grid.matrix(
        "Info",
        "tag-shape",
        shape_headings,
        [
            cell(named_tag(TagVariant::Info, "Default", "Info default")),
            cell(named_tag(TagVariant::Info, "Rounded", "Info rounded").rounded(px(4.))),
            cell(named_tag(TagVariant::Info, "Pill", "Info pill").rounded_full()),
        ],
    );

    let (status_label, status_variant) = TAG_STATUSES[view.actions.tag_status];
    let live = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(named_tag(
            status_variant,
            status_label,
            format!("Current status {status_label}"),
        ))
        .child(
            Button::new("tag-next-status")
                .small()
                .outline()
                .label("Next status")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.tag_status = (view.actions.tag_status + 1) % TAG_STATUSES.len();
                    cx.notify();
                })),
        );

    let status = format!("6 variants  ·  Status: {status_label}");
    let page = grid
        .page()
        .child(grid.section("Variant", headings, view, cx, variant_rows))
        .child(grid.section("Size", size_headings, view, cx, size_rows))
        .child(grid.section("Shape", shape_headings, view, cx, [shape_row]))
        .child(grid.section("Live status", [], view, cx, [grid.row("Status", live)]));
    (status, page)
}

fn link(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;

    let action_link = link_tooltip(
        text_link("link-action", "Open preferences").on_click(cx.listener(|view, _, _, cx| {
            view.actions.link_last = "Open preferences".into();
            view.actions.link_clicks += 1;
            cx.notify();
        })),
        "Run in-app action",
    );

    let inline = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(4.))
        .child("Read")
        .child(link_tooltip(
            text_link("link-inline", "release notes").on_click(cx.listener(|view, _, _, cx| {
                view.actions.link_last = "Release notes".into();
                view.actions.link_clicks += 1;
                cx.notify();
            })),
            "View release notes",
        ))
        .child("before upgrading.");

    let icon_link = {
        let content = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(Icon::new(Symbol::BookOpen).xsmall())
            .child("Documentation");
        let base = Link::new("link-icon")
            .child(content)
            .on_click(cx.listener(|view, _, _, cx| {
                view.actions.link_last = "Documentation".into();
                view.actions.link_clicks += 1;
                cx.notify();
            }));
        library!(
            base.accessibility_label("Documentation")
                .tooltip("Open documentation"),
            base
        )
    };

    // External URLs open only when explicitly clicked by a human user.
    let external = text_link("link-external", "example.org").href("https://example.org");
    let disabled = text_link("link-disabled", "Unavailable")
        .href("https://example.org")
        .disabled(true);

    let status = match state.link_clicks {
        0 => "Ready".into(),
        1 => format!("{}  ·  1 click", state.link_last),
        n => format!("{}  ·  {n} clicks", state.link_last),
    };
    let page = grid
        .page()
        .child(grid.section(
            "Action",
            [],
            view,
            cx,
            [
                grid.row("Click", action_link),
                grid.row("Inline", inline),
                grid.row("With icon", icon_link),
            ],
        ))
        .child(grid.section(
            "External",
            [],
            view,
            cx,
            [grid.row("URL", external), grid.row("Disabled", disabled)],
        ));
    (status, page)
}

fn clipboard(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let entity = cx.weak_entity();
    let record = move |value: SharedString, cx: &mut crate::ui::App| {
        let _ = entity.update(cx, |view, cx| {
            view.actions.clipboard_last = value.to_string();
            view.actions.clipboard_count += 1;
            cx.notify();
        });
    };

    let icon_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child("cargo add saseon")
        .child({
            let record = record.clone();
            Clipboard::new("clip-icon")
                .value("cargo add saseon")
                .tooltip("Copy command")
                .accessibility_label("Copy command")
                .on_copied(move |value, _, cx| record(value, cx))
        });

    let label_row = {
        let record = record.clone();
        Clipboard::new("clip-label")
            .small()
            .label("Copy link")
            .tooltip("Copy documentation link")
            .value("https://example.org/docs")
            .on_copied(move |value, _, cx| record(value, cx))
    };

    let next_token = format!("token-{:03}", state.clipboard_seq);
    let dynamic_entity = cx.weak_entity();
    let dynamic_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(next_token)
        .child({
            let record = record.clone();
            Clipboard::new("clip-dynamic")
                .small()
                .label("Copy token")
                .tooltip("Generate and copy token")
                .value_fn(move |_, cx| {
                    let seq = dynamic_entity
                        .update(cx, |view, cx| {
                            let current = view.actions.clipboard_seq;
                            view.actions.clipboard_seq += 1;
                            cx.notify();
                            current
                        })
                        .unwrap_or(1);
                    format!("token-{seq:03}").into()
                })
                .on_copied(move |value, _, cx| record(value, cx))
        });

    let size_labels = FOUR_SIZES.map(|(name, _)| name);
    let size_row = grid.matrix(
        "Icon",
        "clip-sizes",
        size_labels,
        std::array::from_fn(|i| {
            let (name, size) = FOUR_SIZES[i];
            let record = record.clone();
            cell(
                Clipboard::new(format!("clip-size-{i}"))
                    .with_size(size)
                    .value(format!("size:{name}"))
                    .tooltip(format!("Copy {name}"))
                    .accessibility_label(format!("Copy {name}"))
                    .on_copied(move |value, _, cx| record(value, cx)),
            )
        }),
    );

    let status = match state.clipboard_count {
        0 => "Click to copy".into(),
        1 => format!("Copied \"{}\"  ·  1 time", state.clipboard_last),
        n => format!("Copied \"{}\"  ·  {n} times", state.clipboard_last),
    };
    let page = grid
        .page()
        .child(grid.section(
            "Copy",
            [],
            view,
            cx,
            [
                grid.row("Icon", icon_row),
                grid.row("Label", label_row),
                grid.row("Dynamic", dynamic_row),
            ],
        ))
        .child(grid.section("Size", size_labels, view, cx, [size_row]));
    (status, page)
}

fn breadcrumb(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let depth = state.breadcrumb_depth.clamp(1, BREADCRUMB_TRAIL.len());

    let mut trail = Breadcrumb::new().id("bc-trail");
    for (i, &label) in BREADCRUMB_TRAIL[..depth].iter().enumerate() {
        let mut item = BreadcrumbItem::new(label);
        if i + 1 < depth {
            item = item.on_click(cx.listener(move |view, _, _, cx| {
                view.actions.breadcrumb_depth = i + 1;
                view.actions.breadcrumb_last = label.into();
                cx.notify();
            }));
        }
        trail = trail.child(item);
    }

    let controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("bc-deeper")
                .small()
                .outline()
                .label("Open child")
                .disabled(depth >= BREADCRUMB_TRAIL.len())
                .on_click(cx.listener(|view, _, _, cx| {
                    if view.actions.breadcrumb_depth < BREADCRUMB_TRAIL.len() {
                        view.actions.breadcrumb_depth += 1;
                        view.actions.breadcrumb_last =
                            BREADCRUMB_TRAIL[view.actions.breadcrumb_depth - 1].into();
                        cx.notify();
                    }
                })),
        )
        .child(
            Button::new("bc-reset")
                .small()
                .ghost()
                .label("Reset")
                .disabled(depth == BREADCRUMB_TRAIL.len())
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.breadcrumb_depth = BREADCRUMB_TRAIL.len();
                    view.actions.breadcrumb_last =
                        BREADCRUMB_TRAIL[BREADCRUMB_TRAIL.len() - 1].into();
                    cx.notify();
                })),
        );

    let mixed = Breadcrumb::new()
        .id("bc-mixed")
        .child(
            BreadcrumbItem::new("Home").on_click(cx.listener(|view, _, _, cx| {
                view.actions.breadcrumb_last = "Home".into();
                cx.notify();
            })),
        )
        .child(
            BreadcrumbItem::new("Archive")
                .disabled(true)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.breadcrumb_last = "Archive".into();
                    cx.notify();
                })),
        )
        .child(
            BreadcrumbItem::new("Reports").on_click(cx.listener(|view, _, _, cx| {
                view.actions.breadcrumb_last = "Reports".into();
                cx.notify();
            })),
        )
        .child("Summary");

    let status = format!(
        "At {}  ·  depth {depth}/{}",
        state.breadcrumb_last,
        BREADCRUMB_TRAIL.len()
    );
    let page = grid
        .page()
        .child(grid.section(
            "Navigation",
            [],
            view,
            cx,
            [grid.row("Path", trail), grid.row("Controls", controls)],
        ))
        .child(grid.section("Disabled item", [], view, cx, [grid.row("Mixed", mixed)]));
    (status, page)
}

fn pagination(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;

    let full = Pagination::new("pg-full")
        .small()
        .current_page(state.pagination_full)
        .total_pages(12)
        .visible_pages(5)
        .on_click(cx.listener(|view, page: &usize, _, cx| {
            view.actions.pagination_full = *page;
            cx.notify();
        }));

    let compact = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(
            Pagination::new("pg-compact")
                .compact()
                .current_page(state.pagination_compact)
                .total_pages(8)
                .on_click(cx.listener(|view, page: &usize, _, cx| {
                    view.actions.pagination_compact = *page;
                    cx.notify();
                })),
        )
        .child(format!("Page {} of 8", state.pagination_compact));

    let disabled = Pagination::new("pg-disabled")
        .compact()
        .current_page(3)
        .total_pages(10)
        .disabled(true);

    let size_rows = THREE_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| {
            let pager = Pagination::new(format!("pg-size-{i}"))
                .with_size(size)
                .current_page(state.pagination_sizes[i])
                .total_pages(3)
                .on_click(cx.listener(move |view, page: &usize, _, cx| {
                    view.actions.pagination_sizes[i] = *page;
                    cx.notify();
                }));
            grid.row(name, pager)
        });

    let status = format!(
        "Full: {}/12  ·  Compact: {}/8",
        state.pagination_full, state.pagination_compact
    );
    let page = grid
        .page()
        .child(grid.section(
            "Pages",
            [],
            view,
            cx,
            [
                wide_block(full),
                grid.row("Compact", compact),
                grid.row("Disabled", disabled),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

fn stepper(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.actions;
    let h = state.stepper_horizontal;

    let horizontal = Stepper::new("step-horizontal")
        .selected_index(h)
        .item(step_item("Account"))
        .item(step_item("Plan"))
        .item(step_item("Pay"))
        .item(step_item("Done").icon(Symbol::Check))
        .on_click(cx.listener(|view, step: &usize, _, cx| {
            view.actions.stepper_horizontal = *step;
            cx.notify();
        }));

    let nav = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            Button::new("step-prev")
                .small()
                .outline()
                .label("Back")
                .disabled(h == 0)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.actions.stepper_horizontal =
                        view.actions.stepper_horizontal.saturating_sub(1);
                    cx.notify();
                })),
        )
        .child(
            Button::new("step-next")
                .small()
                .primary()
                .label("Next")
                .disabled(h + 1 >= STEPPER_HORIZONTAL.len())
                .on_click(cx.listener(|view, _, _, cx| {
                    if view.actions.stepper_horizontal + 1 < STEPPER_HORIZONTAL.len() {
                        view.actions.stepper_horizontal += 1;
                        cx.notify();
                    }
                })),
        );

    let centered = Stepper::new("step-centered")
        .text_center(true)
        .selected_index(state.stepper_centered)
        .item(step_item("Upload"))
        .item(step_item("Verify"))
        .item(step_item("Publish"))
        .on_click(cx.listener(|view, step: &usize, _, cx| {
            view.actions.stepper_centered = *step;
            cx.notify();
        }));

    let vertical = Stepper::new("step-vertical")
        .vertical()
        .selected_index(state.stepper_vertical)
        .item(step_item("Details"))
        .item(step_item("Access"))
        .item(step_item("Confirm"))
        .on_click(cx.listener(|view, step: &usize, _, cx| {
            view.actions.stepper_vertical = *step;
            cx.notify();
        }));

    let disabled = Stepper::new("step-disabled")
        .disabled(true)
        .selected_index(1)
        .item(step_item("Start"))
        .item(step_item("Review"))
        .item(step_item("Finish"));

    let size_rows = FOUR_SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let control = Stepper::new(format!("step-size-{i}"))
            .with_size(size)
            .selected_index(state.stepper_sizes[i])
            .item(step_item("One"))
            .item(step_item("Two"))
            .item(step_item("Three"))
            .on_click(cx.listener(move |view, step: &usize, _, cx| {
                view.actions.stepper_sizes[i] = *step;
                cx.notify();
            }));
        grid.row(name, control).py(px(6.))
    });

    let status = format!(
        "Horizontal: {} ({}/4)  ·  Vertical: {}/3",
        STEPPER_HORIZONTAL[h],
        h + 1,
        state.stepper_vertical + 1
    );
    let page = grid
        .page()
        .child(
            grid.section(
                "Horizontal",
                [],
                view,
                cx,
                [
                    wide_block(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .child(horizontal)
                            .child(nav),
                    ),
                    wide_block(centered),
                ],
            ),
        )
        .child(grid.section(
            "Vertical",
            [],
            view,
            cx,
            [
                grid.row("Steps", vertical).py(px(8.)),
                grid.row("Disabled", disabled).py(px(8.)),
            ],
        ))
        .child(grid.section("Size", [], view, cx, size_rows));
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::super::{PAGES, test_window};
    use crate::ui::{Modifiers, component::ThemeMode, px, size};

    const SLUGS: [&str; 12] = [
        "toggle",
        "toggle-group",
        "button-group",
        "dropdown-button",
        "toolbar",
        "tabs",
        "tag",
        "link",
        "clipboard",
        "breadcrumb",
        "pagination",
        "stepper",
    ];

    #[test]
    fn all_action_pages_render_at_desktop_and_compact_widths() {
        let (app, view, mut window) = test_window(Some(ThemeMode::Light));
        for slug in SLUGS {
            let index = PAGES
                .iter()
                .position(|page| page.slug == slug)
                .unwrap_or_else(|| panic!("missing page {slug}"));
            window.update(|window, cx| {
                view.update(cx, |view, cx| view.select(index, window, cx));
            });
            for width in [744., 390.] {
                window.simulate_resize(size(px(width), px(720.)));
                window.run_until_parked();
                assert!(
                    window.debug_bounds("page-body").is_some(),
                    "{slug} @ {width}"
                );
            }
        }
        // Toggle an interactive control without touching external URLs or OS clipboard.
        let toggle_index = PAGES.iter().position(|page| page.slug == "toggle").unwrap();
        window.update(|window, cx| {
            view.update(cx, |view, cx| view.select(toggle_index, window, cx));
        });
        window.simulate_resize(size(px(744.), px(720.)));
        window.run_until_parked();
        let at = window.debug_bounds("cell-toggle-0-0").unwrap().center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(view.read_with(&window, |view, _| view.actions.toggle_variants[0][0]));
        app.quit();
    }
}
