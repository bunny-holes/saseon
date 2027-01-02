//! The parts a dialog's body is made of, as GPUI Kit names them: a header with its title and description, the content,
//! the footer, and the wrappers that close the dialog or run its OK.

use gpui::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
};
use gpui_base::StyledExt as _;

use crate::button::Button;
use crate::keys::{Cancel, Confirm};
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};

/// Implements `ParentElement` and `Styled` for a part that holds children and a style.
macro_rules! holder {
    ($part:ident) => {
        impl ParentElement for $part {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $part {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl Default for $part {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

/// GPUI Kit's `DialogContent`: what a [`super::Dialog::content`] builder fills, its parts one under another.
#[derive(IntoElement)]
pub struct DialogContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogContent {
    /// Empty content.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

holder!(DialogContent);

impl RenderOnce for DialogContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(unit(12.))
            .w_full()
            .flex_1()
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// GPUI Kit's `DialogHeader`: a [`DialogTitle`] and a [`DialogDescription`], one under the other.
#[derive(IntoElement)]
pub struct DialogHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogHeader {
    /// An empty header.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

holder!(DialogHeader);

impl RenderOnce for DialogHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(unit(4.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// GPUI Kit's `DialogTitle`: the dialog's title in the title step and the ink.
#[derive(IntoElement)]
pub struct DialogTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogTitle {
    /// An empty title.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

holder!(DialogTitle);

impl RenderOnce for DialogTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        gpui_base::DialogTitle::new()
            .step(Step::Title)
            .tone(Tone::Ink, &theme)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// GPUI Kit's `DialogDescription`: what the dialog is about, small and muted.
#[derive(IntoElement)]
pub struct DialogDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogDescription {
    /// An empty description.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

holder!(DialogDescription);

impl RenderOnce for DialogDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        gpui_base::DialogDescription::new()
            .step(Step::Small)
            .tone(Tone::Muted, &theme)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// GPUI Kit's `DialogFooter`: the dialog's commands in a row at its end.
#[derive(IntoElement)]
pub struct DialogFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogFooter {
    /// An empty footer.
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

holder!(DialogFooter);

impl RenderOnce for DialogFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .justify_end()
            .flex_wrap()
            .gap(unit(8.))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// GPUI Kit's `DialogFooterButton`: whether a footer's button cancels the dialog or runs its OK.
pub trait DialogFooterButton {
    /// Whether it cancels the dialog.
    fn is_cancel(&self) -> bool {
        false
    }

    /// Whether it runs the dialog's OK.
    fn is_action(&self) -> bool {
        false
    }
}

/// A node out of the flow that takes no focus of its own: an action dispatched from it reaches the dialog it stands
/// in, whatever holds the focus.
fn anchor(id: &'static str, window: &mut Window, cx: &mut App) -> (gpui::FocusHandle, Div) {
    let anchor = window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let node = div().absolute().size_0().track_focus(&anchor);
    (anchor, node)
}

/// GPUI Kit's `DialogClose`: what it holds cancels the dialog when pressed, as Escape does.
#[derive(IntoElement)]
pub struct DialogClose {
    children: Vec<AnyElement>,
    trigger: Option<Box<dyn FnOnce(Button) -> AnyElement>>,
}

impl DialogClose {
    /// An empty wrapper.
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            trigger: None,
        }
    }

    /// A button that cancels the dialog, named "Close", drawn as `build` makes it from saseon's.
    #[must_use]
    pub fn trigger<E: IntoElement>(mut self, build: impl FnOnce(Button) -> E + 'static) -> Self {
        self.trigger = Some(Box::new(move |button| build(button).into_any_element()));
        self
    }
}

impl Default for DialogClose {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for DialogClose {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogClose {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (anchor, node) = anchor("dialog-close-anchor", window, cx);
        let trigger = self.trigger.map(|build| {
            let anchor = anchor.clone();
            build(
                Button::new("close")
                    .label(SharedString::new_static("Close"))
                    .on_click(move |_, window, cx| anchor.dispatch_action(&Cancel, window, cx)),
            )
        });
        let wrapper = div().id("dialog-close").child(node).children(trigger);
        if self.children.is_empty() {
            wrapper
        } else {
            wrapper
                .on_click(move |_, window, cx| anchor.dispatch_action(&Cancel, window, cx))
                .children(self.children)
        }
    }
}

/// GPUI Kit's `DialogAction`: what it holds runs the dialog's OK when pressed, even in an alert
/// that opens on Cancel.
#[derive(IntoElement)]
pub struct DialogAction {
    children: Vec<AnyElement>,
}

impl DialogAction {
    /// An empty wrapper.
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }
}

impl Default for DialogAction {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for DialogAction {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (anchor, node) = anchor("dialog-action-anchor", window, cx);
        div()
            .id("dialog-action")
            .key_context(super::DIALOG_ACTION)
            .child(node)
            .on_click(move |_, window, cx| {
                anchor.dispatch_action(&Confirm { secondary: false }, window, cx);
            })
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{ClickEvent, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::dialog::{AlertDialog, Dialog};
    use crate::test::{self as snap};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::window_ext::WindowExt;
    use gpui::px;

    type Ran = Rc<RefCell<Vec<&'static str>>>;

    /// A button that opens a dialog drawn from its parts: an alert dialog's when `alert`.
    struct Opener {
        ran: Ran,
        alert: bool,
    }

    fn discard(content: DialogContent, _: &mut Window, _: &mut App) -> DialogContent {
        content
            .child(
                DialogHeader::new()
                    .child(DialogTitle::new().child("Discard the draft?"))
                    .child(DialogDescription::new().child("The edits since the last save go.")),
            )
            .child(
                DialogFooter::new()
                    .child(DialogClose::new().child(Button::new("keep").label("Keep")))
                    .child(DialogAction::new().child(Button::new("discard").label("Discard"))),
            )
    }

    impl Render for Opener {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (ok, cancel) = (self.ran.clone(), self.ran.clone());
            let on_ok = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
                ok.borrow_mut().push("ok");
                true
            };
            let on_cancel = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
                cancel.borrow_mut().push("cancel");
                true
            };
            let trigger = Button::new("open").label("Discard draft");
            div().p(px(10.)).child(if self.alert {
                AlertDialog::new(cx)
                    .trigger(trigger)
                    .on_ok(on_ok)
                    .on_cancel(on_cancel)
                    .content(discard)
                    .into_any_element()
            } else {
                Dialog::new(cx)
                    .trigger(trigger)
                    .on_ok(on_ok)
                    .on_cancel(on_cancel)
                    .content(discard)
                    .into_any_element()
            })
        }
    }

    fn click(window: &mut VisualTestContext, selector: &'static str) {
        let at = window
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
            .center();
        window.simulate_click(at, gpui::Modifiers::none());
        window.run_until_parked();
    }

    /// A trigger opens the dialog its content draws, over the window; the button in `DialogAction` runs its OK and the
    /// one in `DialogClose` cancels it, each closing it, in a dialog and in an alert dialog alike.
    #[gpui::test]
    fn the_parts_open_answer_and_close_the_dialog(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        for (name, alert) in [("dialog", false), ("alert", true)] {
            let ran = Ran::default();
            let (_, mut window) = snap::open(cx, {
                let ran = ran.clone();
                move |_, _| Opener { ran, alert }
            });
            window.simulate_resize(size(px(480.), px(360.)));
            window.run_until_parked();
            click(&mut window, "open");
            assert!(window.update(WindowExt::has_active_dialog), "{name} opens");
            insta::assert_snapshot!(
                format!("parts_{name}"),
                format!(
                    "{}\n{}",
                    snap::a11y_tree(&mut window),
                    snap::boxes(&mut window, &["open", "keep", "discard"])
                )
            );
            click(&mut window, "discard");
            assert!(
                !window.update(WindowExt::has_active_dialog),
                "{name} closes on OK"
            );
            click(&mut window, "open");
            click(&mut window, "keep");
            assert!(
                !window.update(WindowExt::has_active_dialog),
                "{name} closes on Cancel"
            );
            assert_eq!(*ran.borrow(), ["ok", "cancel"], "{name}");
        }
    }
}
