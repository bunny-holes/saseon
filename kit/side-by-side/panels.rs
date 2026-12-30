//! Window chrome, sidebar, split, dock and border comparisons for both libraries.
use std::rc::Rc;

use super::{Comparison, Grid};
use crate::ui::{
    App, AppContext as _, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Pixels, Render,
    SharedString, Styled as _, Window,
    assets::IconName as Symbol,
    base,
    component::{
        Disableable as _, Icon, Placement, Selectable as _, Side, Sizable as _, TITLE_BAR_HEIGHT,
        TitleBar, WindowBorder,
        button::{Button, ButtonVariants as _},
        dock::{
            BasePanel, DockArea, DockEvent, DockLayout, DockPlacement, DockSkin, DockToggleEvent,
            Panel, PanelControl, PanelEvent, PanelStyle, panel_handle,
        },
        menu::{PopupMenu, PopupMenuItem},
        resizable::{ResizableState, h_resizable, resizable_panel, v_resizable},
        separator::Separator,
        sidebar::{
            COLLAPSED_WIDTH, Sidebar, SidebarCollapsible, SidebarFooter, SidebarGroup,
            SidebarHeader, SidebarMenu, SidebarMenuItem, SidebarToggleButton,
        },
        status_bar::StatusBar,
        switch::Switch,
    },
    div,
    prelude::FluentBuilder as _,
    px, size,
};

const TITLE_STEPS: [&str; 3] = ["Workspace", "Inspector", "Settings"];
const BRANCHES: [&str; 3] = ["main", "release", "next"];
const ENCODINGS: [&str; 3] = ["UTF-8", "UTF-16", "ASCII"];
const INDENTS: [&str; 3] = ["2sp", "4sp", "Tabs"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BorderPreset {
    Standard,
    Compact,
    Square,
}

impl BorderPreset {
    const ALL: [Self; 3] = [Self::Standard, Self::Compact, Self::Square];

    fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Compact => "Compact",
            Self::Square => "Square",
        }
    }
}

pub(super) struct State {
    // Title bar
    tb_controls: bool,
    tb_maximized: bool,
    tb_compact: bool,
    tb_pinned: bool,
    tb_step: usize,
    tb_actions: usize,
    tb_tabs: usize,
    tb_last_action: &'static str,

    // Status bar
    sb_show_left: bool,
    sb_show_center: bool,
    sb_show_right: bool,
    sb_branch: usize,
    sb_warnings: usize,
    sb_syncing: bool,
    sb_line: usize,
    sb_col: usize,
    sb_encoding: usize,
    sb_indent: usize,
    sb_read_only: bool,
    sb_items: usize,

    // Sidebar
    sidebar_collapsed: bool,
    sidebar_mode: SidebarCollapsible,
    sidebar_side: Side,
    sidebar_active: SharedString,
    sidebar_unread: usize,
    sidebar_custom_items: usize,
    sidebar_header_selected: bool,

    // Resizable
    resizable_h: Option<Entity<ResizableState>>,
    resizable_nested_h: Option<Entity<ResizableState>>,
    resizable_nested_v: Option<Entity<ResizableState>>,
    resizable_show_inspector: bool,
    resizable_events: usize,
    resizable_preset: &'static str,

    // Dock
    dock_area: Option<Entity<DockArea>>,
    dock_skin: Option<Rc<DockSkin>>,
    dock_changes: usize,
    dock_added: usize,
    dock_last_toggle: Option<(DockPlacement, bool)>,

    // Window border
    wb_preset: BorderPreset,
    wb_marks: bool,
    wb_maximized: bool,
    wb_veil: bool,
    wb_pings: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tb_controls: true,
            tb_maximized: false,
            tb_compact: false,
            tb_pinned: false,
            tb_step: 0,
            tb_actions: 0,
            tb_tabs: 2,
            tb_last_action: "Ready",

            sb_show_left: true,
            sb_show_center: true,
            sb_show_right: true,
            sb_branch: 0,
            sb_warnings: 2,
            sb_syncing: false,
            sb_line: 14,
            sb_col: 8,
            sb_encoding: 0,
            sb_indent: 0,
            sb_read_only: false,
            sb_items: 3,

            sidebar_collapsed: false,
            sidebar_mode: SidebarCollapsible::Icon,
            sidebar_side: Side::Left,
            sidebar_active: "Inbox".into(),
            sidebar_unread: 5,
            sidebar_custom_items: 0,
            sidebar_header_selected: false,

            resizable_h: None,
            resizable_nested_h: None,
            resizable_nested_v: None,
            resizable_show_inspector: true,
            resizable_events: 0,
            resizable_preset: "Balanced",

            dock_area: None,
            dock_skin: None,
            dock_changes: 0,
            dock_added: 0,
            dock_last_toggle: None,

            wb_preset: BorderPreset::Standard,
            wb_marks: true,
            wb_maximized: false,
            wb_veil: false,
            wb_pings: 0,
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
        "title-bar" => render_title_bar(view, cx, grid),
        "status-bar" => render_status_bar(view, cx, grid),
        "sidebar" => render_sidebar(view, cx, grid),
        "resizable" => render_resizable(view, window, cx, grid),
        "dock" => render_dock(view, window, cx, grid),
        "window-border" => render_window_border(view, window, cx, grid),
        _ => unreachable!("unknown panel slug: {slug}"),
    }
}

fn wrap_row() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .py(px(6.))
}

fn icon_btn(
    id: impl Into<crate::ui::ElementId>,
    icon: Symbol,
    label: impl Into<SharedString>,
) -> Button {
    let label = label.into();
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(Icon::new(icon))
        .accessibility_label(label.clone())
        .tooltip_placement(Placement::Bottom)
        .tooltip(label)
}

fn stop_drag_strip() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

// ---------------------------------------------------------------------------
// Title Bar
// ---------------------------------------------------------------------------

fn render_title_bar(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.panels;
    let colors = base::Theme::global(cx).tokens.colors;
    let title = TITLE_STEPS[state.tb_step];
    let step = state.tb_step;
    let pinned = state.tb_pinned;
    let controls_on = state.tb_controls;
    let maximized = state.tb_maximized;
    let compact = state.tb_compact;
    let tabs = state.tb_tabs;
    let actions = state.tb_actions;
    let last_action = state.tb_last_action;

    let options = wrap_row()
        .child(
            Switch::new("panels-tb-controls")
                .label("Controls")
                .accessibility_label("Toggle window controls")
                .checked(controls_on)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.tb_controls = *value;
                    view.panels.tb_last_action = if *value {
                        "Controls shown"
                    } else {
                        "Controls hidden"
                    };
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-tb-maximized")
                .label("Maximized")
                .accessibility_label("Toggle maximized preview")
                .checked(maximized)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.tb_maximized = *value;
                    view.panels.tb_last_action = if *value { "Maximized" } else { "Restored" };
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-tb-compact")
                .label("Compact")
                .accessibility_label("Toggle compact title bar height")
                .checked(compact)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.tb_compact = *value;
                    view.panels.tb_last_action = if *value {
                        "Compact height"
                    } else {
                        "Default height"
                    };
                    cx.notify();
                })),
        );

    let title_presets =
        wrap_row().children(TITLE_STEPS.into_iter().enumerate().map(|(i, name)| {
            Button::new(format!("panels-tb-title-{i}"))
                .small()
                .label(name)
                .selected(step == i)
                .toggled(step == i)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.panels.tb_step = i;
                    view.panels.tb_last_action = name;
                    cx.notify();
                }))
        }));

    let nav = stop_drag_strip()
        .child(
            icon_btn("panels-tb-back", Symbol::ChevronLeft, "Previous view")
                .disabled(step == 0)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.panels.tb_step = view.panels.tb_step.saturating_sub(1);
                    view.panels.tb_actions += 1;
                    view.panels.tb_last_action = "Back";
                    cx.notify();
                })),
        )
        .child(
            icon_btn("panels-tb-forward", Symbol::ChevronRight, "Next view")
                .disabled(step + 1 >= TITLE_STEPS.len())
                .on_click(cx.listener(|view, _, _, cx| {
                    view.panels.tb_step = (view.panels.tb_step + 1).min(TITLE_STEPS.len() - 1);
                    view.panels.tb_actions += 1;
                    view.panels.tb_last_action = "Forward";
                    cx.notify();
                })),
        );

    let tools = stop_drag_strip()
        .child(
            icon_btn(
                "panels-tb-pin",
                Symbol::Pin,
                if pinned { "Unpin window" } else { "Pin window" },
            )
            .selected(pinned)
            .toggled(pinned)
            .on_click(cx.listener(|view, _, _, cx| {
                view.panels.tb_pinned = !view.panels.tb_pinned;
                view.panels.tb_actions += 1;
                view.panels.tb_last_action = if view.panels.tb_pinned {
                    "Pinned"
                } else {
                    "Unpinned"
                };
                cx.notify();
            })),
        )
        .child(
            icon_btn("panels-tb-refresh", Symbol::RefreshCw, "Refresh view").on_click(cx.listener(
                |view, _, _, cx| {
                    view.panels.tb_actions += 1;
                    view.panels.tb_last_action = "Refreshed";
                    cx.notify();
                },
            )),
        );

    let on_close = cx.listener(|view, _, _, cx| {
        view.panels.tb_actions += 1;
        view.panels.tb_last_action = "Close clicked";
        cx.notify();
    });
    let primary_bar = TitleBar::new()
        .window_controls(controls_on)
        .on_close_window(on_close)
        .when(compact, |bar| bar.h(px(30.)));
    let primary_bar = library!(
        {
            let on_minimize = cx.listener(|view, _, _, cx| {
                view.panels.tb_actions += 1;
                view.panels.tb_last_action = "Minimize clicked";
                cx.notify();
            });
            let on_zoom = cx.listener(|view, _, _, cx| {
                view.panels.tb_maximized = !view.panels.tb_maximized;
                view.panels.tb_actions += 1;
                view.panels.tb_last_action = if view.panels.tb_maximized {
                    "Maximized"
                } else {
                    "Restored"
                };
                cx.notify();
            });
            primary_bar
                .maximized(maximized)
                .preview(on_minimize, on_zoom)
        },
        primary_bar
    );
    let primary_bar = primary_bar.child(
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .child(nav)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(tools),
    );

    let bar_height = if compact {
        30.
    } else {
        f32::from(TITLE_BAR_HEIGHT)
    };
    let live_preview = div()
        .id("panels-tb-live-frame")
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .child(primary_bar)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .px(px(12.))
                .py(px(10.))
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(format!(
                    "{title}  ·  {bar_height:.0} px  ·  {}",
                    if pinned { "Pinned" } else { "Floating" }
                ))
                .child(format!("Last: {last_action}")),
        );

    let no_controls_bar = TitleBar::new()
        .window_controls(false)
        .on_close_window(cx.listener(|view, _, _, cx| {
            view.panels.tb_actions += 1;
            view.panels.tb_last_action = "Custom bar closed";
            cx.notify();
        }));
    let no_controls_bar = library!(
        no_controls_bar.preview(|_, _, _| {}, |_, _, _| {}),
        no_controls_bar
    );
    let no_controls_bar = no_controls_bar.child(
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(format!("Tabs ({tabs})")),
            )
            .child(
                stop_drag_strip()
                    .child(
                        icon_btn("panels-tb-tab-remove", Symbol::Minus, "Close tab")
                            .disabled(tabs <= 1)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.panels.tb_tabs = view.panels.tb_tabs.saturating_sub(1).max(1);
                                view.panels.tb_actions += 1;
                                view.panels.tb_last_action = "Tab removed";
                                cx.notify();
                            })),
                    )
                    .child(
                        icon_btn("panels-tb-tab-add", Symbol::Plus, "New tab")
                            .disabled(tabs >= 6)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.panels.tb_tabs = (view.panels.tb_tabs + 1).min(6);
                                view.panels.tb_actions += 1;
                                view.panels.tb_last_action = "Tab added";
                                cx.notify();
                            })),
                    ),
            ),
    );

    let minimal_close = cx.listener(|view, _, _, cx| {
        view.panels.tb_actions += 1;
        view.panels.tb_last_action = "Sheet closed";
        cx.notify();
    });
    let minimal_bar = TitleBar::new().on_close_window(minimal_close).h(px(34.));
    let minimal_bar = library!(
        minimal_bar
            .keys([crate::ui::title_bar::WindowKey::Close])
            .preview(|_, _, _| {}, |_, _, _| {}),
        minimal_bar.window_controls(false)
    );
    let minimal_bar = minimal_bar.child(
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_between()
            .gap(px(6.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .child("Utility Panel"),
            )
            .child(
                stop_drag_strip().child(
                    Button::new("panels-tb-reset")
                        .ghost()
                        .xsmall()
                        .label("Reset")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.panels.tb_controls = true;
                            view.panels.tb_maximized = false;
                            view.panels.tb_compact = false;
                            view.panels.tb_pinned = false;
                            view.panels.tb_step = 0;
                            view.panels.tb_tabs = 2;
                            view.panels.tb_last_action = "Reset";
                            cx.notify();
                        })),
                ),
            ),
    );

    let variants = div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap(px(10.))
        .py(px(8.))
        .child(
            div()
                .id("panels-tb-variant-no-controls")
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .border_1()
                .border_color(colors.border)
                .child(no_controls_bar),
        )
        .child(
            div()
                .id("panels-tb-variant-minimal")
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .border_1()
                .border_color(colors.border)
                .child(minimal_bar),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Options", options),
                grid.row("Title", title_presets),
            ],
        ))
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(live_preview)],
        ))
        .child(grid.section("Variants", [], view, cx, [variants]));

    let status = format!(
        "{title}  ·  {last_action}  ·  {actions} {}",
        if actions == 1 { "action" } else { "actions" }
    );
    (status, page)
}

// ---------------------------------------------------------------------------
// Status Bar
// ---------------------------------------------------------------------------

fn render_status_bar(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.panels;
    let colors = base::Theme::global(cx).tokens.colors;
    let branch = BRANCHES[state.sb_branch];
    let encoding = ENCODINGS[state.sb_encoding];
    let indent = INDENTS[state.sb_indent];
    let warnings = state.sb_warnings;
    let syncing = state.sb_syncing;
    let line = state.sb_line;
    let col = state.sb_col;
    let read_only = state.sb_read_only;
    let items = state.sb_items;

    let regions = wrap_row()
        .child(
            Switch::new("panels-sb-left")
                .label("Left")
                .accessibility_label("Show left status region")
                .checked(state.sb_show_left)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.sb_show_left = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-sb-center")
                .label("Center")
                .accessibility_label("Show center status region")
                .checked(state.sb_show_center)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.sb_show_center = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-sb-right")
                .label("Right")
                .accessibility_label("Show right status region")
                .checked(state.sb_show_right)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.sb_show_right = *value;
                    cx.notify();
                })),
        );

    let mut workspace_bar = StatusBar::new();
    if state.sb_show_left {
        workspace_bar = workspace_bar
            .left(
                Button::new("panels-sb-branch")
                    .ghost()
                    .xsmall()
                    .compact()
                    .icon(Icon::new(Symbol::GitBranch))
                    .label(branch)
                    .tooltip("Cycle branch")
                    .accessibility_label(format!("Switch branch, current {branch}"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.sb_branch = (view.panels.sb_branch + 1) % BRANCHES.len();
                        cx.notify();
                    })),
            )
            .left(Separator::vertical().h(px(12.)))
            .left(
                Button::new("panels-sb-warnings")
                    .ghost()
                    .xsmall()
                    .compact()
                    .icon(Icon::new(if warnings == 0 {
                        Symbol::CircleCheck
                    } else {
                        Symbol::TriangleAlert
                    }))
                    .label(format!("{warnings}"))
                    .tooltip("Cycle warnings")
                    .accessibility_label(format!("Warnings {warnings}"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.sb_warnings = (view.panels.sb_warnings + 1) % 4;
                        cx.notify();
                    })),
            );
    }
    if state.sb_show_center {
        workspace_bar = workspace_bar.child(
            Button::new("panels-sb-sync")
                .ghost()
                .xsmall()
                .compact()
                .label(if syncing { "Syncing…" } else { "Saved" })
                .tooltip("Toggle sync state")
                .accessibility_label(if syncing {
                    "Syncing, click to mark saved"
                } else {
                    "Saved, click to start sync"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.panels.sb_syncing = !view.panels.sb_syncing;
                    cx.notify();
                })),
        );
    }
    if state.sb_show_right {
        workspace_bar = workspace_bar
            .right(
                Button::new("panels-sb-pos")
                    .ghost()
                    .xsmall()
                    .compact()
                    .label(format!("Ln {line}:{col}"))
                    .tooltip("Advance cursor")
                    .accessibility_label(format!("Line {line}, Column {col}"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.sb_line = if view.panels.sb_line >= 40 {
                            1
                        } else {
                            view.panels.sb_line + 3
                        };
                        view.panels.sb_col = (view.panels.sb_col % 24) + 2;
                        cx.notify();
                    })),
            )
            .right(
                Button::new("panels-sb-encoding")
                    .ghost()
                    .xsmall()
                    .compact()
                    .label(encoding)
                    .tooltip("Cycle encoding")
                    .accessibility_label(format!("Encoding {encoding}"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.sb_encoding = (view.panels.sb_encoding + 1) % ENCODINGS.len();
                        cx.notify();
                    })),
            )
            .right(
                Button::new("panels-sb-indent")
                    .ghost()
                    .xsmall()
                    .compact()
                    .label(indent)
                    .tooltip("Cycle indentation")
                    .accessibility_label(format!("Indentation {indent}"))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.panels.sb_indent = (view.panels.sb_indent + 1) % INDENTS.len();
                        cx.notify();
                    })),
            );
    }

    let workspace_card = div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .child(
            div()
                .px(px(12.))
                .py(px(14.))
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(format!(
                    "Branch {branch}  ·  {warnings} warnings  ·  {encoding}  ·  {indent}"
                )),
        )
        .child(workspace_bar);

    let bar_frame = |title: &'static str, bar: StatusBar| {
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(colors.muted_foreground)
                    .child(title),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .border_1()
                    .border_color(colors.border)
                    .child(bar),
            )
    };

    let three_region = StatusBar::new()
        .left(branch)
        .child(if syncing { "Syncing…" } else { "Centered" })
        .right(encoding);

    let left_and_center = StatusBar::new().left(format!("{items} items")).child(
        Button::new("panels-sb-add-item")
            .ghost()
            .xsmall()
            .compact()
            .label("Add item")
            .on_click(cx.listener(|view, _, _, cx| {
                view.panels.sb_items += 1;
                cx.notify();
            })),
    );

    let plain_and_right = StatusBar::new()
        .child(if read_only { "Read-only" } else { "Editable" })
        .right(
            Button::new("panels-sb-readonly")
                .ghost()
                .xsmall()
                .compact()
                .icon(Icon::new(if read_only {
                    Symbol::Lock
                } else {
                    Symbol::LockOpen
                }))
                .label(if read_only { "Unlock" } else { "Lock" })
                .tooltip("Toggle read-only mode")
                .accessibility_label(if read_only {
                    "Unlock document"
                } else {
                    "Lock document"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.panels.sb_read_only = !view.panels.sb_read_only;
                    cx.notify();
                })),
        )
        .right(
            Button::new("panels-sb-disabled")
                .ghost()
                .xsmall()
                .compact()
                .label("Locked")
                .disabled(true),
        );

    let alignments = div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap(px(10.))
        .py(px(8.))
        .child(bar_frame("Left, center, right", three_region))
        .child(bar_frame("Left + trailing center", left_and_center))
        .child(bar_frame("Start center + right", plain_and_right));

    let page = grid
        .page()
        .child(grid.section("Controls", [], view, cx, [grid.row("Regions", regions)]))
        .child(grid.section(
            "Workspace",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(workspace_card)],
        ))
        .child(grid.section("Alignment", [], view, cx, [alignments]));

    let status = format!("{branch}  ·  {encoding}  ·  Ln {line}, Col {col}");
    (status, page)
}

// ---------------------------------------------------------------------------
// Sidebar
// ---------------------------------------------------------------------------

fn render_sidebar(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.panels;
    let colors = base::Theme::global(cx).tokens.colors;
    let collapsed = state.sidebar_collapsed;
    let mode = state.sidebar_mode;
    let side = state.sidebar_side;
    let active = state.sidebar_active.clone();
    let unread = state.sidebar_unread;
    let custom_items = state.sidebar_custom_items;
    let header_selected = state.sidebar_header_selected;

    let mode_label = match mode {
        SidebarCollapsible::Icon => "Icon",
        SidebarCollapsible::Offcanvas => "Offcanvas",
        SidebarCollapsible::None => "Fixed",
    };

    let mode_controls = wrap_row().children(
        [
            ("Icon", SidebarCollapsible::Icon),
            ("Offcanvas", SidebarCollapsible::Offcanvas),
            ("Fixed", SidebarCollapsible::None),
        ]
        .into_iter()
        .map(|(label, candidate)| {
            Button::new(format!("panels-side-mode-{label}"))
                .small()
                .label(label)
                .selected(mode == candidate)
                .toggled(mode == candidate)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.panels.sidebar_mode = candidate;
                    cx.notify();
                }))
        }),
    );

    let side_controls = wrap_row()
        .children(
            [("Left", Side::Left), ("Right", Side::Right)]
                .into_iter()
                .map(|(label, candidate)| {
                    Button::new(format!("panels-side-edge-{label}"))
                        .small()
                        .label(label)
                        .selected(side == candidate)
                        .toggled(side == candidate)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.panels.sidebar_side = candidate;
                            cx.notify();
                        }))
                }),
        )
        .child(
            Switch::new("panels-side-collapsed")
                .label("Collapsed")
                .accessibility_label("Toggle demo sidebar collapsed")
                .checked(collapsed)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.sidebar_collapsed = *value;
                    cx.notify();
                })),
        );

    let make_item = |id: &'static str, label: &'static str, icon: Option<Symbol>| {
        let mut item = SidebarMenuItem::new(label)
            .id(id)
            .active(active == label)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.panels.sidebar_active = label.into();
                cx.notify();
            }));
        if let Some(icon) = icon {
            item = item.icon(Icon::new(icon));
        }
        item
    };

    let mut project_children = vec![
        make_item("panels-side-alpha", "Alpha", None),
        make_item("panels-side-beta", "Beta", None),
    ];
    for ix in 0..custom_items {
        let name: SharedString = format!("Draft {}", ix + 1).into();
        let active_match = active == name;
        let pick_name = name.clone();
        project_children.push(
            SidebarMenuItem::new(name)
                .id(format!("panels-side-custom-{ix}"))
                .active(active_match)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.panels.sidebar_active = pick_name.clone();
                    cx.notify();
                })),
        );
    }

    let add_project = cx.weak_entity();
    let workspace_group = SidebarGroup::new("Workspace")
        .suffix(move |_, _| {
            let add_project = add_project.clone();
            icon_btn("panels-side-add-item", Symbol::Plus, "Add draft item")
                .disabled(custom_items >= 3)
                .on_click(move |_, _, cx| {
                    let _ = add_project.update(cx, |view, cx| {
                        view.panels.sidebar_custom_items =
                            (view.panels.sidebar_custom_items + 1).min(3);
                        cx.notify();
                    });
                })
        })
        .child(
            SidebarMenu::new()
                .child(
                    make_item("panels-side-inbox", "Inbox", Some(Symbol::Inbox)).suffix(
                        move |_, _| {
                            div()
                                .text_size(px(11.))
                                .text_color(colors.muted_foreground)
                                .child(format!("{unread}"))
                        },
                    ),
                )
                .child(make_item(
                    "panels-side-starred",
                    "Starred",
                    Some(Symbol::Star),
                ))
                .child(
                    make_item("panels-side-projects", "Projects", Some(Symbol::Folder))
                        .default_open(true)
                        .click_to_toggle(true)
                        .children(project_children),
                )
                .child(
                    SidebarMenuItem::new("Archive")
                        .id("panels-side-archive")
                        .icon(Icon::new(Symbol::Archive))
                        .disable(true),
                ),
        );

    let system_group = SidebarGroup::new("System").child(SidebarMenu::new().child(make_item(
        "panels-side-settings",
        "Settings",
        Some(Symbol::Settings),
    )));

    let effective_collapsed = collapsed && mode != SidebarCollapsible::None;
    let demo_sidebar = Sidebar::new("panels-demo-sidebar")
        .w(px(168.))
        .side(side)
        .collapsible(mode)
        .collapsed(collapsed)
        .header(
            SidebarHeader::new()
                .selected(header_selected)
                .child(Icon::new(Symbol::Layers).small())
                .when(!effective_collapsed, |hdr| {
                    hdr.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Studio"),
                    )
                }),
        )
        .child(workspace_group)
        .child(system_group)
        .footer(
            SidebarFooter::new()
                .child(Icon::new(Symbol::User).small())
                .when(!effective_collapsed, |ftr| {
                    ftr.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .child(active.clone()),
                    )
                }),
        );

    let toggle = div().id("panels-side-toggle-wrap").child(
        SidebarToggleButton::new()
            .side(side)
            .collapsed(collapsed)
            .accessibility_label("Toggle demo sidebar")
            .on_click(cx.listener(|view, _, _, cx| {
                view.panels.sidebar_collapsed = !view.panels.sidebar_collapsed;
                cx.notify();
            })),
    );

    let title_slot = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_weight(FontWeight::SEMIBOLD)
        .child(active.clone());
    let header_bar = div().flex().items_center().justify_between().gap(px(6.));
    let header_bar = if side == Side::Left {
        header_bar.child(toggle).child(title_slot)
    } else {
        header_bar.child(title_slot).child(toggle)
    };

    let content_pane = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(12.))
        .bg(colors.background)
        .child(header_bar)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(colors.muted_foreground)
                        .child(format!(
                            "Mode: {mode_label}  ·  Icon width {:.0} px",
                            f32::from(COLLAPSED_WIDTH)
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(
                            Button::new("panels-side-mark-read")
                                .small()
                                .label(if unread > 0 { "Read one" } else { "Refill" })
                                .on_click(cx.listener(|view, _, _, cx| {
                                    if view.panels.sidebar_unread > 0 {
                                        view.panels.sidebar_unread -= 1;
                                    } else {
                                        view.panels.sidebar_unread = 5;
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("panels-side-header-select")
                                .small()
                                .ghost()
                                .label("Header")
                                .selected(header_selected)
                                .toggled(header_selected)
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.panels.sidebar_header_selected =
                                        !view.panels.sidebar_header_selected;
                                    cx.notify();
                                })),
                        ),
                ),
        );

    let frame = div()
        .w_full()
        .min_w_0()
        .h(px(300.))
        .flex()
        .overflow_hidden()
        .border_1()
        .border_color(colors.border);
    let frame = if side == Side::Left {
        frame.child(demo_sidebar).child(content_pane)
    } else {
        frame.child(content_pane).child(demo_sidebar)
    };

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Mode", mode_controls),
                grid.row("Placement", side_controls),
            ],
        ))
        .child(grid.section(
            "Workspace",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(frame)],
        ));

    let status = format!(
        "{active}  ·  {mode_label}  ·  {}",
        if effective_collapsed {
            "Collapsed"
        } else {
            "Expanded"
        }
    );
    (status, page)
}

// ---------------------------------------------------------------------------
// Resizable
// ---------------------------------------------------------------------------

fn render_resizable(
    view: &mut Comparison,
    _: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let h_state = view
        .panels
        .resizable_h
        .get_or_insert_with(|| cx.new(|_| ResizableState::default()))
        .clone();
    let nested_h = view
        .panels
        .resizable_nested_h
        .get_or_insert_with(|| cx.new(|_| ResizableState::default()))
        .clone();
    let nested_v = view
        .panels
        .resizable_nested_v
        .get_or_insert_with(|| cx.new(|_| ResizableState::default()))
        .clone();

    let colors = base::Theme::global(cx).tokens.colors;
    let show_inspector = view.panels.resizable_show_inspector;
    let events = view.panels.resizable_events;
    let active_preset = view.panels.resizable_preset;
    let sizes: Vec<f32> = h_state
        .read(cx)
        .sizes()
        .iter()
        .map(|s| f32::from(*s).round())
        .collect();

    let pane = |name: &'static str, detail: String| {
        div()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .p(px(10.))
            .bg(colors.background)
            .flex()
            .flex_col()
            .justify_between()
            .child(div().font_weight(FontWeight::MEDIUM).child(name))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(colors.muted_foreground)
                    .child(detail),
            )
    };

    let size_text = |ix: usize, fallback: &'static str| {
        sizes
            .get(ix)
            .filter(|v| **v > 0.)
            .map_or_else(|| fallback.to_owned(), |v| format!("{v:.0} px"))
    };

    let presets = wrap_row()
        .children(
            [
                ("Narrow", px(76.)),
                ("Balanced", px(112.)),
                ("Wide", px(164.)),
            ]
            .into_iter()
            .map(|(label, target)| {
                let h_state = h_state.clone();
                Button::new(format!("panels-res-preset-{label}"))
                    .small()
                    .label(label)
                    .selected(active_preset == label)
                    .toggled(active_preset == label)
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.panels.resizable_preset = label;
                        h_state.update(cx, |state, cx| {
                            state.resize_panel(0, target, window, cx);
                        });
                        view.panels.resizable_events += 1;
                        cx.notify();
                    }))
            }),
        )
        .child(
            Switch::new("panels-res-inspector")
                .label("Inspector")
                .accessibility_label("Toggle inspector panel")
                .checked(show_inspector)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.resizable_show_inspector = *value;
                    cx.notify();
                })),
        );

    let horizontal = div()
        .w_full()
        .min_w_0()
        .h(px(144.))
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .child(
            h_resizable("panels-res-h")
                .with_state(&h_state)
                .on_resize(cx.listener(|view, _state: &Entity<ResizableState>, _, cx| {
                    view.panels.resizable_events += 1;
                    view.panels.resizable_preset = "Custom";
                    cx.notify();
                }))
                .child(
                    resizable_panel()
                        .size(px(112.))
                        .size_range(px(64.)..px(220.))
                        .child(pane("Files", size_text(0, "64..220 px"))),
                )
                .child(
                    resizable_panel()
                        .size_range(px(72.)..Pixels::MAX)
                        .child(pane("Editor", size_text(1, "Flexible"))),
                )
                .child(
                    resizable_panel()
                        .visible(show_inspector)
                        .size(px(96.))
                        .size_range(px(64.)..px(200.))
                        .child(pane("Inspector", size_text(2, "64..200 px"))),
                ),
        );

    let nested_h_sizes: Vec<f32> = nested_h
        .read(cx)
        .sizes()
        .iter()
        .map(|s| f32::from(*s).round())
        .collect();
    let nested_v_sizes: Vec<f32> = nested_v
        .read(cx)
        .sizes()
        .iter()
        .map(|s| f32::from(*s).round())
        .collect();
    let fmt_opt = |list: &[f32], ix: usize, fallback: &'static str| {
        list.get(ix)
            .filter(|v| **v > 0.)
            .map_or_else(|| fallback.to_owned(), |v| format!("{v:.0} px"))
    };

    let nested = div()
        .w_full()
        .min_w_0()
        .h(px(184.))
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .child(
            h_resizable("panels-res-nested-h")
                .with_state(&nested_h)
                .on_resize(cx.listener(|view, _: &Entity<ResizableState>, _, cx| {
                    view.panels.resizable_events += 1;
                    cx.notify();
                }))
                .child(
                    resizable_panel()
                        .size(px(108.))
                        .size_range(px(64.)..px(200.))
                        .child(pane("Outline", fmt_opt(&nested_h_sizes, 0, "64..200 px"))),
                )
                .child(
                    resizable_panel().size_range(px(96.)..Pixels::MAX).child(
                        v_resizable("panels-res-nested-v")
                            .with_state(&nested_v)
                            .on_resize(cx.listener(|view, _: &Entity<ResizableState>, _, cx| {
                                view.panels.resizable_events += 1;
                                cx.notify();
                            }))
                            .child(
                                resizable_panel()
                                    .size(px(104.))
                                    .size_range(px(56.)..px(140.))
                                    .child(pane(
                                        "Canvas",
                                        fmt_opt(&nested_v_sizes, 0, "56..140 px"),
                                    )),
                            )
                            .child(
                                resizable_panel()
                                    .size_range(px(48.)..Pixels::MAX)
                                    .child(pane("Output", fmt_opt(&nested_v_sizes, 1, "Flexible"))),
                            ),
                    ),
                ),
        );

    let page = grid
        .page()
        .child(grid.section("Controls", [], view, cx, [grid.row("Split", presets)]))
        .child(grid.section(
            "Horizontal",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(horizontal)],
        ))
        .child(grid.section(
            "Nested",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(nested)],
        ));

    let summary = if sizes.is_empty() {
        format!("{active_preset}  ·  {events} resizes")
    } else {
        let joined = sizes
            .iter()
            .map(|v| format!("{v:.0}"))
            .collect::<Vec<_>>()
            .join(" / ");
        format!("{joined} px  ·  {events} resizes")
    };
    (summary, page)
}

// ---------------------------------------------------------------------------
// Dock
// ---------------------------------------------------------------------------

struct DockPane {
    key: &'static str,
    title: SharedString,
    summary: SharedString,
    closable: bool,
    clicks: usize,
    focus: FocusHandle,
}

impl DockPane {
    fn new(
        key: &'static str,
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
        closable: bool,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            key,
            title: title.into(),
            summary: summary.into(),
            closable,
            clicks: 0,
            focus: cx.focus_handle(),
        })
    }
}

impl EventEmitter<PanelEvent> for DockPane {}

impl Focusable for DockPane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BasePanel for DockPane {
    fn panel_name(&self) -> &'static str {
        self.key
    }

    fn closable(&self, _: &App) -> bool {
        self.closable
    }

    fn zoomable(&self, _: &App) -> bool {
        true
    }
}

impl Panel for DockPane {
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.title.clone())
    }

    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.title.clone()
    }

    fn toolbar_buttons(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<Vec<Button>> {
        let label = format!("Ping {}", self.title);
        Some(vec![
            icon_btn(
                format!("panels-dock-tool-{}", self.title),
                Symbol::Plus,
                label,
            )
            .on_click(cx.listener(|pane, _, _, cx| {
                pane.clicks += 1;
                cx.notify();
            })),
        ])
    }

    fn dropdown_menu(
        &mut self,
        menu: PopupMenu,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> PopupMenu {
        let entity = cx.weak_entity();
        menu.item(
            PopupMenuItem::new("Reset counter")
                .icon(Icon::new(Symbol::RefreshCw))
                .on_click(move |_, _, cx| {
                    let _ = entity.update(cx, |pane, cx| {
                        pane.clicks = 0;
                        cx.notify();
                    });
                }),
        )
    }

    fn zoom_control(&self, _: &App) -> Option<PanelControl> {
        Some(PanelControl::Both)
    }
}

impl Render for DockPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = base::Theme::global(cx).tokens.colors;
        div()
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .p(px(10.))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(6.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(colors.muted_foreground)
                    .child(self.summary.clone()),
            )
            .child(
                div().flex().flex_wrap().items_center().gap(px(6.)).child(
                    Button::new(format!("panels-dock-ping-{}", self.title))
                        .xsmall()
                        .label(format!("Ping ({})", self.clicks))
                        .on_click(cx.listener(|pane, _, _, cx| {
                            pane.clicks += 1;
                            cx.notify();
                        })),
                ),
            )
    }
}

fn populate_dock(area: &Entity<DockArea>, window: &mut Window, cx: &mut App) {
    let files = panel_handle(DockPane::new(
        "panels_files",
        "Files",
        "Left dock panel",
        true,
        cx,
    ));
    let document = panel_handle(DockPane::new(
        "panels_doc",
        "Document",
        "Primary tab, drag to split",
        false,
        cx,
    ));
    let notes = panel_handle(DockPane::new(
        "panels_notes",
        "Notes",
        "Closable tab beside Document",
        true,
        cx,
    ));
    let preview = panel_handle(DockPane::new(
        "panels_preview",
        "Preview",
        "Second center split",
        true,
        cx,
    ));
    let console = panel_handle(DockPane::new(
        "panels_console",
        "Console",
        "Bottom dock strip",
        true,
        cx,
    ));

    area.update(cx, |area, cx| {
        area.set_center_min_size(size(px(80.), px(64.)), cx);
        area.set_center(
            DockLayout::h_split()
                .child(
                    DockLayout::tabs()
                        .panel_view(document, cx)
                        .panel_view(notes, cx),
                    None,
                )
                .child(DockLayout::tabs().panel_view(preview, cx), None),
            window,
            cx,
        );
        area.set_dock(
            DockPlacement::Left,
            DockLayout::tabs().panel_view(files, cx),
            window,
            cx,
        );
        area.set_dock_size(DockPlacement::Left, px(108.), window, cx);
        area.set_dock(
            DockPlacement::Bottom,
            DockLayout::tabs().panel_view(console, cx),
            window,
            cx,
        );
        area.set_dock_size(DockPlacement::Bottom, px(88.), window, cx);
    });
}

fn ensure_dock(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
) -> (Entity<DockArea>, Rc<DockSkin>) {
    if let (Some(area), Some(skin)) = (&view.panels.dock_area, &view.panels.dock_skin) {
        return (area.clone(), skin.clone());
    }
    let (area, skin) = DockSkin::dock_area("panels-dock-area", Some(1), window, cx);
    populate_dock(&area, window, cx);
    cx.subscribe(&area, |view, _, _event: &DockEvent, cx| {
        view.panels.dock_changes += 1;
        cx.notify();
    })
    .detach();
    cx.subscribe(&area, |view, _, event: &DockToggleEvent, cx| {
        view.panels.dock_last_toggle = Some((event.placement(), event.is_open()));
        cx.notify();
    })
    .detach();
    view.panels.dock_area = Some(area.clone());
    view.panels.dock_skin = Some(skin.clone());
    (area, skin)
}

fn render_dock(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let (area, skin) = ensure_dock(view, window, cx);
    let colors = base::Theme::global(cx).tokens.colors;
    let left_open = area.read(cx).is_dock_open(DockPlacement::Left);
    let bottom_open = area.read(cx).is_dock_open(DockPlacement::Bottom);
    let locked = area.read(cx).is_locked();
    let tab_bar_style = skin.panel_style() == PanelStyle::TabBar;
    let changes = view.panels.dock_changes;
    let added = view.panels.dock_added;

    let dock_buttons = wrap_row()
        .child({
            let area = area.clone();
            Button::new("panels-dock-toggle-left")
                .small()
                .icon(Icon::new(Symbol::PanelLeft))
                .label("Left")
                .selected(left_open)
                .toggled(left_open)
                .on_click(cx.listener(move |_, _, window, cx| {
                    area.update(cx, |dock, cx| {
                        dock.toggle_dock(DockPlacement::Left, window, cx);
                    });
                    cx.notify();
                }))
        })
        .child({
            let area = area.clone();
            Button::new("panels-dock-toggle-bottom")
                .small()
                .icon(Icon::new(Symbol::PanelBottom))
                .label("Bottom")
                .selected(bottom_open)
                .toggled(bottom_open)
                .on_click(cx.listener(move |_, _, window, cx| {
                    area.update(cx, |dock, cx| {
                        dock.toggle_dock(DockPlacement::Bottom, window, cx);
                    });
                    cx.notify();
                }))
        })
        .child({
            let area = area.clone();
            Button::new("panels-dock-add")
                .small()
                .icon(Icon::new(Symbol::Plus))
                .label("Add tab")
                .disabled(added >= 4)
                .on_click(cx.listener(move |view, _, window, cx| {
                    view.panels.dock_added += 1;
                    let n = view.panels.dock_added;
                    let pane = panel_handle(DockPane::new(
                        "panels_extra",
                        format!("Tab {n}"),
                        "Added at runtime",
                        true,
                        cx,
                    ));
                    area.update(cx, |dock, cx| {
                        dock.add_panel_view(pane, DockPlacement::Center, None, window, cx);
                    });
                    cx.notify();
                }))
        })
        .child({
            let area = area.clone();
            Button::new("panels-dock-reset")
                .small()
                .ghost()
                .icon(Icon::new(Symbol::RefreshCw))
                .label("Reset")
                .on_click(cx.listener(move |view, _, window, cx| {
                    view.panels.dock_added = 0;
                    view.panels.dock_last_toggle = None;
                    area.update(cx, |dock, cx| {
                        dock.set_locked(false, window, cx);
                        dock.set_zoomed_out(window, cx);
                    });
                    populate_dock(&area, window, cx);
                    cx.notify();
                }))
        });

    let dock_options = wrap_row()
        .child({
            let skin = skin.clone();
            Switch::new("panels-dock-tabbar")
                .label("Always tabs")
                .accessibility_label("Always show tab bar")
                .checked(tab_bar_style)
                .on_change(cx.listener(move |_, value: &bool, _, cx| {
                    skin.set_panel_style(
                        if *value {
                            PanelStyle::TabBar
                        } else {
                            PanelStyle::Auto
                        },
                        cx,
                    );
                    cx.notify();
                }))
        })
        .child({
            let area = area.clone();
            Switch::new("panels-dock-locked")
                .label("Locked")
                .accessibility_label("Lock dock layout")
                .checked(locked)
                .on_change(cx.listener(move |_, value: &bool, window, cx| {
                    area.update(cx, |dock, cx| dock.set_locked(*value, window, cx));
                    cx.notify();
                }))
        });

    let dock_box = div()
        .w_full()
        .min_w_0()
        .h(px(320.))
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .child(area);

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Docks", dock_buttons),
                grid.row("Options", dock_options),
            ],
        ))
        .child(grid.section(
            "Workspace",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(dock_box)],
        ));

    let toggle_note = view
        .panels
        .dock_last_toggle
        .map(|(placement, open)| {
            format!(
                "  ·  {placement:?} {}",
                if open { "opened" } else { "closed" }
            )
        })
        .unwrap_or_default();
    let status = format!(
        "Left {}  ·  Bottom {}  ·  {changes} edits{toggle_note}",
        if left_open { "open" } else { "closed" },
        if bottom_open { "open" } else { "closed" }
    );
    (status, page)
}

// ---------------------------------------------------------------------------
// Window Border
// ---------------------------------------------------------------------------

fn configured_border(preset: BorderPreset, marks: bool, maximized: bool) -> WindowBorder {
    library!(
        {
            use crate::ui::{draw::Cut, window_border::WINDOW_CUT};
            let cut = match preset {
                BorderPreset::Standard => Cut::top_right_and_bottom_left(WINDOW_CUT),
                BorderPreset::Compact => Cut::top_right(16.),
                BorderPreset::Square => Cut::default(),
            };
            WindowBorder::new()
                .cut(cut)
                .marks(marks)
                .maximized(maximized)
        },
        {
            let _ = (marks, maximized);
            let (shadow, hit) = match preset {
                BorderPreset::Standard => (px(20.), px(4.)),
                BorderPreset::Compact => (px(10.), px(6.)),
                BorderPreset::Square => (px(0.), px(2.)),
            };
            WindowBorder::new().shadow_size(shadow).resize_hit_size(hit)
        }
    )
}

fn render_window_border(
    view: &Comparison,
    window: &Window,
    cx: &Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let state = &view.panels;
    let colors = base::Theme::global(cx).tokens.colors;
    let preset = state.wb_preset;
    let marks = state.wb_marks;
    let maximized = state.wb_maximized;
    let veil = state.wb_veil;
    let pings = state.wb_pings;

    let preset_buttons = wrap_row().children(BorderPreset::ALL.into_iter().map(|candidate| {
        Button::new(format!("panels-wb-preset-{}", candidate.label()))
            .small()
            .label(candidate.label())
            .selected(preset == candidate)
            .toggled(preset == candidate)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.panels.wb_preset = candidate;
                cx.notify();
            }))
    }));

    let flag_switches = wrap_row()
        .child(
            Switch::new("panels-wb-marks")
                .label("Corner marks")
                .accessibility_label("Toggle corner marks")
                .checked(marks)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.wb_marks = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-wb-maximized")
                .label("Maximized")
                .accessibility_label("Toggle maximized frame state")
                .checked(maximized)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.wb_maximized = *value;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("panels-wb-veil")
                .label("Overlay")
                .accessibility_label("Toggle border overlay veil")
                .checked(veil)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.panels.wb_veil = *value;
                    cx.notify();
                })),
        );

    let frame_metrics: String = library!(
        {
            let _ = window;
            let cut_info = match preset {
                BorderPreset::Standard => "Cut 30 px TR/BL",
                BorderPreset::Compact => "Cut 16 px TR",
                BorderPreset::Square => "Square corners",
            };
            format!(
                "{cut_info}  ·  Marks {}  ·  {}",
                if marks { "on" } else { "off" },
                if maximized { "Maximized" } else { "Windowed" }
            )
        },
        {
            let paddings = crate::ui::component::window_paddings(window);
            let radii = crate::ui::component::window_corner_radii(window, cx);
            let mode = match window.window_decorations() {
                crate::ui::Decorations::Server => "Server frame",
                crate::ui::Decorations::Client { .. } => "Client frame",
            };
            format!(
                "{mode}  ·  Inset {:.0} px  ·  Radius {:.0} px",
                f32::from(paddings.top),
                f32::from(radii.top_left)
            )
        }
    );

    let veil_overlay = || {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(colors.background.opacity(0.84))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child("Overlay active")
                    .child(
                        Button::new("panels-wb-dismiss")
                            .small()
                            .label("Dismiss")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.panels.wb_veil = false;
                                cx.notify();
                            })),
                    ),
            )
    };

    let interior = div()
        .relative()
        .size_full()
        .min_w_0()
        .p(px(14.))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("{} Frame", preset.label())),
                )
                .child(
                    Button::new("panels-wb-ping")
                        .small()
                        .label(format!("Ping ({pings})"))
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.panels.wb_pings += 1;
                            cx.notify();
                        })),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(frame_metrics),
        );

    let mut live_border = configured_border(preset, marks, maximized);
    live_border = library!(
        {
            let border = live_border.child(interior);
            if veil {
                border.over(veil_overlay())
            } else {
                border
            }
        },
        {
            let body = interior
                .when(marks, |el| el.border_1().border_color(colors.border))
                .when(veil, |el| el.child(veil_overlay()));
            live_border.child(body)
        }
    );

    let live_preview = div()
        .id("panels-wb-live")
        .w_full()
        .min_w_0()
        .h(px(164.))
        .overflow_hidden()
        .child(live_border);

    let variant_card = |id: &'static str,
                        title: &'static str,
                        target_preset: BorderPreset,
                        target_marks: bool,
                        target_max: bool| {
        let active = preset == target_preset && marks == target_marks && maximized == target_max;
        let card_body = div()
            .size_full()
            .min_w_0()
            .p(px(12.))
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(6.))
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .child(
                Button::new(format!("panels-wb-apply-{id}"))
                    .xsmall()
                    .label(if active { "Active" } else { "Apply" })
                    .selected(active)
                    .toggled(active)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.panels.wb_preset = target_preset;
                        view.panels.wb_marks = target_marks;
                        view.panels.wb_maximized = target_max;
                        cx.notify();
                    })),
            );
        let framed = configured_border(target_preset, target_marks, target_max).child(library!(
            card_body,
            card_body.border_1().border_color(colors.border)
        ));
        div()
            .id(format!("panels-wb-card-{id}"))
            .flex_1()
            .min_w(px(136.))
            .h(px(108.))
            .overflow_hidden()
            .child(framed)
    };

    let variants = div()
        .flex()
        .flex_wrap()
        .w_full()
        .min_w_0()
        .gap(px(10.))
        .py(px(8.))
        .child(variant_card(
            "default",
            "Standard",
            BorderPreset::Standard,
            true,
            false,
        ))
        .child(variant_card(
            "compact",
            "Compact",
            BorderPreset::Compact,
            false,
            false,
        ))
        .child(variant_card(
            "max",
            "Maximized",
            BorderPreset::Square,
            false,
            true,
        ));

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Style", preset_buttons),
                grid.row("Options", flag_switches),
            ],
        ))
        .child(grid.section(
            "Preview",
            [],
            view,
            cx,
            [div().w_full().min_w_0().py(px(8.)).child(live_preview)],
        ))
        .child(grid.section("Variants", [], view, cx, [variants]));

    let status = format!(
        "{}  ·  {}  ·  {pings} pings",
        preset.label(),
        if veil {
            "Overlay"
        } else if maximized {
            "Maximized"
        } else {
            "Windowed"
        }
    );
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::super::{PAGES, settle, test_window};
    use super::BorderPreset;
    use crate::ui::{
        Modifiers, VisualTestContext, base,
        component::{Side, ThemeMode, dock::DockPlacement, sidebar::SidebarCollapsible},
        px, size,
    };

    fn show(
        slug: &str,
        view: &crate::ui::Entity<super::super::Comparison>,
        window: &mut VisualTestContext,
    ) {
        let index = PAGES
            .iter()
            .position(|page| page.slug == slug)
            .expect("panel slug exists in catalog");
        window.update(|window, cx| view.update(cx, |v, cx| v.select(index, window, cx)));
        window.run_until_parked();
        settle(window);
    }

    fn click_id(id: &'static str, window: &mut VisualTestContext) {
        let at = window.update(|window, _| {
            base::test_support::find(window, &[], &id.into())
                .unwrap_or_else(|| panic!("missing interactive control {id}"))
                .bounds()
                .center()
        });
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        settle(window);
    }

    #[test]
    fn panel_pages_interact_and_fit_compact_width() {
        let (app, view, mut window) = test_window(Some(ThemeMode::Light));
        window.update(|_, cx| cx.set_reduce_motion(true));

        // 1. Title Bar
        show("title-bar", &view, &mut window);
        click_id("panels-tb-forward", &mut window);
        click_id("panels-tb-pin", &mut window);
        click_id("panels-tb-tab-add", &mut window);
        view.read_with(&window, |v, _| {
            assert_eq!(v.panels.tb_step, 1);
            assert!(v.panels.tb_pinned);
            assert_eq!(v.panels.tb_tabs, 3);
        });

        // 2. Status Bar
        show("status-bar", &view, &mut window);
        click_id("panels-sb-branch", &mut window);
        click_id("panels-sb-encoding", &mut window);
        click_id("panels-sb-sync", &mut window);
        click_id("panels-sb-readonly", &mut window);
        view.read_with(&window, |v, _| {
            assert_eq!(v.panels.sb_branch, 1);
            assert_eq!(v.panels.sb_encoding, 1);
            assert!(v.panels.sb_syncing);
            assert!(v.panels.sb_read_only);
        });

        // 3. Sidebar
        show("sidebar", &view, &mut window);
        click_id("panels-side-mark-read", &mut window);
        click_id("panels-side-mode-Offcanvas", &mut window);
        click_id("panels-side-edge-Right", &mut window);
        click_id("panels-side-collapsed", &mut window);
        view.read_with(&window, |v, _| {
            assert_eq!(v.panels.sidebar_unread, 4);
            assert_eq!(v.panels.sidebar_mode, SidebarCollapsible::Offcanvas);
            assert_eq!(v.panels.sidebar_side, Side::Right);
            assert!(v.panels.sidebar_collapsed);
        });

        // 4. Resizable
        show("resizable", &view, &mut window);
        click_id("panels-res-preset-Wide", &mut window);
        click_id("panels-res-inspector", &mut window);
        view.read_with(&window, |v, _| {
            assert_eq!(v.panels.resizable_preset, "Wide");
            assert!(!v.panels.resizable_show_inspector);
            assert!(v.panels.resizable_events >= 1);
        });

        // 5. Dock
        show("dock", &view, &mut window);
        click_id("panels-dock-toggle-left", &mut window);
        click_id("panels-dock-add", &mut window);
        click_id("panels-dock-locked", &mut window);
        view.read_with(&window, |v, cx| {
            let area = v.panels.dock_area.as_ref().expect("dock area initialized");
            assert!(!area.read(cx).is_dock_open(DockPlacement::Left));
            assert!(area.read(cx).is_locked());
            assert_eq!(v.panels.dock_added, 1);
        });
        click_id("panels-dock-reset", &mut window);
        view.read_with(&window, |v, cx| {
            let area = v.panels.dock_area.as_ref().expect("dock area initialized");
            assert!(!area.read(cx).is_locked());
            assert_eq!(v.panels.dock_added, 0);
        });

        // 6. Window Border
        show("window-border", &view, &mut window);
        click_id("panels-wb-preset-Compact", &mut window);
        click_id("panels-wb-ping", &mut window);
        click_id("panels-wb-veil", &mut window);
        click_id("panels-wb-dismiss", &mut window);
        view.read_with(&window, |v, _| {
            assert_eq!(v.panels.wb_preset, BorderPreset::Compact);
            assert_eq!(v.panels.wb_pings, 1);
            assert!(!v.panels.wb_veil);
        });

        // Compact width check across all 6 slugs
        window.simulate_resize(size(px(390.), px(900.)));
        window.run_until_parked();
        for slug in [
            "title-bar",
            "status-bar",
            "sidebar",
            "resizable",
            "dock",
            "window-border",
        ] {
            show(slug, &view, &mut window);
            let body = window.debug_bounds("page-body").expect("page-body");
            let examples = window.debug_bounds("examples").expect("examples");
            assert!(
                examples.left() >= body.left() && examples.right() <= body.right() + px(1.),
                "{slug} overflowed at 390px: {examples:?} in {body:?}"
            );
        }

        app.quit();
    }
}
