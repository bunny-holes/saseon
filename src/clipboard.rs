//! A button that copies a value to the clipboard, and says so for two seconds.

use std::rc::Rc;
use std::time::Duration;

use gpui::{App, ClipboardItem, ElementId, IntoElement, RenderOnce, SharedString, Window};

use crate::button::{Button, ButtonVariants as _};
use crate::icon::IconName;
use crate::{Sizable, component::Size};

/// How long the button shows a check after a copy.
const COPIED: Duration = Duration::from_secs(2);

/// What gives the value at the press.
type ValueFn = Rc<dyn Fn(&mut Window, &mut App) -> SharedString>;
/// What is told the value copied.
type OnCopied = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A ghost button with a copy icon, GPUI Kit's `Clipboard`: a press writes [`Self::value`] (or what [`Self::value_fn`]
/// gives then) to the clipboard, and the icon is a check for two seconds after, while another press does nothing. It is
/// read as "Copy" unless told, and takes a visible label with [`Self::label`]; extra small unless sized.
#[derive(IntoElement)]
pub struct Clipboard {
    id: ElementId,
    value: SharedString,
    value_fn: Option<ValueFn>,
    on_copied: Option<OnCopied>,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    size: Size,
}

/// Whether the button copied less than two seconds ago.
#[derive(Default)]
struct Copied(bool);

impl Clipboard {
    /// A button that copies nothing until given a value.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: SharedString::default(),
            value_fn: None,
            on_copied: None,
            label: None,
            tooltip: None,
            accessibility_label: None,
            size: Size::XSmall,
        }
    }

    /// Words after the icon.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The tip under the pointer; its name unless told.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// What a screen reader reads for it; "Copy" unless told, or its label.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The text a press copies.
    #[must_use]
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Asked for the text at the press, in place of [`Self::value`]: for a value that changes, or costs to make.
    #[must_use]
    pub fn value_fn(
        mut self,
        value: impl Fn(&mut Window, &mut App) -> SharedString + 'static,
    ) -> Self {
        self.value_fn = Some(Rc::new(value));
        self
    }

    /// Told the text a press copied.
    #[must_use]
    pub fn on_copied(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copied = Some(Rc::new(handler));
        self
    }
}

/// The size of its button.
impl Sizable for Clipboard {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Clipboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let copied = window.use_keyed_state(self.id.clone(), cx, |_, _| Copied::default());
        let shown = copied.read(cx).0;
        let icon = if shown {
            IconName::Check
        } else {
            IconName::Copy
        };
        let name = self
            .accessibility_label
            .clone()
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| "Copy".into());
        let mut button = match self.label {
            Some(label) => Button::new(self.id).label(label).icon(icon),
            None => Button::icon_only(self.id, icon, name.clone()),
        };
        if let Some(tip) = self.tooltip {
            button = button.tooltip(tip);
        }
        let (value, value_fn, on_copied) = (self.value, self.value_fn, self.on_copied);
        button
            .ghost()
            .with_size(self.size)
            .accessibility_label(name)
            .on_click(move |_, window, cx| {
                if copied.read(cx).0 {
                    return;
                }
                cx.stop_propagation();
                let value = value_fn
                    .as_ref()
                    .map_or_else(|| value.clone(), |value| value(window, cx));
                cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                copied.update(cx, |copied, cx| {
                    copied.0 = true;
                    cx.notify();
                });
                let copied = copied.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(COPIED).await;
                    copied.update(cx, |copied, cx| {
                        copied.0 = false;
                        cx.notify();
                    });
                })
                .detach();
                if let Some(on_copied) = &on_copied {
                    on_copied(value, window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{
        Context, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, div, px,
    };

    use super::*;
    use crate::theme::{ActiveTheme as _, Scheme, Theme, ThemeMode};

    struct Probe {
        heard: Rc<RefCell<Vec<SharedString>>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let heard = self.heard.clone();
            div()
                .size_full()
                .p(px(8.))
                .flex()
                .gap(px(8.))
                .bg(cx.theme().panel())
                .child(
                    Clipboard::new("copy")
                        .value("cargo add saseon")
                        .on_copied(move |value, _, _| heard.borrow_mut().push(value)),
                )
                .child(Clipboard::new("copy-labelled").label("Copy link").small())
        }
    }

    crate::test::states!(
        |_, _| Probe {
            heard: Rc::default()
        },
        (200., 48.),
        ["copy", "copy-labelled"]
    );

    #[gpui::test]
    fn a_press_copies_and_shows_a_check_for_a_while(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let heard: Rc<RefCell<Vec<SharedString>>> = Rc::default();
        let held = heard.clone();
        let (_, mut window) = crate::test::open(cx, move |_, _| Probe { heard: held });
        window.run_until_parked();
        let button = window.debug_bounds("copy").expect("drawn").center();
        window.simulate_click(button, Modifiers::none());
        window.run_until_parked();
        window.simulate_click(button, Modifiers::none());
        window.run_until_parked();
        assert_eq!(
            *heard.borrow(),
            ["cargo add saseon"],
            "the second press is too soon"
        );
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("cargo add saseon")
        );
        cx.executor().advance_clock(COPIED);
        window.run_until_parked();
        window.simulate_click(button, Modifiers::none());
        window.run_until_parked();
        assert_eq!(heard.borrow().len(), 2);
    }
}
