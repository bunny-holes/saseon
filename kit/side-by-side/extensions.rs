//! Saseon's additional parts. Identify the related Kit primitives explicitly.
use super::{Comparison, Grid};
use crate::ui::{
    self, AppContext as _, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Point, Render, Styled as _, Window, base,
    component::{Disableable as _, IconName, Sizable as _, button::Button},
    div, px,
};

#[derive(Default)]
pub(super) struct State {
    count: usize,
    link: Option<usize>,
    corner: usize,
    stack: Option<Entity<base::NavStackState>>,
    point: Option<Point<Pixels>>,
}

fn line() -> Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(8.))
        .py(px(8.))
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    _: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let (name, related, status, rows) = match slug {
        "chip" => {
            let count = view.extensions.count;
            let increment = cx.listener(|view, _, _, cx| {
                view.extensions.count += 1;
                cx.notify();
            });
            let reset = cx.listener(|view, _, _, cx| {
                view.extensions.count = 0;
                cx.notify();
            });
            let examples = library!(
                {
                    use ui::{chip::Chip, theme::Tone};
                    line()
                        .child(
                            Chip::new("add", "Add")
                                .count(count)
                                .count_room(2)
                                .dot(Tone::Success)
                                .on_click(increment),
                        )
                        .child(
                            Chip::icon_only("reset", IconName::RefreshCw, "Reset count")
                                .on_click(reset),
                        )
                        .child(Chip::new("off", "Disabled").disabled(true))
                },
                {
                    line()
                        .child(
                            Button::new("add")
                                .small()
                                .label(format!("Add · {count}"))
                                .on_click(increment),
                        )
                        .child(
                            Button::new("reset")
                                .small()
                                .icon(IconName::RefreshCw)
                                .accessibility_label("Reset count")
                                .tooltip("Reset count")
                                .on_click(reset),
                        )
                        .child(Button::new("off").small().label("Disabled").disabled(true))
                }
            );
            (
                "Chip",
                "Button",
                format!("Count · {count}"),
                vec![grid.row("Count", examples)],
            )
        }
        "linked-text" => {
            let selected = view
                .extensions
                .link
                .map_or("Choose a link", |i| ["One", "Two"][i]);
            let links = library!(
                {
                    use ui::{ActiveTheme as _, linked_text::LinkedText};
                    div().p(px(10.)).bg(cx.theme().panel()).child(
                        LinkedText::new("links", "Open One or Two")
                            .parts([5..8, 12..15])
                            .on_press(cx.listener(|view, at: &usize, _, cx| {
                                view.extensions.link = Some(*at);
                                cx.notify();
                            })),
                    )
                },
                {
                    let link = |index, label: &'static str| {
                        ui::component::link::Link::new(label)
                            .child(label)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.extensions.link = Some(index);
                                cx.notify();
                            }))
                    };
                    line()
                        .child("Open")
                        .child(link(0, "One"))
                        .child("or")
                        .child(link(1, "Two"))
                }
            );
            (
                "Linked Text",
                "Link",
                selected.to_owned(),
                vec![grid.row("Links", links), grid.row("Last", selected)],
            )
        }
        "corner-label" => {
            let current = view.extensions.corner;
            let names = ["Top right", "Top left", "Bottom left", "Bottom right"];
            let tile = div()
                .relative()
                .w(px(136.))
                .h(px(92.))
                .flex()
                .items_center()
                .justify_center()
                .bg(base::Theme::global(cx).tokens.colors.background)
                .child(ui::component::Icon::new(ui::assets::IconName::Image));
            let example = library!(
                {
                    use ui::{corner_label::CornerLabel, draw::Corner};
                    let corner = [
                        Corner::TopRight,
                        Corner::TopLeft,
                        Corner::BottomLeft,
                        Corner::BottomRight,
                    ][current];
                    let next = Button::new("move-label")
                        .small()
                        .label("Next corner")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.extensions.corner = (view.extensions.corner + 1) % 4;
                            cx.notify();
                        }));
                    line()
                        .child(tile.child(CornerLabel::new("corner", "12").corner(corner)))
                        .child(next)
                },
                { line().child(ui::component::badge::Badge::new().count(12).child(tile)) }
            );
            (
                "Corner Label",
                "Badge",
                names[current].to_owned(),
                vec![grid.row("Position", example)],
            )
        }
        "nav-stack" => {
            let stack = view
                .extensions
                .stack
                .get_or_insert_with(|| {
                    let page = cx.new(|_| Step(1));
                    cx.new(|cx| {
                        let mut state = base::NavStackState::new();
                        state.push(page, base::NavMotion::Immediate, cx);
                        state
                    })
                })
                .clone();
            let depth = stack.read(cx).depth();
            let next = stack.read(cx).forward_views().len();
            let controls =
                line().children(["Back", "Forward", "Push"].into_iter().enumerate().map(
                    |(i, label)| {
                        let stack = stack.clone();
                        Button::new(label)
                            .label(label)
                            .small()
                            .disabled((i == 0 && depth == 1) || (i == 1 && next == 0))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                stack.update(cx, |state, cx| {
                                    use base::NavMotion::Animated;
                                    match i {
                                        0 => {
                                            state.pop(Animated, cx);
                                        }
                                        1 => {
                                            state.forward(Animated, cx);
                                        }
                                        _ => {
                                            let step = cx.new(|_| Step(state.depth() + 1));
                                            state.push(step, Animated, cx);
                                        }
                                    }
                                });
                                cx.notify();
                            }))
                    },
                ));
            let stack = library!(
                ui::nav_stack::NavStack::new(&stack),
                base::NavStack::new(&stack)
            );
            (
                "Nav Stack",
                "base::NavStack",
                format!("Depth · {depth}"),
                vec![
                    grid.row("History", controls),
                    div()
                        .w_full()
                        .h(px(120.))
                        .overflow_hidden()
                        .child(stack.size_full()),
                ],
            )
        }
        "surface" => {
            let position = view.extensions.point.map_or_else(
                || "Press or drag".to_owned(),
                |p| format!("x {:.0}  y {:.0}", f32::from(p.x), f32::from(p.y)),
            );
            let area = library!(
                {
                    let show = || {
                        cx.listener(|view, at: &Point<Pixels>, _, cx| {
                            view.extensions.point = Some(*at);
                            cx.notify();
                        })
                    };
                    ui::surface::Surface::new("pointer-area", "Pointer position")
                        .on_press(show())
                        .on_drag(show())
                },
                {
                    use ui::StatefulInteractiveElement as _;
                    div()
                        .id("pointer-area")
                        .role(ui::Role::Group)
                        .aria_label("Pointer position")
                        .on_mouse_down(
                            ui::MouseButton::Left,
                            cx.listener(|view, event: &ui::MouseDownEvent, _, cx| {
                                view.extensions.point = Some(event.position);
                                cx.notify();
                            }),
                        )
                        .on_mouse_move(cx.listener(|view, event: &ui::MouseMoveEvent, _, cx| {
                            if event.pressed_button == Some(ui::MouseButton::Left) {
                                view.extensions.point = Some(event.position);
                                cx.notify();
                            }
                        }))
                }
            );
            let area = area
                .w_full()
                .h(px(132.))
                .flex()
                .items_center()
                .justify_center()
                .bg(base::Theme::global(cx).tokens.colors.background)
                .child(position.clone());
            (
                "Surface",
                "GPUI div",
                position,
                vec![
                    div()
                        .debug_selector(|| "row-Position".into())
                        .w_full()
                        .py(px(8.))
                        .child(area),
                ],
            )
        }
        "board" => {
            let desk = library!(
                {
                    use ui::board::{Board, Cell, Join, Piece};
                    Board::new("desk", 2, 1)
                        .accessibility_label("Desk")
                        .piece(Cell::new(0, 0), Piece::new("studio", "Studio"))
                        .piece(Cell::new(1, 0), Piece::new("office", "Office"))
                        .join(Join::right(Cell::new(0, 0)).words("3 ms"))
                },
                {
                    use ui::component::label::Label;
                    line()
                        .child(Label::new("Studio"))
                        .child(Label::new("3 ms"))
                        .child(Label::new("Office"))
                }
            );
            (
                "Board",
                "Label",
                "Two connected pieces".into(),
                vec![grid.row("Desk", div().w_full().max_w(px(320.)).child(desk))],
            )
        }
        "lamp" => {
            let lamps = library!(
                {
                    use ui::lamp::{Lamp, LampState};
                    line()
                        .child(Lamp::new("on", LampState::On, "Connected"))
                        .child(Lamp::new("away", LampState::Away, "Offline"))
                },
                {
                    use ui::component::badge::Badge;
                    let colors = &base::Theme::global(cx).tokens.colors;
                    line()
                        .child(
                            line()
                                .child(Badge::new().dot().color(colors.primary))
                                .child("Connected"),
                        )
                        .child(
                            line()
                                .child(Badge::new().dot().color(colors.muted_foreground))
                                .child("Offline"),
                        )
                }
            );
            (
                "Lamp",
                "Badge",
                "Connection states".into(),
                vec![grid.row("Status", lamps)],
            )
        }
        "meter" => {
            let rows =
                [("Before", "before", 54.), ("Over", "over", 91.)].map(|(name, id, value)| {
                    let reading = format!("{value}%");
                    let bar = library!(
                        ui::meter::Meter::new(id)
                            .accessibility_label(name)
                            .value(value)
                            .limit(80.)
                            .value_text(reading.clone()),
                        ui::component::progress::Progress::new(id)
                            .accessibility_label(name)
                            .value(value)
                    );
                    grid.row(name, div().w_full().child(bar).child(reading))
                });
            ("Meter", "Progress", "Limit · 80%".into(), rows.into())
        }
        "plate" => {
            let plate = library!(
                ui::plate::Plate::new("accent", ui::theme::Fill::Accent)
                    .accessibility_label("Workspace")
                    .w_full()
                    .child(div().child("Studio")),
                {
                    use ui::StatefulInteractiveElement as _;
                    let colors = &base::Theme::global(cx).tokens.colors;
                    div()
                        .id("accent")
                        .role(ui::Role::Group)
                        .aria_label("Workspace")
                        .w_full()
                        .p(px(12.))
                        .bg(colors.primary)
                        .text_color(colors.primary_foreground)
                        .child("Studio")
                }
            );
            (
                "Plate",
                "GPUI div",
                "Accent and foreground".into(),
                vec![grid.row("Workspace", div().w_full().max_w(px(320.)).child(plate))],
            )
        }
        "readout" => {
            let readings = library!(
                {
                    use ui::readout::Readout;
                    line()
                        .child(
                            Readout::new("now")
                                .label("Latency")
                                .value("7.2")
                                .unit("ms")
                                .widest("100.0"),
                        )
                        .child(
                            Readout::new("old")
                                .label("Latency")
                                .value("12")
                                .unit("ms")
                                .stale("2 min ago"),
                        )
                },
                {
                    use ui::component::label::Label;
                    line()
                        .child(Label::new("Latency 7.2 ms"))
                        .child(Label::new("Latency 12 ms · 2 min ago"))
                }
            );
            (
                "Readout",
                "Label",
                "Current and stale values".into(),
                vec![grid.row("Timing", readings)],
            )
        }
        _ => unreachable!("unknown extension"),
    };
    let title = library!(name, related);
    let mut page = grid.page();
    if title != name {
        page = page.child(div().py(px(12.)).child(format!(
            "{name} is specific to saseon. Related example in Kit 1.2 · {related}"
        )));
    }
    (status, page.child(grid.section(title, [], view, cx, rows)))
}

struct Step(usize);

impl Render for Step {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(base::Theme::global(cx).tokens.colors.background)
            .child(format!("Page {}", self.0))
    }
}

#[test]
fn counters_and_navigation_history() {
    use super::{PAGES, settle, test_window};
    use ui::component::ThemeMode;

    let (app, view, mut window) = test_window(Some(ThemeMode::Light));
    let show = |slug: &str, window: &mut ui::VisualTestContext| {
        let index = PAGES.iter().position(|page| page.slug == slug).unwrap();
        window.update(|window, cx| view.update(cx, |v, cx| v.select(index, window, cx)));
        window.run_until_parked();
    };
    let activate = |id: &'static str, window: &mut ui::VisualTestContext| {
        let at = window.update(|window, _| {
            base::test_support::find(window, &[], &id.into())
                .expect("real button")
                .bounds()
                .center()
        });
        window.simulate_click(at, ui::Modifiers::none());
        window.run_until_parked();
        settle(window);
    };
    show("chip", &mut window);
    activate("add", &mut window);
    assert_eq!(view.read_with(&window, |v, _| v.extensions.count), 1);
    show("nav-stack", &mut window);
    for (id, expected) in [("Push", 2), ("Back", 1), ("Forward", 2)] {
        activate(id, &mut window);
        assert_eq!(
            view.read_with(&window, |v, cx| v
                .extensions
                .stack
                .as_ref()
                .unwrap()
                .read(cx)
                .depth()),
            expected
        );
    }
    show("chip", &mut window);
    assert_eq!(view.read_with(&window, |v, _| v.extensions.count), 1);
    activate("reset", &mut window);
    assert_eq!(view.read_with(&window, |v, _| v.extensions.count), 0);
    show("surface", &mut window);
    let at = window
        .debug_bounds("row-Position")
        .expect("surface")
        .center();
    window.simulate_click(at, ui::Modifiers::none());
    window.run_until_parked();
    assert_eq!(view.read_with(&window, |v, _| v.extensions.point), Some(at));
    app.quit();
}
