//! Interactive comparison pages for pickers: Select, Combobox, Command,
//! Calendar, Date Picker, Time Field, and Color Picker.

use std::{cell::Cell, rc::Rc};

use super::{Comparison, Grid, layout};
use crate::ui::{
    AnyElement, App, AppContext as _, Context, Div, Entity, Focusable as _, FontWeight, Hsla,
    IntoElement, ParentElement as _, SharedString, Styled as _, Subscription, Window, base,
    component::{
        Disableable as _, Icon, IconName, IndexPath, Selectable as _, Sizable as _, Size,
        WindowExt as _,
        button::{Button, ButtonVariants as _},
        calendar::{Calendar, CalendarEvent, CalendarState, Date, Matcher},
        color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState, ColorSelect},
        combobox::{Combobox, ComboboxEvent, ComboboxState},
        command::{Command, CommandEntry, CommandGroup, CommandItem, CommandState},
        date_picker::{DatePicker, DatePickerEvent, DatePickerState, DateRangePreset, DateTime},
        kbd::Kbd,
        scroll::ScrollableElement as _,
        searchable_list::{
            SearchableGroup, SearchableListDelegate, SearchableListItem, SearchableVec,
        },
        select::{Select, SelectEvent, SelectGroup, SelectItem, SelectState},
        time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision},
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

const FIELD_MAX_W: f32 = 280.;
const PANEL_MAX_W: f32 = 380.;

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

#[derive(Default)]
pub(super) struct State {
    select: Option<SelectPage>,
    combobox: Option<ComboboxPage>,
    command: Option<CommandPage>,
    calendar: Option<CalendarPage>,
    date_picker: Option<DatePickerPage>,
    time_field: Option<TimeFieldPage>,
    color_picker: Option<ColorPickerPage>,
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "select" => render_select(view, window, cx, grid),
        "combobox" => render_combobox(view, window, cx, grid),
        "command" => render_command(view, window, cx, grid),
        "calendar" => render_calendar(view, window, cx, grid),
        "date-picker" => render_date_picker(view, window, cx, grid),
        "time-field" => render_time_field(view, window, cx, grid),
        "color-picker" => render_color_picker(view, window, cx, grid),
        _ => unreachable!("unknown picker slug: {slug}"),
    }
}

fn field_box(child: impl IntoElement) -> Div {
    div().w_full().max_w(px(FIELD_MAX_W)).child(child)
}

fn opt_text(value: Option<SharedString>, fallback: &str) -> String {
    value.map_or_else(|| fallback.to_owned(), |text| text.to_string())
}

fn scroll_x_box(child: impl IntoElement) -> Div {
    div().w_full().child(
        div()
            .w_full()
            .py(px(8.))
            .overflow_x_scrollbar()
            .child(child),
    )
}

fn muted_text(text: impl Into<SharedString>, cx: &App) -> Div {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .text_size(px(12.))
        .text_color(colors.muted_foreground)
        .child(text.into())
}

fn value_chip(text: impl Into<SharedString>, cx: &App) -> Div {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .px(px(8.))
        .py(px(3.))
        .border_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

fn swatch_box(color: Option<Hsla>, cx: &App) -> Div {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .flex_none()
        .size(px(18.))
        .border_1()
        .border_color(colors.border)
        .when_some(color, |this, fill| this.bg(fill))
        .when(color.is_none(), |this| this.bg(colors.muted))
}

fn theme_swatches(cx: &App) -> Vec<Hsla> {
    let colors = base::Theme::global(cx).tokens.colors;
    vec![
        colors.primary,
        colors.destructive,
        colors.accent,
        colors.foreground,
        colors.muted_foreground,
        colors.ring,
    ]
}

fn combobox_meta<D: SearchableListDelegate + 'static>(
    combo: Combobox<D>,
    id: &'static str,
    label: &'static str,
) -> Combobox<D> {
    library!(combo.id(id).accessibility_label(label), {
        let _ = (id, label);
        combo
    })
}

fn date_picker_label(picker: DatePicker, label: &'static str) -> DatePicker {
    library!(picker.accessibility_label(label), {
        let _ = label;
        picker
    })
}

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq)]
struct City {
    name: SharedString,
    code: SharedString,
}

impl City {
    fn new(name: &'static str, code: &'static str) -> Self {
        Self {
            name: name.into(),
            code: code.into(),
        }
    }
}

impl SelectItem for City {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.name.clone()
    }

    fn display_title(&self) -> Option<AnyElement> {
        Some(format!("{} ({})", self.name, self.code).into_any_element())
    }

    fn value(&self) -> &Self::Value {
        &self.code
    }
}

const LAYOUT_MODES: [&str; 5] = ["Line", "Grid", "Split", "Stack", "Frame"];
const SORT_ORDERS: [&str; 5] = ["Newest", "Oldest", "Name A-Z", "Name Z-A", "Updated"];
const SIZE_ITEMS: [&str; 3] = ["Alpha", "Beta", "Gamma"];

fn city_groups() -> SearchableVec<SelectGroup<City>> {
    SearchableVec::new(vec![
        SelectGroup::new("Americas").items(vec![
            City::new("Toronto", "YYZ"),
            City::new("Seattle", "SEA"),
            City::new("Austin", "AUS"),
        ]),
        SelectGroup::new("Europe").items(vec![
            City::new("Zurich", "ZRH"),
            City::new("Lisbon", "LIS"),
            City::new("Oslo", "OSL"),
        ]),
        SelectGroup::new("Asia").items(vec![
            City::new("Seoul", "SEL"),
            City::new("Tokyo", "TYO"),
            City::new("Taipei", "TPE"),
        ]),
    ])
}

struct SelectPage {
    basic: Entity<SelectState<Vec<&'static str>>>,
    grouped: Entity<SelectState<SearchableVec<SelectGroup<City>>>>,
    prefixed: Entity<SelectState<SearchableVec<&'static str>>>,
    empty: Entity<SelectState<Vec<SharedString>>>,
    disabled: Entity<SelectState<Vec<&'static str>>>,
    sizes: [Entity<SelectState<Vec<&'static str>>>; 4],
    last_confirmed: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl SelectPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let basic = cx
            .new(|cx| SelectState::new(LAYOUT_MODES.to_vec(), Some(IndexPath::new(0)), window, cx));
        let grouped = cx.new(|cx| {
            SelectState::new(
                city_groups(),
                Some(IndexPath::new(0).section(2)),
                window,
                cx,
            )
            .searchable(true)
        });
        let prefixed = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(SORT_ORDERS.to_vec()),
                Some(IndexPath::new(0)),
                window,
                cx,
            )
            .searchable(true)
        });
        let empty = cx.new(|cx| SelectState::new(Vec::<SharedString>::new(), None, window, cx));
        let disabled =
            cx.new(|cx| SelectState::new(vec!["Locked"], Some(IndexPath::new(0)), window, cx));
        let sizes = std::array::from_fn(|i| {
            cx.new(|cx| {
                SelectState::new(
                    SIZE_ITEMS.to_vec(),
                    Some(IndexPath::new(i % SIZE_ITEMS.len())),
                    window,
                    cx,
                )
            })
        });

        let mut subscriptions = vec![
            cx.subscribe(&basic, |view, _, event: &SelectEvent<_>, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(page) = view.pickers.select.as_mut() {
                    page.last_confirmed = Some(format!("Layout: {}", value.unwrap_or("None")));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&grouped, |view, _, event: &SelectEvent<_>, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(page) = view.pickers.select.as_mut() {
                    let chosen = value.as_ref().map_or("None", SharedString::as_str);
                    page.last_confirmed = Some(format!("City: {chosen}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&prefixed, |view, _, event: &SelectEvent<_>, cx| {
                let SelectEvent::Confirm(value) = event;
                if let Some(page) = view.pickers.select.as_mut() {
                    page.last_confirmed = Some(format!("Sort: {}", value.unwrap_or("None")));
                    page.changes += 1;
                    cx.notify();
                }
            }),
        ];
        for (i, state) in sizes.iter().enumerate() {
            let size_name = FOUR_SIZES[i].0;
            subscriptions.push(
                cx.subscribe(state, move |view, _, event: &SelectEvent<_>, cx| {
                    let SelectEvent::Confirm(value) = event;
                    if let Some(page) = view.pickers.select.as_mut() {
                        page.last_confirmed =
                            Some(format!("{size_name}: {}", value.unwrap_or("None")));
                        page.changes += 1;
                        cx.notify();
                    }
                }),
            );
        }

        Self {
            basic,
            grouped,
            prefixed,
            empty,
            disabled,
            sizes,
            last_confirmed: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn render_select(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .select
        .get_or_insert_with(|| SelectPage::new(window, cx));

    let basic = page.basic.clone();
    let grouped = page.grouped.clone();
    let prefixed = page.prefixed.clone();
    let empty = page.empty.clone();
    let disabled = page.disabled.clone();
    let sizes = page.sizes.clone();
    let last_confirmed = page.last_confirmed.clone();
    let changes = page.changes;

    let basic_val = basic
        .read(cx)
        .selected_value()
        .copied()
        .unwrap_or("None")
        .to_owned();
    let grouped_val = grouped
        .read(cx)
        .selected_value()
        .map_or_else(|| "None".to_owned(), ToString::to_string);
    let prefixed_val = prefixed
        .read(cx)
        .selected_value()
        .copied()
        .unwrap_or("None")
        .to_owned();

    let variant_rows = [
        grid.row(
            "Basic",
            field_box(
                Select::new(&basic)
                    .id("select-basic")
                    .placeholder("Choose layout")
                    .accessibility_label("Layout")
                    .w_full(),
            ),
        ),
        grid.row(
            "Grouped",
            field_box(
                Select::new(&grouped)
                    .id("select-grouped")
                    .placeholder("Choose city")
                    .search_placeholder("Filter cities…")
                    .accessibility_label("City")
                    .cleanable(true)
                    .w_full(),
            ),
        ),
        grid.row(
            "Prefix",
            field_box(
                Select::new(&prefixed)
                    .id("select-prefix")
                    .icon(IconName::Search)
                    .title_prefix("Sort: ")
                    .placeholder("Sort order")
                    .search_placeholder("Filter order…")
                    .accessibility_label("Sort order")
                    .cleanable(true)
                    .menu_max_h(px(160.))
                    .w_full(),
            ),
        ),
        grid.row(
            "Empty",
            field_box(
                Select::new(&empty)
                    .id("select-empty")
                    .placeholder("No options")
                    .accessibility_label("Empty select")
                    .empty(|_, cx| {
                        let colors = base::Theme::global(cx).tokens.colors;
                        div()
                            .h(px(64.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(12.))
                            .text_color(colors.muted_foreground)
                            .child("No items available")
                    })
                    .w_full(),
            ),
        ),
        grid.row(
            "Disabled",
            field_box(
                Select::new(&disabled)
                    .id("select-disabled")
                    .placeholder("Unavailable")
                    .accessibility_label("Disabled select")
                    .disabled(true)
                    .w_full(),
            ),
        ),
    ];

    let size_rows = FOUR_SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let id = format!("select-size-{}", name.to_lowercase());
        grid.row(
            name,
            field_box(
                Select::new(&sizes[i])
                    .id(id)
                    .placeholder(name)
                    .accessibility_label(format!("{name} select"))
                    .with_size(size)
                    .w_full(),
            ),
        )
    });

    let reset_basic = basic.clone();
    let reset_grouped = grouped.clone();
    let reset_prefixed = prefixed.clone();
    let summary_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(format!("Layout: {basic_val}"), cx))
        .child(value_chip(format!("City: {grouped_val}"), cx))
        .child(value_chip(format!("Sort: {prefixed_val}"), cx))
        .child(
            Button::new("select-reset")
                .small()
                .outline()
                .icon(IconName::RefreshCw)
                .label("Reset")
                .tooltip("Reset select values")
                .accessibility_label("Reset select values")
                .on_click(cx.listener(move |view, _, window, cx| {
                    reset_basic.update(cx, |s, cx| {
                        s.set_selected_index(Some(IndexPath::new(0)), window, cx);
                    });
                    reset_grouped.update(cx, |s, cx| {
                        s.set_selected_index(Some(IndexPath::new(0).section(2)), window, cx);
                    });
                    reset_prefixed.update(cx, |s, cx| {
                        s.set_selected_index(Some(IndexPath::new(0)), window, cx);
                    });
                    if let Some(page) = view.pickers.select.as_mut() {
                        page.last_confirmed = Some("Reset".to_owned());
                    }
                    cx.notify();
                })),
        );

    let selection_rows = [
        grid.row("Current", summary_row).py(px(6.)),
        grid.row(
            "Last event",
            muted_text(
                last_confirmed
                    .clone()
                    .unwrap_or_else(|| "Pick any option to confirm".to_owned()),
                cx,
            ),
        ),
    ];

    let content = grid
        .page()
        .child(grid.section("Variants", [], view, cx, variant_rows))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section("Selection", [], view, cx, selection_rows));

    let status = match changes {
        0 => format!("Layout: {basic_val}  ·  City: {grouped_val}  ·  Sort: {prefixed_val}"),
        1 => format!("Layout: {basic_val}  ·  City: {grouped_val}  ·  1 change"),
        n => format!("Layout: {basic_val}  ·  City: {grouped_val}  ·  {n} changes"),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Combobox
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct MaterialOption {
    label: SharedString,
    unavailable: bool,
}

impl MaterialOption {
    fn new(label: &'static str) -> Self {
        Self {
            label: label.into(),
            unavailable: false,
        }
    }

    fn disabled(mut self) -> Self {
        self.unavailable = true;
        self
    }
}

impl SearchableListItem for MaterialOption {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.label
    }

    fn disabled(&self) -> bool {
        self.unavailable
    }
}

const TOOLS: [&str; 6] = ["Canvas", "Vector", "Raster", "Motion", "Audio", "Shader"];
const TAGS: [&str; 7] = [
    "Design", "Layout", "Color", "Type", "Motion", "Icons", "Sound",
];

fn material_groups() -> SearchableVec<SearchableGroup<MaterialOption>> {
    SearchableVec::new(vec![
        SearchableGroup::new("Surface").items(vec![
            MaterialOption::new("Paper"),
            MaterialOption::new("Stone"),
            MaterialOption::new("Glass").disabled(),
        ]),
        SearchableGroup::new("Finish").items(vec![
            MaterialOption::new("Matte"),
            MaterialOption::new("Satin"),
            MaterialOption::new("Gloss").disabled(),
        ]),
    ])
}

struct ComboboxPage {
    single: Entity<ComboboxState<SearchableVec<&'static str>>>,
    multi: Entity<ComboboxState<SearchableVec<&'static str>>>,
    grouped: Entity<ComboboxState<SearchableVec<SearchableGroup<MaterialOption>>>>,
    custom: Entity<ComboboxState<SearchableVec<&'static str>>>,
    disabled: Entity<ComboboxState<Vec<&'static str>>>,
    sizes: [Entity<ComboboxState<Vec<&'static str>>>; 3],
    last_event: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl ComboboxPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let single = cx.new(|cx| {
            ComboboxState::new(
                SearchableVec::new(TOOLS.to_vec()),
                vec![IndexPath::new(0)],
                window,
                cx,
            )
            .searchable(true)
        });
        let multi = cx.new(|cx| {
            ComboboxState::new(
                SearchableVec::new(TAGS.to_vec()),
                vec![IndexPath::new(0), IndexPath::new(2)],
                window,
                cx,
            )
            .multiple(true)
            .searchable(true)
        });
        let grouped = cx.new(|cx| {
            ComboboxState::new(
                material_groups(),
                vec![IndexPath::new(0).section(0)],
                window,
                cx,
            )
            .searchable(true)
        });
        let custom = cx.new(|cx| {
            ComboboxState::new(
                SearchableVec::new(TOOLS.to_vec()),
                vec![IndexPath::new(1)],
                window,
                cx,
            )
            .searchable(true)
        });
        let disabled =
            cx.new(|cx| ComboboxState::new(vec!["Fixed"], vec![IndexPath::new(0)], window, cx));
        let sizes = std::array::from_fn(|i| {
            cx.new(|cx| {
                ComboboxState::new(
                    SIZE_ITEMS.to_vec(),
                    vec![IndexPath::new(i % SIZE_ITEMS.len())],
                    window,
                    cx,
                )
            })
        });

        let mut subscriptions = vec![
            cx.subscribe(&single, |view, _, event: &ComboboxEvent<_>, cx| {
                if let ComboboxEvent::Change(values) = event
                    && let Some(page) = view.pickers.combobox.as_mut()
                {
                    let label = values.first().copied().unwrap_or("None");
                    page.last_event = Some(format!("Single: {label}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&multi, |view, _, event: &ComboboxEvent<_>, cx| {
                if let ComboboxEvent::Change(values) = event
                    && let Some(page) = view.pickers.combobox.as_mut()
                {
                    let joined = if values.is_empty() {
                        "None".to_owned()
                    } else {
                        values.join(", ")
                    };
                    page.last_event = Some(format!("Multiple: {joined}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&grouped, |view, _, event: &ComboboxEvent<_>, cx| {
                if let ComboboxEvent::Change(values) = event
                    && let Some(page) = view.pickers.combobox.as_mut()
                {
                    let label = values.first().map_or("None", SharedString::as_str);
                    page.last_event = Some(format!("Grouped: {label}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&custom, |view, _, event: &ComboboxEvent<_>, cx| {
                if let ComboboxEvent::Change(values) = event
                    && let Some(page) = view.pickers.combobox.as_mut()
                {
                    let label = values.first().copied().unwrap_or("None");
                    page.last_event = Some(format!("Custom: {label}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
        ];
        for (i, state) in sizes.iter().enumerate() {
            let size_name = THREE_SIZES[i].0;
            subscriptions.push(cx.subscribe(
                state,
                move |view, _, event: &ComboboxEvent<_>, cx| {
                    if let ComboboxEvent::Change(values) = event
                        && let Some(page) = view.pickers.combobox.as_mut()
                    {
                        let label = values.first().copied().unwrap_or("None");
                        page.last_event = Some(format!("{size_name}: {label}"));
                        page.changes += 1;
                        cx.notify();
                    }
                },
            ));
        }

        Self {
            single,
            multi,
            grouped,
            custom,
            disabled,
            sizes,
            last_event: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn render_combobox(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .combobox
        .get_or_insert_with(|| ComboboxPage::new(window, cx));

    let single = page.single.clone();
    let multi = page.multi.clone();
    let grouped = page.grouped.clone();
    let custom = page.custom.clone();
    let disabled = page.disabled.clone();
    let sizes = page.sizes.clone();
    let last_event = page.last_event.clone();
    let changes = page.changes;

    let single_val = single
        .read(cx)
        .selected_value()
        .unwrap_or("None")
        .to_owned();
    let multi_vals = multi.read(cx).selected_values();
    let multi_summary = if multi_vals.is_empty() {
        "None".to_owned()
    } else {
        multi_vals.join(", ")
    };
    let grouped_val = opt_text(grouped.read(cx).selected_value(), "None");

    let custom_footer_state = custom.clone();
    let mode_rows = [
        grid.row(
            "Single",
            field_box(combobox_meta(
                Combobox::new(&single)
                    .placeholder("Choose tool")
                    .search_placeholder("Search tools…")
                    .cleanable(true)
                    .w_full(),
                "combobox-single",
                "Single combobox",
            )),
        ),
        grid.row(
            "Multiple",
            field_box(combobox_meta(
                Combobox::new(&multi)
                    .placeholder("Choose tags")
                    .search_placeholder("Filter tags…")
                    .cleanable(true)
                    .w_full(),
                "combobox-multi",
                "Multiple combobox",
            )),
        ),
        grid.row(
            "Grouped",
            field_box(combobox_meta(
                Combobox::new(&grouped)
                    .placeholder("Choose material")
                    .search_placeholder("Filter materials…")
                    .w_full(),
                "combobox-grouped",
                "Grouped combobox",
            )),
        ),
        grid.row(
            "Custom",
            field_box(combobox_meta(
                Combobox::new(&custom)
                    .placeholder("Choose tool")
                    .search_placeholder("Search tools…")
                    .icon(IconName::Search)
                    .check_icon(Icon::new(IconName::CircleCheck))
                    .footer(move |_, _| {
                        let state = custom_footer_state.clone();
                        Button::new("combobox-footer-clear")
                            .ghost()
                            .small()
                            .icon(IconName::Close)
                            .label("Clear choice")
                            .tooltip("Clear current selection")
                            .accessibility_label("Clear current selection")
                            .w_full()
                            .on_click(move |_, _, cx| {
                                state.update(cx, |s, cx| s.clear_selection(cx));
                            })
                    })
                    .w_full(),
                "combobox-custom",
                "Custom combobox",
            )),
        ),
        grid.row(
            "Disabled",
            field_box(combobox_meta(
                Combobox::new(&disabled)
                    .placeholder("Disabled")
                    .disabled(true)
                    .w_full(),
                "combobox-disabled",
                "Disabled combobox",
            )),
        ),
    ];

    let size_rows = THREE_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| {
            let id = match i {
                0 => "combobox-size-small",
                1 => "combobox-size-medium",
                _ => "combobox-size-large",
            };
            grid.row(
                name,
                field_box(combobox_meta(
                    Combobox::new(&sizes[i])
                        .placeholder(name)
                        .with_size(size)
                        .w_full(),
                    id,
                    name,
                )),
            )
        });

    let clear_multi = multi.clone();
    let reset_single = single.clone();
    let reset_multi = multi.clone();
    let reset_grouped = grouped.clone();
    let action_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(format!("Single: {single_val}"), cx))
        .child(value_chip(format!("Multiple: {multi_summary}"), cx))
        .child(value_chip(format!("Grouped: {grouped_val}"), cx))
        .child(
            Button::new("combobox-clear-multi")
                .small()
                .outline()
                .icon(IconName::Close)
                .label("Clear multi")
                .tooltip("Clear multi-select tags")
                .accessibility_label("Clear multi-select tags")
                .on_click(cx.listener(move |_, _, _, cx| {
                    clear_multi.update(cx, |s, cx| s.clear_selection(cx));
                })),
        )
        .child(
            Button::new("combobox-reset")
                .small()
                .outline()
                .icon(IconName::RefreshCw)
                .label("Reset")
                .tooltip("Reset combobox selections")
                .accessibility_label("Reset combobox selections")
                .on_click(cx.listener(move |view, _, window, cx| {
                    reset_single.update(cx, |s, cx| {
                        s.set_selected_indices([IndexPath::new(0)], window, cx);
                    });
                    reset_multi.update(cx, |s, cx| {
                        s.set_selected_indices([IndexPath::new(0), IndexPath::new(2)], window, cx);
                    });
                    reset_grouped.update(cx, |s, cx| {
                        s.set_selected_indices([IndexPath::new(0).section(0)], window, cx);
                    });
                    if let Some(page) = view.pickers.combobox.as_mut() {
                        page.last_event = Some("Reset".to_owned());
                    }
                    cx.notify();
                })),
        );

    let selection_rows = [
        grid.row("Current", action_bar).py(px(6.)),
        grid.row(
            "Last event",
            muted_text(
                last_event
                    .clone()
                    .unwrap_or_else(|| "Select or toggle items to update".to_owned()),
                cx,
            ),
        ),
    ];

    let content = grid
        .page()
        .child(grid.section("Modes", [], view, cx, mode_rows))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section("Selection", [], view, cx, selection_rows));

    let status = match changes {
        0 => format!(
            "Single: {single_val}  ·  Multi: {} selected",
            multi_vals.len()
        ),
        1 => format!(
            "Single: {single_val}  ·  Multi: {} selected  ·  1 change",
            multi_vals.len()
        ),
        n => format!(
            "Single: {single_val}  ·  Multi: {} selected  ·  {n} changes",
            multi_vals.len()
        ),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Command
// ---------------------------------------------------------------------------

struct CommandPage {
    inline: Entity<CommandState>,
    quick: Entity<CommandState>,
    scrollable: Entity<CommandState>,
    dialog: Entity<CommandState>,
    query: SharedString,
    grid_enabled: bool,
    last_command: Option<String>,
    runs: usize,
}

impl CommandPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        Self {
            inline: cx.new(|cx| CommandState::new(window, cx)),
            quick: cx.new(|cx| CommandState::new(window, cx)),
            scrollable: cx.new(|cx| CommandState::new(window, cx)),
            dialog: cx.new(|cx| CommandState::new(window, cx)),
            query: SharedString::default(),
            grid_enabled: true,
            last_command: None,
            runs: 0,
        }
    }
}

fn palette_entries(grid_enabled: bool) -> Vec<CommandEntry> {
    vec![
        CommandGroup::new()
            .label("Navigation")
            .item(
                CommandItem::new()
                    .label("Calendar")
                    .icon(IconName::Calendar)
                    .keywords(["date", "month"]),
            )
            .item(
                CommandItem::new()
                    .label("Search")
                    .icon(IconName::Search)
                    .keywords(["find", "filter"]),
            )
            .item(
                CommandItem::new()
                    .label("Settings")
                    .icon(IconName::Settings)
                    .keywords(["preferences", "options"]),
            )
            .into(),
        CommandEntry::Separator,
        CommandGroup::new()
            .label("Actions")
            .item(
                CommandItem::new()
                    .label("Show grid")
                    .icon(IconName::Palette)
                    .checked(grid_enabled)
                    .keywords(["toggle", "guide"]),
            )
            .item(
                CommandItem::new()
                    .label("Copy link")
                    .icon(IconName::Copy)
                    .keywords(["clipboard", "url"]),
            )
            .item(
                CommandItem::new()
                    .label("Locked action")
                    .icon(IconName::Info)
                    .disabled(true),
            )
            .into(),
    ]
}

fn palette_label(path: IndexPath) -> &'static str {
    match (path.section, path.row) {
        (0, 0) => "Calendar",
        (0, 1) => "Search",
        (0, 2) => "Settings",
        (1, 0) => "Show grid",
        (1, 1) => "Copy link",
        (1, 2) => "Locked action",
        _ => "Command",
    }
}

const QUICK_NAMES: [&str; 3] = ["New note", "Duplicate", "Archive"];

fn quick_items() -> [CommandItem; 3] {
    [
        CommandItem::new()
            .label(QUICK_NAMES[0])
            .icon(IconName::Plus),
        CommandItem::new()
            .label(QUICK_NAMES[1])
            .icon(IconName::Copy),
        CommandItem::new()
            .label(QUICK_NAMES[2])
            .icon(IconName::Delete),
    ]
}

const SCROLL_GROUPS: [(&str, [&str; 4]); 3] = [
    ("Workspace", ["Home", "Inbox", "Files", "Folders"]),
    ("Edit", ["New file", "Rename", "Duplicate", "Remove"]),
    ("Account", ["Profile", "Alerts", "Palette", "Help"]),
];

fn scrollable_entries() -> Vec<CommandEntry> {
    let icons = [
        [
            IconName::Globe,
            IconName::Inbox,
            IconName::File,
            IconName::Folder,
        ],
        [
            IconName::Plus,
            IconName::Settings,
            IconName::Copy,
            IconName::Delete,
        ],
        [
            IconName::User,
            IconName::Bell,
            IconName::Palette,
            IconName::Info,
        ],
    ];
    let mut entries = Vec::new();
    for (g, (heading, items)) in SCROLL_GROUPS.iter().enumerate() {
        if g > 0 {
            entries.push(CommandEntry::Separator);
        }
        let mut group = CommandGroup::new().label(*heading);
        for (i, label) in items.iter().enumerate() {
            group = group.item(CommandItem::new().label(*label).icon(icons[g][i].clone()));
        }
        entries.push(group.into());
    }
    entries
}

fn scrollable_label(path: IndexPath) -> &'static str {
    SCROLL_GROUPS
        .get(path.section)
        .and_then(|(_, items)| items.get(path.row))
        .copied()
        .unwrap_or("Command")
}

fn apply_entries(command: Command, entries: impl IntoIterator<Item = CommandEntry>) -> Command {
    entries.into_iter().fold(command, |cmd, entry| match entry {
        CommandEntry::Item(item) => cmd.item(item),
        CommandEntry::Group(group) => cmd.group(group),
        CommandEntry::Separator => cmd.separator(),
    })
}

fn key_cap(key: &'static str, caption: &'static str) -> Div {
    let mut row = div().flex().items_center().gap(px(4.));
    if let Ok(stroke) = crate::ui::Keystroke::parse(key) {
        row = row.child(Kbd::new(stroke));
    }
    row.child(caption)
}

fn render_command(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .command
        .get_or_insert_with(|| CommandPage::new(window, cx));

    let inline = page.inline.clone();
    let quick = page.quick.clone();
    let scrollable = page.scrollable.clone();
    let dialog_state = page.dialog.clone();
    let grid_enabled = page.grid_enabled;
    let query = page.query.clone();
    let last_command = page.last_command.clone();
    let runs = page.runs;

    let inline_query_owner = cx.weak_entity();
    let inline_confirm_owner = cx.weak_entity();
    let inline_palette = apply_entries(
        Command::new(&inline)
            .w_full()
            .max_w(px(PANEL_MAX_W))
            .placeholder("Type a command or search…")
            .aria_label("Inline command palette")
            .header(|state, _, cx| {
                let colors = base::Theme::global(cx).tokens.colors;
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(12.))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(colors.border)
                    .text_size(px(12.))
                    .text_color(colors.muted_foreground)
                    .child("Commands")
                    .child(format!("{} matches", state.matched_count()))
            })
            .footer(|_, _, cx| {
                let colors = base::Theme::global(cx).tokens.colors;
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .px(px(12.))
                    .py(px(6.))
                    .border_t_1()
                    .border_color(colors.border)
                    .text_size(px(11.))
                    .text_color(colors.muted_foreground)
                    .child(key_cap("down", "Move"))
                    .child(key_cap("enter", "Run"))
                    .child(key_cap("escape", "Clear"))
            })
            .on_query(move |text, _, cx| {
                let text: SharedString = text.to_owned().into();
                let _ = inline_query_owner.update(cx, |view, cx| {
                    if let Some(page) = view.pickers.command.as_mut() {
                        page.query = text;
                        cx.notify();
                    }
                });
            })
            .on_confirm(move |path, _, cx| {
                let _ = inline_confirm_owner.update(cx, |view, cx| {
                    if let Some(page) = view.pickers.command.as_mut() {
                        let name = palette_label(path);
                        if path == IndexPath::new(0).section(1) {
                            page.grid_enabled = !page.grid_enabled;
                            let state = if page.grid_enabled { "on" } else { "off" };
                            page.last_command = Some(format!("{name} ({state})"));
                        } else {
                            page.last_command = Some(name.to_owned());
                        }
                        page.runs += 1;
                        cx.notify();
                    }
                });
            }),
        palette_entries(grid_enabled),
    );

    let quick_owner = cx.weak_entity();
    let quick_palette = Command::new(&quick)
        .w_full()
        .max_w(px(PANEL_MAX_W))
        .searchable(false)
        .aria_label("Quick actions")
        .items(quick_items())
        .on_confirm(move |path, _, cx| {
            let _ = quick_owner.update(cx, |view, cx| {
                if let Some(page) = view.pickers.command.as_mut() {
                    let name = QUICK_NAMES.get(path.row).copied().unwrap_or("Action");
                    page.last_command = Some(name.to_owned());
                    page.runs += 1;
                    cx.notify();
                }
            });
        });

    let scroll_owner = cx.weak_entity();
    let scrollable_palette = apply_entries(
        Command::new(&scrollable)
            .w_full()
            .max_w(px(PANEL_MAX_W))
            .max_h(px(180.))
            .placeholder("Filter 12 commands…")
            .aria_label("Scrollable commands")
            .empty(|_, _, cx| {
                let colors = base::Theme::global(cx).tokens.colors;
                div()
                    .w_full()
                    .py(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(colors.muted_foreground)
                    .child("No matching command")
            })
            .on_confirm(move |path, _, cx| {
                let _ = scroll_owner.update(cx, |view, cx| {
                    if let Some(page) = view.pickers.command.as_mut() {
                        page.last_command = Some(scrollable_label(path).to_owned());
                        page.runs += 1;
                        cx.notify();
                    }
                });
            }),
        scrollable_entries(),
    );

    let dialog_trigger = Button::new("command-open-dialog")
        .outline()
        .small()
        .icon(IconName::Search)
        .label("Open palette")
        .tooltip("Open command palette in dialog")
        .accessibility_label("Open command palette in dialog")
        .on_click(cx.listener(move |view, _, window, cx| {
            let state = dialog_state.clone();
            state.update(cx, |s, cx| s.set_query("", window, cx));
            let grid_on = view.pickers.command.as_ref().is_none_or(|p| p.grid_enabled);
            let owner = cx.weak_entity();
            let focus_once = Rc::new(Cell::new(true));
            window.open_dialog(cx, move |dialog, _, _| {
                let state = state.clone();
                let owner = owner.clone();
                let focus_once = focus_once.clone();
                dialog
                    .close_button(false)
                    .p_0()
                    .content(move |content, window, cx| {
                        if focus_once.replace(false) {
                            let state = state.clone();
                            window.defer(cx, move |window, cx| {
                                state.read(cx).focus_handle(cx).focus(window, cx);
                            });
                        }
                        let confirm_owner = owner.clone();
                        content.child(apply_entries(
                            Command::new(&state)
                                .bordered(false)
                                .placeholder("Run a command…")
                                .aria_label("Dialog command palette")
                                .on_confirm(move |path, window, cx| {
                                    let _ = confirm_owner.update(cx, |view, cx| {
                                        if let Some(page) = view.pickers.command.as_mut() {
                                            let name = palette_label(path);
                                            if path == IndexPath::new(0).section(1) {
                                                page.grid_enabled = !page.grid_enabled;
                                            }
                                            page.last_command = Some(format!("Dialog: {name}"));
                                            page.runs += 1;
                                            cx.notify();
                                        }
                                    });
                                    window.close_dialog(cx);
                                }),
                            palette_entries(grid_on),
                        ))
                    })
            });
        }));

    let clear_inline = inline.clone();
    let activity_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(
            format!("Last: {}", last_command.as_deref().unwrap_or("None")),
            cx,
        ))
        .child(value_chip(
            format!("Grid: {}", if grid_enabled { "On" } else { "Off" }),
            cx,
        ))
        .child(value_chip(
            if query.is_empty() {
                "Query: empty".to_owned()
            } else {
                format!("Query: \"{query}\"")
            },
            cx,
        ))
        .child(
            Button::new("command-clear-query")
                .small()
                .outline()
                .icon(IconName::Close)
                .label("Clear query")
                .tooltip("Clear palette search query")
                .accessibility_label("Clear palette search query")
                .on_click(cx.listener(move |view, _, window, cx| {
                    clear_inline.update(cx, |s, cx| s.set_query("", window, cx));
                    if let Some(page) = view.pickers.command.as_mut() {
                        page.query = SharedString::default();
                        cx.notify();
                    }
                })),
        );

    let content = grid
        .page()
        .child(grid.section(
            "Inline",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(inline_palette)],
        ))
        .child(grid.section(
            "Quick actions",
            [],
            view,
            cx,
            [
                div().w_full().py(px(8.)).child(quick_palette),
                grid.row("Dialog", dialog_trigger),
            ],
        ))
        .child(grid.section(
            "Scrollable",
            [],
            view,
            cx,
            [div().w_full().py(px(8.)).child(scrollable_palette)],
        ))
        .child(grid.section(
            "Activity",
            [],
            view,
            cx,
            [grid.row("State", activity_bar).py(px(6.))],
        ));

    let status = match runs {
        0 if query.is_empty() => {
            format!(
                "Grid: {}  ·  0 commands run",
                if grid_enabled { "On" } else { "Off" }
            )
        }
        0 => format!("Query: \"{query}\"  ·  0 commands run"),
        1 => format!(
            "{}  ·  1 command run",
            last_command.as_deref().unwrap_or("Command")
        ),
        n => format!(
            "{}  ·  {n} commands run",
            last_command.as_deref().unwrap_or("Command")
        ),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

struct CalendarPage {
    single: Entity<CalendarState>,
    range: Entity<CalendarState>,
    restricted: Entity<CalendarState>,
    sized: Entity<CalendarState>,
    size: Size,
    last_event: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl CalendarPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let single = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(
                Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });
        let range = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(
                Date::Range(
                    Some("2026-03-27".parse().expect("valid ISO date")),
                    Some("2026-04-03".parse().expect("valid ISO date")),
                ),
                window,
                cx,
            );
            state
        });
        let restricted = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx).disabled_matcher(vec![0, 6]);
            state.set_date(
                Date::Single(Some("2026-03-16".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });
        let sized = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(
                Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });

        let subscriptions = vec![
            cx.subscribe(&single, |view, _, event: &CalendarEvent, cx| {
                let CalendarEvent::Selected(date) = event;
                if let Some(page) = view.pickers.calendar.as_mut() {
                    let formatted = opt_text(date.format("%Y-%m-%d"), "None");
                    page.last_event = Some(format!("Single: {formatted}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&range, |view, _, event: &CalendarEvent, cx| {
                let CalendarEvent::Selected(date) = event;
                if let Some(page) = view.pickers.calendar.as_mut() {
                    let formatted = opt_text(date.format("%Y-%m-%d"), "Incomplete");
                    page.last_event = Some(format!("Range: {formatted}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&restricted, |view, _, event: &CalendarEvent, cx| {
                let CalendarEvent::Selected(date) = event;
                if let Some(page) = view.pickers.calendar.as_mut() {
                    let formatted = opt_text(date.format("%Y-%m-%d"), "None");
                    page.last_event = Some(format!("Weekdays: {formatted}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
            cx.subscribe(&sized, |view, _, event: &CalendarEvent, cx| {
                let CalendarEvent::Selected(date) = event;
                if let Some(page) = view.pickers.calendar.as_mut() {
                    let formatted = opt_text(date.format("%Y-%m-%d"), "None");
                    page.last_event = Some(format!("Sized: {formatted}"));
                    page.changes += 1;
                    cx.notify();
                }
            }),
        ];

        Self {
            single,
            range,
            restricted,
            sized,
            size: Size::Small,
            last_event: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn format_date(date: Date) -> String {
    opt_text(date.format("%Y-%m-%d"), "None")
}

fn render_calendar(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .calendar
        .get_or_insert_with(|| CalendarPage::new(window, cx));

    let single = page.single.clone();
    let range = page.range.clone();
    let restricted = page.restricted.clone();
    let sized = page.sized.clone();
    let current_size = page.size;
    let last_event = page.last_event.clone();
    let changes = page.changes;

    let single_val = format_date(single.read(cx).date());
    let range_val = format_date(range.read(cx).date());
    let restricted_val = format_date(restricted.read(cx).date());

    let jump_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(format!("Selected: {single_val}"), cx))
        .children(
            [("Mar 14", "2026-03-14"), ("Apr 1", "2026-04-01")].map(|(label, iso)| {
                let state = single.clone();
                Button::new(format!("calendar-jump-{iso}"))
                    .small()
                    .outline()
                    .label(label)
                    .on_click(cx.listener(move |view, _, window, cx| {
                        state.update(cx, |s, cx| {
                            s.set_date(
                                Date::Single(Some(iso.parse().expect("valid ISO date"))),
                                window,
                                cx,
                            );
                        });
                        if let Some(page) = view.pickers.calendar.as_mut() {
                            page.last_event = Some(format!("Jump: {iso}"));
                            page.changes += 1;
                        }
                        cx.notify();
                    }))
            }),
        );

    let size_buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .children(THREE_SIZES.into_iter().map(|(label, size)| {
            Button::new(format!("calendar-size-{}", label.to_lowercase()))
                .small()
                .outline()
                .selected(current_size == size)
                .label(label)
                .on_click(cx.listener(move |view, _, _, cx| {
                    if let Some(page) = view.pickers.calendar.as_mut() {
                        page.size = size;
                        cx.notify();
                    }
                }))
        }));

    let content = grid
        .page()
        .child(grid.section(
            "Single month",
            [],
            view,
            cx,
            [
                scroll_x_box(Calendar::new(&single)),
                grid.row("Date", jump_bar).py(px(4.)),
            ],
        ))
        .child(grid.section(
            "Date range",
            [],
            view,
            cx,
            [
                scroll_x_box(Calendar::new(&range).number_of_months(2)),
                grid.row("Span", value_chip(range_val.clone(), cx)),
            ],
        ))
        .child(grid.section(
            "Weekends disabled",
            [],
            view,
            cx,
            [
                scroll_x_box(Calendar::new(&restricted)),
                grid.row("Weekday", value_chip(restricted_val, cx)),
            ],
        ))
        .child(
            grid.section(
                "Size",
                [],
                view,
                cx,
                [
                    grid.row("Scale", size_buttons),
                    scroll_x_box(Calendar::new(&sized).with_size(current_size)),
                    grid.row(
                        "Last event",
                        muted_text(
                            last_event
                                .unwrap_or_else(|| "Click any day to update selection".to_owned()),
                            cx,
                        ),
                    ),
                ],
            ),
        );

    let status = match changes {
        0 => format!("Single: {single_val}  ·  Range: {range_val}"),
        1 => format!("Single: {single_val}  ·  Range: {range_val}  ·  1 change"),
        n => format!("Single: {single_val}  ·  Range: {range_val}  ·  {n} changes"),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Date Picker
// ---------------------------------------------------------------------------

struct DatePickerPage {
    single: Entity<DatePickerState>,
    range: Entity<DatePickerState>,
    date_time: Entity<DatePickerState>,
    date_time_12h: Entity<DatePickerState>,
    restricted: Entity<DatePickerState>,
    disabled: Entity<DatePickerState>,
    sizes: [Entity<DatePickerState>; 3],
    last_event: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl DatePickerPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let single = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).date_format("%Y-%m-%d");
            state.set_date(
                Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });
        let range = cx.new(|cx| {
            let mut state = DatePickerState::range(window, cx).date_format("%b %-d, %Y");
            state.set_date(
                Date::Range(
                    Some("2026-03-27".parse().expect("valid ISO date")),
                    Some("2026-04-03".parse().expect("valid ISO date")),
                ),
                window,
                cx,
            );
            state
        });
        let date_time = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).time_precision(TimePrecision::Minute);
            state.set_date_time(
                DateTime::Single(Some(
                    "2026-03-14T09:30:00".parse().expect("valid ISO datetime"),
                )),
                window,
                cx,
            );
            state
        });
        let date_time_12h = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx)
                .time_precision(TimePrecision::Second)
                .hour_cycle(HourCycle::H12)
                .default_time("09:00:00".parse().expect("valid ISO time"));
            state.set_date_time(
                DateTime::Single(Some(
                    "2026-03-14T14:15:30".parse().expect("valid ISO datetime"),
                )),
                window,
                cx,
            );
            state
        });
        let restricted = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx)
                .date_format("%Y-%m-%d")
                .disabled_matcher(Matcher::range(
                    Some("2026-03-18".parse().expect("valid ISO date")),
                    Some("2026-03-22".parse().expect("valid ISO date")),
                ));
            state.set_date(
                Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });
        let disabled = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).date_format("%Y-%m-%d");
            state.set_date(
                Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                window,
                cx,
            );
            state
        });
        let sizes = std::array::from_fn(|_| {
            cx.new(|cx| {
                let mut state = DatePickerState::new(window, cx).date_format("%Y-%m-%d");
                state.set_date(
                    Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                    window,
                    cx,
                );
                state
            })
        });

        let subscribe = |entity: &Entity<DatePickerState>,
                         tag: &'static str,
                         fmt: &'static str,
                         cx: &mut Context<Comparison>| {
            cx.subscribe(entity, move |view, _, event: &DatePickerEvent, cx| {
                let DatePickerEvent::Change(value) = event;
                if let Some(page) = view.pickers.date_picker.as_mut() {
                    let text = opt_text(value.format(fmt), "None");
                    page.last_event = Some(format!("{tag}: {text}"));
                    page.changes += 1;
                    cx.notify();
                }
            })
        };

        let mut subscriptions = vec![
            subscribe(&single, "Single", "%Y-%m-%d", cx),
            subscribe(&range, "Range", "%Y-%m-%d", cx),
            subscribe(&date_time, "Date & time", "%Y-%m-%d %H:%M", cx),
            subscribe(&date_time_12h, "12h seconds", "%Y-%m-%d %H:%M:%S", cx),
            subscribe(&restricted, "Restricted", "%Y-%m-%d", cx),
        ];
        for (i, state) in sizes.iter().enumerate() {
            subscriptions.push(subscribe(state, THREE_SIZES[i].0, "%Y-%m-%d", cx));
        }

        Self {
            single,
            range,
            date_time,
            date_time_12h,
            restricted,
            disabled,
            sizes,
            last_event: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn render_date_picker(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .date_picker
        .get_or_insert_with(|| DatePickerPage::new(window, cx));

    let single = page.single.clone();
    let range = page.range.clone();
    let date_time = page.date_time.clone();
    let date_time_12h = page.date_time_12h.clone();
    let restricted = page.restricted.clone();
    let disabled = page.disabled.clone();
    let sizes = page.sizes.clone();
    let last_event = page.last_event.clone();
    let changes = page.changes;

    let single_val = format_date(single.read(cx).date());
    let range_val = format_date(range.read(cx).date());
    let dt_val = opt_text(
        date_time.read(cx).date_time().format("%Y-%m-%d %H:%M"),
        "None",
    );
    let dt12_val = opt_text(
        date_time_12h
            .read(cx)
            .date_time()
            .format("%Y-%m-%d %I:%M:%S %p"),
        "None",
    );

    let single_presets = vec![
        DateRangePreset::single("Mar 14", "2026-03-14".parse().expect("valid ISO date")),
        DateRangePreset::single("Mar 1", "2026-03-01".parse().expect("valid ISO date")),
        DateRangePreset::single("Apr 1", "2026-04-01".parse().expect("valid ISO date")),
    ];
    let range_presets = vec![
        DateRangePreset::range(
            "Last 7 days",
            "2026-03-08".parse().expect("valid ISO date"),
            "2026-03-14".parse().expect("valid ISO date"),
        ),
        DateRangePreset::range(
            "March 2026",
            "2026-03-01".parse().expect("valid ISO date"),
            "2026-03-31".parse().expect("valid ISO date"),
        ),
    ];

    let variant_rows = [
        grid.row(
            "Single",
            field_box(date_picker_label(
                DatePicker::new(&single)
                    .placeholder("Pick a date")
                    .cleanable(true)
                    .presets(single_presets)
                    .w_full(),
                "Single date picker",
            )),
        ),
        grid.row(
            "Range",
            field_box(date_picker_label(
                DatePicker::new(&range)
                    .placeholder("Pick a range")
                    .number_of_months(2)
                    .cleanable(true)
                    .presets(range_presets)
                    .w_full(),
                "Date range picker",
            )),
        ),
        grid.row(
            "Date & time",
            field_box(date_picker_label(
                DatePicker::new(&date_time)
                    .placeholder("Date and time")
                    .cleanable(true)
                    .w_full(),
                "Date and time picker",
            )),
        ),
        grid.row(
            "12h seconds",
            field_box(date_picker_label(
                DatePicker::new(&date_time_12h)
                    .placeholder("12-hour clock")
                    .cleanable(true)
                    .w_full(),
                "12-hour date time picker",
            )),
        ),
        grid.row(
            "Restricted",
            field_box(date_picker_label(
                DatePicker::new(&restricted)
                    .placeholder("Mar 18-22 blocked")
                    .w_full(),
                "Restricted date picker",
            )),
        ),
        grid.row(
            "Disabled",
            field_box(date_picker_label(
                DatePicker::new(&disabled)
                    .placeholder("Disabled")
                    .disabled(true)
                    .w_full(),
                "Disabled date picker",
            )),
        ),
    ];

    let size_rows = THREE_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| {
            grid.row(
                name,
                field_box(date_picker_label(
                    DatePicker::new(&sizes[i])
                        .placeholder(name)
                        .with_size(size)
                        .w_full(),
                    name,
                )),
            )
        });

    let reset_single = single.clone();
    let reset_range = range.clone();
    let reset_dt = date_time.clone();
    let values_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(format!("Single: {single_val}"), cx))
        .child(value_chip(format!("Range: {range_val}"), cx))
        .child(value_chip(format!("Time: {dt_val}"), cx))
        .child(value_chip(format!("12h: {dt12_val}"), cx))
        .child(
            Button::new("date-picker-reset")
                .small()
                .outline()
                .icon(IconName::RefreshCw)
                .label("Reset")
                .tooltip("Reset date pickers")
                .accessibility_label("Reset date pickers")
                .on_click(cx.listener(move |view, _, window, cx| {
                    reset_single.update(cx, |s, cx| {
                        s.set_date(
                            Date::Single(Some("2026-03-14".parse().expect("valid ISO date"))),
                            window,
                            cx,
                        );
                    });
                    reset_range.update(cx, |s, cx| {
                        s.set_date(
                            Date::Range(
                                Some("2026-03-27".parse().expect("valid ISO date")),
                                Some("2026-04-03".parse().expect("valid ISO date")),
                            ),
                            window,
                            cx,
                        );
                    });
                    reset_dt.update(cx, |s, cx| {
                        s.set_date_time(
                            DateTime::Single(Some(
                                "2026-03-14T09:30:00".parse().expect("valid ISO datetime"),
                            )),
                            window,
                            cx,
                        );
                    });
                    if let Some(page) = view.pickers.date_picker.as_mut() {
                        page.last_event = Some("Reset".to_owned());
                    }
                    cx.notify();
                })),
        );

    let value_rows = [
        grid.row("Current", values_bar).py(px(6.)),
        grid.row(
            "Last event",
            muted_text(
                last_event.unwrap_or_else(|| "Open any picker to change its date".to_owned()),
                cx,
            ),
        ),
    ];

    let content = grid
        .page()
        .child(grid.section("Variants", [], view, cx, variant_rows))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section("Values", [], view, cx, value_rows));

    let status = match changes {
        0 => format!("Single: {single_val}  ·  Time: {dt_val}"),
        1 => format!("Single: {single_val}  ·  Time: {dt_val}  ·  1 change"),
        n => format!("Single: {single_val}  ·  Time: {dt_val}  ·  {n} changes"),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Time Field
// ---------------------------------------------------------------------------

struct TimeFieldPage {
    minute_24: Entity<TimeFieldState>,
    second_24: Entity<TimeFieldState>,
    minute_12: Entity<TimeFieldState>,
    second_12: Entity<TimeFieldState>,
    invalid: Entity<TimeFieldState>,
    disabled: Entity<TimeFieldState>,
    sizes: [Entity<TimeFieldState>; 4],
    last_event: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl TimeFieldPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let make = |precision: TimePrecision,
                    cycle: HourCycle,
                    iso: &'static str,
                    window: &mut Window,
                    cx: &mut Context<Comparison>| {
            cx.new(|cx| {
                let mut state = TimeFieldState::new(window, cx)
                    .precision(precision)
                    .hour_cycle(cycle);
                state.set_time(iso.parse().expect("valid ISO time"), window, cx);
                state
            })
        };

        let minute_24 = make(
            TimePrecision::Minute,
            HourCycle::H23,
            "09:30:00",
            window,
            cx,
        );
        let second_24 = make(
            TimePrecision::Second,
            HourCycle::H23,
            "14:05:42",
            window,
            cx,
        );
        let minute_12 = make(
            TimePrecision::Minute,
            HourCycle::H12,
            "09:30:00",
            window,
            cx,
        );
        let second_12 = make(
            TimePrecision::Second,
            HourCycle::H12,
            "18:05:42",
            window,
            cx,
        );
        let invalid = make(
            TimePrecision::Minute,
            HourCycle::H23,
            "23:59:00",
            window,
            cx,
        );
        let disabled = make(
            TimePrecision::Minute,
            HourCycle::H23,
            "12:00:00",
            window,
            cx,
        );
        let sizes = std::array::from_fn(|_| {
            make(
                TimePrecision::Minute,
                HourCycle::H23,
                "09:30:00",
                window,
                cx,
            )
        });

        let watch =
            |entity: &Entity<TimeFieldState>, label: &'static str, cx: &mut Context<Comparison>| {
                cx.subscribe(entity, move |view, _, event: &TimeFieldEvent, cx| {
                    let TimeFieldEvent::Change(time) = event;
                    if let Some(page) = view.pickers.time_field.as_mut() {
                        page.last_event = Some(format!("{label}: {time}"));
                        page.changes += 1;
                        cx.notify();
                    }
                })
            };

        let mut subscriptions = vec![
            watch(&minute_24, "24-hour", cx),
            watch(&second_24, "Seconds", cx),
            watch(&minute_12, "12-hour", cx),
            watch(&second_12, "12h seconds", cx),
            watch(&invalid, "Validated", cx),
        ];
        for (i, state) in sizes.iter().enumerate() {
            subscriptions.push(watch(state, FOUR_SIZES[i].0, cx));
        }

        Self {
            minute_24,
            second_24,
            minute_12,
            second_12,
            invalid,
            disabled,
            sizes,
            last_event: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn render_time_field(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .time_field
        .get_or_insert_with(|| TimeFieldPage::new(window, cx));

    let minute_24 = page.minute_24.clone();
    let second_24 = page.second_24.clone();
    let minute_12 = page.minute_12.clone();
    let second_12 = page.second_12.clone();
    let invalid = page.invalid.clone();
    let disabled = page.disabled.clone();
    let sizes = page.sizes.clone();
    let last_event = page.last_event.clone();
    let changes = page.changes;

    let m24_val = minute_24.read(cx).time().to_string();
    let s24_val = second_24.read(cx).time().to_string();
    let m12_val = minute_12.read(cx).time().to_string();
    let s12_val = second_12.read(cx).time().to_string();
    let invalid_time = invalid.read(cx).time();
    let is_late = invalid_time.hour() >= 22;

    let format_rows = [
        grid.row("24-hour", TimeField::new(&minute_24)),
        grid.row("Seconds", TimeField::new(&second_24)),
        grid.row("12-hour", TimeField::new(&minute_12)),
        grid.row("12h seconds", TimeField::new(&second_12)),
    ];

    let state_rows = [
        grid.row(
            "Invalid",
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(TimeField::new(&invalid).invalid(is_late))
                .child(muted_text(
                    if is_late {
                        "Invalid after 21:59"
                    } else {
                        "Valid window"
                    },
                    cx,
                )),
        ),
        grid.row("Disabled", TimeField::new(&disabled).disabled(true)),
    ];

    let size_rows = FOUR_SIZES
        .into_iter()
        .enumerate()
        .map(|(i, (name, size))| grid.row(name, TimeField::new(&sizes[i]).with_size(size)));

    let preset_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(value_chip(format!("24h: {m24_val}"), cx))
        .child(value_chip(format!("Sec: {s24_val}"), cx))
        .child(value_chip(format!("12h: {m12_val}"), cx))
        .child(value_chip(format!("12h sec: {s12_val}"), cx))
        .children(
            [
                ("09:00", "09:00:00"),
                ("12:30", "12:30:00"),
                ("18:45", "18:45:00"),
            ]
            .map(|(label, iso)| {
                let target = minute_24.clone();
                Button::new(format!("time-preset-{label}"))
                    .small()
                    .outline()
                    .label(label)
                    .on_click(cx.listener(move |view, _, window, cx| {
                        target.update(cx, |s, cx| {
                            s.set_time(iso.parse().expect("valid ISO time"), window, cx);
                        });
                        if let Some(page) = view.pickers.time_field.as_mut() {
                            page.last_event = Some(format!("Preset: {iso}"));
                            page.changes += 1;
                        }
                        cx.notify();
                    }))
            }),
        );

    let value_rows = [
        grid.row("Current", preset_bar).py(px(6.)),
        grid.row(
            "Last event",
            muted_text(
                last_event
                    .unwrap_or_else(|| "Use arrow keys or digits to edit segments".to_owned()),
                cx,
            ),
        ),
    ];

    let content = grid
        .page()
        .child(grid.section("Formats", [], view, cx, format_rows))
        .child(grid.section("States", [], view, cx, state_rows))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section("Values", [], view, cx, value_rows));

    let status = match changes {
        0 => format!("24h: {m24_val}  ·  12h: {m12_val}"),
        1 => format!("24h: {m24_val}  ·  12h: {m12_val}  ·  1 change"),
        n => format!("24h: {m24_val}  ·  12h: {m12_val}  ·  {n} changes"),
    };
    (status, content)
}

// ---------------------------------------------------------------------------
// Color Picker
// ---------------------------------------------------------------------------

struct ColorPickerPage {
    primary: Entity<ColorPickerState>,
    featured: Entity<ColorPickerState>,
    select_filled: Entity<ColorPickerState>,
    select_empty: Entity<ColorPickerState>,
    sizes: [Entity<ColorPickerState>; 4],
    last_event: Option<String>,
    changes: usize,
    _subscriptions: Vec<Subscription>,
}

impl ColorPickerPage {
    fn new(window: &mut Window, cx: &mut Context<Comparison>) -> Self {
        let colors = base::Theme::global(cx).tokens.colors;
        let primary = cx.new(|cx| ColorPickerState::new(window, cx).default_value(colors.primary));
        let featured =
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(colors.destructive));
        let select_filled =
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(colors.primary));
        let select_empty = cx.new(|cx| ColorPickerState::new(window, cx));
        let sizes = std::array::from_fn(|_| {
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(colors.primary))
        });

        let watch = |entity: &Entity<ColorPickerState>,
                     label: &'static str,
                     cx: &mut Context<Comparison>| {
            cx.subscribe(entity, move |view, _, event: &ColorPickerEvent, cx| {
                let ColorPickerEvent::Change(color) = event;
                if let Some(page) = view.pickers.color_picker.as_mut() {
                    let hex = color.map_or_else(|| "None".to_owned(), layout::hex);
                    page.last_event = Some(format!("{label}: {hex}"));
                    page.changes += 1;
                    cx.notify();
                }
            })
        };

        let mut subscriptions = vec![
            watch(&primary, "Primary", cx),
            watch(&featured, "Featured", cx),
            watch(&select_filled, "Filled", cx),
            watch(&select_empty, "Empty", cx),
        ];
        for (i, state) in sizes.iter().enumerate() {
            subscriptions.push(watch(state, FOUR_SIZES[i].0, cx));
        }

        Self {
            primary,
            featured,
            select_filled,
            select_empty,
            sizes,
            last_event: None,
            changes: 0,
            _subscriptions: subscriptions,
        }
    }
}

fn color_hex(value: Option<Hsla>) -> String {
    value.map_or_else(|| "None".to_owned(), layout::hex)
}

fn render_color_picker(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let page = view
        .pickers
        .color_picker
        .get_or_insert_with(|| ColorPickerPage::new(window, cx));

    let primary = page.primary.clone();
    let featured = page.featured.clone();
    let select_filled = page.select_filled.clone();
    let select_empty = page.select_empty.clone();
    let sizes = page.sizes.clone();
    let last_event = page.last_event.clone();
    let changes = page.changes;

    let swatches = theme_swatches(cx);
    let primary_val = primary.read(cx).value();
    let featured_val = featured.read(cx).value();
    let filled_val = select_filled.read(cx).value();
    let empty_val = select_empty.read(cx).value();

    let picker_rows = [
        grid.row(
            "Default",
            ColorPicker::new(&primary)
                .label("Primary")
                .accessibility_label("Primary color picker"),
        ),
        grid.row(
            "Featured",
            ColorPicker::new(&featured)
                .label("Featured")
                .accessibility_label("Featured color picker")
                .featured_colors(swatches.clone()),
        ),
    ];

    let select_rows = [
        grid.row(
            "Filled",
            field_box(
                ColorSelect::new(&select_filled)
                    .accessibility_label("Filled color select")
                    .featured_colors(swatches.clone())
                    .w_full(),
            ),
        ),
        grid.row(
            "Empty",
            field_box(
                ColorSelect::new(&select_empty)
                    .placeholder("Pick a color")
                    .accessibility_label("Empty color select")
                    .featured_colors(swatches)
                    .w_full(),
            ),
        ),
    ];

    let size_rows = FOUR_SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        grid.row(
            name,
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.))
                .w_full()
                .child(
                    ColorPicker::new(&sizes[i])
                        .with_size(size)
                        .accessibility_label(format!("{name} color picker")),
                )
                .child(
                    div().w_full().max_w(px(180.)).child(
                        ColorSelect::new(&sizes[i])
                            .with_size(size)
                            .accessibility_label(format!("{name} color select"))
                            .w_full(),
                    ),
                ),
        )
        .py(px(4.))
    });

    let sync_primary = primary.clone();
    let sync_select = select_filled.clone();
    let clear_empty = select_empty.clone();
    let preview_bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(swatch_box(primary_val, cx))
                .child(value_chip(
                    format!("Primary: {}", color_hex(primary_val)),
                    cx,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(swatch_box(featured_val, cx))
                .child(value_chip(
                    format!("Featured: {}", color_hex(featured_val)),
                    cx,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(swatch_box(filled_val, cx))
                .child(value_chip(format!("Select: {}", color_hex(filled_val)), cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(swatch_box(empty_val, cx))
                .child(value_chip(format!("Empty: {}", color_hex(empty_val)), cx)),
        )
        .child(
            Button::new("color-picker-use-accent")
                .small()
                .outline()
                .icon(IconName::Palette)
                .label("Use accent")
                .tooltip("Reset pickers to theme accent")
                .accessibility_label("Reset pickers to theme accent")
                .on_click(cx.listener(move |view, _, window, cx| {
                    let accent = crate::accent(cx);
                    sync_primary.update(cx, |s, cx| s.set_value(accent, window, cx));
                    sync_select.update(cx, |s, cx| s.set_value(accent, window, cx));
                    if let Some(page) = view.pickers.color_picker.as_mut() {
                        page.last_event = Some(format!("Accent: {}", layout::hex(accent)));
                        page.changes += 1;
                    }
                    cx.notify();
                })),
        )
        .child(
            Button::new("color-picker-clear-empty")
                .small()
                .outline()
                .icon(IconName::Close)
                .label("Clear empty")
                .tooltip("Clear empty color select")
                .accessibility_label("Clear empty color select")
                .on_click(cx.listener(move |view, _, window, cx| {
                    clear_empty.update(cx, |s, cx| s.clear_value(window, cx));
                    if let Some(page) = view.pickers.color_picker.as_mut() {
                        page.last_event = Some("Empty: None".to_owned());
                        page.changes += 1;
                    }
                    cx.notify();
                })),
        );

    let preview_rows = [
        grid.row("Current", preview_bar).py(px(6.)),
        grid.row(
            "Last event",
            muted_text(
                last_event
                    .unwrap_or_else(|| "Open any swatch or color field to pick a color".to_owned()),
                cx,
            ),
        ),
    ];

    let content = grid
        .page()
        .child(grid.section("Color Picker", [], view, cx, picker_rows))
        .child(grid.section("Color Select", [], view, cx, select_rows))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section("Preview", [], view, cx, preview_rows));

    let status = match changes {
        0 => format!(
            "Primary: {}  ·  Select: {}",
            color_hex(primary_val),
            color_hex(filled_val)
        ),
        1 => format!(
            "Primary: {}  ·  Select: {}  ·  1 change",
            color_hex(primary_val),
            color_hex(filled_val)
        ),
        n => format!(
            "Primary: {}  ·  Select: {}  ·  {n} changes",
            color_hex(primary_val),
            color_hex(filled_val)
        ),
    };
    (status, content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comparison::{Comparison, PAGES};
    use crate::ui::{base, component::ThemeMode, size};

    const SLUGS: [&str; 7] = [
        "select",
        "combobox",
        "command",
        "calendar",
        "date-picker",
        "time-field",
        "color-picker",
    ];

    fn open_slug(
        slug: &str,
        width: f32,
    ) -> (
        crate::ui::TestAppContext,
        Entity<Comparison>,
        crate::ui::VisualTestContext,
    ) {
        let index = PAGES
            .iter()
            .position(|page| page.slug == slug)
            .expect("slug exists in PAGES");
        let mut app = crate::ui::TestAppContext::single();
        app.update(crate::ui::init);
        let mut view = None;
        let root = app.add_window(|window, cx| {
            let comparison =
                cx.new(|cx| Comparison::new(index, Some(ThemeMode::Light), window, cx));
            view = Some(comparison.clone());
            base::Root::new(comparison, window, cx)
        });
        let mut window = crate::ui::VisualTestContext::from_window(root.into(), &app);
        window.update(|window, _| window.activate_window());
        window.simulate_resize(size(px(width), px(900.)));
        window.run_until_parked();
        (app, view.expect("comparison view created"), window)
    }

    #[test]
    fn all_picker_pages_render_wide_and_compact() {
        for slug in SLUGS {
            for width in [744., 390.] {
                let (app, view, mut window) = open_slug(slug, width);
                let body = window
                    .debug_bounds("page-body")
                    .expect("page body is rendered");
                assert!(body.size.width > px(0.), "{slug} at {width}");
                view.read_with(&window, |view, _| match slug {
                    "select" => assert!(view.pickers.select.is_some()),
                    "combobox" => assert!(view.pickers.combobox.is_some()),
                    "command" => assert!(view.pickers.command.is_some()),
                    "calendar" => assert!(view.pickers.calendar.is_some()),
                    "date-picker" => assert!(view.pickers.date_picker.is_some()),
                    "time-field" => assert!(view.pickers.time_field.is_some()),
                    "color-picker" => assert!(view.pickers.color_picker.is_some()),
                    _ => unreachable!(),
                });
                app.quit();
            }
        }
    }

    #[test]
    fn picker_states_reflect_real_updates() {
        // Select
        let (app, view, mut window) = open_slug("select", 744.);
        let basic = view.read_with(&window, |v, _| {
            v.pickers.select.as_ref().unwrap().basic.clone()
        });
        window.update(|window, cx| {
            basic.update(cx, |s, cx| {
                s.set_selected_index(Some(IndexPath::new(2)), window, cx);
            });
        });
        window.run_until_parked();
        assert_eq!(
            basic.read_with(&window, |s, _| s.selected_value().copied()),
            Some("Split")
        );
        app.quit();

        // Combobox
        let (app, view, mut window) = open_slug("combobox", 744.);
        let multi = view.read_with(&window, |v, _| {
            v.pickers.combobox.as_ref().unwrap().multi.clone()
        });
        window.update(|_, cx| {
            multi.update(cx, |s, cx| {
                s.add_selected_index(IndexPath::new(3), cx);
            });
        });
        window.run_until_parked();
        assert_eq!(
            multi.read_with(&window, |s, _| s.selected_values()),
            vec!["Design", "Color", "Type"]
        );
        app.quit();

        // Command
        let (app, view, mut window) = open_slug("command", 744.);
        let inline = view.read_with(&window, |v, _| {
            v.pickers.command.as_ref().unwrap().inline.clone()
        });
        window.update(|window, cx| {
            inline.update(cx, |s, cx| s.set_query("set", window, cx));
        });
        window.run_until_parked();
        assert_eq!(
            inline.read_with(&window, |s, cx| s.query(cx)),
            SharedString::from("set")
        );
        app.quit();

        // Calendar
        let (app, view, mut window) = open_slug("calendar", 744.);
        let cal = view.read_with(&window, |v, _| {
            v.pickers.calendar.as_ref().unwrap().single.clone()
        });
        window.update(|window, cx| {
            cal.update(cx, |s, cx| {
                s.set_date(
                    Date::Single(Some("2026-04-01".parse().unwrap())),
                    window,
                    cx,
                );
            });
        });
        window.run_until_parked();
        assert_eq!(
            format_date(cal.read_with(&window, |s, _| s.date())),
            "2026-04-01"
        );
        app.quit();

        // DatePicker
        let (app, view, mut window) = open_slug("date-picker", 744.);
        let dp = view.read_with(&window, |v, _| {
            v.pickers.date_picker.as_ref().unwrap().single.clone()
        });
        window.update(|window, cx| {
            dp.update(cx, |s, cx| {
                s.set_date(
                    Date::Single(Some("2026-03-20".parse().unwrap())),
                    window,
                    cx,
                );
            });
        });
        window.run_until_parked();
        assert_eq!(
            format_date(dp.read_with(&window, |s, _| s.date())),
            "2026-03-20"
        );
        app.quit();

        // TimeField
        let (app, view, mut window) = open_slug("time-field", 744.);
        let tf = view.read_with(&window, |v, _| {
            v.pickers.time_field.as_ref().unwrap().minute_24.clone()
        });
        window.update(|window, cx| {
            tf.update(cx, |s, cx| {
                s.set_time("18:45:00".parse().unwrap(), window, cx);
            });
        });
        window.run_until_parked();
        assert_eq!(
            tf.read_with(&window, |s, _| s.time().to_string()),
            "18:45:00"
        );
        app.quit();

        // ColorPicker
        let (app, view, mut window) = open_slug("color-picker", 744.);
        let cp = view.read_with(&window, |v, _| {
            v.pickers
                .color_picker
                .as_ref()
                .unwrap()
                .select_empty
                .clone()
        });
        let target = window.update(|_, cx| base::Theme::global(cx).tokens.colors.destructive);
        window.update(|window, cx| {
            cp.update(cx, |s, cx| s.set_value(target, window, cx));
        });
        window.run_until_parked();
        assert_eq!(
            color_hex(cp.read_with(&window, |s, _| s.value())),
            layout::hex(target)
        );
        app.quit();
    }
}
