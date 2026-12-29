//! Container and layout component comparisons for both libraries.
use super::{Comparison, Grid};
use crate::ui::{
    App, AppContext as _, Axis, Context, Div, Entity, FontWeight, ParentElement as _, SharedString,
    Styled as _, Window,
    assets::IconName as Symbol,
    base,
    component::{
        Disableable as _, Icon, IconName, Selectable as _, Sizable as _, Size,
        accordion::Accordion,
        button::{Button, ButtonVariants as _},
        carousel::{
            Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPagination,
            CarouselPaginationItem, CarouselPrevious, CarouselState,
        },
        checkbox::Checkbox,
        collapsible::Collapsible,
        grid_layout::{GridArea, GridItem, GridLayoutEvent, GridLayoutState, grid_layout},
        group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _},
        separator::Separator,
        setting::{
            NumberFieldOptions, SelectIndex, SettingField, SettingGroup, SettingItem, SettingPage,
            SettingSection, Settings, SettingsState,
        },
        switch::Switch,
    },
    div,
    prelude::FluentBuilder as _,
    px, rems,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SeparatorTone {
    Hair,
    Muted,
    Accent,
}

impl SeparatorTone {
    fn label(self) -> &'static str {
        match self {
            Self::Hair => "Default",
            Self::Muted => "Muted",
            Self::Accent => "Accent",
        }
    }
}

struct SettingPrefs {
    compact: bool,
    autosave: bool,
    font: SharedString,
    font_size: f64,
    workspace: SharedString,
    telemetry: bool,
}

impl Default for SettingPrefs {
    fn default() -> Self {
        Self {
            compact: true,
            autosave: true,
            font: "Sans".into(),
            font_size: 14.,
            workspace: "Studio".into(),
            telemetry: false,
        }
    }
}

struct CardState {
    selected: Option<usize>,
    unread: bool,
    pinned: bool,
    starred: bool,
    offline: bool,
    opens: usize,
}

impl Default for CardState {
    fn default() -> Self {
        Self {
            selected: Some(1),
            unread: true,
            pinned: false,
            starred: true,
            offline: true,
            opens: 0,
        }
    }
}

impl CardState {
    fn summary(&self) -> String {
        let names = ["Release notes", "Design tokens", "Draft layout"];
        let selected = self
            .selected
            .and_then(|ix| names.get(ix))
            .copied()
            .unwrap_or("None");
        let flags = [
            self.unread.then_some("unread"),
            self.pinned.then_some("pinned"),
            self.starred.then_some("starred"),
            self.offline.then_some("offline"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        if flags.is_empty() {
            format!("Selected: {selected}  ·  {} opens", self.opens)
        } else {
            format!("Selected: {selected}  ·  {} opens  ·  {flags}", self.opens)
        }
    }
}

pub(super) struct State {
    card: CardState,
    group_auto_save: bool,
    group_line_numbers: bool,
    group_mentions: bool,
    group_direct: bool,
    group_syncs: usize,
    group_variant: GroupBoxVariant,
    group_show_footer: bool,
    collapsible_open: [bool; 4],
    collapsible_acks: usize,
    collapsible_strict: bool,
    collapsible_verbose: bool,
    accordion_single: Option<usize>,
    accordion_multi: Vec<usize>,
    accordion_bordered: bool,
    accordion_size: Size,
    separator_dashed: bool,
    separator_labeled: bool,
    separator_tone: SeparatorTone,
    separator_action: &'static str,
    setting_state: Option<Entity<SettingsState>>,
    setting_prefs: Option<Entity<SettingPrefs>>,
    setting_variant: GroupBoxVariant,
    setting_searchable: bool,
    carousel_horizontal: Option<Entity<CarouselState>>,
    carousel_vertical: Option<Entity<CarouselState>>,
    grid_state: Option<Entity<GridLayoutState>>,
    grid_changes: usize,
    grid_reflow: bool,
    grid_swapped: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            card: CardState::default(),
            group_auto_save: true,
            group_line_numbers: false,
            group_mentions: true,
            group_direct: false,
            group_syncs: 0,
            group_variant: GroupBoxVariant::Outline,
            group_show_footer: true,
            collapsible_open: [true, false, true, false],
            collapsible_acks: 0,
            collapsible_strict: true,
            collapsible_verbose: false,
            accordion_single: Some(0),
            accordion_multi: vec![0, 2],
            accordion_bordered: true,
            accordion_size: Size::Medium,
            separator_dashed: false,
            separator_labeled: true,
            separator_tone: SeparatorTone::Hair,
            separator_action: "None",
            setting_state: None,
            setting_prefs: None,
            setting_variant: GroupBoxVariant::Outline,
            setting_searchable: true,
            carousel_horizontal: None,
            carousel_vertical: None,
            grid_state: None,
            grid_changes: 0,
            grid_reflow: false,
            grid_swapped: false,
        }
    }
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "card" => render_card(view, cx, grid),
        "group-box" => render_group_box(view, cx, grid),
        "collapsible" => render_collapsible(view, cx, grid),
        "accordion" => render_accordion(view, cx, grid),
        "separator" => render_separator(view, cx, grid),
        "setting" => render_setting(view, window, cx, grid),
        "carousel" => render_carousel(view, cx, grid),
        "grid-layout" => render_grid_layout(view, cx, grid),
        _ => unreachable!("unknown container page: {slug}"),
    }
}

fn render_card(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let summary = view.containers.card.summary();
    library!(
        {
            use crate::ui::component::card::Card;
            use crate::ui::draw::Cut;

            let colors = base::Theme::global(cx).tokens.colors;
            let state = &view.containers.card;
            let media = |tag: &'static str| {
                div()
                    .h(px(56.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .bg(colors.muted)
                    .text_size(px(11.))
                    .text_color(colors.muted_foreground)
                    .child(tag)
            };

            let fresh_meta = if state.unread {
                "Unread · Click to open".to_owned()
            } else {
                format!("Opened {} times", state.opens)
            };
            let fresh = div().flex_1().min_w(px(164.)).child(
                Card::new("containers-card-fresh", "Release notes")
                    .media(media("NEW"))
                    .meta(fresh_meta)
                    .new_mark(state.unread)
                    .selected(state.selected == Some(0))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.containers.card.selected = Some(0);
                        view.containers.card.unread = false;
                        view.containers.card.opens += 1;
                        cx.notify();
                    })),
            );

            let chosen = div().flex_1().min_w(px(164.)).child(
                Card::new("containers-card-chosen", "Design tokens")
                    .media(media("TOKENS"))
                    .meta(if state.selected == Some(1) {
                        "Selected"
                    } else {
                        "Click to select"
                    })
                    .selected(state.selected == Some(1))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.containers.card.selected = Some(1);
                        view.containers.card.opens += 1;
                        cx.notify();
                    })),
            );

            let pinned = state.pinned;
            let starred = state.starred;
            let actions = div().flex_1().min_w(px(164.)).child(
                Card::new("containers-card-actions", "Draft layout")
                    .meta(if pinned { "Pinned" } else { "Unpinned" })
                    .selected(state.selected == Some(2))
                    .child("Interactive card with bottom actions.")
                    .action(
                        Button::new("containers-card-pin")
                            .small()
                            .compact()
                            .ghost()
                            .selected(pinned)
                            .label(if pinned { "Unpin" } else { "Pin" })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.containers.card.pinned = !view.containers.card.pinned;
                                cx.notify();
                            })),
                    )
                    .action(
                        Button::new("containers-card-star")
                            .small()
                            .compact()
                            .ghost()
                            .selected(starred)
                            .icon(Symbol::Star)
                            .tooltip(if starred { "Remove star" } else { "Star card" })
                            .accessibility_label(if starred { "Remove star" } else { "Star card" })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.containers.card.starred = !view.containers.card.starred;
                                cx.notify();
                            })),
                    )
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.containers.card.selected = Some(2);
                        view.containers.card.opens += 1;
                        cx.notify();
                    })),
            );

            let offline = state.offline;
            let offline_card = div().flex_1().min_w(px(164.)).child(
                Card::new("containers-card-offline", "Cached copy")
                    .media(media(if offline { "OFFLINE" } else { "ONLINE" }))
                    .meta(if offline {
                        "Out of reach"
                    } else {
                        "Synced now"
                    })
                    .offline(offline)
                    .action(
                        Button::new("containers-card-offline-toggle")
                            .small()
                            .compact()
                            .ghost()
                            .label(if offline { "Go online" } else { "Go offline" })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.containers.card.offline = !view.containers.card.offline;
                                cx.notify();
                            })),
                    ),
            );

            let disabled_card = div().flex_1().min_w(px(164.)).child(
                Card::new("containers-card-disabled", "Archived")
                    .media(media("LOCKED"))
                    .meta("Disabled reference")
                    .cut(Cut::top_right(12.))
                    .on_click(|_, _, _| {})
                    .disabled(true),
            );

            let interactive_row = div()
                .w_full()
                .py(px(10.))
                .flex()
                .flex_wrap()
                .gap(px(12.))
                .child(fresh)
                .child(chosen)
                .child(actions);

            let state_row = div()
                .w_full()
                .py(px(10.))
                .flex()
                .flex_wrap()
                .gap(px(12.))
                .child(offline_card)
                .child(disabled_card);

            let page = grid
                .page()
                .child(grid.section("Interactive", [], view, cx, [interactive_row]))
                .child(grid.section("States", [], view, cx, [state_row]));
            (summary, page)
        },
        {
            use crate::ui::component::empty::{
                Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
            };

            let _ = summary;
            let notice = div().w_full().py(px(16.)).child(
                Empty::new().header(
                    EmptyHeader::new()
                        .media(
                            EmptyMedia::new()
                                .with_variant(EmptyMediaVariant::Icon)
                                .child(Icon::new(Symbol::CreditCard)),
                        )
                        .title(EmptyTitle::new().child("saseon only"))
                        .description(
                            EmptyDescription::new().child("GPUI Kit 1.0 has no Card component."),
                        ),
                ),
            );
            let page = grid
                .page()
                .child(grid.section("Availability", [], view, cx, [notice]));
            ("Not in GPUI Kit 1.0".into(), page)
        }
    )
}

fn group_box_with_a11y(id: &'static str, title: &'static str) -> GroupBox {
    let box_ = GroupBox::new().id(id).title(title);
    library!(box_.accessibility_label(title), box_)
}

fn render_group_box(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let state = &view.containers;
    let auto_save = state.group_auto_save;
    let line_numbers = state.group_line_numbers;
    let mentions = state.group_mentions;
    let direct = state.group_direct;
    let syncs = state.group_syncs;
    let variant = state.group_variant;
    let show_footer = state.group_show_footer;

    let normal_box = group_box_with_a11y("containers-gb-normal", "Workspace")
        .normal()
        .footer("Applied immediately.")
        .child(
            Switch::new("containers-gb-autosave")
                .label("Auto save")
                .checked(auto_save)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.group_auto_save = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("containers-gb-lines")
                .label("Line numbers")
                .checked(line_numbers)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.group_line_numbers = *value;
                    cx.notify();
                })),
        );

    let fill_box = group_box_with_a11y("containers-gb-fill", "Notifications")
        .fill()
        .footer("Only unread messages chime.")
        .child(
            Checkbox::new("containers-gb-mentions")
                .label("Mentions")
                .checked(mentions)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.group_mentions = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("containers-gb-direct")
                .label("Direct messages")
                .checked(direct)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.group_direct = *value;
                    cx.notify();
                })),
        );

    let outline_box = group_box_with_a11y("containers-gb-outline", "Sync")
        .outline()
        .footer(format!("Completed {syncs} manual syncs."))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(
                    Button::new("containers-gb-sync")
                        .primary()
                        .small()
                        .label("Sync now")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.containers.group_syncs += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("containers-gb-reset")
                        .ghost()
                        .small()
                        .label("Reset defaults")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.containers.group_auto_save = true;
                            view.containers.group_line_numbers = false;
                            view.containers.group_mentions = true;
                            view.containers.group_direct = false;
                            view.containers.group_syncs = 0;
                            cx.notify();
                        })),
                ),
        );

    let variants = [
        ("Normal", GroupBoxVariant::Normal),
        ("Fill", GroupBoxVariant::Fill),
        ("Outline", GroupBoxVariant::Outline),
    ];
    let controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(variants.into_iter().map(|(label, candidate)| {
            Button::new(format!("containers-gb-variant-{label}"))
                .small()
                .outline()
                .selected(variant == candidate)
                .label(label)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.containers.group_variant = candidate;
                    cx.notify();
                }))
        }))
        .child(
            Switch::new("containers-gb-footer-toggle")
                .small()
                .label("Footer")
                .checked(show_footer)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.group_show_footer = *value;
                    cx.notify();
                })),
        );

    let mut preview = group_box_with_a11y("containers-gb-preview", "Live preview")
        .with_variant(variant)
        .child(format!("Current variant: {}", variant.as_str()));
    if show_footer {
        preview = preview.footer("Switch variants above to compare surface and border.");
    }

    let variants_stack = div()
        .w_full()
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(normal_box)
        .child(fill_box)
        .child(outline_box);

    let preview_block = div().w_full().py(px(10.)).child(preview);

    let page = grid
        .page()
        .child(grid.section("Variants", [], view, cx, [variants_stack]))
        .child(grid.section(
            "Playground",
            [],
            view,
            cx,
            [grid.row("Style", controls), preview_block],
        ));

    let active_toggles = [auto_save, line_numbers, mentions, direct]
        .into_iter()
        .filter(|on| *on)
        .count();
    let status = format!(
        "Variant: {}  ·  {active_toggles}/4 on  ·  {syncs} syncs",
        variant.as_str()
    );
    (status, page)
}

fn render_collapsible(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let colors = base::Theme::global(cx).tokens.colors;
    let open = view.containers.collapsible_open;
    let acks = view.containers.collapsible_acks;
    let strict = view.containers.collapsible_strict;
    let verbose = view.containers.collapsible_verbose;

    let panel_box = |child: Div| {
        div()
            .w_full()
            .p(px(10.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .text_color(colors.surface_foreground)
            .child(child)
    };

    let summary_action = if open[0] { "Collapse" } else { "Expand" };
    let summary = Collapsible::new()
        .w_full()
        .open(open[0])
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Release summary"),
                )
                .child(
                    Button::new("containers-col-toggle-0")
                        .ghost()
                        .small()
                        .compact()
                        .icon(if open[0] {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .tooltip(format!("{summary_action} summary"))
                        .accessibility_label(format!("{summary_action} release summary"))
                        .aria_expanded(open[0])
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.containers.collapsible_open[0] =
                                !view.containers.collapsible_open[0];
                            cx.notify();
                        })),
                ),
        )
        .content(panel_box(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child("Three packages updated with zero breaking changes.")
                .child(
                    div().flex().flex_wrap().items_center().gap(px(8.)).child(
                        Button::new("containers-col-ack")
                            .small()
                            .outline()
                            .label(format!("Acknowledge ({acks})"))
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.containers.collapsible_acks += 1;
                                cx.notify();
                            })),
                    ),
                ),
        ));

    let options_action = if open[1] { "Collapse" } else { "Expand" };
    let options = Collapsible::new()
        .w_full()
        .open(open[1])
        .child(
            Button::new("containers-col-toggle-1")
                .ghost()
                .small()
                .icon(if open[1] {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .label("Advanced options")
                .accessibility_label(format!("{options_action} advanced options"))
                .aria_expanded(open[1])
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.collapsible_open[1] = !view.containers.collapsible_open[1];
                    cx.notify();
                })),
        )
        .content(panel_box(
            div()
                .flex()
                .flex_wrap()
                .gap(px(14.))
                .child(
                    Checkbox::new("containers-col-strict")
                        .label("Strict checks")
                        .checked(strict)
                        .on_change(cx.listener(|view, value: &bool, _, cx| {
                            view.containers.collapsible_strict = *value;
                            cx.notify();
                        })),
                )
                .child(
                    Checkbox::new("containers-col-verbose")
                        .label("Verbose log")
                        .checked(verbose)
                        .on_change(cx.listener(|view, value: &bool, _, cx| {
                            view.containers.collapsible_verbose = *value;
                            cx.notify();
                        })),
                ),
        ));

    let inner_action = if open[3] { "Collapse" } else { "Expand" };
    let inner = Collapsible::new()
        .w_full()
        .open(open[3])
        .child(
            Button::new("containers-col-toggle-3")
                .ghost()
                .small()
                .icon(if open[3] {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .label("Build artifacts")
                .accessibility_label(format!("{inner_action} build artifacts"))
                .aria_expanded(open[3])
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.collapsible_open[3] = !view.containers.collapsible_open[3];
                    cx.notify();
                })),
        )
        .content(
            div()
                .pl(px(16.))
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child("target/debug/saseon · target/debug/gallery"),
        );

    let outer_action = if open[2] { "Collapse" } else { "Expand" };
    let nested = Collapsible::new()
        .w_full()
        .open(open[2])
        .child(
            Button::new("containers-col-toggle-2")
                .ghost()
                .small()
                .icon(if open[2] {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .label("Project files")
                .accessibility_label(format!("{outer_action} project files"))
                .aria_expanded(open[2])
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.collapsible_open[2] = !view.containers.collapsible_open[2];
                    cx.notify();
                })),
        )
        .content(panel_box(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child("src/lib.rs · Cargo.toml")
                .child(inner),
        ));

    let bulk_controls = div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(
            Button::new("containers-col-expand-all")
                .small()
                .outline()
                .label("Expand all")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.collapsible_open = [true; 4];
                    cx.notify();
                })),
        )
        .child(
            Button::new("containers-col-collapse-all")
                .small()
                .outline()
                .label("Collapse all")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.collapsible_open = [false; 4];
                    cx.notify();
                })),
        );

    let basic_stack = div()
        .w_full()
        .py(px(10.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(summary)
        .child(options);
    let nested_stack = div().w_full().py(px(10.)).child(nested);

    let page = grid
        .page()
        .child(grid.section("Controls", [], view, cx, [grid.row("All", bulk_controls)]))
        .child(grid.section("Basic", [], view, cx, [basic_stack]))
        .child(grid.section("Nested", [], view, cx, [nested_stack]));

    let open_count = open.into_iter().filter(|v| *v).count();
    let opts = usize::from(strict) + usize::from(verbose);
    let status = format!("{open_count} of 4 open  ·  {opts} options on  ·  {acks} acks");
    (status, page)
}

fn render_accordion(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let single = view.containers.accordion_single;
    let multi = &view.containers.accordion_multi;
    let bordered = view.containers.accordion_bordered;
    let size = view.containers.accordion_size;

    let single_acc = Accordion::new("containers-acc-single")
        .bordered(true)
        .multiple(false)
        .item(|item| {
            item.icon(IconName::Info)
                .title("Overview")
                .open(single == Some(0))
                .child("Only one section stays open at a time in single mode.")
        })
        .item(|item| {
            item.icon(IconName::Settings)
                .title("Layout")
                .open(single == Some(1))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child("Click another header to switch sections automatically.")
                        .child(
                            div().flex().child(
                                Button::new("containers-acc-jump")
                                    .small()
                                    .outline()
                                    .label("Back to overview")
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.containers.accordion_single = Some(0);
                                        cx.notify();
                                    })),
                            ),
                        ),
                )
        })
        .item(|item| {
            item.icon(IconName::Check)
                .title("Locked section")
                .disabled(true)
                .open(single == Some(2))
                .child("Disabled items ignore pointer and keyboard toggles.")
        })
        .on_toggle_click(cx.listener(|view, open: &[usize], _, cx| {
            view.containers.accordion_single = open.first().copied();
            cx.notify();
        }));

    let sizes = [
        ("Small", Size::Small),
        ("Medium", Size::Medium),
        ("Large", Size::Large),
    ];
    let multi_controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            Switch::new("containers-acc-bordered")
                .small()
                .label("Bordered")
                .checked(bordered)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.accordion_bordered = *value;
                    cx.notify();
                })),
        )
        .children(sizes.into_iter().map(|(label, candidate)| {
            Button::new(format!("containers-acc-size-{label}"))
                .small()
                .outline()
                .selected(size == candidate)
                .label(label)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.containers.accordion_size = candidate;
                    cx.notify();
                }))
        }))
        .child(
            Button::new("containers-acc-open-all")
                .small()
                .ghost()
                .label("Open all")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.accordion_multi = vec![0, 1, 2];
                    cx.notify();
                })),
        )
        .child(
            Button::new("containers-acc-close-all")
                .small()
                .ghost()
                .label("Close all")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.containers.accordion_multi.clear();
                    cx.notify();
                })),
        );

    let multi_acc = Accordion::new("containers-acc-multi")
        .bordered(bordered)
        .multiple(true)
        .with_size(size)
        .item(|item| {
            item.title("Shortcuts")
                .open(multi.contains(&0))
                .child("Tab moves between triggers; Space or Return toggles the focused item.")
        })
        .item(|item| {
            item.title("Themes")
                .open(multi.contains(&1))
                .child("Light and dark appearances update borders and surfaces automatically.")
        })
        .item(|item| {
            item.title("Exports")
                .open(multi.contains(&2))
                .child("Multiple sections remain open together until closed individually.")
        })
        .on_toggle_click(cx.listener(|view, open: &[usize], _, cx| {
            view.containers.accordion_multi = open.to_vec();
            cx.notify();
        }));

    let disabled_acc = Accordion::new("containers-acc-disabled")
        .bordered(true)
        .disabled(true)
        .item(|item| {
            item.title("Read-only summary")
                .open(true)
                .child("Whole accordion is disabled as a reference.")
        })
        .item(|item| {
            item.title("Collapsed item")
                .open(false)
                .child("Cannot be opened while disabled.")
        });

    let page = grid
        .page()
        .child(grid.section(
            "Single",
            [],
            view,
            cx,
            [div().w_full().py(px(10.)).child(single_acc)],
        ))
        .child(grid.section(
            "Multiple",
            [],
            view,
            cx,
            [
                grid.row("Options", multi_controls),
                div().w_full().py(px(10.)).child(multi_acc),
            ],
        ))
        .child(grid.section(
            "Disabled",
            [],
            view,
            cx,
            [div().w_full().py(px(10.)).child(disabled_acc)],
        ));

    let single_label = match single {
        Some(ix) => format!("#{}", ix + 1),
        None => "none".to_owned(),
    };
    let size_label = match size {
        Size::Small => "Small",
        Size::Large => "Large",
        _ => "Medium",
    };
    let status = format!(
        "Single: {single_label}  ·  Multiple: {} open  ·  {size_label}",
        view.containers.accordion_multi.len()
    );
    (status, page)
}

fn tinted_separator(horizontal: bool, dashed: bool, tone: SeparatorTone, _cx: &App) -> Separator {
    let base_sep = match (horizontal, dashed) {
        (true, false) => Separator::horizontal(),
        (true, true) => Separator::horizontal_dashed(),
        (false, false) => Separator::vertical(),
        (false, true) => Separator::vertical_dashed(),
    };
    match tone {
        SeparatorTone::Hair => base_sep,
        SeparatorTone::Muted => library!(
            base_sep.color(crate::ui::theme::Tone::Muted),
            base_sep.color(base::Theme::global(_cx).tokens.colors.muted_foreground)
        ),
        SeparatorTone::Accent => library!(
            base_sep.color(crate::ui::theme::Tone::Accent),
            base_sep.color(base::Theme::global(_cx).tokens.colors.primary)
        ),
    }
}

fn render_separator(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let dashed = view.containers.separator_dashed;
    let labeled = view.containers.separator_labeled;
    let tone = view.containers.separator_tone;
    let last_action = view.containers.separator_action;

    let horizontal_rows = [
        grid.row("Solid", Separator::horizontal()),
        grid.row("Dashed", Separator::horizontal_dashed()),
        grid.row("Labeled", Separator::horizontal().label("Or")),
        grid.row(
            "Dashed label",
            Separator::horizontal_dashed().label("Section"),
        ),
        grid.row(
            "Accent",
            tinted_separator(true, false, SeparatorTone::Accent, cx),
        ),
    ];

    let action_btn = |name: &'static str| {
        Button::new(format!("containers-sep-{name}"))
            .ghost()
            .small()
            .label(name)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.containers.separator_action = name;
                cx.notify();
            }))
    };

    let vertical_strip = div()
        .h(px(28.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(action_btn("Cut"))
        .child(Separator::vertical())
        .child(action_btn("Copy"))
        .child(Separator::vertical_dashed())
        .child(action_btn("Paste"));

    let controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            Switch::new("containers-sep-dashed")
                .small()
                .label("Dashed")
                .checked(dashed)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.separator_dashed = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("containers-sep-label")
                .small()
                .label("Label")
                .checked(labeled)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.separator_labeled = *value;
                    cx.notify();
                })),
        )
        .children(
            [
                SeparatorTone::Hair,
                SeparatorTone::Muted,
                SeparatorTone::Accent,
            ]
            .into_iter()
            .map(|candidate| {
                Button::new(format!("containers-sep-tone-{}", candidate.label()))
                    .small()
                    .outline()
                    .selected(tone == candidate)
                    .label(candidate.label())
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.containers.separator_tone = candidate;
                        cx.notify();
                    }))
            }),
        );

    let mut live_h = tinted_separator(true, dashed, tone, cx);
    if labeled {
        live_h = live_h.label("Divider");
    }
    let live_v = div()
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child("Start")
        .child(tinted_separator(false, dashed, tone, cx))
        .child("End");

    let page = grid
        .page()
        .child(grid.section("Horizontal", [], view, cx, horizontal_rows))
        .child(grid.section(
            "Vertical",
            [],
            view,
            cx,
            [grid.row("Toolbar", vertical_strip)],
        ))
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [
                grid.row("Options", controls),
                grid.row("Horizontal", live_h),
                grid.row("Vertical", live_v),
            ],
        ));

    let style_word = if dashed { "Dashed" } else { "Solid" };
    let label_word = if labeled { "Labeled" } else { "Plain" };
    let status = format!(
        "{style_word}  ·  {label_word}  ·  {}  ·  Action: {last_action}",
        tone.label()
    );
    (status, page)
}

fn ensure_setting_entities(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> (Entity<SettingsState>, Entity<SettingPrefs>) {
    let settings_state = match &view.containers.setting_state {
        Some(existing) => existing.clone(),
        None => {
            let entity = cx.new(|cx| SettingsState::new(window, cx));
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            view.containers.setting_state = Some(entity.clone());
            entity
        }
    };
    let prefs = match &view.containers.setting_prefs {
        Some(existing) => existing.clone(),
        None => {
            let entity = cx.new(|_| SettingPrefs::default());
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            view.containers.setting_prefs = Some(entity.clone());
            entity
        }
    };
    (settings_state, prefs)
}

fn render_setting(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let (settings_state, prefs) = ensure_setting_entities(view, window, cx);
    let colors = base::Theme::global(cx).tokens.colors;
    let group_variant = view.containers.setting_variant;
    let searchable = view.containers.setting_searchable;

    let variants = [
        ("Normal", GroupBoxVariant::Normal),
        ("Fill", GroupBoxVariant::Fill),
        ("Outline", GroupBoxVariant::Outline),
    ];
    let reveal_state = settings_state.clone();
    let privacy_state = settings_state.clone();
    let controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(variants.into_iter().map(|(label, candidate)| {
            Button::new(format!("containers-set-variant-{label}"))
                .small()
                .outline()
                .selected(group_variant == candidate)
                .label(label)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.containers.setting_variant = candidate;
                    cx.notify();
                }))
        }))
        .child(
            Switch::new("containers-set-searchable")
                .small()
                .label("Searchable")
                .checked(searchable)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.setting_searchable = *value;
                    cx.notify();
                })),
        )
        .child(
            Button::new("containers-set-reveal")
                .small()
                .ghost()
                .label("Reveal font size")
                .on_click(move |_, _, cx| {
                    reveal_state.update(cx, |state, cx| {
                        state.reveal_item("containers-setting-font-size", cx);
                    });
                }),
        )
        .child(
            Button::new("containers-set-privacy")
                .small()
                .ghost()
                .label("Open privacy")
                .on_click(move |_, _, cx| {
                    privacy_state.update(cx, |state, cx| {
                        state.set_selected_index(
                            SelectIndex {
                                page_ix: 1,
                                group_ix: None,
                            },
                            cx,
                        );
                    });
                }),
        );

    let (r_compact, w_compact) = (prefs.clone(), prefs.clone());
    let (r_auto, w_auto) = (prefs.clone(), prefs.clone());
    let (r_font, w_font) = (prefs.clone(), prefs.clone());
    let (r_size, w_size) = (prefs.clone(), prefs.clone());
    let (r_name, w_name) = (prefs.clone(), prefs.clone());
    let (r_tel, w_tel) = (prefs.clone(), prefs.clone());

    let interface_group = SettingGroup::new()
        .title("Interface")
        .description("Controls how lists and editors behave.")
        .items([
            SettingItem::new(
                "Compact rows",
                SettingField::switch(
                    move |cx: &App| r_compact.read(cx).compact,
                    move |value: bool, cx: &mut App| {
                        w_compact.update(cx, |p, cx| {
                            p.compact = value;
                            cx.notify();
                        });
                    },
                )
                .default_value(false),
            )
            .id("containers-setting-compact")
            .description("Tighten vertical spacing."),
            SettingItem::new(
                "Auto save",
                SettingField::checkbox(
                    move |cx: &App| r_auto.read(cx).autosave,
                    move |value: bool, cx: &mut App| {
                        w_auto.update(cx, |p, cx| {
                            p.autosave = value;
                            cx.notify();
                        });
                    },
                )
                .default_value(true),
            )
            .id("containers-setting-autosave")
            .description("Save edits without prompting."),
            SettingItem::new(
                "Font family",
                SettingField::dropdown(
                    vec![
                        ("Sans".into(), "Sans".into()),
                        ("Serif".into(), "Serif".into()),
                        ("Mono".into(), "Mono".into()),
                    ],
                    move |cx: &App| r_font.read(cx).font.clone(),
                    move |value: SharedString, cx: &mut App| {
                        w_font.update(cx, |p, cx| {
                            p.font = value;
                            cx.notify();
                        });
                    },
                )
                .default_value("Sans"),
            )
            .id("containers-setting-font"),
        ]);

    let typography_group = SettingGroup::new()
        .title("Typography")
        .footer(|_, _| "Changes apply to live previews right away.")
        .items([
            SettingItem::new(
                "Font size",
                SettingField::number_input(
                    NumberFieldOptions {
                        min: 10.,
                        max: 28.,
                        step: 1.,
                    },
                    move |cx: &App| r_size.read(cx).font_size,
                    move |value: f64, cx: &mut App| {
                        w_size.update(cx, |p, cx| {
                            p.font_size = value;
                            cx.notify();
                        });
                    },
                )
                .default_value(14.),
            )
            .id("containers-setting-font-size")
            .keywords(["scale", "text"]),
            SettingItem::new(
                "Workspace name",
                SettingField::input(
                    move |cx: &App| r_name.read(cx).workspace.clone(),
                    move |value: SharedString, cx: &mut App| {
                        w_name.update(cx, |p, cx| {
                            p.workspace = value;
                            cx.notify();
                        });
                    },
                )
                .default_value("Studio"),
            )
            .id("containers-setting-workspace"),
        ]);

    let privacy_group = SettingGroup::new().title("Diagnostics").items([
        SettingItem::new(
            "Managed telemetry",
            SettingField::checkbox(
                move |cx: &App| r_tel.read(cx).telemetry,
                move |value: bool, cx: &mut App| {
                    w_tel.update(cx, |p, cx| {
                        p.telemetry = value;
                        cx.notify();
                    });
                },
            ),
        )
        .id("containers-setting-telemetry")
        .description("Locked by workspace policy.")
        .disabled(true),
        SettingItem::render(|_, _, _| div().child("Settings are stored in session memory only."))
            .id("containers-setting-note")
            .keywords(["memory", "storage"]),
    ]);

    let settings_view = div()
        .w_full()
        .h(px(420.))
        .my(px(10.))
        .border_1()
        .border_color(colors.border)
        .child(
            Settings::new("containers-settings-demo")
                .state(&settings_state)
                .with_group_variant(group_variant)
                .searchable(searchable)
                .sidebar_width(px(140.))
                .sidebar_size_range(px(110.)..px(240.))
                .page(
                    SettingPage::new("General")
                        .icon(IconName::Settings)
                        .description("Core appearance and editor defaults.")
                        .default_open(true)
                        .groups([interface_group, typography_group]),
                )
                .section(
                    SettingSection::new("Workspace").page(
                        SettingPage::new("Privacy")
                            .icon(IconName::Info)
                            .group(privacy_group),
                    ),
                ),
        );

    let page = grid
        .page()
        .child(grid.section("Controls", [], view, cx, [grid.row("Options", controls)]))
        .child(grid.section("Settings", [], view, cx, [settings_view]));

    let current = prefs.read(cx);
    let compact_label = if current.compact { "on" } else { "off" };
    let status = format!(
        "Compact: {compact_label}  ·  {} {:.0}px  ·  {}",
        current.font, current.font_size, current.workspace
    );
    (status, page)
}

fn ensure_carousel_entities(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
) -> (Entity<CarouselState>, Entity<CarouselState>) {
    let horizontal = match &view.containers.carousel_horizontal {
        Some(existing) => existing.clone(),
        None => {
            let entity = cx.new(|_| CarouselState::new(4));
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            view.containers.carousel_horizontal = Some(entity.clone());
            entity
        }
    };
    let vertical = match &view.containers.carousel_vertical {
        Some(existing) => existing.clone(),
        None => {
            let entity = cx.new(|_| {
                CarouselState::new(3)
                    .with_axis(Axis::Vertical)
                    .with_looping(true)
            });
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            view.containers.carousel_vertical = Some(entity.clone());
            entity
        }
    };
    (horizontal, vertical)
}

fn render_carousel(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let (horizontal, vertical) = ensure_carousel_entities(view, cx);
    let colors = base::Theme::global(cx).tokens.colors;

    let h_slides = [
        (
            "Overview",
            "Slide 1 of 4 · Swipe, click arrows, or press Left/Right.",
        ),
        (
            "Metrics",
            "Slide 2 of 4 · Pagination jumps directly to any slide.",
        ),
        (
            "Schedule",
            "Slide 3 of 4 · Home and End jump to the first or last.",
        ),
        (
            "Activity",
            "Slide 4 of 4 · Toggle loop to wrap past the edges.",
        ),
    ];
    let v_slides = [
        ("Queue", "Vertical 1 of 3 · Up and Down arrows move slides."),
        (
            "Builds",
            "Vertical 2 of 3 · Loop wraps from last back to first.",
        ),
        (
            "Logs",
            "Vertical 3 of 3 · Wheel and drag follow the vertical axis.",
        ),
    ];

    let h_looping = horizontal.read(cx).is_looping();
    let h_index = horizontal.read(cx).selected_index().unwrap_or(0);
    let v_index = vertical.read(cx).selected_index().unwrap_or(0);

    let h_loop = horizontal.clone();
    let h_first = horizontal.clone();
    let h_prev = horizontal.clone();
    let h_next = horizontal.clone();
    let h_last = horizontal.clone();
    let h_controls = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            Switch::new("containers-carousel-loop")
                .small()
                .label("Loop")
                .checked(h_looping)
                .on_change(move |value: &bool, _, cx| {
                    let value = *value;
                    h_loop.update(cx, |state, cx| state.set_looping(value, cx));
                }),
        )
        .child(
            Button::new("containers-carousel-first")
                .small()
                .outline()
                .label("First")
                .on_click(move |_, _, cx| {
                    h_first.update(cx, |state, cx| {
                        state.select_first(cx);
                    });
                }),
        )
        .child(
            Button::new("containers-carousel-prev")
                .small()
                .outline()
                .label("Prev")
                .disabled(!horizontal.read(cx).has_previous())
                .on_click(move |_, _, cx| {
                    h_prev.update(cx, |state, cx| {
                        state.select_previous(cx);
                    });
                }),
        )
        .child(
            Button::new("containers-carousel-next")
                .small()
                .outline()
                .label("Next")
                .disabled(!horizontal.read(cx).has_next())
                .on_click(move |_, _, cx| {
                    h_next.update(cx, |state, cx| {
                        state.select_next(cx);
                    });
                }),
        )
        .child(
            Button::new("containers-carousel-last")
                .small()
                .outline()
                .label("Last")
                .on_click(move |_, _, cx| {
                    h_last.update(cx, |state, cx| {
                        state.select_last(cx);
                    });
                }),
        );

    let h_content = h_slides.iter().enumerate().fold(
        CarouselContent::new(&horizontal),
        |content, (ix, (title, subtitle))| {
            content.child(
                CarouselItem::new(("containers-h-slide", ix), ix, &horizontal).child(
                    div()
                        .h(px(136.))
                        .p(px(16.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.surface)
                        .text_color(colors.surface_foreground)
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(*title))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(colors.muted_foreground)
                                .child(*subtitle),
                        ),
                ),
            )
        },
    );

    let horizontal_demo = div()
        .w_full()
        .px(px(52.))
        .py(px(12.))
        .flex()
        .justify_center()
        .child(
            Carousel::new("containers-carousel-horizontal", &horizontal)
                .accessibility_label("Horizontal slides")
                .w_full()
                .max_w(px(360.))
                .child(h_content)
                .child(CarouselPrevious::new(&horizontal).small())
                .child(CarouselNext::new(&horizontal).small())
                .child(
                    CarouselPagination::new()
                        .accessibility_label("Horizontal slide pagination")
                        .children((0..h_slides.len()).map(|ix| {
                            CarouselPaginationItem::new(("containers-h-page", ix), ix, &horizontal)
                        })),
                ),
        );

    let v_content = v_slides
        .iter()
        .enumerate()
        .fold(
            CarouselContent::new(&vertical),
            |content, (ix, (title, subtitle))| {
                content.child(
                    CarouselItem::new(("containers-v-slide", ix), ix, &vertical).child(
                        div()
                            .h(px(96.))
                            .p(px(12.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(4.))
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface)
                            .text_color(colors.surface_foreground)
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(*title))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(colors.muted_foreground)
                                    .child(*subtitle),
                            ),
                    ),
                )
            },
        )
        .h(px(112.));

    let vertical_demo = div().w_full().py(px(48.)).flex().justify_center().child(
        Carousel::new("containers-carousel-vertical", &vertical)
            .accessibility_label("Vertical slides")
            .w_full()
            .max_w(px(280.))
            .child(v_content)
            .child(CarouselPrevious::new(&vertical).small())
            .child(CarouselNext::new(&vertical).small()),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Horizontal",
            [],
            view,
            cx,
            [grid.row("Controls", h_controls), horizontal_demo],
        ))
        .child(grid.section("Vertical", [], view, cx, [vertical_demo]));

    let loop_text = if h_looping { "Loop on" } else { "Loop off" };
    let status = format!(
        "Horizontal: {}/{}  ·  {loop_text}  ·  Vertical: {}/{}",
        h_index + 1,
        h_slides.len(),
        v_index + 1,
        v_slides.len()
    );
    (status, page)
}

fn default_grid_areas() -> [GridArea; 5] {
    [
        GridArea::new("sales")
            .col(0)
            .row(0)
            .col_span(2)
            .row_span(2)
            .min_span(1, 1),
        GridArea::new("users").col(2).row(0),
        GridArea::new("alerts").col(3).row(0),
        GridArea::new("notes").col(2).row(1).col_span(2),
        GridArea::new("pinned")
            .col(0)
            .row(2)
            .col_span(4)
            .locked(true),
    ]
}

fn ensure_grid_state(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
) -> Entity<GridLayoutState> {
    match &view.containers.grid_state {
        Some(existing) => existing.clone(),
        None => {
            let entity = cx.new(|cx| {
                GridLayoutState::new(cx)
                    .cols(4)
                    .draggable(true)
                    .resizable(true)
                    .default_areas(default_grid_areas())
            });
            cx.subscribe(
                &entity,
                |view, _, event: &GridLayoutEvent, cx| match event {
                    GridLayoutEvent::Change(_) => {
                        view.containers.grid_changes += 1;
                        cx.notify();
                    }
                    GridLayoutEvent::Select(_) => {
                        cx.notify();
                    }
                    _ => {}
                },
            )
            .detach();
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            view.containers.grid_state = Some(entity.clone());
            entity
        }
    }
}

fn render_grid_layout(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let grid_state = ensure_grid_state(view, cx);
    let colors = base::Theme::global(cx).tokens.colors;
    let reflow = view.containers.grid_reflow;
    let changes = view.containers.grid_changes;

    let (draggable, resizable, prevent_collision, compaction, selected_id) = {
        let state = grid_state.read(cx);
        (
            state.is_draggable(),
            state.is_resizable(),
            state.is_collision_prevented(),
            state.compaction_axis(),
            state.selected_item().cloned(),
        )
    };

    let drag_state = grid_state.clone();
    let resize_state = grid_state.clone();
    let collide_state = grid_state.clone();
    let mode_switches = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(
            Switch::new("containers-grid-draggable")
                .small()
                .label("Draggable")
                .checked(draggable)
                .on_change(move |value: &bool, _, cx| {
                    let value = *value;
                    drag_state.update(cx, |s, cx| s.set_draggable(value, cx));
                }),
        )
        .child(
            Switch::new("containers-grid-resizable")
                .small()
                .label("Resizable")
                .checked(resizable)
                .on_change(move |value: &bool, _, cx| {
                    let value = *value;
                    resize_state.update(cx, |s, cx| s.set_resizable(value, cx));
                }),
        )
        .child(
            Switch::new("containers-grid-collision")
                .small()
                .label("Prevent overlap")
                .checked(prevent_collision)
                .on_change(move |value: &bool, _, cx| {
                    let value = *value;
                    collide_state.update(cx, |s, cx| s.set_prevent_collision(value, cx));
                }),
        )
        .child(
            Switch::new("containers-grid-reflow")
                .small()
                .label("Reflow 1 col")
                .checked(reflow)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.containers.grid_reflow = *value;
                    cx.notify();
                })),
        );

    let compactions = [
        ("Vertical", Some(Axis::Vertical)),
        ("Horizontal", Some(Axis::Horizontal)),
        ("Free", None),
    ];
    let swap_state = grid_state.clone();
    let reset_state = grid_state.clone();
    let layout_actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(compactions.into_iter().map(|(label, axis)| {
            let state_handle = grid_state.clone();
            Button::new(format!("containers-grid-compact-{label}"))
                .small()
                .outline()
                .selected(compaction == axis)
                .label(label)
                .on_click(move |_, _, cx| {
                    state_handle.update(cx, |s, cx| s.set_compaction(axis, cx));
                })
        }))
        .child(
            Button::new("containers-grid-swap")
                .small()
                .primary()
                .label("Move sales")
                .on_click(cx.listener(move |view, _, _, cx| {
                    let target_col = if view.containers.grid_swapped { 0 } else { 2 };
                    view.containers.grid_swapped = !view.containers.grid_swapped;
                    swap_state.update(cx, |s, cx| {
                        s.move_item("sales", target_col, 0, cx);
                    });
                })),
        )
        .child(
            Button::new("containers-grid-reset")
                .small()
                .ghost()
                .label("Reset")
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.containers.grid_swapped = false;
                    view.containers.grid_reflow = false;
                    reset_state.update(cx, |s, cx| {
                        s.set_draggable(true, cx);
                        s.set_resizable(true, cx);
                        s.set_prevent_collision(false, cx);
                        s.set_compaction(Some(Axis::Vertical), cx);
                        s.set_areas(default_grid_areas(), cx);
                    });
                    cx.notify();
                })),
        );

    let tile = |id: &'static str, title: &'static str, value: &'static str, locked: bool| {
        let coords = grid_state
            .read(cx)
            .area(id)
            .map(|a| format!("c{} r{} · {}x{}", a.col, a.row, a.col_span, a.row_span))
            .unwrap_or_default();
        GridItem::new(id).child(
            div()
                .size_full()
                .p(px(10.))
                .flex()
                .flex_col()
                .justify_between()
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .text_color(colors.surface_foreground)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(colors.muted_foreground)
                                .child(title),
                        )
                        .when(locked, |header| {
                            header.child(
                                Icon::new(Symbol::Lock)
                                    .xsmall()
                                    .text_color(colors.muted_foreground),
                            )
                        }),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(value))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(colors.muted_foreground)
                        .child(coords),
                ),
        )
    };

    let board = div().w_full().py(px(10.)).child(
        grid_layout("containers-grid-board", &grid_state, cx)
            .accessibility_label("Dashboard grid")
            .row_height(rems(4.5))
            .when(reflow, |layout| layout.reflow(1))
            .items([
                tile("sales", "Sales", "1,284", false),
                tile("users", "Users", "312", false),
                tile("alerts", "Alerts", "4", false),
                tile("notes", "Notes", "Ship Friday", false),
                tile("pinned", "Pinned bar (locked)", "Fixed footer row", true),
            ]),
    );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Behavior", mode_switches),
                grid.row("Layout", layout_actions),
            ],
        ))
        .child(grid.section("Board", [], view, cx, [board]));

    let selected_text = selected_id.as_deref().unwrap_or("none");
    let status = format!("Selected: {selected_text}  ·  {changes} moves");
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_and_grid_areas_are_consistent() {
        let state = State::default();
        assert_eq!(state.collapsible_open, [true, false, true, false]);
        assert_eq!(state.accordion_single, Some(0));
        assert_eq!(state.accordion_multi, vec![0, 2]);
        assert!(state.card.summary().contains("Design tokens"));

        let areas = default_grid_areas();
        assert_eq!(areas.len(), 5);
        assert!(areas[4].locked);
        assert_eq!(areas[0].col_span, 2);
        assert_eq!(areas[0].row_span, 2);
    }

    #[test]
    fn all_container_pages_render() {
        let (app, view, mut window) =
            super::super::test_window(Some(crate::ui::component::ThemeMode::Light));
        let slugs = [
            "card",
            "group-box",
            "collapsible",
            "accordion",
            "separator",
            "setting",
            "carousel",
            "grid-layout",
        ];
        for slug in slugs {
            let index = super::super::PAGES
                .iter()
                .position(|page| page.slug == slug)
                .expect("container slug must exist in PAGES");
            window.update(|window, cx| {
                view.update(cx, |view, cx| {
                    view.select(index, window, cx);
                });
            });
            window.run_until_parked();
        }
        app.quit();
    }
}
