//! Passive input and paint log for the desktop gallery. Only the other window is notified.
use std::collections::{BTreeMap, VecDeque};

use saseon::{
    ActiveTheme as _,
    a11y::static_text,
    button::Button,
    label::Label,
    test::{ControlEvent, ControlTrace, hex},
    theme::MONO,
};
use saseon::{
    App, AppContext as _, Bounds, Context, Div, Entity, Global, Hsla, InteractiveElement as _,
    IntoElement, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Point, Quad, Render, ScrollEvent, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, TaskExt as _, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions,
    canvas, div, point, px, size,
};

const ROW_HEIGHT: f32 = 20.;
const LIMIT: usize = 100;

struct Inspector {
    window: WindowHandle<Log>,
    log: Entity<Log>,
}
impl Global for Inspector {}

pub(super) fn install(window: &Window, cx: &mut App) {
    let main = window.window_handle().window_id();
    cx.on_window_closed(move |cx, id| {
        if cx
            .try_global::<Inspector>()
            .is_some_and(|i| i.window.window_id() == id)
        {
            cx.remove_global::<Inspector>();
            cx.remove_global::<ControlTrace>();
        }
    })
    .detach();
    cx.intercept_keystrokes(move |event, window, cx| {
        let key = &event.keystroke;
        if window.window_handle().window_id() == main
            && matches!(key.key.as_str(), "enter" | "space" | "tab" | "escape")
            && let Some(inspector) = cx.try_global::<Inspector>()
        {
            inspector
                .log
                .clone()
                .update(cx, |log, cx| log.record("KEY", &key.key, cx));
        }
        if key.key == "d" && key.modifiers.shift && key.modifiers.platform {
            if let Some(inspector) = cx.try_global::<Inspector>() {
                let handle = inspector.window;
                cx.defer(move |cx| {
                    let _ = handle.update(cx, |_, w, _| w.remove_window());
                });
            } else if window.window_handle().window_id() == main {
                open(window, cx);
            }
            cx.stop_propagation();
        }
    })
    .detach();
    window.defer(cx, open);
}

fn open(window: &mut Window, cx: &mut App) {
    let host = window.bounds();
    let size = size(px(424.), px(620.));
    let right = host.right() + px(8.);
    let x = window.display(cx).map_or(right, |display| {
        let screen = display.bounds();
        if right + size.width <= screen.right() {
            right
        } else {
            (host.left() - size.width - px(8.)).max(screen.left())
        }
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(x, host.top()),
            size,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some("Saseon · Event trace".into()),
            ..Default::default()
        }),
        focus: false,
        ..Default::default()
    };
    let main = window.window_handle();
    cx.open_window(options, move |inspector, cx| {
        let log = cx.new(|_| Log::default());
        let handle = inspector
            .window_handle()
            .downcast::<Log>()
            .expect("the inspector is rooted in Log");
        let _ = main.update(cx, |_, host, cx| {
            attach(host, cx, log.clone());
            cx.set_global(Inspector {
                window: handle,
                log: log.clone(),
            });
            host.refresh();
        });
        log
    })
    .detach_and_log_err(cx);
}

fn attach(window: &Window, cx: &mut App, log: Entity<Log>) {
    cx.set_global(ControlTrace::new(window, move |event, cx| {
        log.update(cx, |log, cx| match event {
            ControlEvent::Paint {
                name,
                bounds,
                clip,
                focused,
            } => {
                log.next.insert(
                    name,
                    Target {
                        bounds,
                        clip,
                        focused,
                    },
                );
            }
            ControlEvent::Activate(name) => log.record("ACTION", name, cx),
            // What a later saseon reports, which the log does not show yet.
            _ => {}
        });
    }));
}

#[derive(Clone, Copy)]
struct Target {
    bounds: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    focused: bool,
}

#[derive(Default)]
struct Log {
    next: BTreeMap<String, Target>,
    targets: BTreeMap<String, Target>,
    fills: BTreeMap<String, Option<Hsla>>,
    inside: Vec<String>,
    lines: VecDeque<String>,
    scroll: ScrollHandle,
    seq: usize,
    pending: bool,
}

impl Log {
    fn record(&mut self, kind: &str, message: impl std::fmt::Display, cx: &mut Context<Self>) {
        if matches!(
            kind,
            "ENTER" | "LEAVE" | "EXIT" | "DOWN" | "UP" | "SCROLL" | "KEY" | "ACTION"
        ) {
            self.pending = true;
        }
        self.seq += 1;
        let time = jiff::Zoned::now().strftime("%H:%M:%S%.3f").to_string();
        self.lines
            .push_front(format!("{time} {:04} {kind:<7} {message}", self.seq));
        self.lines.truncate(LIMIT);
        // Follow at the top. Otherwise keep the same entry at the same pixel
        // while it is still in the bounded history.
        let offset = self.scroll.offset();
        if offset.y < px(0.) {
            self.scroll
                .set_offset(point(offset.x, offset.y - px(ROW_HEIGHT)));
        }
        cx.notify();
    }

    fn latest(&self, cx: &mut Context<Self>) {
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.lines.clear();
        self.seq = 0;
        self.pending = false;
        self.latest(cx);
    }

    fn pointer(&mut self, pos: Option<Point<Pixels>>, event: &str, cx: &mut Context<Self>) {
        let inside: Vec<_> = self
            .targets
            .iter()
            .filter(|(_, t)| pos.is_some_and(|p| t.bounds.contains(&p) && t.clip.contains(&p)))
            .map(|(name, _)| name.clone())
            .collect();
        let old = std::mem::replace(&mut self.inside, inside.clone());
        for name in old.iter().filter(|name| !inside.contains(name)) {
            self.record("LEAVE", name.clone(), cx);
        }
        for name in inside.iter().filter(|name| !old.contains(name)) {
            self.record("ENTER", name.clone(), cx);
        }
        if !event.is_empty() {
            self.record(
                event,
                if inside.is_empty() {
                    "background".into()
                } else {
                    inside.join(" + ")
                },
                cx,
            );
        }
    }

    fn finish(&mut self, window: &Window, cx: &mut Context<Self>) {
        let quads = window.painted_quads();
        if std::mem::take(&mut self.pending) {
            let region = if self.inside.is_empty() {
                "background".to_owned()
            } else {
                self.inside.join(" + ")
            };
            self.record("PAINT", region, cx);
        }
        let targets = std::mem::take(&mut self.next);
        let mut fills = BTreeMap::new();
        for (name, target) in &targets {
            let fill = target.fill(&quads, window.scale_factor());
            let previous = self.fills.get(name).copied().flatten();
            if previous != fill && (self.fills.contains_key(name) || name == "header") {
                let colour = |value: Option<Hsla>| value.map_or_else(|| "none".into(), hex);
                self.record(
                    "FILL",
                    format!("{name} {} > {}", colour(previous), colour(fill)),
                    cx,
                );
            }
            fills.insert(name.clone(), fill);
        }
        let focused = |items: &BTreeMap<String, Target>| {
            items
                .iter()
                .find(|(_, t)| t.focused)
                .map(|(name, _)| name.clone())
        };
        let old = focused(&self.targets);
        let new = focused(&targets);
        if old != new {
            if let Some(name) = old {
                self.record("BLUR", name, cx);
            }
            if let Some(name) = new {
                self.record("FOCUS", name, cx);
            }
        }
        self.targets = targets;
        self.fills = fills;
    }
}

impl Target {
    fn fill(self, quads: &[Quad], scale: f32) -> Option<Hsla> {
        // Markers occupy the padding box. Match the full surface across its 1px
        // border and device-pixel rounding. A glyph, border or parent cannot qualify.
        let bounds = self.bounds.scale(scale);
        let near =
            |a: saseon::ScaledPixels, b: saseon::ScaledPixels| (a.0 - b.0).abs() <= scale + 0.6;
        quads
            .iter()
            .rev()
            .find(|q| {
                q.content_mask.bounds.contains(&bounds.center())
                    && near(q.bounds.left(), bounds.left())
                    && near(q.bounds.right(), bounds.right())
                    && near(q.bounds.top(), bounds.top())
                    && near(q.bounds.bottom(), bounds.bottom())
            })
            .and_then(|q| q.background.as_solid())
    }
}

impl Render for Log {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let fill = |id| {
            self.fills
                .get(id)
                .copied()
                .flatten()
                .map_or_else(|| "—".into(), hex)
        };
        let header = format!("HEADER {}", fill("header"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.ground())
            .text_color(theme.ink())
            .font_family(MONO)
            .text_size(px(12.))
            .line_height(px(20.))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(14.))
                    .bg(theme.panel())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap(px(6.))
                            .child(static_text(
                                "trace-heading",
                                "Newest first, local time",
                                Label::micro("NEWEST FIRST"),
                            ))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.))
                                    .child(
                                        Button::new("trace-latest")
                                            .label("Latest")
                                            .on_click(cx.listener(|log, _, _, cx| log.latest(cx))),
                                    )
                                    .child(
                                        Button::new("trace-clear")
                                            .label("Clear")
                                            .on_click(cx.listener(|log, _, _, cx| log.clear(cx))),
                                    ),
                            ),
                    )
                    .child(static_text("fills", header.clone(), div().child(header))),
            )
            .child(
                div()
                    .id("trace-history")
                    .debug_selector(|| "history".to_owned())
                    .flex_1()
                    .min_h_0()
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .text_size(px(11.))
                    .line_height(px(ROW_HEIGHT))
                    .p(px(14.))
                    .children(self.lines.iter().enumerate().map(|(index, line)| {
                        static_text(
                            ("event", index),
                            line.clone(),
                            div()
                                .h(px(ROW_HEIGHT))
                                .whitespace_nowrap()
                                .child(line.clone()),
                        )
                    })),
            )
    }
}

pub(super) fn observe_frame(window: &Window, cx: &mut App) {
    if let Some(inspector) = cx.try_global::<Inspector>() {
        let log = inspector.log.clone();
        window.defer(cx, move |w, cx| log.update(cx, |log, cx| log.finish(w, cx)));
    }
}

fn input(pos: Option<Point<Pixels>>, kind: &str, cx: &mut App) {
    if let Some(inspector) = cx.try_global::<Inspector>() {
        inspector
            .log
            .clone()
            .update(cx, |log, cx| log.pointer(pos, kind, cx));
    }
}

pub(super) fn listen(root: Div, cx: &App) -> Div {
    if !cx.has_global::<Inspector>() {
        return root;
    }
    root.child(
        canvas(
            |_, _, _| (),
            |_, (), w, _| {
                w.on_mouse_event(|e: &MouseMoveEvent, phase, _, cx| {
                    if phase.capture() {
                        input(Some(e.position), "", cx);
                    }
                });
                w.on_mouse_event(|_: &MouseExitEvent, phase, _, cx| {
                    if phase.capture() {
                        input(None, "EXIT", cx);
                    }
                });
                w.on_mouse_event(|e: &MouseDownEvent, phase, _, cx| {
                    if phase.capture() {
                        input(Some(e.position), "DOWN", cx);
                    }
                });
                w.on_mouse_event(|e: &MouseUpEvent, phase, _, cx| {
                    if phase.capture() {
                        input(Some(e.position), "UP", cx);
                    }
                });
                w.on_mouse_event(|e: &ScrollEvent, phase, _, cx| {
                    if phase.capture() {
                        input(Some(e.position), "SCROLL", cx);
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WINDOW, gallery::Gallery};
    use saseon::test as snap;
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{Modifiers, TestAppContext, VisualTestContext};

    #[saseon::test]
    fn trace_records_actual_input_and_paint_in_separate_windows(cx: &mut TestAppContext) {
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        cx.update(|cx| cx.set_global(theme));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|w, cx| {
            install(w, cx);
            Gallery::new()
        });
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        let log = window.update(|_, cx| cx.global::<Inspector>().log.clone());
        for (x, y) in [(480., 100.), (480., 46.), (480., 100.), (225., 180.)] {
            window.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
            window.run_until_parked();
        }
        log.read_with(window, |log, _| {
            let events = log.lines.iter().cloned().collect::<Vec<_>>().join("\n");
            assert!(events.contains("ENTER   header"), "{events}");
            assert!(events.contains("header #ffffff > #f4f0ea"), "{events}");
            assert!(events.contains("header #f4f0ea > #ffffff"), "{events}");
        });
        // The tools are on the page of examples.
        let tab = window
            .debug_bounds("pages-tab-1")
            .expect("the tab is visible")
            .center();
        window.simulate_click(tab, Modifiers::none());
        window.run_until_parked();
        // Wait for the destination to come fully into the viewport before aiming at its tool.
        window
            .executor()
            .advance_clock(saseon::motion::Pace::Slide.duration());
        window.update(snap::TestWindowExt::render_frame);
        window.run_until_parked();
        let at = window
            .debug_bounds("target")
            .expect("tool is visible")
            .center();
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        log.read_with(window, |log, _| {
            let events = log.lines.iter().cloned().collect::<Vec<_>>().join("\n");
            assert!(events.contains("ACTION  target"), "{events}");
            assert!(events.contains("FOCUS   target"), "{events}");
        });
        let handle = window.update(|_, cx| cx.global::<Inspector>().window);
        let mut trace = VisualTestContext::from_window(handle.into(), &window.cx);
        trace.simulate_resize(size(px(424.), px(620.)));
        trace.run_until_parked();
        // Keep the timestamp shape in the snapshot without depending on the wall clock.
        let mut tree = snap::a11y_tree(&mut trace);
        log.read_with(window, |log, _| {
            for line in &log.lines {
                let stamp = &line[..12];
                assert!(jiff::civil::Time::strptime("%H:%M:%S%.3f", stamp).is_ok());
                tree = tree.replace(stamp, "12:34:56.789");
            }
        });
        insta::assert_snapshot!(
            "trace",
            format!(
                "{}\n{}",
                tree,
                snap::boxes(&mut trace, &["trace-latest", "trace-clear", "history"])
            )
        );
        // Exercise both controls after prepending enough entries to scroll.
        log.update(&mut trace, |log, cx| {
            for n in 0..LIMIT {
                log.record("TEST", n, cx);
            }
        });
        trace.run_until_parked();
        let scroll = log.read_with(&trace, |log, _| log.scroll.clone());
        assert_eq!(scroll.offset().y, px(0.));
        scroll.set_offset(point(px(0.), px(-72.)));
        log.update(&mut trace, |log, cx| log.record("TEST", "new", cx));
        trace.run_until_parked();
        assert_eq!(scroll.offset().y, px(-72. - ROW_HEIGHT));
        let click = |trace: &mut VisualTestContext, id| {
            let at = trace
                .debug_bounds(id)
                .expect("fixed trace control")
                .center();
            trace.simulate_click(at, Modifiers::none());
            trace.run_until_parked();
        };
        click(&mut trace, "trace-latest");
        assert_eq!(scroll.offset().y, px(0.));
        log.read_with(&trace, |log, _| {
            assert_eq!(log.lines.len(), LIMIT);
            assert!(log.lines[0].ends_with("new"));
        });
        click(&mut trace, "trace-clear");
        log.read_with(&trace, |log, _| {
            assert!(log.lines.is_empty());
            assert_eq!(log.seq, 0);
            assert!(log.fills.contains_key("header"));
        });
        window.simulate_mouse_move(point(px(480.), px(35.)), None, Modifiers::none());
        window.run_until_parked();
        log.read_with(window, |log, _| {
            assert!(log.lines.back().is_some_and(|line| line.contains("0001 ")));
        });
        window.simulate_event(MouseExitEvent {
            position: point(px(480.), px(-1.)),
            ..Default::default()
        });
        window.run_until_parked();
        log.read_with(window, |log, _| {
            assert_eq!(log.fills["header"], Some(theme.panel()));
            assert!(log.lines.iter().any(|line| line.contains("EXIT ")));
            assert!(log.lines.iter().any(|line| line.contains("LEAVE   header")));
        });
        window.simulate_keystrokes("cmd-shift-d");
        window.run_until_parked();
        assert!(!window.update(|_, cx| cx.has_global::<ControlTrace>()));
        window.simulate_keystrokes("cmd-shift-d");
        window.run_until_parked();
        assert!(window.update(|_, cx| cx.has_global::<ControlTrace>()));
    }

    #[test]
    fn trace_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = snap::SceneTest::new(saseon::assets::Assets);
            scene
                .app()
                .update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
            let theme = Theme::new(&Scheme::SASEON, look);
            scene.app().update(|cx| cx.set_global(theme));
            let frame = scene.draw(size(px(424.), px(620.)), |_, cx| {
                cx.new(|_| Log {
                    fills: BTreeMap::from([("header".into(), Some(theme.panel2()))]),
                    lines: VecDeque::from([
                        format!(
                            "12:34:56.789 0003 FILL    header {} > {}",
                            hex(theme.panel()),
                            hex(theme.panel2())
                        ),
                        "12:34:56.789 0002 PAINT   header".into(),
                        "12:34:56.789 0001 ENTER   header".into(),
                    ]),
                    ..Default::default()
                })
            });
            insta::assert_snapshot!(format!("trace_{name}"), frame);
        }
    }
}
