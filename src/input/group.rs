//! One frame round a text control and what sits beside it: an icon, a unit, a button.
//!
//! The parts are GPUI Kit's: [`InputGroup`] is the frame, [`InputGroupInput`] and [`InputGroupTextarea`] are the
//! ordinary [`Input`] and [`Textarea`] put in it, [`InputGroupAddon`] holds text, icons and buttons on one of its four
//! sides, [`InputGroupButton`] is a small ghost [`Button`] and [`InputGroupText`] is muted text. The app keeps the
//! state; the group draws only the frame and puts the parts in it.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, prelude::FluentBuilder as _, px,
};
use gpui_base::{Selectable, StyledExt as _, h_flex, v_flex};

use super::{Input, Textarea, height};
use crate::button::{Button, ButtonVariant, ButtonVariants};
use crate::draw::{self, Fade, focus_visible};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Danger};
use crate::{Disableable, Sizable, component::Size};

/// GPUI Kit's `InputGroup` in saseon's lines: one hair-line frame round a text control and its addons, which turns
/// ink while the control has the focus and takes the error's line when the app says the text is invalid. A press on
/// an addon or the frame puts the focus in the control. The app keeps the `InputState` or `TextareaState`.
///
/// ```ignore
/// InputGroup::new("search")
///     .input(InputGroupInput::new(&self.search).aria_label("Search"))
///     .addon(InputGroupAddon::new("icon").child(IconName::Search))
/// ```
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "GPUI Kit's builder keeps each switch as a field of its own"
)]
pub struct InputGroup {
    id: ElementId,
    style: StyleRefinement,
    control: Option<InputGroupControl>,
    addons: Vec<InputGroupAddon>,
    size: Size,
    disabled: bool,
    readonly: bool,
    invalid: bool,
    focus_ring: bool,
    aria_label: Option<SharedString>,
}

impl InputGroup {
    /// An empty group.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            control: None,
            addons: Vec::new(),
            size: Size::default(),
            disabled: false,
            readonly: false,
            invalid: false,
            focus_ring: true,
            aria_label: None,
        }
    }

    /// The text control, one line or several, in place of the one before.
    #[must_use]
    pub fn input(mut self, input: impl Into<InputGroupControl>) -> Self {
        self.control = Some(input.into());
        self
    }

    /// One more addon. Addons on one side keep the order they were given in.
    #[must_use]
    pub fn addon(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }

    /// Nothing in the group can be edited or pressed.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The text can be chosen and copied, not changed; the addons still answer.
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Shows that the app found the text invalid. It refuses no edit.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The group's name. Its text control is named with its own `aria_label`.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Sizable for InputGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl gpui_base::FocusableExt for InputGroup {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring
    }
}

impl Styled for InputGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Which of its four sides an addon stands on, beside the text or above and below it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupAddonAlignment {
    /// Before the text, on its line.
    #[default]
    InlineStart,
    /// After the text, on its line.
    InlineEnd,
    /// Above the text.
    BlockStart,
    /// Below the text.
    BlockEnd,
}

/// The single-line control of a group: an [`Input`] put in the frame, with all it can do.
pub type InputGroupInput = Input;

/// The control of several lines: a [`Textarea`] put in the frame, with all it can do.
pub type InputGroupTextarea = Textarea;

/// The text control [`InputGroup::input`] takes: an [`Input`] or a [`Textarea`].
pub enum InputGroupControl {
    /// One line.
    Input(Input),
    /// Several lines.
    Textarea(Textarea),
}

impl From<Input> for InputGroupControl {
    fn from(input: Input) -> Self {
        Self::Input(input)
    }
}

impl From<Textarea> for InputGroupControl {
    fn from(textarea: Textarea) -> Self {
        Self::Textarea(textarea)
    }
}

impl InputGroupControl {
    fn is_disabled(&self) -> bool {
        match self {
            Self::Input(input) => input.disabled,
            Self::Textarea(textarea) => textarea.disabled,
        }
    }

    fn focus(&self, cx: &App) -> gpui::FocusHandle {
        match self {
            Self::Input(input) => input.state.read(cx).presentation().focus_handle().clone(),
            Self::Textarea(textarea) => textarea
                .state
                .read(cx)
                .presentation()
                .focus_handle()
                .clone(),
        }
    }

    /// The control without its own frame, which the group draws. An addon beside it takes over part of its room.
    fn render(self, group: Presentation) -> AnyElement {
        match self {
            Self::Input(input) => {
                let disabled = group.disabled || input.disabled;
                let readonly = group.readonly || input.readonly;
                input
                    .with_size(group.size)
                    .appearance(false)
                    .disabled(disabled)
                    .readonly(readonly)
                    .flex_1()
                    .min_w_0()
                    .when(group.inline_start, |input| input.pl(unit(4.)))
                    .when(group.inline_end, |input| input.pr(unit(4.)))
                    .into_any_element()
            }
            Self::Textarea(textarea) => {
                let disabled = group.disabled || textarea.disabled;
                let readonly = group.readonly || textarea.readonly;
                textarea
                    .with_size(group.size)
                    .appearance(false)
                    .disabled(disabled)
                    .readonly(readonly)
                    .flex_1()
                    .min_w_0()
                    .min_h(unit(64.))
                    .into_any_element()
            }
        }
    }
}

/// What the addons and the control are told of the group they stand in.
#[derive(Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one switch for each thing the parts are told"
)]
struct Presentation {
    size: Size,
    disabled: bool,
    readonly: bool,
    inline_start: bool,
    inline_end: bool,
}

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let disabled = self.disabled
            || self
                .control
                .as_ref()
                .is_some_and(InputGroupControl::is_disabled);
        let focus = self.control.as_ref().map(|control| control.focus(cx));
        let focused = !disabled
            && focus
                .as_ref()
                .is_some_and(|focus| focus.contains_focused(window, cx));
        let keyboard = focused
            && focus
                .as_ref()
                .is_some_and(|focus| focus_visible(focus, window));
        let multiline = matches!(self.control, Some(InputGroupControl::Textarea(_)));
        let has = |alignment| self.addons.iter().any(|addon| addon.alignment == alignment);
        let blocks =
            has(InputGroupAddonAlignment::BlockStart) || has(InputGroupAddonAlignment::BlockEnd);
        let group = Presentation {
            size: self.size,
            disabled,
            readonly: self.readonly,
            inline_start: has(InputGroupAddonAlignment::InlineStart),
            inline_end: has(InputGroupAddonAlignment::InlineEnd),
        };
        let (mut inline_start, mut inline_end, mut block_start, mut block_end) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for addon in self.addons {
            match addon.alignment {
                InputGroupAddonAlignment::InlineStart => &mut inline_start,
                InputGroupAddonAlignment::InlineEnd => &mut inline_end,
                InputGroupAddonAlignment::BlockStart => &mut block_start,
                InputGroupAddonAlignment::BlockEnd => &mut block_end,
            }
            .push(addon.render_in(group, cx));
        }
        let control = self.control.map(|control| control.render(group));
        let line = if self.invalid {
            theme.danger(Danger::Tone)
        } else {
            theme.field_edge(focused)
        };
        let shape = draw::Outline::current(cx, draw::Chamfer::Key, false);
        let selector = self.id.clone();
        v_flex()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .role(Role::Group)
            .when_some(
                self.aria_label,
                gpui::StatefulInteractiveElement::aria_label,
            )
            .relative()
            .w_full()
            .min_w_0()
            .when(!multiline && !blocks, |group| {
                group.h(sized(self.size, height(self.size)))
            })
            .bg(theme.panel())
            .border_1()
            .border_color(line)
            .rounded(shape.radius())
            .text_color(theme.ink())
            .when(disabled, |group| {
                // Nothing an app put in an addon gets past a disabled group, but Tab, which moves on.
                group
                    .opacity(Fade::Disabled.share())
                    .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(|event, _, cx| {
                        if event.keystroke.key != "tab" {
                            cx.stop_propagation();
                        }
                    })
            })
            .refine_style(&self.style)
            .when(keyboard && self.focus_ring && !theme.is_quiet(), |group| {
                group.child(shape.focus(theme.ring()))
            })
            .when_some(focus.filter(|_| !disabled), |group, focus| {
                group.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    // A button in an addon keeps the press for itself.
                    if !window.default_prevented() {
                        window.focus(&focus, cx);
                        window.prevent_default();
                    }
                })
            })
            .children(block_start)
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_center()
                    .when(!multiline && !blocks, gpui::Styled::h_full)
                    .children(inline_start)
                    .children(control)
                    .children(inline_end),
            )
            .children(block_end)
    }
}

/// GPUI Kit's `InputGroupAddon`: text, icons, buttons or anything else on one side of a group, in muted ink.
#[derive(IntoElement)]
pub struct InputGroupAddon {
    id: ElementId,
    alignment: InputGroupAddonAlignment,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl InputGroupAddon {
    /// An empty addon before the text.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            alignment: InputGroupAddonAlignment::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The side it stands on.
    #[must_use]
    pub fn align(mut self, alignment: InputGroupAddonAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    fn render_in(self, group: Presentation, cx: &App) -> AnyElement {
        let small = matches!(group.size, Size::XSmall | Size::Small);
        let side = px(if small { 8. } else { 12. });
        let selector = self.id.clone();
        h_flex()
            .id(self.id)
            .debug_selector(|| selector.to_string())
            .flex_none()
            .gap(unit(8.))
            .items_center()
            .text_size(unit(if small { 12. } else { 14. }))
            .text_color(cx.theme().muted())
            .cursor_text()
            .map(|addon| match self.alignment {
                InputGroupAddonAlignment::InlineStart => {
                    addon.pl(unit(if small { 6. } else { 8. }))
                }
                InputGroupAddonAlignment::InlineEnd => addon.pr(unit(if small { 3. } else { 4. })),
                InputGroupAddonAlignment::BlockStart => addon.w_full().px(side).pt(unit(8.)),
                InputGroupAddonAlignment::BlockEnd => addon.w_full().px(side).pb(unit(8.)),
            })
            .refine_style(&self.style)
            .children(self.children)
            .into_any_element()
    }
}

impl ParentElement for InputGroupAddon {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for InputGroupAddon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputGroupAddon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_in(Presentation::default(), cx)
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// GPUI Kit's `InputGroupButton`: a [`Button`] drawn small and ghost, to stand in a group's addon. One with only an
/// icon is square and is named by its accessibility label.
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one of Kit's builder flags"
)]
pub struct InputGroupButton {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<SharedString>,
    name: Option<SharedString>,
    tooltip: Option<SharedString>,
    variant: Option<ButtonVariant>,
    outline: bool,
    disabled: bool,
    selected: bool,
    size: Size,
    tab_index: isize,
    on_click: Option<ClickHandler>,
    caret: bool,
    style: gpui::StyleRefinement,
}

impl InputGroupButton {
    /// A ghost button with nothing on it yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            name: None,
            tooltip: None,
            variant: None,
            outline: false,
            disabled: false,
            selected: false,
            size: Size::XSmall,
            tab_index: 0,
            on_click: None,
            caret: false,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// The words on it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The icon on it.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// The name assistive technology reads, which a button with only an icon needs.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.name = Some(label.into());
        self
    }

    /// Words shown while the pointer rests on it.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Drawn with its line round it instead of ghost.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// A chevron after its words, as GPUI Kit's, for a button that opens a menu.
    #[must_use]
    pub fn dropdown_caret(mut self, caret: bool) -> Self {
        self.caret = caret;
        self
    }

    /// Its id, which a menu it opens is kept by.
    pub(crate) fn id(&self) -> ElementId {
        self.id.clone()
    }

    /// Where it stands in the tab order.
    #[must_use]
    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = tab_index;
        self
    }

    /// What a press does.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Sizable for InputGroupButton {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl ButtonVariants for InputGroupButton {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }
}

impl Disableable for InputGroupButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Selectable for InputGroupButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for InputGroupButton {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputGroupButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = self.name.or_else(|| self.label.clone()).unwrap_or_default();
        let button = match (self.label, self.icon) {
            (Some(label), icon) => {
                let button = Button::new(self.id).label(label).accessibility_label(name);
                match icon {
                    Some(icon) => button.icon(icon),
                    None => button,
                }
            }
            (None, Some(icon)) => Button::icon_only(self.id, icon, name),
            (None, None) => Button::new(self.id).label(name),
        };
        let button = match self.variant {
            Some(variant) => button.with_variant(variant),
            None if self.outline => button.outline(),
            None => button.ghost(),
        };
        button
            .with_size(self.size)
            .disabled(self.disabled)
            .selected(self.selected)
            .dropdown_caret(self.caret)
            .when_some(self.tooltip, Button::tooltip)
            .when_some(self.on_click, |button, handler| button.on_click(handler))
            .refine_style(&self.style)
    }
}

/// GPUI Kit's `InputGroupText`: muted words, with icons if given, in a group's addon.
#[derive(IntoElement, Default)]
pub struct InputGroupText {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl InputGroupText {
    /// Empty text.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for InputGroupText {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for InputGroupText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputGroupText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .gap(unit(8.))
            .items_center()
            .text_color(cx.theme().muted())
            .refine_style(&self.style)
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Entity, Render, TestAppContext};

    use super::*;
    use crate::icon::IconName;
    use crate::input::{InputState, TextareaState};

    struct Probe {
        search: Entity<InputState>,
        note: Entity<TextareaState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                search: cx.new(|cx| InputState::new(window, cx).placeholder("Search")),
                note: cx.new(|cx| TextareaState::new(window, cx).rows(2).placeholder("A note")),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            v_flex()
                .gap(px(8.))
                .p(px(8.))
                .w(px(280.))
                .size_full()
                .bg(cx.theme().ground())
                .child(
                    InputGroup::new("search-group")
                        .input(InputGroupInput::new(&self.search).aria_label("Search"))
                        .addon(InputGroupAddon::new("search-icon").child(IconName::Search))
                        .addon(
                            InputGroupAddon::new("search-go")
                                .align(InputGroupAddonAlignment::InlineEnd)
                                .child(
                                    InputGroupButton::new("go")
                                        .icon(IconName::ChevronRight)
                                        .accessibility_label("Go"),
                                ),
                        ),
                )
                .child(
                    InputGroup::new("note-group")
                        .invalid(true)
                        .input(InputGroupTextarea::new(&self.note).aria_label("Note"))
                        .addon(
                            InputGroupAddon::new("note-count")
                                .align(InputGroupAddonAlignment::BlockEnd)
                                .child(InputGroupText::new().child("0 / 140")),
                        ),
                )
        }
    }

    crate::test::states!(
        Probe::new,
        (300., 200.),
        [
            "search-group",
            "search-icon",
            "go",
            "note-group",
            "note-count"
        ]
    );

    #[gpui::test]
    fn a_press_on_an_addon_puts_the_focus_in_the_text(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        let icon = window
            .debug_bounds("search-icon")
            .expect("the icon is drawn");
        window.simulate_click(icon.center(), gpui::Modifiers::none());
        window.run_until_parked();
        let focused = window.update(|window, cx| {
            probe
                .read(cx)
                .search
                .read(cx)
                .presentation()
                .focus_handle()
                .is_focused(window)
        });
        assert!(focused);
    }
}
