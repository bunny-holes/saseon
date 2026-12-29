//! The toolbar and sidebar select the same live page.
//! The window controls remain reachable even when only the samples are visible.
use super::{Comparison, PAGES, groups, section};
use crate::palette::Scheme;
use crate::ui::{
    Anchor, AppContext as _, Context, Div, Entity, FontWeight, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, StatefulInteractiveElement as _,
    Styled as _,
    assets::IconName as Symbol,
    base,
    component::{
        Icon, IconName, Placement, Selectable as _, Sizable as _, TITLE_BAR_HEIGHT, ThemeMode,
        TitleBar,
        button::{Button, ButtonVariants as _},
        command::{Command, CommandGroup, CommandItem, CommandState},
        live_region::LiveRegion,
        menu::{DropdownMenu as _, PopupMenuItem},
        sidebar::{COLLAPSED_WIDTH, Sidebar, SidebarCollapsible, SidebarFooter, SidebarMenuItem},
        status_bar::StatusBar,
        toolbar::{Toolbar, ToolbarGroup},
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

const SIDE_WIDTH: f32 = 184.;

#[derive(Default)]
pub(super) struct Layout {
    // Until the first manual fold, adapt to the actual window width.
    folded: Option<bool>,
    hide_sidebar: bool,
    hide_header: bool,
    hide_footer: bool,
    focus_mode: bool,
    background: usize,
    reset_count: usize,
}

#[derive(Clone, Copy)]
enum Region {
    Sidebar,
    Header,
    Footer,
}

impl Comparison {
    pub(crate) fn toggle_focus_mode(&mut self) {
        self.layout.focus_mode = !self.layout.focus_mode;
    }
}

impl Layout {
    fn folded(&self, width: Pixels) -> bool {
        self.folded.unwrap_or(width < px(780.))
    }

    pub(super) fn page_width(&self, width: Pixels) -> Pixels {
        if !self.visible(Region::Sidebar) {
            width
        } else if self.folded(width) {
            width - COLLAPSED_WIDTH
        } else {
            width - px(SIDE_WIDTH)
        }
    }

    fn visible(&self, region: Region) -> bool {
        !self.focus_mode
            && !match region {
                Region::Sidebar => self.hide_sidebar,
                Region::Header => self.hide_header,
                Region::Footer => self.hide_footer,
            }
    }

    fn toggle(&mut self, region: Region) {
        let hide = self.visible(region);
        self.focus_mode = false;
        match region {
            Region::Sidebar => self.hide_sidebar = hide,
            Region::Header => self.hide_header = hide,
            Region::Footer => self.hide_footer = hide,
        }
    }

    fn reset(&mut self) {
        *self = Self {
            reset_count: self.reset_count + 1,
            ..Default::default()
        };
    }
}

fn control(id: &'static str, child: impl IntoElement) -> Div {
    div()
        .debug_selector(move || id.into())
        .flex_none()
        .child(child)
}

fn sidebar(view: &Comparison, width: Pixels, cx: &Context<Comparison>) -> impl IntoElement {
    let state = &view.layout;
    let folded = state.folded(width);
    let hidden = !state.visible(Region::Sidebar);
    // Only the text beside each icon folds.
    let item = |name: &'static str, icon: Symbol| {
        SidebarMenuItem::new(name)
            .icon(Icon::new(icon).size(px(16.)))
            .h(px(28.))
            .py_0()
            // Centre the 16 px icon at x=24, allowing for the right border.
            .pl(px(if folded { 1. } else { 4. }))
            .pr_0()
    };
    let components = item("Components", Symbol::LayoutGrid)
        .id("sidebar-top")
        .accessibility_label(if folded {
            "Components · Expand sidebar"
        } else {
            "Components · Fold sidebar"
        })
        .font_weight(FontWeight::SEMIBOLD)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.layout.folded = Some(!folded);
            cx.notify();
        }));
    let pages = section(view.selected).map(|(index, page)| {
        item(page.label, page.icon)
            .id(format!("nav-{}", page.label))
            .active(view.selected == index)
            .on_click(cx.listener(move |view, _, window, cx| view.select(index, window, cx)))
    });
    let fills = crate::BACKGROUNDS
        .iter()
        .enumerate()
        .map(|(index, &label)| {
            SidebarMenuItem::new(label)
                .id(format!("fill-{label}"))
                .active(state.background == index)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.layout.background = index;
                    cx.notify();
                }))
        });
    let background = item("Background", Symbol::Layers)
        .id(format!("backgrounds-{}", state.reset_count))
        .default_open(false)
        .click_to_open(folded)
        .click_to_toggle(!folded)
        .children(fills)
        .when(folded, |item| {
            item.on_click(cx.listener(|view, _, _, cx| {
                view.layout.folded = Some(false);
                cx.notify();
            }))
        });
    Sidebar::new("component-sidebar")
        .w(px(SIDE_WIDTH))
        .collapsible(if hidden {
            SidebarCollapsible::Offcanvas
        } else {
            SidebarCollapsible::Icon
        })
        .collapsed(folded || hidden)
        .child(
            crate::sidebar_menu(components, folded)
                .children(pages)
                .child(background),
        )
        .when(!folded, |bar| {
            bar.footer(
                SidebarFooter::new()
                    .debug_selector(|| "sidebar-bottom".into())
                    .child(swatch(crate::background_color(state.background, cx), cx))
                    .child(background_hex(state.background, cx)),
            )
        })
}

fn swatch(color: crate::ui::Hsla, cx: &crate::ui::App) -> Div {
    div()
        .flex_none()
        .size(px(13.))
        .bg(color)
        .border_1()
        .border_color(base::Theme::global(cx).tokens.colors.border)
}

/// All icon commands have a name independent of hovering or the current width.
fn tool(
    id: &'static str,
    icon: impl Into<Icon>,
    name: impl Into<crate::ui::SharedString>,
) -> Button {
    let name = name.into();
    Button::new(id)
        .small()
        .ghost()
        .icon(icon.into())
        .accessibility_label(name.clone())
        .tooltip_placement(Placement::Bottom)
        .tooltip(name)
}

fn color_presets(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let current = view.scheme;
    let entity = cx.weak_entity();
    let name = current.map_or("Default", Scheme::name);
    let dark = base::Theme::global(cx).appearance == base::ThemeAppearance::Dark;
    control(
        "colors",
        tool("colors", IconName::Palette, format!("Colors · {name}")).dropdown_menu_with_anchor(
            Anchor::TopRight,
            move |menu, _, _| {
                let mut menu = menu.min_w(px(244.)).check_side(super::Side::Right);
                for (scheme, accent) in crate::presets(dark) {
                    let name = scheme.map_or("Default", Scheme::name);
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::element(move |_, _| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(div().size(px(14.)).bg(accent))
                                .child(div().w(px(92.)).child(name))
                                .child(div().text_size(px(12.)).child(hex(accent)))
                        })
                        .accessibility_label(format!("{name} {}", hex(accent)))
                        .checked(current == scheme)
                        .on_click(move |_, _, cx| {
                            let _ = entity.update(cx, |view, cx| {
                                view.scheme = scheme;
                                crate::change_scheme(scheme, cx);
                                cx.notify();
                            });
                        }),
                    );
                }
                menu
            },
        ),
    )
}

fn appearance(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let current = view.appearance;
    let entity = cx.weak_entity();
    let icon = Icon::new(match current {
        None => Symbol::Monitor,
        Some(ThemeMode::Light) => Symbol::Sun,
        Some(ThemeMode::Dark) => Symbol::Moon,
    });
    control(
        "appearance",
        tool(
            "appearance",
            icon,
            format!(
                "Appearance · {}",
                match current {
                    None => "System",
                    Some(ThemeMode::Light) => "Light",
                    Some(ThemeMode::Dark) => "Dark",
                }
            ),
        )
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            let mut menu = menu.min_w(px(178.)).check_side(super::Side::Right);
            for (label, icon, mode) in [
                ("System", Symbol::Monitor, None),
                ("Light", Symbol::Sun, Some(ThemeMode::Light)),
                ("Dark", Symbol::Moon, Some(ThemeMode::Dark)),
            ] {
                let entity = entity.clone();
                menu = menu.item(
                    PopupMenuItem::new(label)
                        .icon(icon)
                        .checked(mode == current)
                        .on_click(move |_, window, cx| {
                            let _ = entity.update(cx, |view, cx| {
                                view.appearance = mode;
                                crate::change_theme(mode, window, cx);
                                cx.notify();
                            });
                        }),
                );
            }
            menu
        }),
    )
}

/// The fill under the page, including the colour under a pattern.
pub(super) fn background_hex(index: usize, cx: &crate::ui::App) -> String {
    hex(crate::background_color(index, cx))
}

pub(super) fn hex(color: crate::ui::Hsla) -> String {
    let color = color.to_rgb();
    let [r, g, b] =
        [color.r, color.g, color.b].map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn view_menu(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let entity = cx.weak_entity();
    let regions = [
        (Region::Sidebar, "Sidebar", Symbol::PanelLeft),
        (Region::Header, "Component toolbar", Symbol::PanelTop),
        (Region::Footer, "Status bar", Symbol::PanelBottom),
    ]
    .map(|(region, name, icon)| (region, name, icon, view.layout.visible(region)));
    control(
        "view-menu",
        tool("view-menu", IconName::Ellipsis, "View options").dropdown_menu_with_anchor(
            Anchor::TopRight,
            move |menu, _, _| {
                let mut menu = menu.min_w(px(196.)).check_side(super::Side::Right);
                for (region, name, icon, visible) in regions {
                    let entity = entity.clone();
                    menu = menu.item(
                        PopupMenuItem::new(name)
                            .icon(Icon::new(icon))
                            .checked(visible)
                            .on_click(move |_, _, cx| {
                                let _ = entity.update(cx, |view, cx| {
                                    view.layout.toggle(region);
                                    cx.notify();
                                });
                            }),
                    );
                }
                let entity = entity.clone();
                menu.separator().item(
                    PopupMenuItem::new("Reset layout")
                        .icon(IconName::RefreshCw)
                        .on_click(move |_, _, cx| {
                            let _ = entity.update(cx, |view, cx| {
                                view.layout.reset();
                                view.closed.clear();
                                cx.notify();
                            });
                        }),
                )
            },
        ),
    )
}

/// Buttons take their own presses. Only the remaining title area drags or zooms the window.
fn tools(id: &'static str, label: &'static str) -> base::Toolbar {
    base::Toolbar::new(id)
        .aria_label(label)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

impl Comparison {
    fn toggle_finder(&mut self, window: &mut crate::ui::Window, cx: &mut Context<Self>) {
        if self.finder.is_some() {
            self.select(self.selected, window, cx);
            return;
        }
        let state = cx.new(|cx| CommandState::new(window, cx));
        state.update(cx, |state, cx| state.focus(window, cx));
        self.finder = Some(state);
        cx.notify();
    }
}

pub(super) fn finder(
    state: &Entity<CommandState>,
    view: &Comparison,
    height: Pixels,
    cx: &Context<Comparison>,
) -> Div {
    let choose = cx.weak_entity();
    let cancel = cx.weak_entity();
    let mut commands = Command::new(state)
        .aria_label("All components")
        .placeholder("Find a component…")
        .max_h((height - px(220.)).max(px(72.)))
        .on_confirm(move |path, window, cx| {
            let Some(page) = groups()
                .nth(path.section)
                .and_then(|group| group.get(path.row))
            else {
                return;
            };
            if let Some(index) = PAGES.iter().position(|p| p.slug == page.slug) {
                let _ = choose.update(cx, |view, cx| view.select(index, window, cx));
            }
        })
        .on_cancel(move |window, cx| {
            let _ = cancel.update(cx, |view, cx| view.select(view.selected, window, cx));
        });
    for pages in groups() {
        let name = pages[0].group;
        commands = commands.group(CommandGroup::new().label(name).items(pages.iter().map(
            |page| {
                CommandItem::new()
                    .label(page.label)
                    .icon(Icon::new(page.icon))
                    .keywords([page.slug, name])
                    .checked(page.slug == PAGES[view.selected].slug)
            },
        )));
    }
    div()
        .debug_selector(|| "finder".into())
        .flex()
        .justify_center()
        .w_full()
        .p(px(12.))
        .child(div().w_full().max_w(px(520.)).child(commands))
}

fn page_picker(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let open = view.finder.is_some();
    let shortcut = if cx.platform_info().is_mac() {
        "⌘K"
    } else {
        "Ctrl+K"
    };
    let button = tool(
        "page-picker",
        Icon::new(if open { Symbol::X } else { Symbol::Search }),
        if open {
            "Close component search".to_owned()
        } else {
            format!("Find a component · {shortcut}")
        },
    )
    .aria_expanded(open)
    .on_click(cx.listener(|view, _, window, cx| view.toggle_finder(window, cx)));
    control("page-picker", button)
}

fn group_picker(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let current = PAGES[view.selected].group;
    let entity = cx.weak_entity();
    let trigger = tool(
        "groups",
        Icon::new(Symbol::LayoutGrid),
        format!("Categories · {current}"),
    )
    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, window, _| {
        let mut menu = menu
            .min_w(px(202.))
            .check_side(super::Side::Right)
            .scrollable(true)
            .max_h((window.viewport_size().height - px(104.)).max(px(112.)));
        let mut first = 0;
        for pages in groups() {
            let entity = entity.clone();
            let page = &pages[0];
            let index = first;
            first += pages.len();
            menu = menu.item(
                PopupMenuItem::new(page.group)
                    .icon(Icon::new(page.icon))
                    .checked(current == page.group)
                    .on_click(move |_, window, cx| {
                        let _ = entity.update(cx, |view, cx| view.select(index, window, cx));
                    }),
            );
        }
        menu
    });
    control("groups", trigger)
}

fn title(view: &Comparison, width: Pixels, cx: &Context<Comparison>) -> impl IntoElement {
    let state = &view.layout;
    let expanded = state.visible(Region::Sidebar) && !state.folded(width);
    let toggle = tool(
        "fold",
        if expanded {
            IconName::PanelLeftClose
        } else {
            IconName::PanelLeftOpen
        },
        if expanded {
            "Fold sidebar"
        } else {
            "Expand sidebar"
        },
    )
    .aria_expanded(expanded)
    .on_click(cx.listener(move |view, _, _, cx| {
        view.layout.focus_mode = false;
        view.layout.hide_sidebar = false;
        view.layout.folded = Some(expanded);
        cx.notify();
    }));
    let focus = tool(
        "focus-mode",
        Icon::new(if state.focus_mode {
            Symbol::Minimize2
        } else {
            Symbol::Focus
        }),
        if state.focus_mode {
            "Exit focus mode · Esc"
        } else {
            "Focus on samples"
        },
    )
    .toggled(state.focus_mode)
    .on_click(cx.listener(|view, _, _, cx| {
        view.toggle_focus_mode();
        cx.notify();
    }));
    let caption = if width < px(440.) {
        String::new()
    } else if width < px(520.) {
        crate::SHORT_NAME.to_owned()
    } else {
        PAGES[view.selected].title()
    };
    TitleBar::new()
        .on_close_window(|_, window, _| window.remove_window())
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(if width < px(470.) { 2. } else { 10. }))
                .pr(px(4.))
                .child(
                    tools("navigation-tools", "Navigation")
                        .child(control("fold", toggle))
                        .child(page_picker(view, cx)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(caption),
                )
                .child(
                    tools("display-tools", "Display")
                        .child(control("focus-mode", focus))
                        .child(color_presets(view, cx))
                        .child(appearance(view, cx))
                        .child(view_menu(view, cx)),
                ),
        )
}

fn header(view: &Comparison, cx: &Context<Comparison>) -> Div {
    let modifier = if cx.platform_info().is_mac() {
        "⌘"
    } else {
        "Ctrl+"
    };
    let mut group = ToolbarGroup::new("component-pages")
        .label("Components")
        .gap(px(4.));
    for (index, page) in section(view.selected) {
        let selected = view.selected == index;
        let button = tool(page.label, Icon::new(page.icon), page.label)
            .when(index < 4, |button| {
                button.tooltip(format!("{} · {modifier}{}", page.label, index + 1))
            })
            .selected(selected)
            .toggled(selected)
            .on_click(cx.listener(move |view, _, window, cx| view.select(index, window, cx)));
        group = group.content(
            control(page.label, button)
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center(),
        );
    }
    div()
        .debug_selector(|| "pages".into())
        .flex()
        .flex_none()
        .child(
            Toolbar::new("component-toolbar")
                .w_full()
                .h(px(88.) - TITLE_BAR_HEIGHT)
                .px(px(10.))
                .items_start()
                .pt(px(50.) - TITLE_BAR_HEIGHT)
                .pb_0()
                .content(group)
                .content(div().flex_1())
                .content(group_picker(view, cx)),
        )
}

pub(super) fn window(
    view: &Comparison,
    status: String,
    content: Div,
    width: Pixels,
    cx: &Context<Comparison>,
) -> impl IntoElement {
    let state = &view.layout;
    let colors = base::Theme::global(cx).tokens.colors;
    let page = &PAGES[view.selected];
    let body = div()
        .id("page-body")
        .debug_selector(|| "page-body".into())
        .role(crate::ui::Role::Main)
        .aria_label(if view.finder.is_some() {
            "Find a component"
        } else {
            page.label
        })
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .child(crate::backdrop(state.background, cx))
        .child(
            div()
                .id(if view.finder.is_some() {
                    "component-finder"
                } else {
                    page.slug
                })
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_scroll()
                .child(content),
        );
    let footer = StatusBar::new()
        .h(px(36.))
        .ml(px(crate::FOOT_INSET))
        .left(LiveRegion::new("sample-status", status))
        .right(swatch(crate::accent(cx), cx))
        .right(hex(crate::accent(cx)));
    div()
        .id("comparison")
        .track_focus(&view.focus)
        .size_full()
        .flex()
        .flex_col()
        .text_size(px(13.))
        .text_color(colors.foreground)
        .on_key_down(
            cx.listener(|view, event: &crate::ui::KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if key.key == "k" && key.modifiers == crate::ui::Modifiers::secondary_key(cx) {
                    view.toggle_finder(window, cx);
                    cx.stop_propagation();
                } else if key.key == "escape"
                    && view.finder.is_none()
                    && view.layout.focus_mode
                    && !key.modifiers.modified()
                {
                    view.layout.focus_mode = false;
                    cx.stop_propagation();
                    cx.notify();
                } else if key.modifiers == crate::ui::Modifiers::secondary_key(cx)
                    && let Ok(number) = key.key.parse::<usize>()
                    && (1..=4).contains(&number)
                {
                    view.select(number - 1, window, cx);
                    cx.stop_propagation();
                }
            }),
        )
        .child(title(view, width, cx))
        .when(state.visible(Region::Header), |window| {
            window.child(header(view, cx))
        })
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(sidebar(view, width, cx))
                .child(body),
        )
        .when(!state.visible(Region::Footer), |window| {
            window.pb(px(crate::FOOT_INSET))
        })
        .when(state.visible(Region::Footer), |window| {
            window.child(control("page-footer", footer))
        })
}

#[cfg(test)]
pub(super) fn exercise(
    view: &crate::ui::Entity<Comparison>,
    window: &mut crate::ui::VisualTestContext,
) {
    use super::click;
    use crate::ui::{Modifiers, VisualTestContext};
    let bounds = |window: &mut VisualTestContext| {
        super::settle(window);
        (
            window.debug_bounds("page-body").unwrap(),
            window.debug_bounds("row-Medium").unwrap(),
        )
    };
    let option = |window: &mut VisualTestContext, index: usize| {
        click(window, "view-menu");
        let menu = crate::menu_bounds(window).expect("view options opened");
        let at = crate::ui::point(
            menu.center().x,
            menu.origin.y + menu.size.height * ((index as f32 + 0.5) / 4.),
        );
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    };
    let (folded, wider_row) = bounds(window);
    assert_eq!(folded.origin.y, px(88.));
    assert!(window.debug_bounds("pages").is_some());
    assert!(window.debug_bounds("page-footer").is_some());
    crate::check_layout("Folded", window);
    click(window, "fold");
    let (open, row) = bounds(window);
    assert!(folded.size.width > open.size.width);
    assert!(wider_row.size.width > row.size.width);
    click(window, "focus-mode");
    let (hidden, widest_row) = bounds(window);
    assert!(hidden.size.width > folded.size.width);
    assert!(widest_row.size.width > wider_row.size.width);
    assert!(hidden.size.height > open.size.height);
    assert!(window.debug_bounds("pages").is_none());
    assert!(window.debug_bounds("page-footer").is_none());
    assert_eq!(view.read_with(window, |v, _| v.selected), 3);
    assert!(window.debug_bounds("colors").is_some());
    crate::check_layout("Hidden", window);
    window.simulate_keystrokes("escape");
    window.run_until_parked();
    assert_eq!(bounds(window), (open, row));
    option(window, 0);
    option(window, 1);
    option(window, 2);
    assert_eq!(bounds(window), (hidden, widest_row));
    option(window, 0);
    assert!(window.debug_bounds("pages").is_none());
    bounds(window);
    // Changing pages through the sidebar works with the toolbar hidden.
    let at = crate::sidebar_bounds(window, "nav-Checkboxes", 2).center();
    window.simulate_click(at, Modifiers::none());
    window.run_until_parked();
    assert_eq!(view.read_with(window, |v, _| v.selected), 1);
    assert!(window.debug_bounds("row-Parent").is_some());
    option(window, 1);
    option(window, 2);
    assert_eq!(bounds(window).0, open);
    let at = crate::sidebar_bounds(window, "backgrounds-0", 5).center();
    window.simulate_click(at, Modifiers::none());
    window.run_until_parked();
    let fill = crate::sidebar_bounds(window, "fill-Panel", 7).center();
    window.simulate_click(fill, Modifiers::none());
    window.run_until_parked();
    assert_eq!(view.read_with(window, |v, _| v.layout.background), 1);
    option(window, 3);
    assert_eq!(bounds(window).0, folded);
    assert_eq!(view.read_with(window, |v, _| v.layout.background), 0);
}
