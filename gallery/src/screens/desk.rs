//! A desk of computers that share one keyboard and one pointer: a rail, a plate, rows, a strip of facts, a network
//! and a line at the foot. Every one of them is a part of saseon's; nothing here draws a shape, names a colour or sets
//! the size of a letter.

use std::time::Duration;

use saseon::a11y::static_text;
use saseon::board::{Board, BoardVariant, Cell, Join, Piece, PieceVariant, Slot};
use saseon::button::{Button, ButtonVariants};
use saseon::description_list::DescriptionList;
use saseon::icon::{Icon, IconName};
use saseon::lamp::{Lamp, LampState};
use saseon::list::ListItem;
use saseon::meter::Meter;
use saseon::motion::PageSlide;
use saseon::plate::Plate;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::status_bar::StatusBar;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::styles::{Preset, StyleSheet};
use saseon::tab::{Tab, TabBar};
use saseon::text::Step;
use saseon::theme::{Fill, Tone};
use saseon::{ActiveTheme as _, Selectable as _, Sizable as _};
use saseon::{
    AnyElement, AppContext as _, Axis, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::settings::Settings;

/// How long the power is held.
const HOLD: Duration = Duration::from_millis(800);
const COLUMN: f32 = 320.;
/// Below this window width the board goes between the overview and the device list.
const NARROW: f32 = 760.;
const COLUMNS: u16 = 4;
const ROWS: u16 = 3;

/// One computer of the desk.
struct Machine {
    name: &'static str,
    address: &'static str,
    /// How long the way to it takes, in milliseconds; none while it is away.
    latency: Option<u16>,
    icon: IconName,
    at: Cell,
}

/// What went on at the desk, the last first.
const LOG: [(&str, &str); 6] = [
    ("12:45", "The pointer went to desk-pc"),
    ("12:44", "The pointer came back from surface"),
    ("12:41", "surface was reached in 5 ms"),
    ("12:38", "thinkpad went away"),
    ("12:31", "kiosk was reached in 14 ms"),
    ("12:30", "Sharing began"),
];

/// What the app behind the screen keeps.
pub(super) struct Desk {
    /// The page the rail is on: the desk, the settings or the log.
    page: usize,
    /// The settings, made the first time their page is opened.
    settings: Option<Entity<Settings>>,
    sharing: bool,
    machines: Vec<Machine>,
    chosen: usize,
    /// Whether the one found nearby is being put in a cell.
    placing: bool,
}

const NEARBY: &str = "air-13";

impl Desk {
    pub(super) fn new() -> Self {
        let machine = |name, address, latency, icon, (column, row)| Machine {
            name,
            address,
            latency,
            icon,
            at: Cell::new(column, row),
        };
        Self {
            page: 0,
            settings: None,
            sharing: true,
            machines: vec![
                machine("studio-mac", "192.168.0.12", Some(0), IconName::Mac, (1, 1)),
                machine(
                    "desk-pc",
                    "192.168.0.21",
                    Some(3),
                    IconName::Windows,
                    (2, 1),
                ),
                machine("kiosk", "192.168.0.61", Some(14), IconName::Windows, (1, 0)),
                machine(
                    "surface",
                    "192.168.0.47",
                    Some(5),
                    IconName::Windows,
                    (2, 2),
                ),
                machine("thinkpad", "192.168.0.34", None, IconName::Windows, (0, 1)),
            ],
            chosen: 1,
            placing: false,
        }
    }

    /// The others: all but this computer, which is the first.
    fn others(&self) -> impl Iterator<Item = (usize, &Machine)> {
        self.machines.iter().enumerate().skip(1)
    }

    fn reached(&self) -> usize {
        self.others()
            .filter(|(_, machine)| self.sharing && machine.latency.is_some())
            .count()
    }

    fn choose(&mut self, machine: usize, cx: &mut Context<Self>) {
        self.chosen = machine;
        cx.notify();
    }

    fn rail(&self, narrow: bool, cx: &Context<Self>) -> impl IntoElement {
        let tab = |icon, name: &'static str| {
            if narrow {
                Tab::new().label(name)
            } else {
                Tab::new().icon(icon).accessibility_label(name)
            }
        };
        TabBar::new("rail")
            .axis(if narrow {
                Axis::Horizontal
            } else {
                Axis::Vertical
            })
            .accessibility_label("Pages")
            .selected_index(self.page)
            .child(tab(IconName::Layout, "Desk"))
            .child(tab(IconName::Settings, "Settings"))
            .child(tab(IconName::Log, "Log"))
            .on_click(cx.listener(|desk, page: &usize, _, cx| {
                desk.page = *page;
                cx.notify();
            }))
    }

    /// This computer, and the one key that starts and stops the sharing.
    fn this(&self, neural: bool, cx: &Context<Self>) -> impl IntoElement {
        let this = &self.machines[0];
        let total = self.machines.len() - 1;
        let reached = self.reached();
        let (state, tip) = if self.sharing {
            (
                format!("Sharing with {reached} of {total}"),
                "Hold to stop sharing",
            )
        } else {
            ("Not sharing".to_owned(), "Hold to share")
        };
        let fill = if self.sharing {
            Fill::Panel2
        } else {
            Fill::Panel
        };
        let power = if neural {
            Button::dial("power", IconName::Power, "Power")
        } else {
            Button::panel_key("power", IconName::Power, "Power")
                .when(self.sharing, ButtonVariants::primary)
        };
        Plate::new("this", fill)
            .accessibility_label("This computer")
            .gap_by(Space::Tight)
            .child(static_text(
                "this-is",
                "This computer",
                div().step(Step::Mono).child("This computer"),
            ))
            .child(static_text(
                "this-name",
                this.name,
                div()
                    .step(if neural { Step::Title } else { Step::Banner })
                    .child(this.name),
            ))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap_by(Space::Gap)
                    .mt(px(Space::Near.px()))
                    .child(
                        div()
                            .child(static_text(
                                "this-state",
                                state.clone(),
                                div().step(Step::Body).child(state),
                            ))
                            .child(static_text(
                                "this-address",
                                this.address,
                                div().step(Step::Mono).child(this.address),
                            )),
                    )
                    .child(power.large().tooltip(tip).on_hold(
                        HOLD,
                        cx.listener(|desk, (): &(), _, cx| {
                            desk.sharing = !desk.sharing;
                            cx.notify();
                        }),
                    )),
            )
            .when(!neural, |panel| {
                panel.child(
                    div().mt(px(Space::Gap.px())).child(
                        Meter::new("reached")
                            .small()
                            .accessibility_label("Connected computers")
                            .range(0., total as f32)
                            .value(reached as f32)
                            .value_text(format!("{reached} of {total}")),
                    ),
                )
            })
    }

    fn rows(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Near)
            .children(self.others().map(|(index, machine)| {
                let name = machine.name;
                let latency = machine.latency.filter(|_| self.sharing);
                ListItem::new(format!("row-{name}"))
                    .title(name)
                    .meta(machine.address)
                    .leading(Icon::new(machine.icon))
                    .offline(latency.is_none())
                    .selected(index == self.chosen)
                    .suffix(move |_, _| -> AnyElement {
                        match latency {
                            Some(latency) => Readout::new(format!("{name}-latency"))
                                .small()
                                .accessibility_label("Latency")
                                .value(latency.to_string())
                                .unit("ms")
                                .into_any_element(),
                            None => Lamp::new(format!("{name}-away"), LampState::Away, "Offline")
                                .into_any_element(),
                        }
                    })
                    .on_click(cx.listener(move |desk, _, _, cx| desk.choose(index, cx)))
            }))
    }

    /// What was found nearby and has no cell yet.
    fn nearby(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        if self.machines.iter().any(|machine| machine.name == NEARBY) {
            return None;
        }
        let command = if self.placing {
            Button::new("place").label("Cancel").outline()
        } else {
            Button::new("place").label("Place").primary()
        };
        Some(
            ListItem::new("nearby")
                .title(NEARBY)
                .meta("Found nearby")
                .leading(Icon::new(IconName::Plus).accessibility_label("New"))
                .action(command.on_click(cx.listener(|desk, _, _, cx| {
                    desk.placing = !desk.placing;
                    cx.notify();
                }))),
        )
    }

    fn overview(&self, neural: bool, cx: &Context<Self>) -> saseon::Div {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Margin)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(static_text(
                        "place-name",
                        "Desk",
                        div()
                            .step(if neural { Step::Heading } else { Step::Sign })
                            .child("Desk"),
                    ))
                    .child(static_text(
                        "where",
                        "At the office",
                        div()
                            .step(Step::Body)
                            .tone(Tone::Muted, theme)
                            .child("At the office"),
                    )),
            )
            .child(self.this(neural, cx))
    }

    fn devices(&self, neural: bool, cx: &Context<Self>) -> saseon::Div {
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .when(neural, |devices| {
                devices.child(static_text(
                    "devices",
                    "Computers",
                    div().step(Step::Strong).child("Computers"),
                ))
            })
            .child(self.rows(cx))
            .children(self.nearby(cx))
    }

    /// The way between every two computers that stand side by side, or one over the other, with how long it takes.
    fn joins(&self, show_latency: bool) -> Vec<Join> {
        let stands = |at: Cell| self.machines.iter().find(|machine| machine.at == at);
        self.machines
            .iter()
            .flat_map(|machine| {
                let at = machine.at;
                [
                    (
                        Join::right(at),
                        stands(Cell::new(at.column() + 1, at.row())),
                    ),
                    (
                        Join::below(at),
                        stands(Cell::new(at.column(), at.row() + 1)),
                    ),
                ]
                .map(|(join, other)| {
                    let other = other?;
                    let way = machine.latency.zip(other.latency).filter(|_| self.sharing);
                    Some(match way {
                        Some((one, two)) if show_latency => {
                            join.words(format!("{} ms", one.max(two)))
                        }
                        Some(_) => join,
                        None => join.live(false),
                    })
                })
            })
            .flatten()
            .collect()
    }

    fn board(&self, neural: bool, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let wide =
            window.viewport_size().width >= px(1090.) && window.viewport_size().height >= px(740.);
        let live = |machine: &Machine| self.sharing && machine.latency.is_some();
        let pieces = self.machines.iter().enumerate().map(|(index, machine)| {
            let variant = match index {
                0 if self.sharing => PieceVariant::Accent,
                _ if live(machine) => PieceVariant::Default,
                _ => PieceVariant::Offline,
            };
            let piece = Piece::new(machine.name, machine.name)
                .with_variant(variant)
                .stand(!neural)
                .when(wide && !neural, |piece| piece.icon(machine.icon))
                .selected(index == self.chosen && !self.placing)
                .on_click(cx.listener(move |desk, _, _, cx| {
                    if index > 0 {
                        desk.choose(index, cx);
                    }
                }));
            (machine.at, piece)
        });
        let slots = (0..ROWS)
            .flat_map(|row| (0..COLUMNS).map(move |column| Cell::new(column, row)))
            .filter(|_| self.placing)
            .filter(|cell| !self.machines.iter().any(|machine| machine.at == *cell))
            .map(|cell| {
                let slot = Slot::free(
                    format!("slot-{}-{}", cell.column(), cell.row()),
                    format!("Put {NEARBY} here"),
                );
                let slot = slot.on_click(cx.listener(move |desk, _, _, cx| {
                    desk.machines.push(Machine {
                        name: NEARBY,
                        address: "192.168.0.52",
                        latency: Some(7),
                        icon: IconName::Mac,
                        at: cell,
                    });
                    desk.placing = false;
                    let placed = desk.machines.len() - 1;
                    desk.choose(placed, cx);
                }));
                (cell, slot)
            });
        // Leave the spare column out of the centred group until a
        // placement needs it. Existing machines keep their cell coordinates.
        let columns = if self.placing {
            COLUMNS
        } else {
            self.machines
                .iter()
                .map(|machine| machine.at.column() + 1)
                .max()
                .unwrap_or(1)
        };
        // A link label needs room between both selection outlines. The
        // device rows always carry the readings, even on a compact board.
        let viewport = window.viewport_size();
        let show_latency = viewport.width >= px(COLUMN + 64. + 224. * f32::from(columns))
            && viewport.height >= px(760.);
        Board::new("board", columns, ROWS)
            .accessibility_label("Desk")
            .joins(self.joins(show_latency))
            .pieces(pieces.collect::<Vec<_>>())
            .slots(slots.collect::<Vec<_>>())
            // All that the facts and the line at the foot leave, however wide the window is.
            .flex_1()
            .min_h_0()
    }

    fn facts(&self, narrow: bool) -> impl IntoElement {
        let fastest = self
            .others()
            .filter_map(|(_, machine)| machine.latency)
            .min()
            .filter(|_| self.sharing)
            .map_or_else(|| "\u{2014}".to_owned(), |latency| format!("{latency} ms"));
        DescriptionList::strip()
            .item(
                "Connected",
                format!("{}/{}", self.reached(), self.machines.len() - 1),
                1,
            )
            .item("Keyboard on", self.machines[0].name, 1)
            .item("Fastest", fastest, 1)
            .when(narrow, |list| {
                list.item("Port", "24801", 1).item("Cipher", "ML-KEM", 1)
            })
    }

    /// What is going on now: whom the pointer is on, or the code the one that is placed is to be given.
    fn now(&self, narrow: bool) -> impl IntoElement {
        let (what, whom) = if self.placing {
            ("Pick a cell for", NEARBY)
        } else {
            ("Pointer on", self.machines[self.chosen].name)
        };
        StatusBar::new()
            .left(DescriptionList::strip().large().item(what, whom, 1))
            .when(!self.placing && !narrow, |bar| {
                bar.right(
                    div().id("connection-details").child(
                        DescriptionList::strip()
                            .item("Port", "24801", 1)
                            .item("Cipher", "ML-KEM", 1),
                    ),
                )
            })
            .when(self.placing, |bar| {
                bar.right(
                    Readout::new("code")
                        .accessibility_label("Pairing code")
                        .value("482913")
                        .grouped(3),
                )
            })
    }
}

impl Desk {
    fn settings(&mut self, cx: &mut Context<Self>) -> Entity<Settings> {
        self.settings
            .get_or_insert_with(|| cx.new(|cx| Settings::new(cx)))
            .clone()
    }

    fn log(cx: &Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        div()
            .id("desk-log")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Section)
            .child(static_text(
                "log-name",
                "Log",
                div().step(Step::Sign).child("Log"),
            ))
            .child(div().flex().flex_col().children(LOG.map(|(at, what)| {
                div()
                    .flex()
                    .items_center()
                    .gap_by(Space::Section)
                    .pad_y(Space::Inset)
                    .rule(Side::Bottom, Tone::Faint, &theme)
                    .child(static_text(
                        format!("time-{at}"),
                        at,
                        div()
                            .flex_none()
                            .step(Step::Value)
                            .tone(Tone::Signal, &theme)
                            .child(at),
                    ))
                    .child(static_text(
                        format!("event-{at}"),
                        what,
                        div().step(Step::Lead).child(what),
                    ))
            })))
    }
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let narrow = window.viewport_size().width < px(NARROW);
        let sheet = StyleSheet::current(cx).over(Preset::Industrial.sheet());
        let neural = sheet.board_variant() == Some(BoardVariant::Neural);
        let current = self.page;
        let mut body = |index, window: &Window, cx: &mut Context<Self>| {
            match index {
                1 => return self.settings(cx).into_any_element(),
                2 => return Self::log(cx).into_any_element(),
                _ => {}
            }
            let overview = self.overview(neural, cx);
            let devices = self.devices(neural, cx);
            let facts = div()
                .pad_x(Space::Section)
                .pad_y(Space::Inset)
                .rule(
                    if narrow { Side::Top } else { Side::Bottom },
                    Tone::Faint,
                    &theme,
                )
                .child(self.facts(narrow));
            let board = self.board(neural, window, cx);
            let main = div().flex().flex_col().min_w_0();
            let main = if narrow {
                main.child(board).child(self.now(narrow)).child(facts)
            } else {
                main.child(facts).child(board).child(self.now(narrow))
            };
            if narrow {
                div()
                    .id("desk-scroll")
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .child(overview.flex_none())
                    .child(main.flex_none())
                    .child(devices.flex_none().pad(Space::Margin))
                    .into_any_element()
            } else {
                div()
                    .size_full()
                    .flex()
                    .child(
                        div()
                            .id("desk-column")
                            .w(px(COLUMN))
                            .flex_none()
                            .h_full()
                            .overflow_y_scroll()
                            .rule(Side::Right, Tone::Faint, &theme)
                            .child(overview.child(devices)),
                    )
                    .child(main.flex_1().h_full())
                    .into_any_element()
            }
        };
        let axis = if narrow {
            Axis::Horizontal
        } else {
            Axis::Vertical
        };
        let mut slide = PageSlide::new("desk-travel", current, axis, body(current, window, cx))
            .paired(window, cx);
        if let Some(old) = slide.previous_index() {
            slide = slide.outgoing(body(old, window, cx));
        }
        let desk = div()
            .id("desk-screen")
            .size_full()
            .flex()
            .fill(Fill::Ground, &theme)
            .step(Step::Body)
            .map(|screen| {
                if narrow {
                    screen
                        .flex_col()
                        .child(
                            div()
                                .flex_none()
                                .pad(Space::Near)
                                .child(self.rail(true, cx)),
                        )
                        .child(div().flex_1().min_h_0().child(slide))
                } else {
                    screen
                        .child(self.rail(false, cx))
                        .child(div().flex_1().min_w_0().h_full().child(slide))
                }
            });
        sheet.scope(desk)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use saseon::test::{TestWindowExt, a11y_tree};
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{Modifiers, TestAppContext, VisualTestContext, size};

    use super::*;

    fn open(cx: &mut TestAppContext, width: f32) -> (saseon::Entity<Desk>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (desk, window) = saseon::test::open(cx, |_, _| Desk::new());
        window.simulate_resize(size(px(width), px(800.)));
        window.run_until_parked();
        (desk, window)
    }

    fn click(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect("it is drawn").center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    #[saseon::test]
    fn the_row_and_the_piece_of_one_computer_are_chosen_together(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        insta::assert_snapshot!("desk", a11y_tree(&mut window));
        click(&mut window, "row-surface");
        assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 3);
        let tree = a11y_tree(&mut window);
        let after = tree
            .split("Pointer on")
            .nth(1)
            .expect("the line at the foot");
        assert!(after.contains("surface"), "{tree}");
        click(&mut window, "kiosk");
        assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 2);
    }

    fn advance(window: &mut VisualTestContext, ms: u64) {
        window.executor().advance_clock(Duration::from_millis(ms));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
    }

    #[saseon::test]
    fn the_page_slides_beside_a_fixed_rail_and_reverses(cx: &mut TestAppContext) {
        for width in [1200., 390.] {
            let (_, mut window) = open(cx, width);
            let page = |window: &mut VisualTestContext| {
                window
                    .debug_bounds("desk-travel-page")
                    .expect("page")
                    .origin
            };
            let origin = page(&mut window);
            let rail = window.debug_bounds("rail-tab-1");
            click(&mut window, "rail-tab-1");
            let start = page(&mut window);
            advance(&mut window, 100);
            let halfway = page(&mut window);
            let leaving = window
                .debug_bounds("desk-travel-outgoing")
                .expect("both pages travel together");
            if width < NARROW {
                assert_eq!(leaving.right(), halfway.x);
            } else {
                assert_eq!(leaving.bottom(), halfway.y);
            }
            assert_eq!(rail, window.debug_bounds("rail-tab-1"));
            let axis = |point: saseon::Point<saseon::Pixels>| {
                if width < NARROW { point.x } else { point.y }
            };
            assert!(
                axis(start) > axis(halfway) && axis(halfway) > axis(origin),
                "{start:?} {halfway:?} {origin:?}"
            );
            click(&mut window, "rail-tab-0");
            assert!(axis(page(&mut window)) < axis(origin));
            advance(&mut window, 330);
            assert_eq!(page(&mut window), origin);
            assert!(window.debug_bounds("desk-travel-outgoing").is_none());
        }
    }

    #[saseon::test]
    fn reduced_motion_skips_the_slide_and_opens_all_slots_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));
        let (_, mut window) = open(cx, 1200.);
        let start = window.debug_bounds("desk-travel-page");
        click(&mut window, "rail-tab-2");
        assert_eq!(start, window.debug_bounds("desk-travel-page"));
        click(&mut window, "rail-tab-0");
        click(&mut window, "place");
        assert!(window.debug_bounds("slot-3-0").expect("spare cell").right() < px(1200.));
    }

    #[saseon::test]
    fn each_tab_of_the_rail_opens_its_page(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 1200.);
        for (tab, holds) in [
            ("rail-tab-1", "Share the clipboard"),
            ("rail-tab-2", "thinkpad went away"),
            ("rail-tab-0", "Found nearby"),
        ] {
            click(&mut window, tab);
            let tree = a11y_tree(&mut window);
            assert!(tree.contains(holds), "{tab}: {tree}");
        }
    }

    #[saseon::test]
    fn held_by_a_key_the_power_stops_the_sharing(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        // The rail is one stop, and the power the next.
        window.simulate_keystrokes("tab tab");
        let tree = a11y_tree(&mut window);
        let focused = tree.lines().find(|line| line.contains("focused"));
        assert!(focused.is_some_and(|line| line.contains("Power")), "{tree}");
        window.update(|window, cx| {
            let space = saseon::Keystroke::parse("space").expect("a key GPUI knows");
            window.dispatch_event(
                saseon::PlatformInput::KeyDown(saseon::KeyDownEvent {
                    keystroke: space,
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
        });
        window
            .executor()
            .advance_clock(HOLD + Duration::from_millis(10));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
        assert!(!desk.read_with(&window, |desk, _| desk.sharing));
        let tree = a11y_tree(&mut window);
        assert!(
            tree.contains("Not sharing") && tree.contains("0/4"),
            "{tree}"
        );
    }

    #[saseon::test]
    fn the_spare_column_enters_and_leaves_without_moving_the_rail(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 1200.);
        let middle = |window: &mut VisualTestContext| {
            window
                .debug_bounds("studio-mac")
                .expect("local computer")
                .center()
                .x
        };
        let before = middle(&mut window);
        let rail = window.debug_bounds("rail-tab-0");
        click(&mut window, "place");
        advance(&mut window, 100);
        let during = middle(&mut window);
        advance(&mut window, 230);
        let after = middle(&mut window);
        assert!(
            before > during && during > after,
            "{before:?} {during:?} {after:?}"
        );
        click(&mut window, "place");
        advance(&mut window, 330);
        assert_eq!(middle(&mut window), before);
        assert_eq!(window.debug_bounds("rail-tab-0"), rail);
    }

    #[saseon::test]
    fn what_was_found_is_placed_in_a_free_cell(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 1200.);
        let board = window.debug_bounds("board").expect("board");
        let middle = window.debug_bounds("studio-mac").expect("middle screen");
        let reading = window
            .debug_bounds("board-join-1-1-right")
            .expect("latency");
        let right = window.debug_bounds("desk-pc").expect("right screen");
        assert!(middle.right() < reading.left() && reading.right() < right.left());
        assert!(
            (middle.center().x - board.center().x).abs() < px(2.),
            "{middle:?} {board:?}"
        );
        click(&mut window, "place");
        assert!(window.debug_bounds("slot-3-2").is_some());
        click(&mut window, "place");
        assert!(window.debug_bounds("slot-3-2").is_none());
        assert_eq!(window.debug_bounds("studio-mac"), Some(middle));
        click(&mut window, "place");
        let tree = a11y_tree(&mut window);
        assert!(tree.contains("Pairing code, 4 8 2, 9 1 3"), "{tree}");
        advance(&mut window, 330);
        click(&mut window, "slot-3-0");
        assert_eq!(desk.read_with(&window, |desk, _| desk.machines.len()), 6);
        let tree = a11y_tree(&mut window);
        assert!(
            !tree.contains("Found nearby") && !tree.contains("Pairing code"),
            "{tree}"
        );
    }

    #[saseon::test]
    fn in_a_very_wide_window_the_board_leaves_the_line_at_the_foot_its_room(
        cx: &mut TestAppContext,
    ) {
        let (_, mut window) = open(cx, 2560.);
        let board = window.debug_bounds("board").expect("it is drawn");
        assert!(board.bottom() < px(800. - 80.), "{board:?}");
    }

    #[saseon::test]
    fn a_desk_follows_the_preset_without_losing_the_selection(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 390.);
        click(&mut window, "surface");
        for preset in [
            Preset::Minimal,
            Preset::Fluent,
            Preset::Brutalist,
            Preset::Industrial,
            Preset::Neural,
        ] {
            window.update(|_, cx| preset.sheet().install(cx));
            window.run_until_parked();
            let board = window.debug_bounds("board").expect("board");
            // A plate cell is 4:3 and a dot cell is 32:28. The desk has three of each axis.
            let ratio = if matches!(preset, Preset::Industrial | Preset::Neural) {
                32. / 28.
            } else {
                4. / 3.
            };
            assert!(
                (board.size.height * ratio - board.size.width).abs() < px(2.),
                "{preset:?} {board:?}"
            );
            assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 3);
            let piece = window.debug_bounds("surface").expect("selected monitor");
            assert!(piece.bottom() <= board.bottom() && piece.right() <= board.right());
        }
    }

    #[saseon::test]
    fn a_narrow_window_shows_the_board_between_power_and_devices(cx: &mut TestAppContext) {
        let (desk, mut window) = open(cx, 390.);
        let bounds =
            |window: &mut VisualTestContext, id| window.debug_bounds(id).expect("it is drawn");
        let plate = bounds(&mut window, "this");
        let board = bounds(&mut window, "board");
        assert!(plate.right() <= px(390.) && board.right() <= px(390.));
        let row = bounds(&mut window, "row-desk-pc");
        assert!(window.debug_bounds("board-join-1-1-right").is_none());
        assert!(a11y_tree(&mut window).contains("Latency, 3 ms"));
        assert!(plate.bottom() < board.top());
        assert!(
            board.size.height >= px(200.) && board.bottom() < px(800.),
            "{board:?}"
        );
        assert!(board.bottom() < row.top());
        click(&mut window, "surface");
        assert_eq!(desk.read_with(&window, |desk, _| desk.chosen), 3);
    }
}
