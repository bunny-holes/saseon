//! Motion: the easing of the web draft's transitions, and the system's Reduce Motion, which every part follows.
//!
//! Every part that moves (a tip fading in, the new ring sweeping out) moves through GPUI's `with_animation`, which
//! stands still while `App::reduce_motion` is set: a one-shot motion shows its end at once and a repeating one its
//! start, and no frame is asked for. [`follow_system`] sets it from the system and keeps it set as the system's
//! setting changes. An app's own motion, a value it moves on a timer, asks `App::reduce_motion` and jumps to its end.

use gpui::App;

/// Follows the system's Reduce Motion: sets `App::reduce_motion` from it now, and again each time it changes on macOS
/// and iOS, drawing every window again. On Windows it reads "Animation effects" at the call. On Linux and Android it
/// reads nothing and leaves it off; on Linux the behaviour layer [`crate::init`] starts follows the desktop portal's
/// `reduced-motion` instead, from its first answer, which comes a moment after the call, and as it changes. An app
/// calls it once, at start, after `init`; a test sets `App::set_reduce_motion` itself.
pub fn follow_system(cx: &mut App) {
    cx.set_reduce_motion(system::reduces_motion());
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        use futures::StreamExt as _;

        let (changed, mut heard) = futures::channel::mpsc::unbounded();
        let watch = saseon_os::watch_reduce_motion(move || {
            // The app may be gone, with the receiver.
            let _ = changed.unbounded_send(());
        });
        cx.spawn(async move |cx| {
            let _watch = watch;
            while heard.next().await.is_some() {
                cx.update(|cx| cx.set_reduce_motion(system::reduces_motion()));
            }
        })
        .detach();
    }
}

/// What the system says of Reduce Motion.
mod system {
    /// Whether the system asks for less motion: Reduce Motion on macOS and iOS, "Animation effects" off on Windows.
    #[cfg(target_os = "macos")]
    pub(super) fn reduces_motion() -> bool {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }

    #[cfg(target_os = "ios")]
    pub(super) fn reduces_motion() -> bool {
        objc2_ui_kit::UIAccessibilityIsReduceMotionEnabled()
    }

    #[cfg(windows)]
    pub(super) fn reduces_motion() -> bool {
        saseon_os::animates().is_some_and(|animates| !animates)
    }

    #[cfg(not(any(target_os = "macos", target_os = "ios", windows)))]
    pub(super) fn reduces_motion() -> bool {
        false
    }
}

/// CSS `ease`, that is cubic-bezier(0.25, 0.1, 0.25, 1): GPUI has no such curve, and the draft's notice moves along it.
pub fn ease(t: f32) -> f32 {
    cubic_bezier(t, [0.25, 0.1, 0.25, 1.])
}

/// CSS `ease-out`, that is cubic-bezier(0, 0, 0.58, 1): the draft's `sweep` of a new ring follows it.
pub fn ease_out(t: f32) -> f32 {
    cubic_bezier(t, [0., 0., 0.58, 1.])
}

/// CSS `ease-in-out`, that is cubic-bezier(0.42, 0, 0.58, 1): what each stretch of the draft's `nudge` runs along.
pub fn ease_in_out(t: f32) -> f32 {
    cubic_bezier(t, [0.42, 0., 0.58, 1.])
}

/// Tailwind's default transition curve, cubic-bezier(0.4, 0, 0.2, 1): what the draft's `transition-opacity` runs along,
/// so a `Tip` fades in on it.
pub fn standard(t: f32) -> f32 {
    cubic_bezier(t, [0.4, 0., 0.2, 1.])
}

/// The CSS `cubic-bezier(x1, y1, x2, y2)` timing function: the progress `t` of the time gives the progress of the value.
fn cubic_bezier(t: f32, [x1, y1, x2, y2]: [f32; 4]) -> f32 {
    // One coordinate of the curve at parameter `s`, whose end points are 0 and 1.
    fn bezier(s: f32, p1: f32, p2: f32) -> f32 {
        let u = 1. - s;
        3. * u * u * s * p1 + 3. * u * s * s * p2 + s * s * s
    }

    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }
    // x grows with the parameter, so halving the range finds the parameter whose x is `t`; y there is the answer.
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..24 {
        let middle = low.midpoint(high);
        if bezier(middle, x1, x2) < t {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(low.midpoint(high), y1, y2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_the_tailwind_curve_at_its_middle() {
        assert!((standard(0.5) - 0.77556).abs() < 0.001);
        assert!((standard(0.25) - 0.23659).abs() < 0.001);
    }

    #[test]
    fn ease_out_is_the_css_curve_at_its_middle() {
        assert!((ease_out(0.5) - 0.68464).abs() < 0.001);
        assert!((ease_out(0.25) - 0.37814).abs() < 0.001);
    }

    #[test]
    fn ease_in_out_is_the_css_curve_at_its_quarter_and_middle() {
        assert!((ease_in_out(0.25) - 0.12915).abs() < 0.001);
        assert!((ease_in_out(0.5) - 0.5).abs() < 0.001);
        assert_eq!(ease_in_out(0.), 0.);
        assert_eq!(ease_in_out(1.), 1.);
    }

    #[test]
    fn ease_starts_at_zero_and_ends_at_one() {
        assert_eq!(ease(0.), 0.);
        assert_eq!(ease(1.), 1.);
    }

    #[test]
    fn ease_is_the_css_curve_at_its_middle() {
        assert!((ease(0.5) - 0.8024).abs() < 0.001);
    }
}
