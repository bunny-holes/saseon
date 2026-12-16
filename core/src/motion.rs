//! The system's Reduce Motion, which every part follows.
//!
//! Every part that moves (a tip fading in, the new ring sweeping out) moves through GPUI's `with_animation`, which
//! stands still while `App::reduce_motion` is set: a one-shot motion shows its end at once and a repeating one its
//! start, and no frame is asked for. The behaviour layer that [`crate::init`] starts sets it from the system
//! (`gpui_base::apply_system_reduce_motion`), and [`follow_system_reduce_motion`] keeps it set as the system's setting
//! changes where that layer does not. An app's own motion, a value it moves on a timer, asks `App::reduce_motion` and
//! jumps to its end.

use gpui::App;

/// Keeps `App::reduce_motion` with the system's Reduce Motion where the behaviour layer does not, drawing every window
/// again when it changes. The layer reads it once when [`crate::init`] starts it on macOS and Windows, and follows the
/// desktop portal's `reduced-motion` on Linux, from its first answer, which comes a moment after `init`, and as it
/// changes. On top of that:
///
/// - macOS: each time the setting changes, the layer reads it again (`gpui_base::apply_system_reduce_motion`).
/// - iOS, which the layer does not read: Reduce Motion is read now and each time it changes.
/// - Windows, Linux, Android and the web: nothing more.
///
/// An app calls it once, at start, after `init`; a test sets `App::set_reduce_motion` itself.
pub fn follow_system_reduce_motion(cx: &mut App) {
    #[cfg(target_os = "ios")]
    cx.set_reduce_motion(objc2_ui_kit::UIAccessibilityIsReduceMotionEnabled());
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
                cx.update(|cx| {
                    #[cfg(target_os = "macos")]
                    gpui_base::apply_system_reduce_motion(cx);
                    #[cfg(target_os = "ios")]
                    cx.set_reduce_motion(objc2_ui_kit::UIAccessibilityIsReduceMotionEnabled());
                });
            }
        })
        .detach();
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    let _ = cx;
}
