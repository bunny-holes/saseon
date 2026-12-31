//! A box that opens beside a control and holds anything: a form, a list, a picker.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Context, ElementId, FocusHandle, IntoElement, MouseButton,
    ParentElement as _, Pixels, RenderOnce, Styled as _, Window, div, prelude::FluentBuilder as _,
    px,
};
use gpui_base as base;
use gpui_base::Selectable;

use crate::draw::{Chamfer, Cut, Lift, cut, plate, shadow};
use crate::space::Space;
use crate::styled::{StyledExt as _, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Theme, Tone, floats, making_floating};

/// The shape of a floating box, unless the app gives it another.
pub(crate) fn floating_cut() -> Cut {
    cut(Chamfer::Row)
}

/// The floating box's 1px line, which the plate draws without taking room.
pub(crate) const BORDER: f32 = 1.;
/// How far a floating box stands from its control.
pub(crate) const GAP: f32 = 4.;

/// Edge clearance used by GPUI Base when it positions a popup inside the window.
pub(crate) const WINDOW_MARGIN: Pixels = px(8.);

/// Space for a floating panel, including its border. The positioner can move it but cannot shrink it.
pub(crate) fn room(window: &Window) -> gpui::Size<Pixels> {
    let viewport = window.viewport_size();
    let edges = (WINDOW_MARGIN + window.client_inset().unwrap_or_default()) * 2.;
    gpui::size(
        (viewport.width - edges).max(px(0.)),
        (viewport.height - edges).max(px(0.)),
    )
}

/// The box every part that floats over the window is drawn in, a popover's, a menu's, a select's list: the panel, a
/// 1px ink line cut at its top right corner, and its shadow, in which the cut goes on. Its children go over the plate.
pub(crate) fn floating(theme: &Theme) -> gpui::Div {
    floating_in(floating_cut(), theme)
}

/// [`floating`] with its corners cut as `cut` says.
pub(crate) fn floating_in(cut: Cut, theme: &Theme) -> gpui::Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .p(unit(BORDER))
        .child(shadow(cut, Lift::Float, theme.shadow()))
        .child(plate(cut, Some(theme.panel()), Some(theme.ink())))
}

type Content =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;
type Trigger = Box<dyn FnOnce(bool, &Window, &App) -> AnyElement>;

/// What hears the box open and close.
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// GPUI Kit's `Popover` in saseon's lines, on the behaviour layer's: a box that opens from its trigger, by the pointer,
/// Return or Space, beside it at [`Self::anchor`] (under its left edge unless told), kept inside the window. The box is
/// the panel edged with an ink line cut at a corner, its content [`Space::Inset`] in, unless [`Self::appearance`] is
/// off. It takes the focus as it opens and gives it back as it closes; Escape or a press outside closes it. It is read
/// as a dialog. The app may hold whether it is open ([`Self::open`], [`Self::on_open_change`]) or leave that to it.
///
/// ```
/// use saseon::{IntoElement, ParentElement as _, div};
/// use saseon::button::Button;
/// use saseon::popover::Popover;
///
/// # fn view() -> impl IntoElement {
/// Popover::new("share")
///     .trigger(Button::new("share-button").label("Share"))
///     .content(|_, _, _| div().child("Anyone with the link can see it."))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    anchor: Anchor,
    offset: Option<Pixels>,
    trigger: Option<Trigger>,
    content: Option<Content>,
    appearance: bool,
    default_open: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    overlay_closable: bool,
    mouse_button: MouseButton,
    track_focus: Option<FocusHandle>,
    boundary: Option<gpui::Bounds<Pixels>>,
    style: gpui::StyleRefinement,
    cut: Cut,
    trigger_style: Option<gpui::StyleRefinement>,
    children: Vec<AnyElement>,
}

impl Popover {
    /// A closed popover with a stable id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            offset: None,
            trigger: None,
            content: None,
            appearance: true,
            default_open: false,
            open: None,
            on_open_change: None,
            overlay_closable: true,
            mouse_button: MouseButton::Left,
            track_focus: None,
            boundary: None,
            style: gpui::StyleRefinement::default(),
            cut: floating_cut(),
            trigger_style: None,
            children: Vec::new(),
        }
    }

    /// The style of what holds the trigger, as GPUI Kit's `trigger_style`: it is what the parent lays out and the box is
    /// placed from, so `w_full` or `flex_1` goes here for the trigger to fill its place.
    #[must_use]
    pub fn trigger_style(mut self, style: gpui::StyleRefinement) -> Self {
        self.trigger_style = Some(style);
        self
    }

    /// The bounds the box keeps inside, the window's unless told.
    #[must_use]
    pub fn boundary(mut self, boundary: gpui::Bounds<Pixels>) -> Self {
        self.boundary = Some(boundary);
        self
    }

    /// GPUI Kit's arrow toward the trigger: the line language draws the box's cut corner and no arrow, so it is taken
    /// and not drawn.
    #[must_use]
    pub fn arrow(self, _arrow: bool) -> Self {
        self
    }

    /// Which corners of the box are cut: the bottom right one, 8px, unless told.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = cut;
        self
    }

    /// The corner of the box that stands at the trigger: `TopLeft`, the default, opens it under the trigger's left edge.
    #[must_use]
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// How far the box stands from the trigger, 4px unless told.
    #[must_use]
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = Some(offset);
        self
    }

    /// The button that opens it, drawn as open while it is.
    #[must_use]
    pub fn trigger<T: Selectable + IntoElement + 'static>(mut self, trigger: T) -> Self {
        self.trigger = Some(Box::new(move |open, _, _| {
            let was = trigger.is_open();
            trigger.open(was || open).into_any_element()
        }));
        self
    }

    /// What the box holds, made each time it is drawn open.
    #[must_use]
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// Whether the box is drawn, as it is unless told: without, the content stands alone, as a menu draws its own.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Whether it starts open, when the app does not hold it.
    #[must_use]
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Whether it is open, held by the app.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Run `change` with whether it is open, when it opens or closes.
    #[must_use]
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }

    /// Whether a press outside closes it, as it does unless told.
    #[must_use]
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// The mouse button that opens it from the trigger: the left one unless told.
    #[must_use]
    pub fn mouse_button(mut self, button: MouseButton) -> Self {
        self.mouse_button = button;
        self
    }

    /// The handle the focus goes back to when it closes, rather than what had it.
    #[must_use]
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.track_focus = Some(handle.clone());
        self
    }
}

/// As GPUI Kit's, what it holds is drawn in the box, after what [`Popover::content`] makes.
impl gpui::ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// As GPUI Kit's, what the app styles is laid over the box's inside: a width, or the room round what it holds.
impl gpui::Styled for Popover {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = self.appearance;
        let content = self.content;
        let style = self.style;
        let cut = self.cut;
        let children = self.children;
        let mut popover = base::Popover::new(self.id)
            .when_some(self.boundary, base::Popover::boundary)
            .anchor(self.anchor)
            .offset(self.offset.unwrap_or(px(GAP)))
            .default_open(self.default_open)
            .overlay_closable(self.overlay_closable)
            .mouse_button(self.mouse_button)
            .when_some(self.open, base::Popover::open)
            .when_some(self.track_focus, |popover, handle| {
                popover.track_focus(&handle)
            })
            .when_some(self.on_open_change, |popover, change| {
                popover.on_open_change(move |open, window, cx| change(open, window, cx))
            })
            .content(move |state, window, cx| {
                floats(making_floating(cx, |cx| {
                    let inner = content.map(|content| content(state, window, cx));
                    if !appearance {
                        return div()
                            .refine_style(&style)
                            .children(inner)
                            .children(children);
                    }
                    let theme = *cx.theme();
                    floating_in(cut, &theme).child(
                        div()
                            .relative()
                            .pad(Space::Inset)
                            .step(Step::Body)
                            .tone(Tone::Ink, &theme)
                            .refine_style(&style)
                            .children(inner)
                            .children(children),
                    )
                }))
            });
        if let Some(trigger) = self.trigger {
            popover = popover.trigger_with(trigger);
        }
        if let Some(style) = &self.trigger_style {
            popover = popover.refine_style(style);
        }
        popover
    }
}

/// The behaviour layer's own, at the names GPUI Kit's `popover` gives them.
pub use gpui_base::PopoverState;

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, Modifiers, Render, TestAppContext, VisualTestContext,
    };

    use super::*;
    use crate::button::Button;
    use crate::test::TestWindowExt as _;

    struct Probe {
        open: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.entity().downgrade();
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .items_start()
                .bg(cx.theme().ground())
                .child(
                    Popover::new("share")
                        .open(self.open)
                        .on_open_change(move |open, _, cx| {
                            let open = *open;
                            let _ = view.update(cx, |probe, cx| {
                                probe.open = open;
                                cx.notify();
                            });
                        })
                        .trigger(Button::new("share-button").label("Share"))
                        .content(|_, _, _| {
                            div()
                                .debug_selector(|| "share-words".to_owned())
                                .child("Anyone with the link can see it.")
                        }),
                )
        }
    }

    crate::test::states!(
        |_, _| Probe { open: true },
        (320., 160.),
        ["share-button", "share-words"]
    );

    fn open_on(cx: &mut TestAppContext) -> (gpui::Entity<Probe>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        crate::test::open(cx, |_, _| Probe { open: false })
    }

    #[gpui::test]
    fn the_trigger_opens_it_and_escape_closes_it(cx: &mut TestAppContext) {
        let (probe, mut window) = open_on(cx);
        let button = window.debug_bounds("share-button").expect("drawn").center();
        window.simulate_click(button, Modifiers::none());
        window.run_until_parked();
        assert!(probe.read_with(&window, |p, _| p.open));
        assert!(window.debug_bounds("share-words").is_some());
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!probe.read_with(&window, |p, _| p.open));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(probe.read_with(&window, |p, _| p.open), "Return opens it");
    }

    /// GPUI Kit's shape: what the popover holds given as its children, its inside styled by the app.
    mod kit_shape {
        use super::*;

        struct Probe;

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .p(px(8.))
                    .size_full()
                    .flex()
                    .items_start()
                    .bg(cx.theme().ground())
                    .child(
                        Popover::new("kit")
                            .open(true)
                            .arrow(true)
                            .trigger(Button::new("kit-button").label("Open"))
                            .w(px(200.))
                            .p_0()
                            .child(
                                div()
                                    .debug_selector(|| "kit-words".to_owned())
                                    .child("Held as a child."),
                            ),
                    )
            }
        }

        crate::test::states!(|_, _| Probe, (320., 160.), ["kit-button", "kit-words"]);
    }
}
