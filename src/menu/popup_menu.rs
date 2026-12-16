//! The list a menu shows.

use std::rc::Rc;

use gpui::{
    Action, AnyElement, App, AppContext as _, ClickEvent, Context, DismissEvent, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Pixels, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px, svg,
};

use crate::icon::{IconName, IconNamed};
use crate::popover::floating;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Danger, Theme, Tone};

/// The height of a command's row.
const ROW: f32 = 28.;
/// The width a menu takes at least, unless told.
const MIN_WIDTH: f32 = 160.;
/// The side of an icon or a check in a row.
const MARK: f32 = 16.;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a command does when it is chosen.
enum Run {
    /// Nothing: a row that only says.
    Nothing,
    /// An action, sent where [`PopupMenu::action_context`] says, or where the menu was opened from.
    Action(Box<dyn Action>),
    /// A callback.
    Click(Handler),
    /// An address, opened by the system.
    Link(SharedString),
}

/// A row of a [`PopupMenu`]: a command ([`Self::new`]), a link ([`Self::link`]), a line between groups
/// ([`Self::separator`]) or a group's name ([`Self::label`]).
pub struct PopupMenuItem {
    kind: Kind,
    label: SharedString,
    name: Option<SharedString>,
    icon: Option<SharedString>,
    run: Run,
    disabled: bool,
    checked: Option<bool>,
    danger: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Command,
    Separator,
    Label,
}

impl PopupMenuItem {
    /// A command with the words `label`, which do nothing until [`Self::on_click`] or [`Self::action`] says.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            kind: Kind::Command,
            label: label.into(),
            name: None,
            icon: None,
            run: Run::Nothing,
            disabled: false,
            checked: None,
            danger: false,
        }
    }

    /// A line between groups of commands.
    pub fn separator() -> Self {
        Self {
            kind: Kind::Separator,
            ..Self::new("")
        }
    }

    /// A group's name, muted, which is not a command.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            kind: Kind::Label,
            ..Self::new(label)
        }
    }

    /// A command that opens `href` in the system's browser.
    pub fn link(label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        Self {
            run: Run::Link(href.into()),
            icon: Some(IconNamed::path(IconName::ExternalLink)),
            ..Self::new(label)
        }
    }

    /// An icon before the words.
    #[must_use]
    pub fn icon(mut self, icon: impl IconNamed) -> Self {
        self.icon = Some(icon.path());
        self
    }

    /// The name assistive technology reads, when the words are not enough.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The action the command sends, whose key the row shows at its end.
    #[must_use]
    pub fn action(mut self, action: Box<dyn Action>) -> Self {
        self.run = Run::Action(action);
        self
    }

    /// Whether the command is out of reach: muted, passed by the arrow keys, deaf to the pointer.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A command that is an option, on or off: a check before its words while it is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// A command that destroys, in the danger tone.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Run `handler` when the command is chosen, by the pointer, Return or Space.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.run = Run::Click(Rc::new(handler));
        self
    }

    fn reachable(&self) -> bool {
        self.kind == Kind::Command && !self.disabled
    }
}

/// GPUI Kit's `PopupMenu` in saseon's lines: a list of commands in a floating box, with lines between groups, a group's
/// name, an icon, a check, the key of a command's action at its end. The arrows go along the commands that can be
/// chosen, round from the ends, Home and End to the first and the last; Return, Space or a press chooses one, and
/// the menu closes; Escape or a press outside closes it with nothing chosen. It is read as a menu, each command as a
/// menu item and the one the arrows are on as focused.
///
/// A menu is an entity: [`Self::build`] makes one, which a [`super::DropdownMenu`] or a [`super::ContextMenuExt`]
/// opens; it says it is done with [`DismissEvent`].
pub struct PopupMenu {
    focus: FocusHandle,
    items: Vec<PopupMenuItem>,
    action_context: Option<FocusHandle>,
    name: Option<SharedString>,
    selected: Option<usize>,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
}

impl PopupMenu {
    fn new(cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            items: Vec::new(),
            action_context: None,
            name: None,
            selected: None,
            min_width: None,
            max_width: None,
        }
    }

    /// A menu, filled by `f`.
    pub fn build(
        window: &mut Window,
        cx: &mut App,
        f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self,
    ) -> Entity<Self> {
        cx.new(|cx| f(Self::new(cx), window, cx))
    }

    /// Where the commands' actions go, and where the keys they show are looked up: the view that takes them.
    #[must_use]
    pub fn action_context(mut self, handle: FocusHandle) -> Self {
        self.action_context = Some(handle);
        self
    }

    /// The menu's name for assistive technology, usually the words of what opens it.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The width it takes at least, 160px unless told.
    #[must_use]
    pub fn min_w(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    /// The width it takes at most.
    #[must_use]
    pub fn max_w(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// A command that sends `action`.
    #[must_use]
    pub fn menu(self, label: impl Into<SharedString>, action: Box<dyn Action>) -> Self {
        self.item(PopupMenuItem::new(label).action(action))
    }

    /// A command that sends `action`, out of reach when `disabled`.
    #[must_use]
    pub fn menu_with_disabled(
        self,
        label: impl Into<SharedString>,
        action: Box<dyn Action>,
        disabled: bool,
    ) -> Self {
        self.item(PopupMenuItem::new(label).action(action).disabled(disabled))
    }

    /// A command with an icon that sends `action`.
    #[must_use]
    pub fn menu_with_icon(
        self,
        label: impl Into<SharedString>,
        icon: impl IconNamed,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(PopupMenuItem::new(label).icon(icon).action(action))
    }

    /// An option that sends `action`, checked while `checked`.
    #[must_use]
    pub fn menu_with_check(
        self,
        label: impl Into<SharedString>,
        checked: bool,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(PopupMenuItem::new(label).checked(checked).action(action))
    }

    /// A link, opened by the system's browser.
    #[must_use]
    pub fn link(self, label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        self.item(PopupMenuItem::link(label, href))
    }

    /// A group's name.
    #[must_use]
    pub fn label(self, label: impl Into<SharedString>) -> Self {
        self.item(PopupMenuItem::label(label))
    }

    /// A line between groups. None comes first, last or after another.
    #[must_use]
    pub fn separator(mut self) -> Self {
        if self
            .items
            .last()
            .is_some_and(|last| last.kind != Kind::Separator)
        {
            self.items.push(PopupMenuItem::separator());
        }
        self
    }

    /// A row.
    #[must_use]
    pub fn item(mut self, item: impl Into<PopupMenuItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Whether it has no rows.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The commands' rows, by where the arrows go from `from`, `step` at a time, round from the ends.
    fn next(&self, from: Option<usize>, step: isize) -> Option<usize> {
        let count = self.items.len();
        let reachable: Vec<usize> = (0..count)
            .filter(|&ix| self.items[ix].reachable())
            .collect();
        let (first, last) = (*reachable.first()?, *reachable.last()?);
        let Some(from) = from else {
            return Some(if step > 0 { first } else { last });
        };
        let place = reachable.iter().position(|&ix| ix == from);
        Some(match place {
            Some(place) => {
                let len = reachable.len().cast_signed();
                reachable[((place.cast_signed() + step).rem_euclid(len)) as usize]
            }
            None if step > 0 => first,
            None => last,
        })
    }

    fn select(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        if self.selected != ix {
            self.selected = ix;
            cx.notify();
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        match key {
            "down" => self.select(self.next(self.selected, 1), cx),
            "up" => self.select(self.next(self.selected, -1), cx),
            "home" => self.select(self.next(None, 1), cx),
            "end" => self.select(self.next(None, -1), cx),
            "enter" | "space" => match self.selected {
                Some(ix) => self.choose(ix, &ClickEvent::default(), window, cx),
                None => return,
            },
            "escape" => self.dismiss(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Close the menu with nothing chosen.
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        cx.emit(DismissEvent);
    }

    fn choose(
        &mut self,
        ix: usize,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.items.get(ix).filter(|item| item.reachable()) else {
            return;
        };
        match &item.run {
            Run::Nothing => {}
            Run::Click(handler) => handler(event, window, cx),
            Run::Link(href) => cx.open_url(href),
            Run::Action(action) => {
                let action = action.boxed_clone();
                let context = self.action_context.clone();
                window.defer(cx, move |window, cx| {
                    if let Some(context) = context {
                        context.focus(window, cx);
                    }
                    window.dispatch_action(action, cx);
                });
            }
        }
        self.dismiss(cx);
    }

    fn shortcut(&self, item: &PopupMenuItem, window: &Window, cx: &App) -> Option<SharedString> {
        let Run::Action(action) = &item.run else {
            return None;
        };
        let focus = self.action_context.as_ref().unwrap_or(&self.focus);
        let key = saseon_kit::kbd::binding_for_action_in(action.as_ref(), focus, window)?;
        Some(saseon_kit::kbd::format(&key, saseon_core::title_bar::system(cx)).into())
    }

    fn row(
        &self,
        ix: usize,
        checks: bool,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let item = &self.items[ix];
        match item.kind {
            Kind::Separator => div()
                .my(px(Space::Tight.px()))
                .h(px(1.))
                .bg(theme.hair())
                .into_any_element(),
            Kind::Label => div()
                .id(ElementId::NamedInteger("menu-label".into(), ix as u64))
                .h(px(ROW))
                .flex()
                .items_center()
                .pad_x(Space::Near)
                .step(Step::Small)
                .tone(Tone::Muted, theme)
                .child(item.label.clone())
                .into_any_element(),
            Kind::Command => {
                let selected = self.selected == Some(ix);
                let reachable = item.reachable();
                let ink = if item.danger {
                    theme.danger(Danger::Tone)
                } else {
                    theme.ink()
                };
                let shortcut = self.shortcut(item, window, cx);
                let mark = |icon: SharedString, color| {
                    svg()
                        .path(icon)
                        .size(px(MARK))
                        .flex_none()
                        .text_color(color)
                };
                div()
                    .id(ElementId::NamedInteger("menu-item".into(), ix as u64))
                    .role(if item.checked.is_some() {
                        gpui::Role::MenuItemCheckBox
                    } else {
                        gpui::Role::MenuItem
                    })
                    .aria_label(item.name.clone().unwrap_or_else(|| item.label.clone()))
                    .when_some(item.checked, |row, checked| {
                        row.aria_toggled(if checked {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                    })
                    .when(
                        selected,
                        gpui::StatefulInteractiveElement::aria_active_descendant,
                    )
                    .h(px(ROW))
                    .flex()
                    .items_center()
                    .gap(px(Space::Near.px()))
                    .pad_x(Space::Near)
                    .step(Step::Body)
                    .text_color(ink)
                    .when(selected && reachable, |row| row.bg(theme.panel2()))
                    .when(!reachable, |row| row.opacity(0.45))
                    .when(checks, |row| {
                        row.child(
                            div()
                                .size(px(MARK))
                                .flex_none()
                                .when(item.checked == Some(true), |slot| {
                                    slot.child(mark(IconNamed::path(IconName::Check), ink))
                                }),
                        )
                    })
                    .when_some(item.icon.clone(), |row, icon| {
                        row.child(mark(icon, theme.muted()))
                    })
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(item.label.clone()),
                    )
                    .when_some(shortcut, |row, key| {
                        row.child(
                            div()
                                .flex_none()
                                .step(Step::Small)
                                .tone(Tone::Muted, theme)
                                .child(key),
                        )
                    })
                    .when(reachable, |row| {
                        row.on_hover(cx.listener(move |menu, hovered: &bool, _, cx| {
                            if *hovered {
                                menu.select(Some(ix), cx);
                            }
                        }))
                        .on_click(cx.listener(
                            move |menu, event: &ClickEvent, window, cx| {
                                menu.choose(ix, event, window, cx);
                            },
                        ))
                    })
                    .into_any_element()
            }
        }
    }
}

impl EventEmitter<DismissEvent> for PopupMenu {}

impl Focusable for PopupMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PopupMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let checks = self.items.iter().any(|item| item.checked.is_some());
        let rows: Vec<AnyElement> = (0..self.items.len())
            .map(|ix| self.row(ix, checks, &theme, window, cx))
            .collect();
        floating(&theme).child(
            div()
                .id("menu")
                .debug_selector(|| "menu".to_owned())
                .relative()
                .role(gpui::Role::Menu)
                .when_some(
                    self.name.clone(),
                    gpui::StatefulInteractiveElement::aria_label,
                )
                .track_focus(&self.focus)
                .key_context("PopupMenu")
                .on_key_down(cx.listener(Self::key_down))
                .on_mouse_down_out(cx.listener(|menu, _, _, cx| menu.dismiss(cx)))
                .occlude()
                .flex()
                .flex_col()
                .p(px(Space::Tight.px()))
                .min_w(self.min_width.unwrap_or(px(MIN_WIDTH)))
                .when_some(self.max_width, gpui::Styled::max_w)
                .children(rows),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, TestAppContext, VisualTestContext, actions};

    use super::*;
    use crate::test::TestWindowExt as _;

    actions!(menu_test, [Copy, Paste, Remove]);

    struct Probe {
        menu: Entity<PopupMenu>,
        done: usize,
        copied: usize,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let menu = PopupMenu::build(window, cx, |menu, _, _| {
                menu.accessibility_label("Edit")
                    .label("Clipboard")
                    .menu_with_icon("Copy", IconName::Copy, Box::new(Copy))
                    .menu_with_disabled("Paste", Box::new(Paste), true)
                    .separator()
                    .menu_with_check("Wrap lines", true, Box::new(Paste))
                    .item(
                        PopupMenuItem::new("Remove")
                            .danger()
                            .action(Box::new(Remove)),
                    )
            });
            cx.subscribe(&menu, |probe: &mut Self, _, _: &DismissEvent, _| {
                probe.done += 1;
            })
            .detach();
            Self {
                menu,
                done: 0,
                copied: 0,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .size_full()
                .flex()
                .items_start()
                .bg(cx.theme().ground())
                .on_action(cx.listener(|probe, _: &Copy, _, _| probe.copied += 1))
                .child(self.menu.clone())
        }
    }

    crate::test::states!(Probe::new, (240., 220.), ["menu"]);

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, Probe::new);
        window.update(|window, cx| {
            let focus = probe.read(cx).menu.read(cx).focus.clone();
            focus.focus(window, cx);
        });
        window.run_until_parked();
        (probe, window)
    }

    #[gpui::test]
    fn the_arrows_pass_what_cannot_be_chosen_and_return_chooses(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let selected = |window: &mut VisualTestContext| {
            probe.read_with(window, |probe, cx| probe.menu.read(cx).selected)
        };
        window.update(|window, cx| window.press("down", cx));
        assert_eq!(
            selected(&mut window),
            Some(1),
            "the first command, past the label"
        );
        window.update(|window, cx| window.press("down", cx));
        assert_eq!(
            selected(&mut window),
            Some(4),
            "past the disabled one and the line"
        );
        window.update(|window, cx| window.press("end", cx));
        assert_eq!(selected(&mut window), Some(5));
        window.update(|window, cx| window.press("down", cx));
        assert_eq!(selected(&mut window), Some(1), "round from the end");
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |probe, _| (probe.copied, probe.done)),
            (1, 1)
        );
    }

    #[gpui::test]
    fn escape_and_a_press_outside_close_it(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.done), 1);
        window.simulate_click(gpui::point(px(230.), px(210.)), Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.done), 2);
    }
}
