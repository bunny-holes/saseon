//! A command that asks first: a press arms it and shows what a second press will do, and only that second press runs
//! it. Escape, a press elsewhere, the focus leaving and the command being disabled let it go. A button keeps one
//! [`Guard`] in its state; what it shows while armed is the design's.

use gpui::SharedString;

/// Whether a guarded command is armed, and for which label: kept between frames in the state of the control that
/// guards it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Guard {
    armed: Option<SharedString>,
}

impl Guard {
    /// Whether the guard stays armed this frame, letting it go unless the command is `guarded`, can run (`enabled`),
    /// has the focus and was armed for the same `label`: a label that changed is another command.
    pub fn keep(
        &mut self,
        guarded: bool,
        enabled: bool,
        focused: bool,
        label: &SharedString,
    ) -> bool {
        if !guarded || !enabled || !focused || self.armed.as_ref() != Some(label) {
            self.armed = None;
        }
        self.armed.is_some()
    }

    /// A press on the command, which was `armed` as the frame drew it: the second press of an armed guard lets it go and
    /// says to run the command; any other arms it for `label` and says to wait.
    pub fn press(&mut self, armed: bool, label: SharedString) -> bool {
        if armed && self.armed.take().is_some() {
            true
        } else {
            self.armed = Some(label);
            false
        }
    }

    /// Lets the guard go, as Escape or a press elsewhere does.
    pub fn disarm(&mut self) {
        self.armed = None;
    }

    /// Whether it is armed.
    pub fn is_armed(&self) -> bool {
        self.armed.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_press_runs_and_anything_else_lets_go() {
        let label = SharedString::from("Forget");
        let mut guard = Guard::default();
        let armed = guard.keep(true, true, true, &label);
        assert!(!guard.press(armed, label.clone()));
        assert!(guard.keep(true, true, true, &label));
        assert!(guard.press(true, label.clone()));
        assert!(!guard.is_armed());

        guard.press(false, label.clone());
        assert!(!guard.keep(true, true, false, &label), "the focus left");
        guard.press(false, label.clone());
        assert!(
            !guard.keep(true, true, true, &"Other".into()),
            "another label"
        );
        guard.press(false, label.clone());
        guard.disarm();
        assert!(!guard.keep(true, true, true, &label));
    }
}
