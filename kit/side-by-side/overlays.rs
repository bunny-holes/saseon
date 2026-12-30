//! Overlay, popup, menu, notification, dialog, sheet and alert comparison pages.
use std::{cell::Cell, rc::Rc, time::Duration};

use super::{Comparison, Grid};
use crate::ui::{
    Action, Anchor, App, AppContext as _, Bounds, ClickEvent, Context, DismissEvent, Div, Entity,
    FocusHandle, Focusable as _, FontWeight, Global, InteractiveElement as _, IntoElement,
    KeyBinding, Menu, MenuItem, MouseButton, MouseDownEvent, ParentElement as _, Pixels, Point,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, base,
    component::{
        ActiveTheme as _, Disableable as _, ElementExt as _, Icon, IconName, Placement, Side,
        Sizable as _, Size, Theme, WindowExt as _,
        alert::Alert,
        avatar::Avatar,
        button::{Button, ButtonVariant, ButtonVariants as _, Toggle},
        checkbox::Checkbox,
        clipboard::Clipboard,
        dialog::{
            AlertDialog, Dialog, DialogAction, DialogClose, DialogDescription, DialogEntrance,
            DialogFooter, DialogHeader, DialogTitle,
        },
        h_flex,
        hover_card::HoverCard,
        input::{Input, InputState},
        menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem},
        native_menu::NativeMenu,
        notification::{Notification, NotificationType},
        popover::Popover,
        radio::{Radio, RadioGroup},
        separator::Separator,
        switch::Switch,
        text::markdown,
        tooltip::Tooltip,
        v_flex,
    },
    div, point,
    prelude::FluentBuilder as _,
    px,
};

const TOOLTIP_CONTEXT: &str = "overlays-tooltip";
const MENU_CONTEXT: &str = "overlays-menu";
const NATIVE_MENU_CONTEXT: &str = "overlays-native-menu";

macro_rules! unit_action {
    ($name:ident, $id:literal) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        struct $name;

        impl Action for $name {
            fn boxed_clone(&self) -> Box<dyn Action> {
                Box::new(*self)
            }

            fn partial_eq(&self, action: &dyn Action) -> bool {
                action
                    .as_any()
                    .downcast_ref::<Self>()
                    .is_some_and(|other| other == self)
            }

            fn name(&self) -> &'static str {
                $id
            }

            fn name_for_type() -> &'static str
            where
                Self: Sized,
            {
                $id
            }

            fn build(_: crate::ui::private::serde_json::Value) -> crate::ui::Result<Box<dyn Action>>
            where
                Self: Sized,
            {
                Ok(Box::new(Self))
            }
        }
    };
}

unit_action!(InspectTooltip, "overlays_tooltip::Inspect");
unit_action!(MenuCopy, "overlays_menu::Copy");
unit_action!(MenuCut, "overlays_menu::Cut");
unit_action!(MenuPaste, "overlays_menu::Paste");
unit_action!(MenuDuplicate, "overlays_menu::Duplicate");
unit_action!(MenuDelete, "overlays_menu::Delete");
unit_action!(MenuToggleWrap, "overlays_menu::ToggleWrap");
unit_action!(MenuSortName, "overlays_menu::SortName");
unit_action!(MenuSortDate, "overlays_menu::SortDate");

#[derive(Clone, Debug, PartialEq, Eq)]
struct NativePick(SharedString);

impl Action for NativePick {
    fn boxed_clone(&self) -> Box<dyn Action> {
        Box::new(self.clone())
    }

    fn partial_eq(&self, action: &dyn Action) -> bool {
        action
            .as_any()
            .downcast_ref::<Self>()
            .is_some_and(|other| other == self)
    }

    fn name(&self) -> &'static str {
        "overlays_native_menu::Pick"
    }

    fn name_for_type() -> &'static str
    where
        Self: Sized,
    {
        "overlays_native_menu::Pick"
    }

    fn build(_: crate::ui::private::serde_json::Value) -> crate::ui::Result<Box<dyn Action>>
    where
        Self: Sized,
    {
        Ok(Box::new(Self(SharedString::default())))
    }
}

struct OverlaysKeysBound;
impl Global for OverlaysKeysBound {}

struct UniqueNotice;
struct KeyedNotice;

fn ensure_keys(cx: &mut App) {
    if cx.has_global::<OverlaysKeysBound>() {
        return;
    }
    cx.set_global(OverlaysKeysBound);
    #[cfg(target_os = "macos")]
    let bindings = [
        KeyBinding::new("cmd-shift-i", InspectTooltip, Some(TOOLTIP_CONTEXT)),
        KeyBinding::new("cmd-c", MenuCopy, Some(MENU_CONTEXT)),
        KeyBinding::new("cmd-x", MenuCut, Some(MENU_CONTEXT)),
        KeyBinding::new("cmd-v", MenuPaste, Some(MENU_CONTEXT)),
        KeyBinding::new("cmd-d", MenuDuplicate, Some(MENU_CONTEXT)),
    ];
    #[cfg(not(target_os = "macos"))]
    let bindings = [
        KeyBinding::new("ctrl-shift-i", InspectTooltip, Some(TOOLTIP_CONTEXT)),
        KeyBinding::new("ctrl-c", MenuCopy, Some(MENU_CONTEXT)),
        KeyBinding::new("ctrl-x", MenuCut, Some(MENU_CONTEXT)),
        KeyBinding::new("ctrl-v", MenuPaste, Some(MENU_CONTEXT)),
        KeyBinding::new("ctrl-d", MenuDuplicate, Some(MENU_CONTEXT)),
    ];
    cx.bind_keys(bindings);
}

pub(super) struct State {
    tooltip_last: String,
    tooltip_clicks: usize,
    tooltip_check: bool,
    tooltip_switch: bool,
    tooltip_toggle: bool,
    tooltip_radio: usize,
    tooltip_removable_visible: bool,

    popover_open: bool,
    popover_input: Option<Entity<InputState>>,
    popover_saved: String,
    popover_last: String,
    popover_events: usize,

    hover_card_last: String,
    hover_card_events: usize,

    menu_focus: Option<FocusHandle>,
    menu_context_focus: Option<FocusHandle>,
    menu_word_wrap: bool,
    menu_check_right: bool,
    menu_sort: u8,
    menu_last: String,
    menu_events: usize,

    native_focus: Option<FocusHandle>,
    native_word_wrap: bool,
    native_last: String,
    native_events: usize,
    native_builder_bounds: Rc<Cell<Bounds<Pixels>>>,
    native_gpui_bounds: Rc<Cell<Bounds<Pixels>>>,

    notification_seq: usize,
    notification_pushed: usize,
    notification_last: String,

    dialog_input: Option<Entity<InputState>>,
    dialog_overlay: bool,
    dialog_overlay_closable: bool,
    dialog_close_button: bool,
    dialog_keyboard: bool,
    dialog_entrance: DialogEntrance,
    dialog_saved: String,
    dialog_last: String,
    dialog_events: usize,

    alert_dialog_keyboard: bool,
    alert_dialog_close_button: bool,
    alert_dialog_last: String,
    alert_dialog_events: usize,

    sheet_input: Option<Entity<InputState>>,
    sheet_overlay: bool,
    sheet_overlay_closable: bool,
    sheet_last: String,
    sheet_events: usize,

    alert_size: Size,
    alert_dismissed: [bool; 2],
    alert_last: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tooltip_last: String::new(),
            tooltip_clicks: 0,
            tooltip_check: true,
            tooltip_switch: true,
            tooltip_toggle: false,
            tooltip_radio: 0,
            tooltip_removable_visible: true,

            popover_open: false,
            popover_input: None,
            popover_saved: String::new(),
            popover_last: String::new(),
            popover_events: 0,

            hover_card_last: String::new(),
            hover_card_events: 0,

            menu_focus: None,
            menu_context_focus: None,
            menu_word_wrap: true,
            menu_check_right: false,
            menu_sort: 0,
            menu_last: String::new(),
            menu_events: 0,

            native_focus: None,
            native_word_wrap: true,
            native_last: String::new(),
            native_events: 0,
            native_builder_bounds: Rc::default(),
            native_gpui_bounds: Rc::default(),

            notification_seq: 0,
            notification_pushed: 0,
            notification_last: String::new(),

            dialog_input: None,
            dialog_overlay: true,
            dialog_overlay_closable: true,
            dialog_close_button: true,
            dialog_keyboard: true,
            dialog_entrance: DialogEntrance::SlideDown,
            dialog_saved: String::new(),
            dialog_last: String::new(),
            dialog_events: 0,

            alert_dialog_keyboard: true,
            alert_dialog_close_button: false,
            alert_dialog_last: String::new(),
            alert_dialog_events: 0,

            sheet_input: None,
            sheet_overlay: true,
            sheet_overlay_closable: true,
            sheet_last: String::new(),
            sheet_events: 0,

            alert_size: Size::Medium,
            alert_dismissed: [false, false],
            alert_last: String::new(),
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
    ensure_keys(cx);
    match slug {
        "tooltip" => tooltip_page(view, cx, grid),
        "popover" => popover_page(view, window, cx, grid),
        "hover-card" => hover_card_page(view, cx, grid),
        "menu" => menu_page(view, cx, grid),
        "native-menu" => native_menu_page(view, cx, grid),
        "notification" => notification_page(view, cx, grid),
        "dialog" => dialog_page(view, window, cx, grid),
        "alert-dialog" => alert_dialog_page(view, cx, grid),
        "sheet" => sheet_page(view, window, cx, grid),
        "alert" => alert_page(view, cx, grid),
        _ => (slug.to_owned(), grid.page()),
    }
}

fn wrap_row() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .w_full()
        .min_w_0()
        .py(px(6.))
}

fn target_box(id: &'static str, label: &'static str, cx: &App) -> crate::ui::Stateful<Div> {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .min_w_0()
        .min_h(px(64.))
        .px(px(12.))
        .py(px(10.))
        .border_1()
        .border_color(colors.border)
        .bg(colors.muted)
        .text_color(colors.muted_foreground)
        .child(label)
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::TopLeft => "TopLeft",
        Anchor::TopCenter => "TopCenter",
        Anchor::TopRight => "TopRight",
        Anchor::LeftCenter => "LeftCenter",
        Anchor::RightCenter => "RightCenter",
        Anchor::BottomLeft => "BottomLeft",
        Anchor::BottomCenter => "BottomCenter",
        Anchor::BottomRight => "BottomRight",
    }
}

fn entrance_name(entrance: DialogEntrance) -> &'static str {
    match entrance {
        DialogEntrance::SlideDown => "SlideDown",
        DialogEntrance::Fade => "Fade",
        DialogEntrance::FadeSlide => "FadeSlide",
        DialogEntrance::None => "None",
        _ => "Other",
    }
}

fn format_events(count: usize, last: &str, empty: &str) -> String {
    match count {
        0 if last.is_empty() => empty.to_owned(),
        0 => last.to_owned(),
        1 => format!("{last}  ·  1 event"),
        n => format!("{last}  ·  {n} events"),
    }
}

fn tooltip_page(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let entity = cx.weak_entity();
    let colors = base::Theme::global(cx).tokens.colors;
    let tip_button = |id: &'static str,
                      label: &'static str,
                      tip: &'static str,
                      placement: Option<Placement>,
                      delay: Option<Duration>| {
        let mut button = Button::new(id)
            .outline()
            .label(label)
            .accessibility_label(format!("{label} tooltip trigger"))
            .tooltip(tip)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.overlays.tooltip_last = format!("Triggered {label}");
                view.overlays.tooltip_clicks += 1;
                cx.notify();
            }));
        if let Some(at) = placement {
            button = button.tooltip_placement(at);
        }
        if let Some(wait) = delay {
            button = button.tooltip_show_delay(wait);
        }
        button
    };

    let directions = wrap_row()
        .gap(px(12.))
        .py(px(12.))
        .child(tip_button(
            "tooltip-dir-default",
            "Default",
            "Default placement",
            None,
            None,
        ))
        .child(tip_button(
            "tooltip-dir-top",
            "Top",
            "Shown above trigger",
            Some(Placement::Top),
            None,
        ))
        .child(tip_button(
            "tooltip-dir-right",
            "Right",
            "Shown on the right",
            Some(Placement::Right),
            None,
        ))
        .child(tip_button(
            "tooltip-dir-bottom",
            "Bottom",
            "Shown below trigger",
            Some(Placement::Bottom),
            None,
        ))
        .child(tip_button(
            "tooltip-dir-left",
            "Left",
            "Shown on the left",
            Some(Placement::Left),
            None,
        ));

    let icon_and_action = wrap_row()
        .child(
            Button::new("tooltip-icon-info")
                .outline()
                .icon(IconName::Info)
                .accessibility_label("Quick info")
                .tooltip("Quick info")
                .tooltip_placement(Placement::Top)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.tooltip_last = "Clicked Quick info".to_owned();
                    view.overlays.tooltip_clicks += 1;
                    cx.notify();
                })),
        )
        .child(
            Button::new("tooltip-action-hint")
                .primary()
                .label("Inspect")
                .tooltip_with_action("Run inspect action", &InspectTooltip, Some(TOOLTIP_CONTEXT))
                .tooltip_placement(Placement::Bottom)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.tooltip_last = "Ran Inspect".to_owned();
                    view.overlays.tooltip_clicks += 1;
                    cx.notify();
                })),
        );

    let delays = wrap_row()
        .child(tip_button(
            "tooltip-delay-zero",
            "Immediate",
            "Opens immediately on hover",
            Some(Placement::Top),
            Some(Duration::ZERO),
        ))
        .child(tip_button(
            "tooltip-delay-default",
            "Default",
            "Uses the default delay",
            Some(Placement::Top),
            None,
        ))
        .child(tip_button(
            "tooltip-delay-slow",
            "Slow",
            "Waits 800 ms before opening",
            Some(Placement::Top),
            Some(Duration::from_millis(800)),
        ));

    let controls = wrap_row()
        .gap(px(14.))
        .child(
            Checkbox::new("tooltip-checkbox")
                .label("Auto save")
                .checked(view.overlays.tooltip_check)
                .tooltip("Save edits automatically")
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.tooltip_check = *value;
                    view.overlays.tooltip_last =
                        format!("Auto save {}", if *value { "on" } else { "off" });
                    view.overlays.tooltip_clicks += 1;
                    cx.notify();
                })),
        )
        .child(
            Switch::new("tooltip-switch")
                .label("Hints")
                .checked(view.overlays.tooltip_switch)
                .tooltip("Show inline hints")
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.tooltip_switch = *value;
                    view.overlays.tooltip_last =
                        format!("Hints {}", if *value { "on" } else { "off" });
                    view.overlays.tooltip_clicks += 1;
                    cx.notify();
                })),
        )
        .child({
            let toggle = Toggle::new("tooltip-toggle")
                .icon(IconName::Heart)
                .checked(view.overlays.tooltip_toggle)
                .tooltip("Toggle favorite")
                .on_click(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.tooltip_toggle = *value;
                    view.overlays.tooltip_last =
                        format!("Favorite {}", if *value { "on" } else { "off" });
                    view.overlays.tooltip_clicks += 1;
                    cx.notify();
                }));
            library!(toggle.accessibility_label("Toggle favorite"), toggle)
        })
        .child(
            Clipboard::new("tooltip-clipboard")
                .value("saseon-tooltip")
                .tooltip("Copy sample value")
                .on_copied({
                    let entity = entity.clone();
                    move |value: SharedString, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.overlays.tooltip_last = format!("Copied {value}");
                            view.overlays.tooltip_clicks += 1;
                            cx.notify();
                        });
                    }
                }),
        );

    let radio_row = RadioGroup::horizontal("tooltip-radio-group")
        .selected_index(Some(view.overlays.tooltip_radio))
        .children([
            Radio::new("tooltip-radio-a")
                .label("Compact")
                .tooltip("Tight spacing"),
            Radio::new("tooltip-radio-b")
                .label("Roomy")
                .tooltip("Relaxed spacing"),
        ])
        .on_change(cx.listener(|view, selected: &usize, _, cx| {
            view.overlays.tooltip_radio = *selected;
            view.overlays.tooltip_last = if *selected == 0 {
                "Selected Compact".to_owned()
            } else {
                "Selected Roomy".to_owned()
            };
            view.overlays.tooltip_clicks += 1;
            cx.notify();
        }));

    let custom_target = div()
        .id("tooltip-custom-host")
        .px(px(10.))
        .py(px(6.))
        .border_1()
        .border_color(colors.border)
        .bg(colors.muted)
        .child("Hover for GPUI Tooltip")
        .tooltip(|window, cx| {
            Tooltip::new("Built with Tooltip::new")
                .action(&InspectTooltip, Some(TOOLTIP_CONTEXT))
                .build(window, cx)
        });

    let removable = wrap_row()
        .when(view.overlays.tooltip_removable_visible, |row| {
            row.child(
                Button::new("tooltip-remove-trigger")
                    .danger()
                    .label("Remove trigger")
                    .tooltip("Dismisses cleanly when removed")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.overlays.tooltip_removable_visible = false;
                        view.overlays.tooltip_last = "Removed trigger".to_owned();
                        view.overlays.tooltip_clicks += 1;
                        cx.notify();
                    })),
            )
        })
        .when(!view.overlays.tooltip_removable_visible, |row| {
            row.child(
                Button::new("tooltip-restore-trigger")
                    .outline()
                    .label("Restore trigger")
                    .tooltip("Show removable trigger again")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.overlays.tooltip_removable_visible = true;
                        view.overlays.tooltip_last = "Restored trigger".to_owned();
                        view.overlays.tooltip_clicks += 1;
                        cx.notify();
                    })),
            )
        });

    let page = grid
        .page()
        .key_context(TOOLTIP_CONTEXT)
        .on_action(cx.listener(|view, _: &InspectTooltip, _, cx| {
            view.overlays.tooltip_last = "Shortcut Inspect".to_owned();
            view.overlays.tooltip_clicks += 1;
            cx.notify();
        }))
        .child(grid.section(
            "Placement",
            [],
            view,
            cx,
            [
                grid.row("Directions", directions),
                grid.row("Action", icon_and_action),
            ],
        ))
        .child(grid.section("Delay", [], view, cx, [grid.row("Timing", delays)]))
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [grid.row("Inputs", controls), grid.row("Radio", radio_row)],
        ))
        .child(grid.section(
            "Lifecycle",
            [],
            view,
            cx,
            [
                grid.row("Custom", wrap_row().child(custom_target)),
                grid.row("Unmount", removable),
            ],
        ));

    let status = format_events(
        view.overlays.tooltip_clicks,
        &view.overlays.tooltip_last,
        "Hover or Tab to preview 4 directions & default",
    );
    (status, page)
}

fn popover_page(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let input = view
        .overlays
        .popover_input
        .get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx).placeholder("Quick note")))
        .clone();
    let entity = cx.weak_entity();
    let colors = base::Theme::global(cx).tokens.colors;

    let basic = Popover::new("popover-basic")
        .trigger(Button::new("popover-basic-btn").outline().label("Open"))
        .w(px(260.))
        .content({
            let entity = entity.clone();
            move |_, _, cx| {
                let entity = entity.clone();
                v_flex()
                    .gap(px(8.))
                    .child(div().font_weight(FontWeight::MEDIUM).child("Quick summary"))
                    .child(Separator::horizontal())
                    .child(
                        div()
                            .text_color(colors.muted_foreground)
                            .child("Click outside, press Escape, or dismiss below."),
                    )
                    .child(
                        h_flex().justify_end().child(
                            Button::new("popover-basic-dismiss")
                                .small()
                                .primary()
                                .label("Dismiss")
                                .on_click(cx.listener(move |_, _, _, cx| {
                                    let _ = entity.update(cx, |view, cx| {
                                        view.overlays.popover_last = "Dismissed basic".to_owned();
                                        view.overlays.popover_events += 1;
                                        cx.notify();
                                    });
                                    cx.emit(DismissEvent);
                                })),
                        ),
                    )
            }
        });

    let controlled_open = view.overlays.popover_open;
    let controlled = wrap_row()
        .child(
            Popover::new("popover-controlled")
                .open(controlled_open)
                .on_open_change(cx.listener(|view, open: &bool, _, cx| {
                    view.overlays.popover_open = *open;
                    view.overlays.popover_last = if *open {
                        "Opened note form".to_owned()
                    } else {
                        "Closed note form".to_owned()
                    };
                    view.overlays.popover_events += 1;
                    cx.notify();
                }))
                .track_focus(&input.focus_handle(cx))
                .trigger(
                    Button::new("popover-controlled-btn")
                        .outline()
                        .label("Edit Note"),
                )
                .w(px(280.))
                .content({
                    let entity = entity.clone();
                    let input = input.clone();
                    move |_, _, _| {
                        let save_entity = entity.clone();
                        let save_input = input.clone();
                        let cancel_entity = entity.clone();
                        v_flex()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Controlled form"),
                            )
                            .child(Input::new(&input))
                            .child(
                                h_flex()
                                    .justify_end()
                                    .gap(px(6.))
                                    .child(
                                        Button::new("popover-form-cancel")
                                            .small()
                                            .outline()
                                            .label("Cancel")
                                            .on_click(move |_, _, cx| {
                                                let _ = cancel_entity.update(cx, |view, cx| {
                                                    view.overlays.popover_open = false;
                                                    view.overlays.popover_last =
                                                        "Cancelled note".to_owned();
                                                    view.overlays.popover_events += 1;
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        Button::new("popover-form-save")
                                            .small()
                                            .primary()
                                            .label("Save")
                                            .on_click(move |_, _, cx| {
                                                let text = save_input.read(cx).value().to_string();
                                                let _ = save_entity.update(cx, |view, cx| {
                                                    view.overlays.popover_open = false;
                                                    view.overlays.popover_saved = text.clone();
                                                    view.overlays.popover_last = if text.is_empty()
                                                    {
                                                        "Saved empty note".to_owned()
                                                    } else {
                                                        format!("Saved \"{text}\"")
                                                    };
                                                    view.overlays.popover_events += 1;
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            )
                    }
                }),
        )
        .child(
            Button::new("popover-external-toggle")
                .ghost()
                .label(if controlled_open {
                    "Close externally"
                } else {
                    "Open externally"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.popover_open = !view.overlays.popover_open;
                    view.overlays.popover_last = if view.overlays.popover_open {
                        "Opened externally".to_owned()
                    } else {
                        "Closed externally".to_owned()
                    };
                    view.overlays.popover_events += 1;
                    cx.notify();
                })),
        );

    let right_click = Popover::new("popover-right-click")
        .mouse_button(MouseButton::Right)
        .trigger(
            Button::new("popover-right-btn")
                .outline()
                .label("Right-click me"),
        )
        .w(px(240.))
        .content({
            let entity = entity.clone();
            move |_, _, cx| {
                let entity = entity.clone();
                v_flex()
                    .gap(px(8.))
                    .child("Opened with secondary mouse button.")
                    .child(
                        Button::new("popover-right-close")
                            .small()
                            .outline()
                            .label("Close")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.popover_last = "Closed right-click".to_owned();
                                    view.overlays.popover_events += 1;
                                    cx.notify();
                                });
                                cx.emit(DismissEvent);
                            })),
                    )
            }
        });

    let anchors = wrap_row().children(
        [
            ("popover-anchor-tl", "Top Left", Anchor::TopLeft),
            ("popover-anchor-tr", "Top Right", Anchor::TopRight),
            ("popover-anchor-bl", "Bottom Left", Anchor::BottomLeft),
            ("popover-anchor-br", "Bottom Right", Anchor::BottomRight),
        ]
        .into_iter()
        .map(|(id, label, anchor)| {
            Popover::new(id)
                .anchor(anchor)
                .trigger(Button::new(format!("{id}-btn")).outline().label(label))
                .on_open_change(cx.listener(move |view, open: &bool, _, cx| {
                    if *open {
                        view.overlays.popover_last = format!("Anchor {label}");
                        view.overlays.popover_events += 1;
                        cx.notify();
                    }
                }))
                .w(px(210.))
                .child(format!("Anchored at {label}."))
        }),
    );

    let sticky = Popover::new("popover-sticky")
        .overlay_closable(false)
        .trigger(
            Button::new("popover-sticky-btn")
                .outline()
                .label("Stay Open"),
        )
        .w(px(240.))
        .content({
            let entity = entity.clone();
            move |_, _, cx| {
                let entity = entity.clone();
                v_flex()
                    .gap(px(8.))
                    .child("Outside clicks do not dismiss this popover.")
                    .child(
                        Button::new("popover-sticky-close")
                            .small()
                            .primary()
                            .label("Done")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.popover_last = "Closed sticky".to_owned();
                                    view.overlays.popover_events += 1;
                                    cx.notify();
                                });
                                cx.emit(DismissEvent);
                            })),
                    )
            }
        });

    let custom_surface = Popover::new("popover-plain")
        .appearance(false)
        .trigger(
            Button::new("popover-plain-btn")
                .outline()
                .label("Plain Surface"),
        )
        .content({
            let entity = entity.clone();
            move |_, _, cx| {
                let entity = entity.clone();
                v_flex()
                    .w(px(230.))
                    .p(px(12.))
                    .gap(px(8.))
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Custom container"),
                    )
                    .child("Built with appearance(false).")
                    .child(
                        Button::new("popover-plain-close")
                            .small()
                            .outline()
                            .label("Close")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.popover_last = "Closed plain".to_owned();
                                    view.overlays.popover_events += 1;
                                    cx.notify();
                                });
                                cx.emit(DismissEvent);
                            })),
                    )
            }
        });

    let page = grid
        .page()
        .child(grid.section(
            "Triggers",
            [],
            view,
            cx,
            [
                grid.row("Basic", wrap_row().child(basic)),
                grid.row("Controlled", controlled),
                grid.row("Mouse", wrap_row().child(right_click)),
            ],
        ))
        .child(grid.section("Placement", [], view, cx, [grid.row("Anchors", anchors)]))
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row("Outside", wrap_row().child(sticky)),
                grid.row("Surface", wrap_row().child(custom_surface)),
            ],
        ));

    let base_status = if view.overlays.popover_saved.is_empty() {
        format_events(
            view.overlays.popover_events,
            &view.overlays.popover_last,
            "Controlled closed",
        )
    } else {
        format!(
            "{}  ·  note: {}",
            format_events(
                view.overlays.popover_events,
                &view.overlays.popover_last,
                "Ready",
            ),
            view.overlays.popover_saved
        )
    };
    (base_status, page)
}

fn hover_card_page(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let colors = base::Theme::global(cx).tokens.colors;

    let basic = HoverCard::new("hover-card-basic")
        .open_delay(Duration::from_millis(150))
        .trigger(
            Button::new("hover-card-basic-trigger")
                .outline()
                .label("Hover for details")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.hover_card_last = "Clicked basic trigger".to_owned();
                    view.overlays.hover_card_events += 1;
                    cx.notify();
                })),
        )
        .on_open_change(cx.listener(|view, open: &bool, _, cx| {
            view.overlays.hover_card_last = if *open {
                "Opened basic card".to_owned()
            } else {
                "Closed basic card".to_owned()
            };
            view.overlays.hover_card_events += 1;
            cx.notify();
        }))
        .w(px(260.))
        .child(
            v_flex()
                .gap(px(4.))
                .child(div().font_weight(FontWeight::MEDIUM).child("Hover Card"))
                .child(
                    div()
                        .text_color(colors.muted_foreground)
                        .child("Preview extra context while resting the pointer on a trigger."),
                ),
        );

    let rich = HoverCard::new("hover-card-rich")
        .open_delay(Duration::from_millis(150))
        .trigger(
            Button::new("hover-card-rich-trigger")
                .ghost()
                .icon(IconName::User)
                .label("@alex")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.hover_card_last = "Selected @alex".to_owned();
                    view.overlays.hover_card_events += 1;
                    cx.notify();
                })),
        )
        .on_open_change(cx.listener(|view, open: &bool, _, cx| {
            if *open {
                view.overlays.hover_card_last = "Opened @alex card".to_owned();
                view.overlays.hover_card_events += 1;
                cx.notify();
            }
        }))
        .content(move |_, _, _| {
            h_flex()
                .w(px(260.))
                .gap(px(10.))
                .items_start()
                .child(Avatar::new().name("Alex Rivera"))
                .child(
                    v_flex()
                        .gap(px(2.))
                        .min_w_0()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Alex Rivera"))
                        .child(div().text_color(colors.muted_foreground).child("@alex"))
                        .child("Maintains UI primitives and keyboard navigation."),
                )
        });

    let timings = wrap_row()
        .child(
            HoverCard::new("hover-card-instant")
                .open_delay(Duration::ZERO)
                .close_delay(Duration::from_millis(100))
                .trigger(
                    Button::new("hover-card-instant-btn")
                        .outline()
                        .label("Instant (0 ms)")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.overlays.hover_card_last = "Clicked Instant".to_owned();
                            view.overlays.hover_card_events += 1;
                            cx.notify();
                        })),
                )
                .on_open_change(cx.listener(|view, open: &bool, _, cx| {
                    if *open {
                        view.overlays.hover_card_last = "Opened Instant".to_owned();
                        view.overlays.hover_card_events += 1;
                        cx.notify();
                    }
                }))
                .w(px(220.))
                .child("Opens immediately and closes after 100 ms."),
        )
        .child(
            HoverCard::new("hover-card-default-delay")
                .trigger(
                    Button::new("hover-card-default-btn")
                        .outline()
                        .label("Default")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.overlays.hover_card_last = "Clicked Default".to_owned();
                            view.overlays.hover_card_events += 1;
                            cx.notify();
                        })),
                )
                .on_open_change(cx.listener(|view, open: &bool, _, cx| {
                    if *open {
                        view.overlays.hover_card_last = "Opened Default".to_owned();
                        view.overlays.hover_card_events += 1;
                        cx.notify();
                    }
                }))
                .w(px(220.))
                .child("Uses the default 600 ms open / 300 ms close delay."),
        )
        .child(
            HoverCard::new("hover-card-slow")
                .open_delay(Duration::from_millis(900))
                .close_delay(Duration::from_millis(500))
                .trigger(
                    Button::new("hover-card-slow-btn")
                        .outline()
                        .label("Slow (900 ms)")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.overlays.hover_card_last = "Clicked Slow".to_owned();
                            view.overlays.hover_card_events += 1;
                            cx.notify();
                        })),
                )
                .on_open_change(cx.listener(|view, open: &bool, _, cx| {
                    if *open {
                        view.overlays.hover_card_last = "Opened Slow".to_owned();
                        view.overlays.hover_card_events += 1;
                        cx.notify();
                    }
                }))
                .w(px(220.))
                .child("Opens after 900 ms and lingers for 500 ms."),
        );

    let anchors = wrap_row().children(
        [
            ("hover-card-tl", "Top Left", Anchor::TopLeft),
            ("hover-card-tr", "Top Right", Anchor::TopRight),
            ("hover-card-bl", "Bottom Left", Anchor::BottomLeft),
            ("hover-card-br", "Bottom Right", Anchor::BottomRight),
        ]
        .into_iter()
        .map(|(id, label, anchor)| {
            HoverCard::new(id)
                .anchor(anchor)
                .open_delay(Duration::from_millis(120))
                .trigger(
                    Button::new(format!("{id}-btn"))
                        .outline()
                        .label(label)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.overlays.hover_card_last = format!("Clicked {label}");
                            view.overlays.hover_card_events += 1;
                            cx.notify();
                        })),
                )
                .on_open_change(cx.listener(move |view, open: &bool, _, cx| {
                    if *open {
                        view.overlays.hover_card_last = format!("Anchored {label}");
                        view.overlays.hover_card_events += 1;
                        cx.notify();
                    }
                }))
                .w(px(210.))
                .child(format!("Card anchored at {label}."))
        }),
    );

    let scrollable = HoverCard::new("hover-card-scroll")
        .open_delay(Duration::from_millis(150))
        .trigger(
            Button::new("hover-card-scroll-btn")
                .outline()
                .label("API Notes")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.hover_card_last = "Clicked API Notes".to_owned();
                    view.overlays.hover_card_events += 1;
                    cx.notify();
                })),
        )
        .w(px(280.))
        .child(
            div()
                .id("hover-card-scroll-body")
                .max_h(px(140.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().font_weight(FontWeight::MEDIUM).child("HoverCard API"))
                .child("1. open_delay configures hover dwell time before opening.")
                .child("2. close_delay keeps the card visible while crossing to it.")
                .child("3. anchor selects the corner relative to the trigger.")
                .child("4. appearance(false) removes the default panel frame.")
                .child("5. Always keep critical info reachable without hover."),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Default",
            [],
            view,
            cx,
            [
                grid.row("Basic", wrap_row().child(basic)),
                grid.row("Rich", wrap_row().child(rich)),
            ],
        ))
        .child(grid.section("Timing", [], view, cx, [grid.row("Delays", timings)]))
        .child(grid.section(
            "Layout",
            [],
            view,
            cx,
            [
                grid.row("Anchors", anchors),
                grid.row("Scroll", wrap_row().child(scrollable)),
            ],
        ));

    let status = format_events(
        view.overlays.hover_card_events,
        &view.overlays.hover_card_last,
        "Hover triggers to preview cards",
    );
    (status, page)
}

fn fill_edit_menu(
    menu: PopupMenu,
    focus: FocusHandle,
    entity: crate::ui::WeakEntity<Comparison>,
    word_wrap: bool,
    check_side: Side,
    sort: u8,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let custom_entity = entity.clone();
    let delete_entity = entity;
    menu.action_context(focus.clone())
        .min_w(px(210.))
        .check_side(check_side)
        .label("Clipboard")
        .menu_with_icon("Copy", IconName::Copy, Box::new(MenuCopy))
        .menu("Cut", Box::new(MenuCut))
        .menu("Paste", Box::new(MenuPaste))
        .menu_with_disabled("Duplicate", Box::new(MenuDuplicate), true)
        .separator()
        .menu_with_check("Word wrap", word_wrap, Box::new(MenuToggleWrap))
        .submenu("Sort by", window, cx, move |sub, _, _| {
            sub.action_context(focus.clone())
                .check_side(check_side)
                .menu_with_check("Name", sort == 0, Box::new(MenuSortName))
                .menu_with_check("Date", sort == 1, Box::new(MenuSortDate))
        })
        .separator()
        .item(
            PopupMenuItem::element(|_, cx| {
                let colors = base::Theme::global(cx).tokens.colors;
                v_flex().child("Custom row").child(
                    div()
                        .text_size(px(11.))
                        .text_color(colors.muted_foreground)
                        .child("Rendered via element"),
                )
            })
            .accessibility_label("Custom row")
            .on_click(move |_, _, cx| {
                let _ = custom_entity.update(cx, |view, cx| {
                    view.overlays.menu_last = "Custom row".to_owned();
                    view.overlays.menu_events += 1;
                    cx.notify();
                });
            }),
        )
        .separator()
        .item(
            PopupMenuItem::new("Delete")
                .icon(IconName::Delete)
                .danger()
                .on_click(move |_, _, cx| {
                    let _ = delete_entity.update(cx, |view, cx| {
                        view.overlays.menu_last = "Delete".to_owned();
                        view.overlays.menu_events += 1;
                        cx.notify();
                    });
                }),
        )
}

fn menu_page(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let focus = view
        .overlays
        .menu_focus
        .get_or_insert_with(|| cx.focus_handle())
        .clone();
    let context_focus = view
        .overlays
        .menu_context_focus
        .get_or_insert_with(|| cx.focus_handle())
        .clone();
    let entity = cx.weak_entity();
    let word_wrap = view.overlays.menu_word_wrap;
    let check_side = if view.overlays.menu_check_right {
        Side::Right
    } else {
        Side::Left
    };
    let sort = view.overlays.menu_sort;

    let edit_dropdown = Button::new("menu-edit-dropdown")
        .outline()
        .label("Edit")
        .dropdown_caret(true)
        .dropdown_menu({
            let focus = focus.clone();
            let entity = entity.clone();
            move |menu, window, cx| {
                fill_edit_menu(
                    menu,
                    focus.clone(),
                    entity.clone(),
                    word_wrap,
                    check_side,
                    sort,
                    window,
                    cx,
                )
            }
        });

    let check_controls = wrap_row()
        .child(
            Button::new("menu-toggle-check-side")
                .outline()
                .label(if view.overlays.menu_check_right {
                    "Check side: Right"
                } else {
                    "Check side: Left"
                })
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.menu_check_right = !view.overlays.menu_check_right;
                    view.overlays.menu_last = if view.overlays.menu_check_right {
                        "Check side Right".to_owned()
                    } else {
                        "Check side Left".to_owned()
                    };
                    view.overlays.menu_events += 1;
                    cx.notify();
                })),
        )
        .child(
            Button::new("menu-options-dropdown")
                .outline()
                .label("Options")
                .dropdown_caret(true)
                .dropdown_menu_with_anchor(Anchor::TopRight, {
                    let focus = focus.clone();
                    move |menu, _, _| {
                        menu.action_context(focus.clone())
                            .min_w(px(190.))
                            .check_side(check_side)
                            .menu_with_check("Word wrap", word_wrap, Box::new(MenuToggleWrap))
                            .separator()
                            .menu_with_check("Sort by Name", sort == 0, Box::new(MenuSortName))
                            .menu_with_check("Sort by Date", sort == 1, Box::new(MenuSortDate))
                    }
                }),
        );

    let scrollable_dropdown = Button::new("menu-scrollable-dropdown")
        .outline()
        .label("Long List")
        .dropdown_caret(true)
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                menu = menu.min_w(px(190.)).scrollable(true).max_h(px(200.));
                for index in 1..=16 {
                    let entity = entity.clone();
                    menu = menu.item(PopupMenuItem::new(format!("Preset {index:02}")).on_click(
                        move |_, _, cx| {
                            let _ = entity.update(cx, |view, cx| {
                                view.overlays.menu_last = format!("Preset {index:02}");
                                view.overlays.menu_events += 1;
                                cx.notify();
                            });
                        },
                    ));
                }
                menu
            }
        });

    let context_area = target_box("menu-context-area", "Right-click or press Shift+F10", cx)
        .track_focus(&context_focus)
        .on_mouse_down(MouseButton::Left, {
            let context_focus = context_focus.clone();
            move |_, window, cx| context_focus.focus(window, cx)
        })
        .context_menu({
            let focus = focus.clone();
            let entity = entity.clone();
            move |menu, window, cx| {
                fill_edit_menu(
                    menu,
                    focus.clone(),
                    entity.clone(),
                    word_wrap,
                    check_side,
                    sort,
                    window,
                    cx,
                )
            }
        });

    let page = grid
        .page()
        .track_focus(&focus)
        .key_context(MENU_CONTEXT)
        .on_action(cx.listener(|view, _: &MenuCopy, _, cx| {
            view.overlays.menu_last = "Copy".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuCut, _, cx| {
            view.overlays.menu_last = "Cut".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuPaste, _, cx| {
            view.overlays.menu_last = "Paste".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuDuplicate, _, cx| {
            view.overlays.menu_last = "Duplicate".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuDelete, _, cx| {
            view.overlays.menu_last = "Delete".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuToggleWrap, _, cx| {
            view.overlays.menu_word_wrap = !view.overlays.menu_word_wrap;
            view.overlays.menu_last = if view.overlays.menu_word_wrap {
                "Word wrap on".to_owned()
            } else {
                "Word wrap off".to_owned()
            };
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuSortName, _, cx| {
            view.overlays.menu_sort = 0;
            view.overlays.menu_last = "Sort: Name".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .on_action(cx.listener(|view, _: &MenuSortDate, _, cx| {
            view.overlays.menu_sort = 1;
            view.overlays.menu_last = "Sort: Date".to_owned();
            view.overlays.menu_events += 1;
            cx.notify();
        }))
        .child(grid.section(
            "Dropdown",
            [],
            view,
            cx,
            [
                grid.row("Commands", wrap_row().child(edit_dropdown)),
                grid.row("Checks", check_controls),
                grid.row("Scroll", wrap_row().child(scrollable_dropdown)),
            ],
        ))
        .child(grid.section(
            "Context",
            [],
            view,
            cx,
            [grid.row("Region", div().w_full().py(px(6.)).child(context_area))],
        ));

    let status = format_events(
        view.overlays.menu_events,
        &view.overlays.menu_last,
        if word_wrap {
            "Word wrap on  ·  Sort: Name"
        } else {
            "Word wrap off"
        },
    );
    (status, page)
}

fn pick_action(label: &'static str) -> Box<dyn Action> {
    Box::new(NativePick(SharedString::new_static(label)))
}

fn build_native_menu(word_wrap: bool) -> NativeMenu {
    NativeMenu::new()
        .menu("Cut", pick_action("Cut"))
        .menu_with_icon("Copy", IconName::Copy, pick_action("Copy"))
        .menu("Paste", pick_action("Paste"))
        .separator()
        .menu_with_icon("Inbox", IconName::Inbox, pick_action("Inbox"))
        .menu_with_disabled("Disabled item", true, pick_action("Disabled"))
        .menu_with_check("Word wrap", word_wrap, pick_action("Word wrap"))
        .separator()
        .submenu(
            "Open Recent",
            NativeMenu::new()
                .menu("Project A", pick_action("Project A"))
                .menu("Project B", pick_action("Project B"))
                .separator()
                .submenu(
                    "Archive",
                    NativeMenu::new().menu("Project C", pick_action("Project C")),
                ),
        )
}

fn build_gpui_native_menu() -> NativeMenu {
    NativeMenu::from(Menu::new("Edit").items([
        MenuItem::action("Copy", NativePick("GPUI Copy".into())),
        MenuItem::action("Paste", NativePick("GPUI Paste".into())),
        MenuItem::separator(),
        MenuItem::submenu(Menu::new("Share").items([
            MenuItem::action("Copy Link", NativePick("Share Link".into())),
            MenuItem::action("Send Mail", NativePick("Share Mail".into())),
        ])),
    ]))
}

fn native_menu_page(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let focus = view
        .overlays
        .native_focus
        .get_or_insert_with(|| cx.focus_handle())
        .clone();
    let builder_bounds = view.overlays.native_builder_bounds.clone();
    let gpui_bounds = view.overlays.native_gpui_bounds.clone();

    let builder_button = div()
        .on_prepaint({
            let bounds_ref = builder_bounds.clone();
            move |bounds, _, _| bounds_ref.set(bounds)
        })
        .child(
            Button::new("native-menu-open-builder")
                .outline()
                .label("Open Native Menu")
                .dropdown_caret(true)
                .on_click(cx.listener({
                    let focus = focus.clone();
                    let bounds_ref = builder_bounds;
                    move |view, _: &ClickEvent, window, cx| {
                        focus.focus(window, cx);
                        let bounds = bounds_ref.get();
                        let pos = Point {
                            x: bounds.origin.x,
                            y: bounds.origin.y + bounds.size.height + px(4.),
                        };
                        build_native_menu(view.overlays.native_word_wrap).show(pos, window, cx);
                    }
                })),
        );

    let right_target = target_box(
        "native-menu-right-target",
        "Right-click to open OS menu",
        cx,
    )
    .on_mouse_down(
        MouseButton::Right,
        cx.listener({
            let focus = focus.clone();
            move |view, event: &MouseDownEvent, window, cx| {
                focus.focus(window, cx);
                let pos = point(event.position.x + px(4.), event.position.y);
                build_native_menu(view.overlays.native_word_wrap).show(pos, window, cx);
            }
        }),
    );

    let gpui_button = div()
        .on_prepaint({
            let bounds_ref = gpui_bounds.clone();
            move |bounds, _, _| bounds_ref.set(bounds)
        })
        .child(
            Button::new("native-menu-open-gpui")
                .outline()
                .label("Open GPUI Menu")
                .dropdown_caret(true)
                .on_click(cx.listener({
                    let focus = focus.clone();
                    let bounds_ref = gpui_bounds;
                    move |_, _: &ClickEvent, window, cx| {
                        focus.focus(window, cx);
                        let bounds = bounds_ref.get();
                        let pos = Point {
                            x: bounds.origin.x,
                            y: bounds.origin.y + bounds.size.height + px(4.),
                        };
                        build_gpui_native_menu().show(pos, window, cx);
                    }
                })),
        );

    let gpui_right_target = target_box(
        "native-menu-gpui-target",
        "Right-click for GPUI Menu::items",
        cx,
    )
    .on_mouse_down(
        MouseButton::Right,
        cx.listener({
            let focus = focus.clone();
            move |_, event: &MouseDownEvent, window, cx| {
                focus.focus(window, cx);
                let pos = point(event.position.x + px(4.), event.position.y);
                build_gpui_native_menu().show(pos, window, cx);
            }
        }),
    );

    let page = grid
        .page()
        .track_focus(&focus)
        .key_context(NATIVE_MENU_CONTEXT)
        .on_action(cx.listener(|view, pick: &NativePick, _, cx| {
            if pick.0.as_ref() == "Word wrap" {
                view.overlays.native_word_wrap = !view.overlays.native_word_wrap;
                view.overlays.native_last = if view.overlays.native_word_wrap {
                    "Word wrap on".to_owned()
                } else {
                    "Word wrap off".to_owned()
                };
            } else {
                view.overlays.native_last = pick.0.to_string();
            }
            view.overlays.native_events += 1;
            cx.notify();
        }))
        .child(grid.section(
            "Builder",
            [],
            view,
            cx,
            [
                grid.row("Button", wrap_row().child(builder_button)),
                grid.row("Context", div().w_full().py(px(6.)).child(right_target)),
            ],
        ))
        .child(grid.section(
            "GPUI Menu",
            [],
            view,
            cx,
            // Row names are ids within the page, so they differ from Builder's.
            [
                grid.row("Menu button", wrap_row().child(gpui_button)),
                grid.row(
                    "Menu context",
                    div().w_full().py(px(6.)).child(gpui_right_target),
                ),
            ],
        ));

    let status = format_events(
        view.overlays.native_events,
        &view.overlays.native_last,
        "Click or right-click to open OS menu",
    );
    (status, page)
}

fn notification_page(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let entity = cx.weak_entity();
    let current_placement = cx.theme().notification.placement;
    let current_max = cx.theme().notification.max_items;

    let anchors = [
        Anchor::TopLeft,
        Anchor::TopCenter,
        Anchor::TopRight,
        Anchor::BottomLeft,
        Anchor::BottomCenter,
        Anchor::BottomRight,
    ];

    let placement_btn = Button::new("notification-placement")
        .outline()
        .label(format!("Placement: {}", anchor_name(current_placement)))
        .dropdown_caret(true)
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                for anchor in anchors {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(anchor_name(anchor))
                            .checked(current_placement == anchor)
                            .on_click(move |_, _, cx| {
                                Theme::update(cx, |theme| {
                                    theme.notification.placement = anchor;
                                });
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.notification_last =
                                        format!("Placement {}", anchor_name(anchor));
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    let max_btn = Button::new("notification-max-items")
        .outline()
        .label(format!("Max: {current_max}"))
        .dropdown_caret(true)
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                for limit in [1usize, 2, 3, 5, 10] {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(format!("{limit} items"))
                            .checked(current_max == limit)
                            .on_click(move |_, _, cx| {
                                Theme::update(cx, |theme| {
                                    theme.notification.max_items = limit;
                                });
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.notification_last = format!("Max {limit}");
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    let clear_btn = Button::new("notification-clear")
        .ghost()
        .label("Clear all")
        .on_click(cx.listener(|view, _, window, cx| {
            window.clear_notifications(cx);
            view.overlays.notification_last = "Cleared stack".to_owned();
            cx.notify();
        }));

    let simple_types = wrap_row()
        .child(
            Button::new("notification-plain")
                .outline()
                .label("Plain")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed Plain".to_owned();
                    window.push_notification("Draft saved.", cx);
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-info")
                .info()
                .label("Info")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed Info".to_owned();
                    window.push_notification(
                        (NotificationType::Info, "Background sync started."),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-success")
                .success()
                .label("Success")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed Success".to_owned();
                    window.push_notification((NotificationType::Success, "Changes published."), cx);
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-warning")
                .warning()
                .label("Warning")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed Warning".to_owned();
                    window
                        .push_notification((NotificationType::Warning, "Connection is slow."), cx);
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-error")
                .danger()
                .label("Error")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed Error".to_owned();
                    window.push_notification(
                        (NotificationType::Error, "Could not reach server."),
                        cx,
                    );
                    cx.notify();
                })),
        );

    let titled_types = wrap_row()
        .child(
            Button::new("notification-titled-info")
                .outline()
                .label("Info")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Titled Info".to_owned();
                    window.push_notification(
                        Notification::info("Indexing finished in 1.2 seconds.")
                            .title("Workspace ready"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-titled-success")
                .outline()
                .label("Success")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Titled Success".to_owned();
                    window.push_notification(
                        Notification::success("Release artifact uploaded and verified.")
                            .title("Build uploaded"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-titled-warning")
                .outline()
                .label("Warning")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Titled Warning".to_owned();
                    window.push_notification(
                        Notification::warning("Two keys expire within a week.")
                            .title("Rotate credentials"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-titled-error")
                .outline()
                .label("Error")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Titled Error".to_owned();
                    window.push_notification(
                        Notification::error("Upload stopped before completion.")
                            .title("Sync failed"),
                        cx,
                    );
                    cx.notify();
                })),
        );

    let dedupe = wrap_row()
        .child(
            Button::new("notification-unique")
                .outline()
                .label("Unique")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_seq += 1;
                    view.overlays.notification_pushed += 1;
                    let seq = view.overlays.notification_seq;
                    view.overlays.notification_last = format!("Replaced unique #{seq}");
                    window.push_notification(
                        Notification::info(format!("Replaced in place (revision #{seq})."))
                            .id::<UniqueNotice>()
                            .title("Unique slot"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-key-a")
                .outline()
                .label("Key A")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_seq += 1;
                    view.overlays.notification_pushed += 1;
                    let seq = view.overlays.notification_seq;
                    view.overlays.notification_last = format!("Key A #{seq}");
                    window.push_notification(
                        Notification::info(format!("Channel A update #{seq}."))
                            .id1::<KeyedNotice>("a")
                            .title("Channel A"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-key-b")
                .outline()
                .label("Key B")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_seq += 1;
                    view.overlays.notification_pushed += 1;
                    let seq = view.overlays.notification_seq;
                    view.overlays.notification_last = format!("Key B #{seq}");
                    window.push_notification(
                        Notification::success(format!("Channel B update #{seq}."))
                            .id1::<KeyedNotice>("b")
                            .title("Channel B"),
                        cx,
                    );
                    cx.notify();
                })),
        )
        .child(
            Button::new("notification-remove-a")
                .ghost()
                .label("Remove A")
                .on_click(cx.listener(|view, _, window, cx| {
                    window.remove_notification1::<KeyedNotice>("a", cx);
                    view.overlays.notification_last = "Removed Key A".to_owned();
                    cx.notify();
                })),
        );

    let interactive = wrap_row()
        .child(
            Button::new("notification-persistent")
                .outline()
                .label("Persistent")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |view, _, window, cx| {
                        view.overlays.notification_pushed += 1;
                        view.overlays.notification_last = "Pushed persistent".to_owned();
                        let entity = entity.clone();
                        window.push_notification(
                            Notification::warning("Stays open until dismissed.")
                                .title("Manual dismiss")
                                .autohide(false)
                                .on_close(move |_, cx| {
                                    let _ = entity.update(cx, |view, cx| {
                                        view.overlays.notification_last =
                                            "Closed persistent".to_owned();
                                        cx.notify();
                                    });
                                }),
                            cx,
                        );
                        cx.notify();
                    }
                })),
        )
        .child(
            Button::new("notification-action")
                .outline()
                .label("With Action")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |view, _, window, cx| {
                        view.overlays.notification_pushed += 1;
                        view.overlays.notification_last = "Pushed action toast".to_owned();
                        let entity = entity.clone();
                        window.push_notification(
                            Notification::error("Request timed out.")
                                .title("Retry available")
                                .action(move |_, _, cx| {
                                    let entity = entity.clone();
                                    Button::new("notification-retry-action")
                                        .primary()
                                        .small()
                                        .label("Retry")
                                        .on_click(cx.listener(move |note, _, window, cx| {
                                            let _ = entity.update(cx, |view, cx| {
                                                view.overlays.notification_last =
                                                    "Retried from toast".to_owned();
                                                cx.notify();
                                            });
                                            note.dismiss(window, cx);
                                        }))
                                }),
                            cx,
                        );
                        cx.notify();
                    }
                })),
        )
        .child(
            Button::new("notification-custom")
                .outline()
                .label("Custom Body")
                .on_click(cx.listener(|view, _, window, cx| {
                    view.overlays.notification_pushed += 1;
                    view.overlays.notification_last = "Pushed custom".to_owned();
                    window.push_notification(
                        Notification::new()
                            .icon(IconName::Bell)
                            .title("Release summary")
                            .content(|_, _, _| {
                                markdown("- Faster startup\n- Cleaner focus ring")
                                    .into_any_element()
                            }),
                        cx,
                    );
                    cx.notify();
                })),
        );

    let page = grid
        .page()
        .child(
            grid.section(
                "Settings",
                [],
                view,
                cx,
                [grid.row(
                    "Stack",
                    wrap_row()
                        .child(placement_btn)
                        .child(max_btn)
                        .child(clear_btn),
                )],
            ),
        )
        .child(grid.section(
            "Types",
            [],
            view,
            cx,
            [
                grid.row("Simple", simple_types),
                grid.row("Titled", titled_types),
            ],
        ))
        .child(grid.section(
            "Behaviour",
            [],
            view,
            cx,
            [
                grid.row("Identity", dedupe),
                grid.row("Interactive", interactive),
            ],
        ));

    let status =
        if view.overlays.notification_pushed == 0 && view.overlays.notification_last.is_empty() {
            format!("{}  ·  max {current_max}", anchor_name(current_placement))
        } else {
            format!(
                "{}  ·  {} pushed",
                view.overlays.notification_last, view.overlays.notification_pushed
            )
        };
    (status, page)
}

fn dialog_page(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let input = view
        .overlays
        .dialog_input
        .get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx).placeholder("Display name")))
        .clone();
    let entity = cx.weak_entity();
    let overlay = view.overlays.dialog_overlay;
    let overlay_closable = view.overlays.dialog_overlay_closable;
    let close_button = view.overlays.dialog_close_button;
    let keyboard = view.overlays.dialog_keyboard;
    let entrance = view.overlays.dialog_entrance;

    let flags = wrap_row()
        .gap(px(14.))
        .child(
            Checkbox::new("dialog-opt-overlay")
                .label("Overlay")
                .checked(overlay)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.dialog_overlay = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("dialog-opt-closable")
                .label("Backdrop closes")
                .checked(overlay_closable)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.dialog_overlay_closable = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("dialog-opt-close-btn")
                .label("Close button")
                .checked(close_button)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.dialog_close_button = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("dialog-opt-keyboard")
                .label("Escape key")
                .checked(keyboard)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.dialog_keyboard = *value;
                    cx.notify();
                })),
        );

    let entrance_btn = Button::new("dialog-entrance")
        .outline()
        .label(format!("Entrance: {}", entrance_name(entrance)))
        .dropdown_caret(true)
        .dropdown_menu({
            let entity = entity.clone();
            move |mut menu, _, _| {
                for choice in [
                    DialogEntrance::SlideDown,
                    DialogEntrance::Fade,
                    DialogEntrance::FadeSlide,
                    DialogEntrance::None,
                ] {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(entrance_name(choice))
                            .checked(entrance == choice)
                            .on_click(move |_, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.overlays.dialog_entrance = choice;
                                    view.overlays.dialog_last =
                                        format!("Entrance {}", entrance_name(choice));
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    let declarative =
        Dialog::new(cx)
            .trigger(
                Button::new("dialog-declarative-trigger")
                    .primary()
                    .label("Edit Profile"),
            )
            .width(px(380.))
            .overlay(overlay)
            .overlay_closable(overlay_closable)
            .close_button(close_button)
            .keyboard(keyboard)
            .entrance(entrance)
            .on_ok({
                let entity = entity.clone();
                let input = input.clone();
                move |_, _, cx| {
                    let value = input.read(cx).value().to_string();
                    let _ = entity.update(cx, |view, cx| {
                        view.overlays.dialog_saved = value.clone();
                        view.overlays.dialog_last = if value.is_empty() {
                            "Confirmed empty".to_owned()
                        } else {
                            format!("Saved \"{value}\"")
                        };
                        view.overlays.dialog_events += 1;
                        cx.notify();
                    });
                    true
                }
            })
            .on_cancel({
                let entity = entity.clone();
                move |_, _, cx| {
                    let _ = entity.update(cx, |view, cx| {
                        view.overlays.dialog_last = "Cancelled profile".to_owned();
                        view.overlays.dialog_events += 1;
                        cx.notify();
                    });
                    true
                }
            })
            .content({
                let input = input.clone();
                move |content, _, _| {
                    content
                        .child(
                            DialogHeader::new()
                                .child(DialogTitle::new().child("Edit Profile"))
                                .child(
                                    DialogDescription::new().child(
                                        "Update your display name, then press Return or Save.",
                                    ),
                                ),
                        )
                        .child(Input::new(&input))
                        .child(
                            DialogFooter::new()
                                .child(DialogClose::new().child(
                                    Button::new("dialog-decl-cancel").outline().label("Cancel"),
                                ))
                                .child(DialogAction::new().child(
                                    Button::new("dialog-decl-save").primary().label("Save"),
                                )),
                        )
                }
            });

    let imperative = wrap_row()
        .child(
            Button::new("dialog-open-basic")
                .outline()
                .label("Basic")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            let ok_entity = entity.clone();
                            dialog
                                .title("Workspace Status")
                                .width(px(360.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .close_button(close_button)
                                .keyboard(keyboard)
                                .entrance(entrance)
                                .child("All services are operating normally.")
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            Button::new("dialog-basic-close")
                                                .outline()
                                                .label("Close")
                                                .on_click(move |_, window, cx| {
                                                    let _ = ok_entity.update(cx, |view, cx| {
                                                        view.overlays.dialog_last =
                                                            "Closed Basic".to_owned();
                                                        view.overlays.dialog_events += 1;
                                                        cx.notify();
                                                    });
                                                    window.close_dialog(cx);
                                                }),
                                        ),
                                )
                        });
                    }
                })),
        )
        .child(
            Button::new("dialog-open-centered")
                .outline()
                .label("Centered")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            let close_entity = entity.clone();
                            dialog
                                .centered()
                                .title("Centered Dialog")
                                .width(px(340.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .close_button(close_button)
                                .keyboard(keyboard)
                                .entrance(entrance)
                                .child("Stands vertically centered inside the window.")
                                .footer(
                                    DialogFooter::new().child(
                                        Button::new("dialog-centered-ok")
                                            .primary()
                                            .label("Got it")
                                            .on_click(move |_, window, cx| {
                                                let _ = close_entity.update(cx, |view, cx| {
                                                    view.overlays.dialog_last =
                                                        "Closed Centered".to_owned();
                                                    view.overlays.dialog_events += 1;
                                                    cx.notify();
                                                });
                                                window.close_dialog(cx);
                                            }),
                                    ),
                                )
                        });
                    }
                })),
        )
        .child(
            Button::new("dialog-open-nested")
                .outline()
                .label("Nested")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            let inner_entity = entity.clone();
                            dialog
                                .title("First Dialog")
                                .width(px(360.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .close_button(close_button)
                                .keyboard(keyboard)
                                .entrance(entrance)
                                .child("Open another dialog above this layer.")
                                .footer(
                                    DialogFooter::new()
                                        .child(
                                            Button::new("dialog-nested-second")
                                                .outline()
                                                .label("Open Second")
                                                .on_click(move |_, window, cx| {
                                                    let all_entity = inner_entity.clone();
                                                    window.open_dialog(cx, move |second, _, _| {
                                                        let all_entity = all_entity.clone();
                                                        second
                                                            .title("Second Dialog")
                                                            .width(px(320.))
                                                            .overlay_closable(overlay_closable)
                                                            .child("Stacked above the first dialog.")
                                                            .footer(
                                                                DialogFooter::new()
                                                                    .child(
                                                                        Button::new(
                                                                            "dialog-nested-close-one",
                                                                        )
                                                                        .outline()
                                                                        .label("Close Top")
                                                                        .on_click(
                                                                            |_, window, cx| {
                                                                                window.close_dialog(
                                                                                    cx,
                                                                                );
                                                                            },
                                                                        ),
                                                                    )
                                                                    .child(
                                                                        Button::new(
                                                                            "dialog-nested-close-all",
                                                                        )
                                                                        .primary()
                                                                        .label("Close All")
                                                                        .on_click(
                                                                            move |_, window, cx| {
                                                                                let _ = all_entity
                                                                                    .update(
                                                                                        cx,
                                                                                        |view, cx| {
                                                                                            view.overlays.dialog_last = "Closed all dialogs".to_owned();
                                                                                            view.overlays.dialog_events += 1;
                                                                                            cx.notify();
                                                                                        },
                                                                                    );
                                                                                window
                                                                                    .close_all_dialogs(
                                                                                        cx,
                                                                                    );
                                                                            },
                                                                        ),
                                                                    ),
                                                            )
                                                    });
                                                }),
                                        )
                                        .child(
                                            Button::new("dialog-nested-done")
                                                .primary()
                                                .label("Done")
                                                .on_click(|_, window, cx| window.close_dialog(cx)),
                                        ),
                                )
                        });
                    }
                })),
        )
        .child(
            Button::new("dialog-open-scroll")
                .outline()
                .label("Scrollable")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_dialog(cx, move |dialog, _, _| {
                            let close_entity = entity.clone();
                            dialog
                                .title("Release Notes")
                                .width(px(400.))
                                .max_h(px(360.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .close_button(close_button)
                                .keyboard(keyboard)
                                .entrance(entrance)
                                .child(
                                    v_flex().gap(px(10.)).children((1..=10).map(|step| {
                                        div().child(format!(
                                            "Section {step}: Keep keyboard focus trapped inside the active dialog while allowing the body to scroll."
                                        ))
                                    })),
                                )
                                .footer(
                                    DialogFooter::new().child(
                                        Button::new("dialog-scroll-close")
                                            .primary()
                                            .label("Close")
                                            .on_click(move |_, window, cx| {
                                                let _ = close_entity.update(cx, |view, cx| {
                                                    view.overlays.dialog_last =
                                                        "Closed Scrollable".to_owned();
                                                    view.overlays.dialog_events += 1;
                                                    cx.notify();
                                                });
                                                window.close_dialog(cx);
                                            }),
                                    ),
                                )
                        });
                    }
                })),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row("Flags", flags),
                grid.row("Motion", wrap_row().child(entrance_btn)),
            ],
        ))
        .child(grid.section(
            "Open",
            [],
            view,
            cx,
            [
                grid.row("Declarative", wrap_row().child(declarative)),
                grid.row("Imperative", imperative),
            ],
        ));

    let status = if view.overlays.dialog_saved.is_empty() {
        format_events(
            view.overlays.dialog_events,
            &view.overlays.dialog_last,
            "Configure options and open a dialog",
        )
    } else {
        format!(
            "{}  ·  saved: {}",
            format_events(
                view.overlays.dialog_events,
                &view.overlays.dialog_last,
                "Ready",
            ),
            view.overlays.dialog_saved
        )
    };
    (status, page)
}

fn alert_dialog_page(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let entity = cx.weak_entity();
    let keyboard = view.overlays.alert_dialog_keyboard;
    let close_button = view.overlays.alert_dialog_close_button;

    let options = wrap_row()
        .gap(px(14.))
        .child(
            Checkbox::new("alert-dialog-opt-keyboard")
                .label("Escape cancels")
                .checked(keyboard)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.alert_dialog_keyboard = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("alert-dialog-opt-close")
                .label("Close button")
                .checked(close_button)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.alert_dialog_close_button = *value;
                    cx.notify();
                })),
        );

    let declarative = wrap_row()
        .child(
            AlertDialog::new(cx)
                .width(px(360.))
                .keyboard(keyboard)
                .close_button(close_button)
                .trigger(
                    Button::new("alert-dialog-discard-trigger")
                        .outline()
                        .label("Discard Draft"),
                )
                .on_ok({
                    let entity = entity.clone();
                    move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.overlays.alert_dialog_last = "Discarded draft".to_owned();
                            view.overlays.alert_dialog_events += 1;
                            cx.notify();
                        });
                        true
                    }
                })
                .on_cancel({
                    let entity = entity.clone();
                    move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.overlays.alert_dialog_last = "Kept draft".to_owned();
                            view.overlays.alert_dialog_events += 1;
                            cx.notify();
                        });
                        true
                    }
                })
                .content(|content, _, _| {
                    content
                        .child(
                            DialogHeader::new()
                                .child(DialogTitle::new().child("Discard unsaved changes?"))
                                .child(
                                    DialogDescription::new()
                                        .child("Edits since the last save will be lost."),
                                ),
                        )
                        .child(
                            DialogFooter::new()
                                .child(
                                    DialogClose::new().child(
                                        Button::new("alert-dialog-discard-cancel")
                                            .outline()
                                            .label("Cancel"),
                                    ),
                                )
                                .child(
                                    DialogAction::new().child(
                                        Button::new("alert-dialog-discard-ok")
                                            .danger()
                                            .label("Discard"),
                                    ),
                                ),
                        )
                }),
        )
        .child(
            AlertDialog::new(cx)
                .width(px(340.))
                .keyboard(keyboard)
                .close_button(close_button)
                .trigger(
                    Button::new("alert-dialog-perm-trigger")
                        .outline()
                        .label("Permission Prompt"),
                )
                .on_ok({
                    let entity = entity.clone();
                    move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.overlays.alert_dialog_last = "Allowed access".to_owned();
                            view.overlays.alert_dialog_events += 1;
                            cx.notify();
                        });
                        true
                    }
                })
                .on_cancel({
                    let entity = entity.clone();
                    move |_, _, cx| {
                        let _ = entity.update(cx, |view, cx| {
                            view.overlays.alert_dialog_last = "Denied access".to_owned();
                            view.overlays.alert_dialog_events += 1;
                            cx.notify();
                        });
                        true
                    }
                })
                .content(|content, _, _| {
                    content
                        .child(
                            DialogHeader::new()
                                .items_center()
                                .child(Icon::new(IconName::TriangleAlert).size(px(28.)))
                                .child(DialogTitle::new().child("Allow local access?"))
                                .child(
                                    DialogDescription::new()
                                        .child("Grant permission to inspect workspace files."),
                                ),
                        )
                        .child(
                            DialogFooter::new()
                                .child(
                                    DialogClose::new().child(
                                        Button::new("alert-dialog-perm-deny")
                                            .outline()
                                            .label("Deny"),
                                    ),
                                )
                                .child(
                                    DialogAction::new().child(
                                        Button::new("alert-dialog-perm-allow")
                                            .primary()
                                            .label("Allow"),
                                    ),
                                ),
                        )
                }),
        );

    let imperative = wrap_row()
        .child(
            Button::new("alert-dialog-notice")
                .outline()
                .label("Notice")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_alert_dialog(cx, move |alert, _, _| {
                            let entity = entity.clone();
                            alert
                                .title("Session expired")
                                .description("Sign in again to resume syncing.")
                                .ok_text("Got it")
                                .keyboard(keyboard)
                                .close_button(close_button)
                                .on_ok(move |_, _, cx| {
                                    let _ = entity.update(cx, |view, cx| {
                                        view.overlays.alert_dialog_last =
                                            "Acknowledged notice".to_owned();
                                        view.overlays.alert_dialog_events += 1;
                                        cx.notify();
                                    });
                                    true
                                })
                        });
                    }
                })),
        )
        .child(
            Button::new("alert-dialog-confirm")
                .outline()
                .label("Confirm")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_alert_dialog(cx, move |alert, _, _| {
                            let ok_entity = entity.clone();
                            let cancel_entity = entity.clone();
                            alert
                                .icon(Icon::new(IconName::Info))
                                .title("Archive workspace")
                                .description("Archived workspaces remain searchable as read-only.")
                                .confirm()
                                .ok_text("Archive")
                                .cancel_text("Keep active")
                                .keyboard(keyboard)
                                .close_button(close_button)
                                .on_ok(move |_, _, cx| {
                                    let _ = ok_entity.update(cx, |view, cx| {
                                        view.overlays.alert_dialog_last =
                                            "Archived workspace".to_owned();
                                        view.overlays.alert_dialog_events += 1;
                                        cx.notify();
                                    });
                                    true
                                })
                                .on_cancel(move |_, _, cx| {
                                    let _ = cancel_entity.update(cx, |view, cx| {
                                        view.overlays.alert_dialog_last = "Kept active".to_owned();
                                        view.overlays.alert_dialog_events += 1;
                                        cx.notify();
                                    });
                                    true
                                })
                        });
                    }
                })),
        )
        .child(
            Button::new("alert-dialog-danger")
                .danger()
                .label("Delete Item")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_alert_dialog(cx, move |alert, _, _| {
                            let ok_entity = entity.clone();
                            let cancel_entity = entity.clone();
                            alert
                                .icon(Icon::new(IconName::TriangleAlert))
                                .title("Delete file")
                                .description("This action cannot be undone.")
                                .confirm()
                                .ok_text("Delete")
                                .ok_variant(ButtonVariant::Danger)
                                .keyboard(keyboard)
                                .close_button(close_button)
                                .on_ok(move |_, _, cx| {
                                    let _ = ok_entity.update(cx, |view, cx| {
                                        view.overlays.alert_dialog_last = "Deleted file".to_owned();
                                        view.overlays.alert_dialog_events += 1;
                                        cx.notify();
                                    });
                                    true
                                })
                                .on_cancel(move |_, _, cx| {
                                    let _ = cancel_entity.update(cx, |view, cx| {
                                        view.overlays.alert_dialog_last =
                                            "Cancelled delete".to_owned();
                                        view.overlays.alert_dialog_events += 1;
                                        cx.notify();
                                    });
                                    true
                                })
                        });
                    }
                })),
        );

    let page = grid
        .page()
        .child(grid.section("Options", [], view, cx, [grid.row("Behavior", options)]))
        .child(grid.section(
            "Open",
            [],
            view,
            cx,
            [
                grid.row("Declarative", declarative),
                grid.row("Imperative", imperative),
            ],
        ));

    let status = format_events(
        view.overlays.alert_dialog_events,
        &view.overlays.alert_dialog_last,
        "Requires an explicit response (backdrop never closes)",
    );
    (status, page)
}

fn sheet_page(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let input = view
        .overlays
        .sheet_input
        .get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx).placeholder("Filter query")))
        .clone();
    let entity = cx.weak_entity();
    let overlay = view.overlays.sheet_overlay;
    let overlay_closable = view.overlays.sheet_overlay_closable;

    let options = wrap_row()
        .gap(px(14.))
        .child(
            Checkbox::new("sheet-opt-overlay")
                .label("Overlay")
                .checked(overlay)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.sheet_overlay = *value;
                    cx.notify();
                })),
        )
        .child(
            Checkbox::new("sheet-opt-closable")
                .label("Backdrop closes")
                .checked(overlay_closable)
                .on_change(cx.listener(|view, value: &bool, _, cx| {
                    view.overlays.sheet_overlay_closable = *value;
                    cx.notify();
                })),
        );

    let edges = wrap_row().children(
        [
            ("sheet-edge-right", "Right", Placement::Right, px(320.)),
            ("sheet-edge-left", "Left", Placement::Left, px(320.)),
            ("sheet-edge-top", "Top", Placement::Top, px(240.)),
            ("sheet-edge-bottom", "Bottom", Placement::Bottom, px(240.)),
        ]
        .into_iter()
        .map(|(id, label, placement, extent)| {
            Button::new(id)
                .outline()
                .label(label)
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_sheet_at(placement, cx, move |sheet, _, _| {
                            let apply_entity = entity.clone();
                            let close_entity = entity.clone();
                            sheet
                                .title(format!("{label} Sheet"))
                                .size(extent)
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .on_close(move |_, _, cx| {
                                    let _ = close_entity.update(cx, |view, cx| {
                                        view.overlays.sheet_last = format!("Closed {label}");
                                        view.overlays.sheet_events += 1;
                                        cx.notify();
                                    });
                                })
                                .child(format!("Anchored along the {label} edge of the window."))
                                .footer(
                                    h_flex()
                                        .gap(px(8.))
                                        .child(
                                            Button::new(format!("{id}-cancel"))
                                                .outline()
                                                .label("Cancel")
                                                .on_click(|_, window, cx| window.close_sheet(cx)),
                                        )
                                        .child(
                                            Button::new(format!("{id}-apply"))
                                                .primary()
                                                .label("Apply")
                                                .on_click(move |_, window, cx| {
                                                    let _ = apply_entity.update(cx, |view, cx| {
                                                        view.overlays.sheet_last =
                                                            format!("Applied {label}");
                                                        view.overlays.sheet_events += 1;
                                                        cx.notify();
                                                    });
                                                    window.close_sheet(cx);
                                                }),
                                        ),
                                )
                        });
                    }
                }))
        }),
    );

    let content_buttons = wrap_row()
        .child(
            Button::new("sheet-open-form")
                .primary()
                .label("Form Sheet")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    let input = input.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        let input = input.clone();
                        window.open_sheet(cx, move |sheet, _, _| {
                            let save_entity = entity.clone();
                            let save_input = input.clone();
                            sheet
                                .title("Filter Settings")
                                .size(px(340.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .child(
                                    v_flex()
                                        .gap(px(10.))
                                        .child("Enter a query and apply to update the status bar.")
                                        .child(Input::new(&input)),
                                )
                                .footer(
                                    h_flex()
                                        .gap(px(8.))
                                        .child(
                                            Button::new("sheet-form-cancel")
                                                .outline()
                                                .label("Cancel")
                                                .on_click(|_, window, cx| window.close_sheet(cx)),
                                        )
                                        .child(
                                            Button::new("sheet-form-save")
                                                .primary()
                                                .label("Save")
                                                .on_click(move |_, window, cx| {
                                                    let text =
                                                        save_input.read(cx).value().to_string();
                                                    let _ = save_entity.update(cx, |view, cx| {
                                                        view.overlays.sheet_last =
                                                            if text.is_empty() {
                                                                "Saved empty filter".to_owned()
                                                            } else {
                                                                format!("Filter \"{text}\"")
                                                            };
                                                        view.overlays.sheet_events += 1;
                                                        cx.notify();
                                                    });
                                                    window.close_sheet(cx);
                                                }),
                                        ),
                                )
                        });
                    }
                })),
        )
        .child(
            Button::new("sheet-open-stacked")
                .outline()
                .label("Sheet + Dialog")
                .on_click(cx.listener({
                    let entity = entity.clone();
                    move |_, _, window, cx| {
                        let entity = entity.clone();
                        window.open_sheet_at(Placement::Right, cx, move |sheet, _, _| {
                            let dialog_entity = entity.clone();
                            sheet
                                .title("Inspector")
                                .size(px(340.))
                                .overlay(overlay)
                                .overlay_closable(overlay_closable)
                                .child(
                                    v_flex()
                                        .gap(px(10.))
                                        .child("Open a confirmation dialog on top of this sheet.")
                                        .child(
                                            Button::new("sheet-launch-dialog")
                                                .outline()
                                                .label("Open Dialog")
                                                .on_click(move |_, window, cx| {
                                                    let ok_entity = dialog_entity.clone();
                                                    window.open_dialog(cx, move |dialog, _, _| {
                                                        let ok_entity = ok_entity.clone();
                                                        dialog
                                                            .title("Nested Over Sheet")
                                                            .width(px(320.))
                                                            .child("Closing this dialog returns to the sheet.")
                                                            .footer(
                                                                DialogFooter::new().child(
                                                                    Button::new("sheet-dialog-ok")
                                                                        .primary()
                                                                        .label("Done")
                                                                        .on_click(
                                                                            move |_, window, cx| {
                                                                                let _ = ok_entity
                                                                                    .update(
                                                                                        cx,
                                                                                        |view, cx| {
                                                                                            view.overlays.sheet_last = "Confirmed over sheet".to_owned();
                                                                                            view.overlays.sheet_events += 1;
                                                                                            cx.notify();
                                                                                        },
                                                                                    );
                                                                                window.close_dialog(
                                                                                    cx,
                                                                                );
                                                                            },
                                                                        ),
                                                                ),
                                                            )
                                                    });
                                                }),
                                        ),
                                )
                                .footer(
                                    Button::new("sheet-stacked-close")
                                        .outline()
                                        .label("Close")
                                        .on_click(|_, window, cx| window.close_sheet(cx)),
                                )
                        });
                    }
                })),
        );

    let page = grid
        .page()
        .child(grid.section("Options", [], view, cx, [grid.row("Flags", options)]))
        .child(grid.section("Placement", [], view, cx, [grid.row("Edges", edges)]))
        .child(grid.section(
            "Composition",
            [],
            view,
            cx,
            [grid.row("Panels", content_buttons)],
        ));

    let status = format_events(
        view.overlays.sheet_events,
        &view.overlays.sheet_last,
        "Open a sheet from any window edge",
    );
    (status, page)
}

fn alert_page(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let size = view.overlays.alert_size;
    let dismissed = view.overlays.alert_dismissed;
    let any_dismissed = dismissed.iter().any(|hidden| *hidden);

    let size_controls = wrap_row()
        .children(
            [
                ("alert-size-small", "Small", Size::Small),
                ("alert-size-medium", "Medium", Size::Medium),
                ("alert-size-large", "Large", Size::Large),
            ]
            .into_iter()
            .map(|(id, label, target)| {
                let active = size == target;
                let button =
                    Button::new(id)
                        .label(label)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.overlays.alert_size = target;
                            view.overlays.alert_last = format!("Size {label}");
                            cx.notify();
                        }));
                if active {
                    button.primary()
                } else {
                    button.outline()
                }
            }),
        )
        .child(
            Button::new("alert-restore-dismissed")
                .ghost()
                .label("Restore dismissed")
                .disabled(!any_dismissed)
                .on_click(cx.listener(|view, _, _, cx| {
                    view.overlays.alert_dismissed = [false, false];
                    view.overlays.alert_last = "Restored alerts".to_owned();
                    cx.notify();
                })),
        );

    let variants = v_flex()
        .w_full()
        .gap(px(10.))
        .py(px(10.))
        .child(
            Alert::info("alert-variant-info", "Scheduled maintenance starts at 22:00 UTC.")
                .title("Scheduled maintenance")
                .with_size(size)
                .visible(!dismissed[0])
                .on_close(cx.listener(|view, _, _, cx| {
                    view.overlays.alert_dismissed[0] = true;
                    view.overlays.alert_last = "Dismissed info alert".to_owned();
                    cx.notify();
                })),
        )
        .child(
            Alert::success("alert-variant-success", "All checks passed without warnings.")
                .title("Build ready")
                .with_size(size),
        )
        .child(
            Alert::warning(
                "alert-variant-warning",
                "Two access tokens expire within five days. Rotate them in Security settings.",
            )
            .with_size(size),
        )
        .child(
            Alert::error(
                "alert-variant-error",
                markdown(
                    "Unable to save workspace changes.\n- Check your network connection\n- Retry the submission",
                ),
            )
            .title("Save failed")
            .with_size(size),
        );

    let banners = v_flex()
        .w_full()
        .gap(px(8.))
        .py(px(10.))
        .child(
            Alert::new(
                "alert-banner-closable",
                "Reporting is read-only while the nightly export runs.",
            )
            .banner()
            .with_size(size)
            .visible(!dismissed[1])
            .on_close(cx.listener(|view, _, _, cx| {
                view.overlays.alert_dismissed[1] = true;
                view.overlays.alert_last = "Dismissed banner".to_owned();
                cx.notify();
            })),
        )
        .child(
            Alert::info(
                "alert-banner-info",
                "A newer release is ready to install on restart.",
            )
            .banner()
            .with_size(size),
        )
        .child(
            Alert::success("alert-banner-success", "Imported 420 records successfully.")
                .banner()
                .with_size(size),
        )
        .child(
            Alert::warning(
                "alert-banner-warning",
                "Workspace storage reached 90% capacity.",
            )
            .banner()
            .with_size(size),
        )
        .child(
            Alert::error("alert-banner-error", "Live updates paused while offline.")
                .banner()
                .with_size(size),
        );

    let custom_icon = v_flex().w_full().py(px(10.)).child(
        Alert::new(
            "alert-custom-icon",
            "Two reviews overlap by 30 minutes. Adjust one slot before sending invites.",
        )
        .title("Schedule overlap")
        .icon(IconName::Calendar)
        .with_size(size),
    );

    let page = grid
        .page()
        .child(grid.section("Controls", [], view, cx, [grid.row("Size", size_controls)]))
        .child(grid.section("Variants", [], view, cx, [variants]))
        .child(grid.section("Banner", [], view, cx, [banners]))
        .child(grid.section("Custom Icon", [], view, cx, [custom_icon]));

    let size_label = match size {
        Size::Small | Size::XSmall => "Small",
        Size::Large => "Large",
        _ => "Medium",
    };
    let status = if view.overlays.alert_last.is_empty() {
        format!("{size_label}  ·  10 alerts")
    } else {
        format!("{}  ·  {size_label}", view.overlays.alert_last)
    };
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::component::ThemeMode;

    const SLUGS: [&str; 10] = [
        "tooltip",
        "popover",
        "hover-card",
        "menu",
        "native-menu",
        "notification",
        "dialog",
        "alert-dialog",
        "sheet",
        "alert",
    ];

    #[test]
    fn state_defaults_keep_modal_options_sane() {
        let state = State::default();
        assert!(state.dialog_overlay);
        assert!(state.dialog_overlay_closable);
        assert!(state.dialog_close_button);
        assert!(state.dialog_keyboard);
        assert!(state.alert_dialog_keyboard);
        assert!(!state.alert_dialog_close_button);
        assert!(state.sheet_overlay);
        assert!(state.sheet_overlay_closable);
        assert_eq!(state.alert_size, Size::Medium);
        assert_eq!(state.alert_dismissed, [false, false]);
    }

    #[test]
    fn every_overlay_slug_renders_without_opening_modal_layers() {
        for slug in SLUGS {
            let index = super::super::PAGES
                .iter()
                .position(|page| page.slug == slug)
                .expect("overlay slug is registered in PAGES");
            let mut app = crate::ui::TestAppContext::single();
            app.update(crate::ui::init);
            let root = app.add_window(|window, cx| {
                let view = cx.new(|cx| Comparison::new(index, Some(ThemeMode::Light), window, cx));
                crate::ui::component::Root::new(view, window, cx)
            });
            let mut window = crate::ui::VisualTestContext::from_window(root.into(), &mut app);
            window.run_until_parked();
            window.update(|window, cx| {
                assert!(!window.has_active_dialog(cx), "{slug} auto-opened a dialog");
                assert!(!window.has_active_sheet(cx), "{slug} auto-opened a sheet");
            });
            app.quit();
        }
    }
}
