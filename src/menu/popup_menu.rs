//! The list a menu shows.

use std::rc::Rc;

use gpui::{
    Action, AnyElement, App, AppContext as _, ClickEvent, Context, DismissEvent, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseDownEvent, ParentElement as _, Pixels, Point, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, anchored, deferred, div,
    prelude::FluentBuilder as _, px, svg,
};

use gpui_base::ElementExt as _;
use crate::draw::{Outline, Radius};
use crate::Side;
use crate::draw::Fade;
use crate::icon::{Icon, IconName, IconNamed};
use crate::popover::{BORDER, floating};
use crate::scroll::Scrollbar;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::unit_in;
use crate::theme::{ActiveTheme as _, Danger, Theme, Tone};
use gpui_base::{A11yDisabledExt as _, CheckboxState, TestSupportExt as _};

/// The height of a command's row.
const ROW: f32 = 28.;
/// The width a menu takes at least, unless told.
const MIN_WIDTH: f32 = 160.;
/// The side of an icon or a check in a row.
const MARK: f32 = 16.;
/// The height a scrollable menu takes at most, unless told: half the window, up to this.
const MAX_HEIGHT: f32 = 450.;
/// GPUI Kit treats a menu with more than twenty rows as scrollable by default.
const LONG_MENU: usize = 20;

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

/// A row of a [`PopupMenu`]: a command ([`Self::new`]), a link ([`Self::link`]), a menu of its own
/// ([`Self::submenu`]), a line between groups ([`Self::separator`]) or a group's name ([`Self::label`]).
pub struct PopupMenuItem {
    kind: Kind,
    submenu: Option<Entity<PopupMenu>>,
    label: SharedString,
    name: Option<SharedString>,
    icon: Option<SharedString>,
    run: Run,
    disabled: bool,
    checked: Option<bool>,
    toggle: Option<ReadToggle>,
    danger: bool,
    draw: Option<Draw>,
}

type ReadToggle = Rc<dyn Fn(&App) -> CheckboxState>;

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Command,
    Submenu,
    Separator,
    Label,
}

impl gpui::prelude::FluentBuilder for PopupMenuItem {}

impl PopupMenuItem {
    /// A command with the words `label`, which do nothing until [`Self::on_click`] or [`Self::action`] says.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            kind: Kind::Command,
            submenu: None,
            label: label.into(),
            name: None,
            icon: None,
            run: Run::Nothing,
            disabled: false,
            checked: None,
            toggle: None,
            danger: false,
            draw: None,
        }
    }

    /// A command drawn by `builder` in place of its words, as GPUI Kit's. Name it for assistive technology with
    /// [`Self::accessibility_label`].
    pub fn element<F, E>(builder: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        Self {
            draw: Some(Rc::new(move |window, cx| {
                builder(window, cx).into_any_element()
            })),
            ..Self::new("")
        }
    }

    /// A row that opens `menu` beside it, as GPUI Kit's `PopupMenuItem::submenu`: under the pointer, or by Right,
    /// Return or Space; Left goes back. A command chosen in it closes every menu.
    pub fn submenu(label: impl Into<SharedString>, menu: Entity<PopupMenu>) -> Self {
        Self {
            kind: Kind::Submenu,
            submenu: Some(menu),
            ..Self::new(label)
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
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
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
        matches!(self.kind, Kind::Command | Kind::Submenu) && !self.disabled
    }
}

/// GPUI Kit's `PopupMenu` in saseon's lines: a list of commands in a floating box, with lines between groups, a group's
/// name, an icon, a check, the key of a command's action at its end. The arrows go along the commands that can be
/// chosen, round from the ends, Home and End to the first and the last; Return, Space or a press chooses one, and
/// the menu closes; Escape or a press outside closes it with nothing chosen. A row may open a menu of its own beside
/// it ([`Self::submenu`]), under the pointer or by Right, and Left comes back. It is read as a menu, each command as a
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
    max_height: Option<Pixels>,
    scrollable: bool,
    scroll: ScrollHandle,
    check_side: Side,
    first_line: bool,
    external_link_icon: bool,
    /// The menu this one opens from, when it is a submenu.
    parent: Option<WeakEntity<Self>>,
    /// Where it was drawn last, for a submenu to tell a press on it from one outside.
    /// Where its box was laid out.
    place: Rc<std::cell::Cell<gpui::Bounds<Pixels>>>,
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
            max_height: None,
            scrollable: false,
            scroll: ScrollHandle::new(),
            check_side: Side::Left,
            first_line: false,
            external_link_icon: true,
            parent: None,
            place: Rc::default(),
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

    /// Limit the menu's height. It always fits within the window and scrolls if necessary.
    #[must_use]
    pub fn max_h(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Limit the default height to half the window, up to 450px at the default text size.
    /// Menus with more than 20 rows have this limit automatically. [`Self::max_h`] takes precedence.
    #[must_use]
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// The side of the row its options' checks are on: before the words ([`Side::Left`], the default) or at the end.
    #[must_use]
    pub fn check_side(mut self, side: Side) -> Self {
        self.check_side = side;
        self
    }

    /// A row that opens a menu of its own, filled by `f`, as GPUI Kit's `PopupMenu::submenu`.
    #[must_use]
    pub fn submenu(
        self,
        label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl Fn(Self, &mut Window, &mut Context<Self>) -> Self + 'static,
    ) -> Self {
        self.submenu_with_icon(None, label, window, cx, f)
    }

    /// A row with an icon that opens a menu of its own, filled by `f`.
    #[must_use]
    pub fn submenu_with_icon(
        self,
        icon: Option<Icon>,
        label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl Fn(Self, &mut Window, &mut Context<Self>) -> Self + 'static,
    ) -> Self {
        let label = label.into();
        let menu = Self::build(window, cx, f);
        let parent = cx.entity().downgrade();
        menu.update(cx, |menu, _| {
            menu.parent = Some(parent);
            menu.name.get_or_insert_with(|| label.clone());
        });
        let mut item = PopupMenuItem::submenu(label, menu);
        item.icon = icon.map(crate::icon::glyph);
        self.item(item)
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
        icon: impl Into<crate::icon::Icon>,
        action: Box<dyn Action>,
    ) -> Self {
        self.item(PopupMenuItem::new(label).icon(icon).action(action))
    }

    /// Keep the icons of multi-line menu items beside the first line.
    #[must_use]
    pub fn align_icons_to_first_line(mut self, enabled: bool) -> Self {
        self.first_line = enabled;
        self
    }

    /// A toggle that stays open and reads its state after each change.
    #[must_use]
    pub fn menu_toggle(
        self,
        label: impl Into<SharedString>,
        checked: impl Fn(&App) -> bool + 'static,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu_toggle_state(
            label,
            move |cx| {
                if checked(cx) {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                }
            },
            toggle,
        )
    }

    /// A persistent toggle that also presents a mixed state to assistive technology.
    #[must_use]
    pub fn menu_toggle_state(
        self,
        label: impl Into<SharedString>,
        state: impl Fn(&App) -> CheckboxState + 'static,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut item = PopupMenuItem::new(label).on_click(toggle);
        item.toggle = Some(Rc::new(state));
        self.item(item)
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

    /// A command drawn by `builder` that sends `action`, as GPUI Kit's.
    #[must_use]
    pub fn menu_element<F, E>(self, action: Box<dyn Action>, builder: F) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.item(PopupMenuItem::element(builder).action(action))
    }

    /// A command drawn by `builder` that sends `action`, out of reach when `disabled`, as GPUI Kit's.
    #[must_use]
    pub fn menu_element_with_disabled<F, E>(
        self,
        action: Box<dyn Action>,
        disabled: bool,
        builder: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.item(
            PopupMenuItem::element(builder)
                .action(action)
                .disabled(disabled),
        )
    }

    /// A command with an icon, drawn by `builder`, that sends `action`, as GPUI Kit's.
    #[must_use]
    pub fn menu_element_with_icon<F, E>(
        self,
        icon: impl Into<crate::icon::Icon>,
        action: Box<dyn Action>,
        builder: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.item(PopupMenuItem::element(builder).icon(icon).action(action))
    }

    /// An option drawn by `builder` that sends `action`, checked while `checked`, as GPUI Kit's.
    #[must_use]
    pub fn menu_element_with_check<F, E>(
        self,
        checked: bool,
        action: Box<dyn Action>,
        builder: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut App) -> E + 'static,
        E: IntoElement,
    {
        self.item(
            PopupMenuItem::element(builder)
                .checked(checked)
                .action(action),
        )
    }

    /// Whether a link shows the arrow out of a box after its words; it does unless told, as GPUI Kit's.
    #[must_use]
    pub fn external_link_icon(mut self, visible: bool) -> Self {
        self.external_link_icon = visible;
        self
    }

    /// Makes the menu again with `f`, from no rows, keeping how it is set up, as GPUI Kit's: for a menu that is open
    /// while what it offers changes.
    pub fn rebuild(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl FnOnce(Self, &mut Window, &mut Context<Self>) -> Self,
    ) {
        let mut menu = std::mem::replace(self, Self::new(cx));
        menu.items.clear();
        menu.selected = None;
        menu.scroll = ScrollHandle::new();
        *self = f(menu, window, cx);
        cx.notify();
    }

    /// A link, opened by the system's browser.
    #[must_use]
    pub fn link(self, label: impl Into<SharedString>, href: impl Into<SharedString>) -> Self {
        self.item(PopupMenuItem::link(label, href))
    }

    /// A link with `icon` in place of the arrow out of a box, opened by the system's browser, as GPUI Kit's.
    #[must_use]
    pub fn link_with_icon(
        self,
        label: impl Into<SharedString>,
        icon: impl Into<crate::icon::Icon>,
        href: impl Into<SharedString>,
    ) -> Self {
        self.item(PopupMenuItem::link(label, href).icon(icon))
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
            if let Some(open) = self.open_submenu().cloned() {
                open.update(cx, |menu, cx| menu.select(None, cx));
            }
            self.selected = ix;
            cx.notify();
        }
    }

    /// A picker opens on its current value. A context menu's checks are independent commands.
    pub(super) fn reveal_checked(&mut self) {
        let mut checked = self.items.iter().enumerate().filter(|(_, item)| {
            item.checked == Some(true) && item.toggle.is_none() && item.reachable()
        });
        // A set of switches has no single current value.
        if let Some((ix, _)) = checked.next()
            && checked.next().is_none()
        {
            self.selected = Some(ix);
            self.scroll.scroll_to_item(ix);
        }
    }

    /// Keep keyboard navigation visible without snapping back when the pointer scrolls.
    fn navigate(&mut self, from: Option<usize>, step: isize, cx: &mut Context<Self>) {
        let next = self.next(from, step);
        if let Some(ix) = next {
            self.scroll.scroll_to_item(ix);
        }
        self.select(next, cx);
    }

    /// The submenu of the row the arrows or the pointer are on, which is open beside it.
    fn open_submenu(&self) -> Option<&Entity<Self>> {
        self.items.get(self.selected?)?.submenu.as_ref()
    }

    /// Go into the open submenu: its first command, and the keys.
    fn enter_submenu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.open_submenu().cloned() else {
            return false;
        };
        open.update(cx, |menu, cx| {
            menu.navigate(None, 1, cx);
            menu.focus.focus(window, cx);
        });
        cx.notify();
        true
    }

    /// Back from a submenu to the menu it opens from, the row that opens it still chosen.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(parent) = self.parent.as_ref().and_then(WeakEntity::upgrade) else {
            return false;
        };
        self.select(None, cx);
        parent.update(cx, |menu, cx| {
            menu.focus.focus(window, cx);
            cx.notify();
        });
        true
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        match key {
            "down" => self.navigate(self.selected, 1, cx),
            "up" => self.navigate(self.selected, -1, cx),
            "home" => self.navigate(None, 1, cx),
            "end" => self.navigate(None, -1, cx),
            "enter" | "space" => match self.selected {
                Some(ix) => self.choose(ix, &ClickEvent::default(), window, cx),
                None => return,
            },
            "right" => {
                // A submenu keeps Left and Right from the menu it opens from, which would open it again.
                if !self.enter_submenu(window, cx) && self.parent.is_none() {
                    return;
                }
            }
            "left" => {
                if !self.leave(window, cx) {
                    return;
                }
            }
            "escape" => self.dismiss(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Close the menu with nothing chosen, and the menus it opens from.
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        cx.emit(DismissEvent);
        if let Some(parent) = self.parent.as_ref().and_then(WeakEntity::upgrade) {
            parent.update(cx, Self::dismiss);
        }
    }

    /// A press outside the menu: it closes them all, unless it is in a submenu open beside it, which hears it, or in
    /// a menu this one opens from.
    fn pressed_out(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.open_submenu().is_some() || self.in_a_parent(event.position, cx) {
            return;
        }
        self.dismiss(cx);
    }

    /// Where the commands' actions go: the action context of the first menu, or that menu itself, for a submenu's
    /// own focus is not in the view that takes them.
    fn context(&self, cx: &App) -> Option<FocusHandle> {
        if self.action_context.is_some() {
            return self.action_context.clone();
        }
        let mut context = None;
        let mut parent = self.parent.as_ref().and_then(WeakEntity::upgrade);
        while let Some(menu) = parent {
            let menu = menu.read(cx);
            context = menu
                .action_context
                .clone()
                .or_else(|| Some(menu.focus.clone()));
            parent = menu.parent.as_ref().and_then(WeakEntity::upgrade);
        }
        context
    }

    fn in_a_parent(&self, position: Point<Pixels>, cx: &App) -> bool {
        let mut parent = self.parent.as_ref().and_then(WeakEntity::upgrade);
        while let Some(menu) = parent {
            let menu = menu.read(cx);
            if menu.place.get().contains(&position) {
                return true;
            }
            parent = menu.parent.as_ref().and_then(WeakEntity::upgrade);
        }
        false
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
        if item.kind == Kind::Submenu {
            self.select(Some(ix), cx);
            self.enter_submenu(window, cx);
            return;
        }
        match &item.run {
            Run::Nothing => {}
            Run::Click(handler) => handler(event, window, cx),
            Run::Link(href) => cx.open_url(href),
            Run::Action(action) => {
                let action = action.boxed_clone();
                let context = self.context(cx);
                window.defer(cx, move |window, cx| {
                    if let Some(context) = context {
                        context.focus(window, cx);
                    }
                    window.dispatch_action(action, cx);
                });
            }
        }
        if item.toggle.is_some() {
            cx.notify();
        } else {
            self.dismiss(cx);
        }
    }

    fn shortcut(&self, item: &PopupMenuItem, window: &Window, cx: &App) -> Option<SharedString> {
        let Run::Action(action) = &item.run else {
            return None;
        };
        let context = self.context(cx);
        let focus = context.as_ref().unwrap_or(&self.focus);
        let key = saseon_kit::kbd::binding_for_action_in(action.as_ref(), focus, window)?;
        Some(saseon_kit::kbd::format(&key, saseon_core::title_bar::system(cx)).into())
    }

    fn row(
        &self,
        ix: usize,
        checks: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let item = &self.items[ix];
        match item.kind {
            Kind::Separator => div()
                .flex_none()
                .my(unit(Space::Tight.px()))
                .h(px(1.))
                .bg(theme.hair())
                .into_any_element(),
            Kind::Label => div()
                .flex_none()
                .id(ElementId::NamedInteger("menu-label".into(), ix as u64))
                .h(unit(ROW))
                .flex()
                .items_center()
                .pad_x(Space::Near)
                .step(Step::Small)
                .tone(Tone::Muted, theme)
                .child(item.label.clone())
                .into_any_element(),
            Kind::Command | Kind::Submenu => {
                let selected = self.selected == Some(ix);
                let checked = item.toggle.as_ref().map(|read| read(cx)).or_else(|| {
                    item.checked.map(|on| {
                        if on {
                            CheckboxState::Checked
                        } else {
                            CheckboxState::Unchecked
                        }
                    })
                });
                let check_end = self.check_side == Side::Right;
                let reachable = item.reachable();
                let ink = if item.danger {
                    theme.danger(Danger::Tone)
                } else {
                    theme.ink()
                };
                let shortcut = self.shortcut(item, window, cx);
                let drawn = item.draw.clone().map(|draw| draw(window, cx));
                let mark = |icon: SharedString, color| {
                    svg()
                        .path(icon)
                        .size(unit(MARK))
                        .flex_none()
                        .text_color(color)
                };
                let check = || {
                    div()
                        .size(unit(MARK))
                        .flex_none()
                        .when(checked == Some(CheckboxState::Checked), |slot| {
                            slot.child(mark(IconNamed::path(IconName::Check), ink))
                        })
                        .when(checked == Some(CheckboxState::Indeterminate), |slot| {
                            slot.child(mark(IconNamed::path(IconName::Minus), ink))
                        })
                };
                div()
                    .id(ElementId::NamedInteger("menu-item".into(), ix as u64))
                    .role(if checked.is_some() {
                        gpui::Role::MenuItemCheckBox
                    } else {
                        gpui::Role::MenuItem
                    })
                    .aria_label(item.name.clone().unwrap_or_else(|| item.label.clone()))
                    .when_some(checked, |row, value| {
                        row.aria_toggled(match value {
                            CheckboxState::Checked => gpui::Toggled::True,
                            CheckboxState::Unchecked => gpui::Toggled::False,
                            CheckboxState::Indeterminate => gpui::Toggled::Mixed,
                        })
                    })
                    .when(
                        selected,
                        gpui::StatefulInteractiveElement::aria_active_descendant,
                    )
                    .when(item.kind == Kind::Submenu, |row| {
                        row.aria_expanded(selected && reachable)
                    })
                    .relative()
                    .flex()
                    .flex_none()
                    .map(|row| {
                        if self.first_line {
                            row.min_h(unit(ROW))
                                .items_start()
                                .py(unit((ROW - MARK) * 0.5))
                        } else {
                            row.h(unit(ROW)).items_center()
                        }
                    })
                    .gap(unit(Space::Near.px()))
                    .pad_x(Space::Near)
                    .step(Step::Body)
                    .text_color(ink)
                    .when(selected && reachable, |row| {
                        row.child(Outline::of(Radius::Key).plate(Some(theme.panel2()), None))
                    })
                    .when(!reachable, |row| row.fade(Fade::Disabled))
                    .when(checks && !check_end, |row| row.child(check()))
                    .when_some(
                        item.icon.clone().filter(|icon| {
                            self.external_link_icon
                                || *icon != IconNamed::path(IconName::ExternalLink)
                        }),
                        |row, icon| row.child(mark(icon, theme.muted())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .when(!self.first_line, gpui::Styled::whitespace_nowrap)
                            .child(drawn.unwrap_or_else(|| item.label.clone().into_any_element())),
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
                    .when(checks && check_end, |row| row.child(check()))
                    .when(item.kind == Kind::Submenu, |row| {
                        row.child(mark(IconNamed::path(IconName::ChevronRight), theme.muted()))
                    })
                    .when_some(
                        item.submenu.clone().filter(|_| selected && reachable),
                        |row, menu| row.child(beside(menu)),
                    )
                    .when(reachable, |row| {
                        row.on_mouse_move(cx.listener(
                            move |menu, _: &gpui::MouseMoveEvent, _, cx| {
                                if menu.selected != Some(ix) {
                                    menu.select(Some(ix), cx);
                                }
                            },
                        ))
                        .on_click(cx.listener(
                            move |menu, event: &ClickEvent, window, cx| {
                                menu.choose(ix, event, window, cx);
                            },
                        ))
                    })
                    .test_support()
                    .a11y_disabled(!reachable)
                    .into_any_element()
            }
        }
    }
}

/// A submenu, floated beside the row that opens it, flipped to the other side where it does not fit.
fn beside(menu: Entity<PopupMenu>) -> impl IntoElement {
    div()
        .absolute()
        .top(unit(-Space::Tight.px() - 1.))
        .left_full()
        .ml(unit(Space::Tight.px() + 1.))
        .child(
            deferred(
                anchored()
                    .snap_to_window_with_margin(super::WINDOW_MARGIN)
                    .child(
                        div()
                            .id("submenu")
                            .debug_selector(|| "submenu".to_owned())
                            .occlude()
                            .child(menu),
                    ),
            )
            .with_priority(1),
        )
}

/// `when` and `map` while it is built, as GPUI Kit's.
impl gpui::prelude::FluentBuilder for PopupMenu {}

impl EventEmitter<DismissEvent> for PopupMenu {}

impl Focusable for PopupMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PopupMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let checks = self
            .items
            .iter()
            .any(|item| item.checked.is_some() || item.toggle.is_some());
        let rows: Vec<AnyElement> = (0..self.items.len())
            .map(|ix| self.row(ix, checks, &theme, window, cx))
            .collect();
        // Placement moves the box but cannot shrink it. Keep the frame and the menu's
        // own padding inside the available room, including when the window is resized.
        let available = crate::popover::room(window);
        let frame = unit_in(window, BORDER) * 2.;
        let room = available.height;
        let padding = unit_in(window, Space::Tight.px()) * 2.;
        let max_height = match self.max_height {
            Some(height) => height.min(room),
            None if self.scrollable || self.items.len() > LONG_MENU => {
                (window.viewport_size().height * 0.5)
                    .min(unit_in(window, MAX_HEIGHT))
                    .max(unit_in(window, ROW) + padding + frame)
                    .min(room)
            }
            None => room,
        };
        let rows_height = (max_height - frame - padding).max(px(0.));
        if let Some(ix) = self.selected
            && rows_height < self.scroll.bounds().size.height
        {
            self.scroll.scroll_to_item(ix);
        }
        let width = (available.width - frame).max(px(0.));
        let max_width = self.max_width.unwrap_or(width).min(width);
        let min_width = self
            .min_width
            .unwrap_or(unit_in(window, MIN_WIDTH))
            .min(max_width);
        let place = Rc::clone(&self.place);
        floating(&theme).on_prepaint(move |bounds, _, _| place.set(bounds)).child(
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
                .on_mouse_down_out(cx.listener(|menu, event, _, cx| menu.pressed_out(event, cx)))
                .occlude()
                .flex()
                .flex_col()
                .p(unit(Space::Tight.px()))
                .min_w(min_width)
                .max_w(max_width)
                .child(
                    div()
                        .id("menu-rows")
                        .debug_selector(|| "menu-rows".to_owned())
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .max_h(rows_height)
                        .children(rows),
                )
                .child(Scrollbar::vertical(&self.scroll).id("menu-scrollbar")),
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
    fn the_missing_corner_cannot_hover_or_choose_a_menu_item(cx: &mut TestAppContext) {
        use crate::test::TestQueryExt as _;
        let (probe, mut window) = opened(cx);
        let menu = probe.read_with(&window, |probe, _| probe.menu.clone());
        window.update(|window, cx| {
            menu.update(cx, |menu, cx| {
                menu.rebuild(window, cx, |menu, _, _| menu.menu("Copy", Box::new(Copy)));
            });
        });
        window.run_until_parked();
        let row = window.update(|window, _| window.find_by_label("Copy").bounds());
        let outside = row.top_right() + gpui::point(px(-0.5), px(0.5));
        assert!(row.contains(&outside));
        window.simulate_mouse_move(outside, None, Modifiers::none());
        window.run_until_parked();
        assert_eq!(menu.read_with(&window, |menu, _| menu.selected), None);
        window.simulate_click(outside, Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.copied), 0);
        window.simulate_mouse_move(row.center(), None, Modifiers::none());
        window.run_until_parked();
        assert_eq!(menu.read_with(&window, |menu, _| menu.selected), Some(0));
        window.simulate_click(row.center(), Modifiers::none());
        window.run_until_parked();
        assert_eq!(probe.read_with(&window, |probe, _| probe.copied), 1);
    }

    #[gpui::test]
    fn menu_queries_read_the_rendered_label_check_and_bounds(cx: &mut TestAppContext) {
        use crate::test::TestQueryExt as _;

        let (_, mut window) = opened(cx);
        window.update(|window, _| {
            let command = window.find_by_label("Copy");
            let checked = window.find_by_label("Wrap lines");
            assert_eq!(window.find_by_label("Paste").disabled(), Some(true));
            assert_eq!(command.disabled(), None);
            assert_eq!(command.role(), Some(gpui::Role::MenuItem));
            assert_eq!(checked.role(), Some(gpui::Role::MenuItemCheckBox));
            assert_eq!(checked.checked(), Some(true));
            assert!(command.visible() && checked.visible());
            assert!(command.bounds().bottom() <= checked.bounds().top());
        });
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

    /// A menu whose second row opens another, open, and whose options are checked at the end.
    mod kit_elements {
        use super::super::*;
        use super::{Copy, Paste};

        struct Probe {
            menu: Entity<PopupMenu>,
        }

        impl Probe {
            fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
                let menu = PopupMenu::build(window, cx, |menu, _, _| {
                    menu.accessibility_label("Kit")
                        .external_link_icon(false)
                        .item(
                            PopupMenuItem::element(|_, _| {
                                div().flex().gap(px(4.)).child("Drawn").child("row")
                            })
                            .accessibility_label("Drawn row"),
                        )
                        .menu_element_with_check(true, Box::new(Copy), |_, _| {
                            div().child("Checked")
                        })
                        .menu_element_with_icon(IconName::Info, Box::new(Paste), |_, _| {
                            div().child("With icon")
                        })
                        .link("Site", "https://saseon.xiyo.dev")
                        .link_with_icon("Code", IconName::Github, "https://github.com")
                });
                Self { menu }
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
                    .child(self.menu.clone())
            }
        }

        crate::test::states!(Probe::new, (300., 200.), ["menu"]);

        #[gpui::test]
        fn rebuild_starts_from_no_rows(cx: &mut gpui::TestAppContext) {
            cx.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
            });
            let (probe, mut window) = crate::test::open(cx, Probe::new);
            let menu = probe.read_with(&window, |probe, _| probe.menu.clone());
            window.update(|window, cx| {
                menu.update(cx, |menu, cx| {
                    menu.rebuild(window, cx, |menu, _, _| menu.menu("Only", Box::new(Copy)));
                });
            });
            let labels = menu.read_with(&window, |menu, _| {
                menu.items
                    .iter()
                    .map(|item| item.label.to_string())
                    .collect::<Vec<_>>()
            });
            assert_eq!(labels, ["Only"]);
            assert_eq!(
                menu.read_with(&window, |menu, _| menu.name.clone()),
                Some("Kit".into()),
                "kept how it was set up"
            );
        }
    }

    mod submenus {
        use gpui::{Modifiers, TestAppContext, VisualTestContext};

        use super::super::*;
        use super::{Copy, Paste};
        use crate::test::TestWindowExt as _;

        pub(super) struct Probe {
            menu: Entity<PopupMenu>,
            done: usize,
            copied: usize,
        }

        impl Probe {
            pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
                let menu = PopupMenu::build(window, cx, |menu, window, cx| {
                    menu.accessibility_label("View")
                        .check_side(Side::Right)
                        .menu_with_check("Wrap lines", true, Box::new(Paste))
                        .submenu("Share", window, cx, |menu, _, _| {
                            menu.menu("Copy link", Box::new(Copy))
                                .menu("Paste link", Box::new(Paste))
                        })
                        .menu("Paste", Box::new(Paste))
                });
                menu.update(cx, |menu, _| menu.selected = Some(1));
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

            fn child(&self, cx: &App) -> Entity<PopupMenu> {
                self.menu.read(cx).items[1]
                    .submenu
                    .clone()
                    .expect("the second row opens a menu")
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

        crate::test::states!(Probe::new, (420., 160.), ["menu", "submenu"]);

        fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
            cx.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
            });
            let (probe, mut window) = crate::test::open(cx, Probe::new);
            window.simulate_resize(gpui::size(px(420.), px(160.)));
            window.update(|window, cx| {
                probe.update(cx, |probe, cx| {
                    probe.menu.update(cx, |menu, cx| {
                        menu.select(None, cx);
                        menu.focus.focus(window, cx);
                    });
                });
            });
            window.run_until_parked();
            (probe, window)
        }

        #[gpui::test]
        fn right_goes_in_left_comes_back_and_a_choice_closes_both(cx: &mut TestAppContext) {
            let (probe, mut window) = opened(cx);
            let child = probe.read_with(&window, Probe::child);
            window.update(|window, cx| {
                window.press("down", cx);
                window.press("down", cx);
            });
            window.run_until_parked();
            assert!(
                window.debug_bounds("submenu").is_some(),
                "the row the arrows are on opens its menu"
            );
            window.update(|window, cx| window.press("right", cx));
            window.run_until_parked();
            assert_eq!(child.read_with(&window, |menu, _| menu.selected), Some(0));
            assert!(window.update(|window, cx| child.read(cx).focus.is_focused(window)));
            window.update(|window, cx| window.press("left", cx));
            window.run_until_parked();
            assert_eq!(child.read_with(&window, |menu, _| menu.selected), None);
            assert_eq!(
                probe.read_with(&window, |probe, cx| probe.menu.read(cx).selected),
                Some(1),
                "back on the row that opens it"
            );
            window.update(|window, cx| window.press("enter", cx));
            window.run_until_parked();
            assert_eq!(child.read_with(&window, |menu, _| menu.selected), Some(0));
            window.update(|window, cx| window.press("enter", cx));
            window.run_until_parked();
            assert_eq!(
                probe.read_with(&window, |probe, _| (probe.copied, probe.done)),
                (1, 1),
                "the submenu's command is sent and the menu it opens from closes"
            );
        }

        #[gpui::test]
        fn the_pointer_opens_it_and_a_press_in_it_does_not_close_the_menu(cx: &mut TestAppContext) {
            let (probe, mut window) = opened(cx);
            let row = window
                .debug_bounds("menu")
                .expect("the menu is drawn")
                .origin
                + gpui::point(px(40.), px(4. + 28. + 14.));
            window.simulate_mouse_move(row, None, Modifiers::none());
            window.run_until_parked();
            let submenu = window
                .debug_bounds("submenu")
                .expect("the pointer opens it");
            assert!(
                submenu.origin.x > row.x,
                "it stands beside the menu, not over it"
            );
            window.simulate_click(
                submenu.origin + gpui::point(px(40.), px(18.)),
                Modifiers::none(),
            );
            window.run_until_parked();
            assert_eq!(
                probe.read_with(&window, |probe, _| (probe.copied, probe.done)),
                (1, 1),
                "a press in the submenu chooses there, then both close"
            );
            window.simulate_click(gpui::point(px(410.), px(150.)), Modifiers::none());
            window.run_until_parked();
            assert_eq!(probe.read_with(&window, |probe, _| probe.done), 2);
        }
    }
}
