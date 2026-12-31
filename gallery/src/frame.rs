//! The gallery's window on a desktop: a strip at the foot that keeps the gallery out of the bottom left cut. saseon draws
//! the window's edge round it and the title strip with its keys above it. A phone and a browser draw the gallery with no
//! frame.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use saseon::ActiveTheme as _;
use saseon::window_border::WINDOW_CUT;
use saseon::{
    AnyView, Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _,
    Subscription, Window, div, px,
};

/// The gallery, or one part alone, above the foot of saseon's frame.
pub(crate) struct Framed {
    gallery: AnyView,
    meter: Option<Meter>,
    _shortcut: Subscription,
}

impl Framed {
    /// `gallery` in the frame.
    pub(crate) fn new(gallery: AnyView, window: &Window, cx: &mut Context<Self>) -> Self {
        let id = window.window_handle().window_id();
        let frame = cx.weak_entity();
        let shortcut = cx.intercept_keystrokes(move |event, window, cx| {
            let key = &event.keystroke;
            if key.key.eq_ignore_ascii_case("f")
                && key.modifiers.shift
                && key.modifiers.secondary(cx)
                && key.modifiers.number_of_modifiers() == 2
                && window.window_handle().window_id() == id
            {
                let _ = frame.update(cx, |frame, cx| {
                    frame.meter = frame.meter.is_none().then(Meter::default);
                    cx.notify();
                });
                cx.stop_propagation();
            }
        });
        Self {
            gallery,
            meter: (std::env::var("SASEON_FPS").as_deref() == Ok("1")).then(Meter::default),
            _shortcut: shortcut,
        }
    }
}

impl Render for Framed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let reading = self.meter.as_mut().map(|meter| {
            let budget = window
                .refresh_interval(cx)
                .unwrap_or(Duration::from_secs_f64(1. / 60.));
            meter.record(Instant::now(), budget)
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().child(self.gallery.clone()))
            // The gallery paints its ground to its edges; this strip, the cut's height, holds the cut corner.
            .child(
                div()
                    .flex_none()
                    .h(px(WINDOW_CUT))
                    .border_t_1()
                    .border_color(theme.hair())
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .font_family(saseon::theme::MONO)
                    .text_size(px(12.))
                    .text_color(theme.ink())
                    .children(reading),
            )
    }
}

/// Sample the desktop view's render starts without requesting extra frames.
#[derive(Default)]
struct Meter {
    frames: VecDeque<Instant>,
    updated: Option<Instant>,
    label: SharedString,
}

impl Meter {
    fn record(&mut self, now: Instant, budget: Duration) -> SharedString {
        if self
            .frames
            .back()
            .is_some_and(|last| now.duration_since(*last) >= Duration::from_secs(1))
        {
            self.frames.clear();
            self.updated = None;
        }
        self.frames.push_back(now);
        while self
            .frames
            .front()
            .is_some_and(|first| now.duration_since(*first) > Duration::from_secs(1))
        {
            self.frames.pop_front();
        }
        if self
            .updated
            .is_some_and(|last| now.duration_since(last) < Duration::from_millis(200))
        {
            return self.label.clone();
        }
        self.updated = Some(now);
        let mut worst = Duration::ZERO;
        let mut slow = 0;
        let mut span = Duration::ZERO;
        for (a, b) in self.frames.iter().zip(self.frames.iter().skip(1)) {
            let gap = b.duration_since(*a);
            span += gap;
            worst = worst.max(gap);
            if gap > budget.mul_f64(1.5) {
                slow += 1;
            }
        }
        if span.is_zero() {
            self.label = "FPS —   Scroll to measure".into();
        } else {
            let fps = (self.frames.len() - 1) as f64 / span.as_secs_f64();
            let ms = worst.as_secs_f64() * 1000.;
            let threshold = budget.as_secs_f64() * 1500.;
            self.label =
                format!("{fps:.0} FPS   MAX {ms:.1} ms   SLOW {slow} (>{threshold:.1} ms)").into();
        }
        self.label.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[saseon::test]
    fn shortcut_toggles_the_footer(cx: &mut saseon::TestAppContext) {
        use saseon::theme::{Scheme, Theme, ThemeMode};
        use saseon::{AppContext as _, OperatingSystem, PlatformInfo, PlatformTarget};

        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        // The secondary modifier follows the runtime OS even when the title bar uses a different layout.
        for (os, shortcut, other) in [
            (OperatingSystem::Mac, "cmd-shift-f", "ctrl-shift-f"),
            (OperatingSystem::Windows, "ctrl-shift-f", "cmd-shift-f"),
            (OperatingSystem::Linux, "ctrl-shift-f", "cmd-shift-f"),
        ] {
            cx.set_platform_info(PlatformInfo {
                os,
                target: PlatformTarget::Native,
            });
            let (frame, window) = cx.add_window_view(|window, cx| {
                let gallery = cx.new(|_| crate::Gallery::new());
                Framed::new(gallery.into(), window, cx)
            });
            let visible = |window: &saseon::VisualTestContext| {
                frame.read_with(window, |frame, _| frame.meter.is_some())
            };
            let initial = visible(window);
            window.simulate_keystrokes(other);
            assert_eq!(visible(window), initial, "{os:?} ignores {other}");
            window.simulate_keystrokes(shortcut);
            assert_eq!(visible(window), !initial, "{os:?} toggles");
            window.simulate_keystrokes(shortcut);
            assert_eq!(visible(window), initial, "{os:?} restores");
        }
    }

    #[test]
    fn frame_rate_counts_intervals_and_resets_after_idle() {
        let mut meter = Meter::default();
        let start = Instant::now();
        let budget = Duration::from_millis(10);
        for step in 0..=18 {
            meter.record(start + budget * step, budget);
        }
        let sample = meter.record(start + budget * 20, budget);
        assert_eq!(sample.as_ref(), "95 FPS   MAX 20.0 ms   SLOW 1 (>15.0 ms)");
        let idle = meter.record(start + Duration::from_secs(2), budget);
        assert!(idle.contains("Scroll"));
    }
}
