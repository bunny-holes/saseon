//! GPUI Kit's command palette: a search over a list of commands, in groups, each with its key, which the arrows move
//! along and Return runs.
//!
//! [`Command`] holds the entries and how they are drawn, again on every frame; [`CommandState`] holds what the person
//! does with them: the search, the command the arrows are on, and the focus.

use std::rc::Rc;

use gpui::{
    Action, AnyElement, App, AppContext as _, Context, DefiniteLength, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    div, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::IndexPath;

use crate::draw::{Chamfer, Fade, chosen_plate};
use crate::icon::{IconName, IconNamed};
use crate::input::{Input, InputEvent, InputState};
use crate::space::Space;
use crate::spinner::Spinner;
use crate::styled::StyledExt as _;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Theme, Tone};
use crate::{Disableable, Sizable as _, component::Size};

/// The height of a command's row and of a group's heading.
const ROW: f32 = 32.;
/// The side of a command's icon and of the check after a command that is on.
const MARK: f32 = 16.;
/// How tall the list grows before it scrolls, unless [`Command::max_h`] says otherwise.
const MAX_HEIGHT: f32 = 300.;

/// What a [`Command`] calls with a path.
type OnPath = Rc<dyn Fn(IndexPath, &mut Window, &mut App)>;
/// What a [`Command`] calls with the search.
type OnQuery = Rc<dyn Fn(&str, &mut Window, &mut App)>;
/// What a [`Command`] calls when it is let go.
type OnCancel = Rc<dyn Fn(&mut Window, &mut App)>;
/// A command that can be chosen, by where it was given, with the action it runs.
type Runs = (IndexPath, Option<Box<dyn Action>>);
/// What a [`Command`] draws from its state: its heading, its foot or what it shows when nothing is found.
type Slot = Box<dyn Fn(&CommandState, &mut Window, &mut App) -> AnyElement>;
/// What a [`CommandItem`] draws in place of its icon and words.
type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// GPUI Kit's `CommandItem`: one command, with its words, its icon, the action it runs and the key that runs it.
#[derive(Default)]
pub struct CommandItem {
    label: SharedString,
    icon: Option<SharedString>,
    action: Option<Box<dyn Action>>,
    checked: bool,
    keywords: Vec<SharedString>,
    disabled: bool,
    draw: Option<Draw>,
}

impl Clone for CommandItem {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            icon: self.icon.clone(),
            action: self.action.as_ref().map(|action| action.boxed_clone()),
            checked: self.checked,
            keywords: self.keywords.clone(),
            disabled: self.disabled,
            draw: self.draw.clone(),
        }
    }
}

impl CommandItem {
    /// A command with no words yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The words it shows, which a search looks in.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The icon before its words.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// The action it runs when it is chosen; the key bound to it shows at the row's end.
    #[must_use]
    pub fn action(mut self, action: Box<dyn Action>) -> Self {
        self.action = Some(action);
        self
    }

    /// Whether it is on, with a check at the row's end; a key bound to its action takes that place.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Other words a search finds it by, which it does not show.
    #[must_use]
    pub fn keywords<I, S>(mut self, keywords: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// What the row draws in place of its icon and words, as GPUI Kit's: its words still name it and are searched,
    /// and the row takes the height of what it draws, at least a row's.
    #[must_use]
    pub fn child<E: IntoElement>(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.draw = Some(Rc::new(move |window, cx| {
            draw(window, cx).into_any_element()
        }));
        self
    }

    /// Whether it is kept by a search for `query`: its words or one of its keywords hold the query, by any case.
    fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || std::iter::once(&self.label)
                .chain(&self.keywords)
                .any(|words| words.to_lowercase().contains(query))
    }
}

impl Disableable for CommandItem {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// GPUI Kit's `CommandGroup`: commands under a heading, which hides when a search keeps none of them.
#[derive(Clone, Default)]
pub struct CommandGroup {
    label: Option<SharedString>,
    items: Vec<CommandItem>,
}

impl CommandGroup {
    /// A group with no heading and no commands yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Its heading.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// One more command.
    #[must_use]
    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    /// More commands.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Its heading, if it has one.
    pub fn heading(&self) -> Option<&SharedString> {
        self.label.as_ref()
    }
}

/// GPUI Kit's `CommandEntry`: what a palette lists, in order.
#[derive(Clone)]
pub enum CommandEntry {
    /// A command outside any group.
    Item(CommandItem),
    /// Commands under a heading.
    Group(CommandGroup),
    /// A line between what comes before and after.
    Separator,
}

/// A command outside any group, as GPUI Kit's.
impl From<CommandItem> for CommandEntry {
    fn from(item: CommandItem) -> Self {
        Self::Item(item)
    }
}

/// Commands under a heading, as GPUI Kit's.
impl From<CommandGroup> for CommandEntry {
    fn from(group: CommandGroup) -> Self {
        Self::Group(group)
    }
}

/// What [`CommandState`] tells the app.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandEvent {
    /// The search changed to this.
    Query(SharedString),
}

/// GPUI Kit's `CommandState`: the search, the command the arrows are on, and the focus.
pub struct CommandState {
    input: Entity<InputState>,
    selected: Option<IndexPath>,
    /// The commands the search keeps that can be chosen, in the order they are drawn, as the last frame found them.
    reachable: Vec<IndexPath>,
    matched: usize,
    loading: bool,
    placeholder: SharedString,
    on_query: Option<OnQuery>,
    _change: Subscription,
}

impl EventEmitter<CommandEvent> for CommandState {}

impl CommandState {
    /// No search yet, the arrows on the first command.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).clean_on_escape());
        let change = cx.subscribe_in(&input, window, |state, input, event, window, cx| {
            if matches!(event, InputEvent::Change) {
                let query: SharedString = input.read(cx).value().to_string().into();
                state.selected = None;
                if let Some(on_query) = state.on_query.clone() {
                    on_query(&query, window, cx);
                }
                cx.emit(CommandEvent::Query(query));
                cx.notify();
            }
        });
        Self {
            input,
            selected: None,
            reachable: Vec::new(),
            matched: 0,
            loading: false,
            placeholder: SharedString::default(),
            on_query: None,
            _change: change,
        }
    }

    /// The search as it is now.
    pub fn query(&self, cx: &App) -> SharedString {
        self.input.read(cx).value().to_string().into()
    }

    /// Write `query` into the search, which narrows the list as typing would.
    pub fn set_query(
        &mut self,
        query: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = query.into();
        self.input
            .update(cx, |input, cx| input.set_value(query, window, cx));
    }

    /// Where the command the arrows are on was given: its group and its place in it.
    pub fn selected_index(&self) -> Option<IndexPath> {
        self.selected.or_else(|| self.reachable.first().copied())
    }

    /// Put the arrows on the command at `index`, or on the first again.
    pub fn set_selected_index(
        &mut self,
        index: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = index;
        cx.notify();
    }

    /// How many commands the search kept in the last frame, those that cannot be chosen too.
    pub fn matched_count(&self) -> usize {
        self.matched
    }

    /// Give the search the focus.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let focus = self.input.read(cx).focus_handle(cx);
        focus.focus(window, cx);
    }

    /// Show that the commands are being looked for, with a spinner in the search.
    pub fn set_loading(&mut self, loading: bool, _: &mut Window, cx: &mut Context<Self>) {
        self.loading = loading;
        cx.notify();
    }

    /// Whether the commands are being looked for.
    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Move the arrows `step` along the commands that can be chosen, round from the ends.
    fn step(&mut self, step: isize) -> Option<IndexPath> {
        let len = self.reachable.len().cast_signed();
        if len == 0 {
            return None;
        }
        let place = self
            .selected_index()
            .and_then(|at| self.reachable.iter().position(|&path| path == at));
        let next = match place {
            Some(place) => (place.cast_signed() + step).rem_euclid(len),
            None if step > 0 => 0,
            None => len - 1,
        };
        self.selected = Some(self.reachable[next as usize]);
        self.selected
    }
}

impl Focusable for CommandState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

/// GPUI Kit's `Command`: a command palette, a search over the commands it lists.
///
/// ```no_run
/// # use saseon::command::{Command, CommandGroup, CommandItem, CommandState};
/// # use saseon::IconName;
/// # use saseon::AppContext as _;
/// # fn palette(window: &mut saseon::Window, cx: &mut saseon::App) -> Command {
/// let state = cx.new(|cx| CommandState::new(window, cx));
/// Command::new(&state)
///     .group(
///         CommandGroup::new()
///             .label("Suggestions")
///             .item(CommandItem::new().label("Calendar").icon(IconName::Calendar)),
///     )
///     .placeholder("Type a command or search…")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Command {
    state: Entity<CommandState>,
    entries: Vec<CommandEntry>,
    searchable: bool,
    filterable: bool,
    bordered: bool,
    placeholder: SharedString,
    label: SharedString,
    max_h: DefiniteLength,
    on_query: Option<OnQuery>,
    on_select: Option<OnPath>,
    on_confirm: Option<OnPath>,
    on_cancel: Option<OnCancel>,
    empty: Option<Slot>,
    header: Option<Slot>,
    footer: Option<Slot>,
    size: Size,
    style: gpui::StyleRefinement,
}

impl Command {
    /// A palette that keeps what is done with it in `state`.
    pub fn new(state: &Entity<CommandState>) -> Self {
        Self {
            state: state.clone(),
            entries: Vec::new(),
            searchable: true,
            filterable: true,
            bordered: true,
            placeholder: "Search".into(),
            label: "Commands".into(),
            max_h: px(MAX_HEIGHT).into(),
            on_query: None,
            on_select: None,
            on_confirm: None,
            on_cancel: None,
            empty: None,
            header: None,
            footer: None,
            size: Size::Medium,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Taken, as GPUI Kit's: the line language draws cut corners, never round ones.
    #[must_use]
    pub fn rounded(self, _radius: impl Into<gpui::Pixels>) -> Self {
        self
    }

    /// One more command, outside any group.
    #[must_use]
    pub fn item(mut self, item: CommandItem) -> Self {
        self.entries.push(CommandEntry::Item(item));
        self
    }

    /// More commands, outside any group.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.entries
            .extend(items.into_iter().map(CommandEntry::Item));
        self
    }

    /// Commands under a heading.
    #[must_use]
    pub fn group(mut self, group: CommandGroup) -> Self {
        self.entries.push(CommandEntry::Group(group));
        self
    }

    /// A line between what comes before and after.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.entries.push(CommandEntry::Separator);
        self
    }

    /// Whether it has a search; without one the arrows still move along the commands.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Whether the search narrows the list; an app that looks for the commands itself, as the search changes, turns
    /// this off and lists what it found.
    #[must_use]
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Whether it is drawn in a box of its own, with a line round it; off inside a dialog or a popover.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// What the search shows while it is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// What a screen reader calls the list.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// How tall the list grows before it scrolls.
    #[must_use]
    pub fn max_h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.max_h = height.into();
        self
    }

    /// Run `callback` with the search each time it changes.
    #[must_use]
    pub fn on_query(mut self, callback: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_query = Some(Rc::new(callback));
        self
    }

    /// Run `callback` with where the command was given each time the arrows or the pointer move onto another.
    #[must_use]
    pub fn on_select(
        mut self,
        callback: impl Fn(IndexPath, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    /// Run `callback` with where the command was given once it is chosen, after its action has run.
    #[must_use]
    pub fn on_confirm(
        mut self,
        callback: impl Fn(IndexPath, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(callback));
        self
    }

    /// Run `callback` when Escape lets the palette go with an empty search.
    #[must_use]
    pub fn on_cancel(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(callback));
        self
    }

    /// What it shows when the search keeps nothing, in place of "No results".
    #[must_use]
    pub fn empty<E: IntoElement>(
        mut self,
        f: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.empty = Some(Box::new(move |state, window, cx| {
            f(state, window, cx).into_any_element()
        }));
        self
    }

    /// What it shows above the search.
    #[must_use]
    pub fn header<E: IntoElement>(
        mut self,
        f: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.header = Some(Box::new(move |state, window, cx| {
            f(state, window, cx).into_any_element()
        }));
        self
    }

    /// What it shows under the list.
    #[must_use]
    pub fn footer<E: IntoElement>(
        mut self,
        f: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.footer = Some(Box::new(move |state, window, cx| {
            f(state, window, cx).into_any_element()
        }));
        self
    }
}

/// A line of the list as it is drawn.
enum Row {
    Heading(SharedString),
    Item(IndexPath, CommandItem),
    Separator,
}

/// The entries' rows that `query` keeps: groups by their place after the commands outside any, which are group 0
/// when there are some, headings only over a group that keeps a command, and a line only between rows.
fn rows(entries: Vec<CommandEntry>, query: &str) -> Vec<Row> {
    let loose = entries
        .iter()
        .any(|entry| matches!(entry, CommandEntry::Item(_)));
    let mut section = usize::from(loose);
    let mut loose_row = 0;
    let mut rows = Vec::new();
    for entry in entries {
        match entry {
            CommandEntry::Item(item) => {
                let path = IndexPath::new(loose_row).section(0);
                loose_row += 1;
                if item.matches(query) {
                    rows.push(Row::Item(path, item));
                }
            }
            CommandEntry::Group(group) => {
                let kept: Vec<Row> = group
                    .items
                    .into_iter()
                    .enumerate()
                    .filter(|(_, item)| item.matches(query))
                    .map(|(row, item)| Row::Item(IndexPath::new(row).section(section), item))
                    .collect();
                section += 1;
                if !kept.is_empty() {
                    rows.extend(group.label.map(Row::Heading));
                    rows.extend(kept);
                }
            }
            CommandEntry::Separator => {
                if rows
                    .last()
                    .is_some_and(|row| !matches!(row, Row::Separator))
                {
                    rows.push(Row::Separator);
                }
            }
        }
    }
    if matches!(rows.last(), Some(Row::Separator)) {
        rows.pop();
    }
    rows
}

/// Run the command at `path`: its action, then the app's `on_confirm`.
fn confirm(
    path: IndexPath,
    action: Option<Box<dyn Action>>,
    on_confirm: Option<OnPath>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(action) = action {
        window.dispatch_action(action, cx);
    }
    if let Some(on_confirm) = on_confirm {
        on_confirm(path, window, cx);
    }
}

/// The search field's size: a large palette has a medium field, any other a small one.
impl crate::Sizable for Command {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// A width, a margin or a colour the app sets is laid over the palette.
impl gpui::Styled for Command {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Command {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            state,
            entries,
            searchable,
            filterable,
            bordered,
            placeholder,
            label,
            max_h,
            on_query,
            on_select,
            on_confirm,
            on_cancel,
            empty,
            header,
            footer,
            size,
            style,
        } = self;
        let (input, query, loading) = {
            let read = state.read(cx);
            let query = if filterable {
                read.query(cx).trim().to_lowercase()
            } else {
                String::new()
            };
            (read.input.clone(), query, read.loading)
        };
        if state.read(cx).placeholder != placeholder {
            state.update(cx, |state, _| state.placeholder = placeholder.clone());
            input.update(cx, |input, cx| {
                input.set_placeholder(placeholder.clone(), window, cx);
            });
        }
        let rows = rows(entries, &query);
        let reachable: Vec<IndexPath> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Item(path, item) if !item.disabled => Some(*path),
                _ => None,
            })
            .collect();
        let matched = rows
            .iter()
            .filter(|row| matches!(row, Row::Item(..)))
            .count();
        let actions: Rc<Vec<Runs>> = Rc::new(
            rows.iter()
                .filter_map(|row| match row {
                    Row::Item(path, item) if !item.disabled => Some((
                        *path,
                        item.action.as_ref().map(|action| action.boxed_clone()),
                    )),
                    _ => None,
                })
                .collect(),
        );
        let selected = state.update(cx, |state, _| {
            state.on_query = on_query;
            state.reachable = reachable;
            state.matched = matched;
            state.selected_index()
        });
        let focus = input.read(cx).focus_handle(cx);

        let shortcut = |action: &dyn Action, window: &Window, cx: &App| -> Option<SharedString> {
            let key = saseon_kit::kbd::binding_for_action_in(action, &focus, window)?;
            Some(saseon_kit::kbd::format(&key, saseon_core::title_bar::system(cx)).into())
        };
        let mut drawn: Vec<Option<AnyElement>> = rows
            .iter()
            .map(|row| match row {
                Row::Item(_, item) => item.draw.clone(),
                _ => None,
            })
            .map(|draw| draw.map(|draw| draw(window, cx)))
            .collect();
        let options: Vec<AnyElement> = rows
            .iter()
            .enumerate()
            .map(|(at, row)| match row {
                Row::Heading(heading) => div()
                    .h(unit(ROW))
                    .flex()
                    .items_center()
                    .pad_x(Space::Near)
                    .step(Step::Small)
                    .tone(Tone::Muted, &theme)
                    .child(heading.clone())
                    .into_any_element(),
                Row::Separator => div()
                    .my(unit(Space::Tight.px()))
                    .h(px(1.))
                    .bg(theme.hair())
                    .into_any_element(),
                Row::Item(path, item) => {
                    let key = item
                        .action
                        .as_ref()
                        .and_then(|action| shortcut(action.as_ref(), window, cx));
                    option(
                        &theme,
                        at,
                        *path,
                        item,
                        key,
                        selected == Some(*path),
                        &state,
                        on_select.clone(),
                        on_confirm.clone(),
                        drawn[at].take(),
                    )
                }
            })
            .collect();
        let nothing = rows.is_empty();
        let draw = |slot: Slot, window: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| slot(state, window, cx))
        };
        let empty = nothing.then(|| {
            empty.map_or_else(
                || "No results".into_any_element(),
                |empty| draw(empty, window, cx),
            )
        });
        let header = header.map(|header| draw(header, window, cx));
        let footer = footer.map(|footer| draw(footer, window, cx));

        let up = state.clone();
        let down = state.clone();
        let enter = state.clone();
        let select_up = on_select.clone();
        let select_down = on_select;
        let confirming = actions;
        let move_by = |state: &Entity<CommandState>,
                       step: isize,
                       on_select: Option<&OnPath>,
                       window: &mut Window,
                       cx: &mut App| {
            let path = state.update(cx, |state, cx| {
                let path = state.step(step);
                cx.notify();
                path
            });
            if let (Some(path), Some(on_select)) = (path, on_select) {
                on_select(path, window, cx);
            }
        };
        div()
            .id(ElementId::Name(
                format!("command-{}", state.entity_id()).into(),
            ))
            .debug_selector(|| "command".to_owned())
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .when(bordered, |palette| {
                palette
                    .bg(theme.panel())
                    .border_1()
                    .border_color(theme.hair())
            })
            .capture_action(move |_: &gpui_base::input::MoveUp, window, cx| {
                move_by(&up, -1, select_up.as_ref(), window, cx);
            })
            .capture_action(move |_: &gpui_base::input::MoveDown, window, cx| {
                move_by(&down, 1, select_down.as_ref(), window, cx);
            })
            .capture_action(move |_: &gpui_base::input::Enter, window, cx| {
                let Some(path) = enter.read(cx).selected_index() else {
                    return;
                };
                let action = confirming
                    .iter()
                    .find(|(at, _)| *at == path)
                    .map(|(_, action)| action.as_ref().map(|action| action.boxed_clone()));
                if let Some(action) = action {
                    confirm(path, action, on_confirm.clone(), window, cx);
                }
            })
            .when_some(on_cancel, |palette, on_cancel| {
                let input = input.clone();
                palette.capture_action(move |_: &gpui_base::input::Escape, window, cx| {
                    if input.read(cx).value().is_empty() {
                        on_cancel(window, cx);
                    } else {
                        cx.propagate();
                    }
                })
            })
            .children(header)
            .when(searchable, |palette| {
                palette.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(unit(Space::Near.px()))
                        .p(unit(Space::Tight.px()))
                        .border_b_1()
                        .border_color(theme.hair())
                        .child(
                            div().flex_1().child(
                                Input::new(&input)
                                    .accessibility_label(label.clone())
                                    .prefix(IconName::Search)
                                    .cleanable(true)
                                    .with_size(if size == Size::Large {
                                        Size::Medium
                                    } else {
                                        Size::Small
                                    }),
                            ),
                        )
                        .when(loading, |search| search.child(Spinner::new())),
                )
            })
            .child(
                div()
                    .id("commands")
                    .debug_selector(|| "commands".to_owned())
                    .role(gpui::Role::ListBox)
                    .aria_label(label)
                    .flex()
                    .flex_col()
                    .p(unit(Space::Tight.px()))
                    .max_h(max_h)
                    .overflow_y_scroll()
                    .children(options)
                    .children(empty.map(|empty| {
                        div()
                            .h(unit(ROW))
                            .flex()
                            .items_center()
                            .justify_center()
                            .step(Step::Body)
                            .tone(Tone::Muted, &theme)
                            .child(empty)
                    })),
            )
            .children(footer)
            .refine_style(&style)
    }
}

/// A command's row: its icon, its words, then its key or its check.
#[expect(
    clippy::too_many_arguments,
    reason = "one row's look and its two callbacks"
)]
fn option(
    theme: &Theme,
    at: usize,
    path: IndexPath,
    item: &CommandItem,
    key: Option<SharedString>,
    selected: bool,
    state: &Entity<CommandState>,
    on_select: Option<OnPath>,
    on_confirm: Option<OnPath>,
    drawn: Option<AnyElement>,
) -> AnyElement {
    let disabled = item.disabled;
    let hover = state.clone();
    let action = item.action.as_ref().map(|action| action.boxed_clone());
    let mark = |icon: SharedString, color| {
        svg()
            .path(icon)
            .size(unit(MARK))
            .flex_none()
            .text_color(color)
    };
    div()
        .id(("command-item", at))
        .relative()
        .debug_selector(move || format!("command-{}-{}", path.section, path.row))
        .role(gpui::Role::ListBoxOption)
        .aria_label(item.label.clone())
        .aria_selected(selected)
        .when(
            selected,
            gpui::StatefulInteractiveElement::aria_active_descendant,
        )
        .min_h(unit(ROW))
        .flex_none()
        .flex()
        .items_center()
        .gap(unit(Space::Near.px()))
        .pad_x(Space::Near)
        .step(Step::Body)
        .tone(Tone::Ink, theme)
        .when(selected && !disabled, |row| {
            row.child(chosen_plate(Chamfer::Key, 0., theme.panel2()))
        })
        .when(disabled, |row| row.fade(Fade::Disabled))
        .map(|row| match drawn {
            Some(drawn) => row.child(div().flex_1().min_w_0().child(drawn)),
            None => row
                .when_some(item.icon.clone(), |row, icon| {
                    row.child(mark(icon, theme.muted()))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(item.label.clone()),
                ),
        })
        .map(|row| match key {
            Some(key) => row.child(
                div()
                    .flex_none()
                    .step(Step::Small)
                    .tone(Tone::Muted, theme)
                    .child(key),
            ),
            None if item.checked => row.child(mark(IconNamed::path(IconName::Check), theme.ink())),
            None => row,
        })
        .when(!disabled, |row| {
            row.on_hover(move |hovered, window, cx| {
                if !*hovered {
                    return;
                }
                let moved = hover.update(cx, |state, cx| {
                    let moved = state.selected_index() != Some(path);
                    state.selected = Some(path);
                    cx.notify();
                    moved
                });
                if let (true, Some(on_select)) = (moved, on_select.as_ref()) {
                    on_select(path, window, cx);
                }
            })
            .on_click(move |_, window, cx| {
                let action = action.as_ref().map(|action| action.boxed_clone());
                confirm(path, action, on_confirm.clone(), window, cx);
            })
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Render, TestAppContext, actions};

    use super::*;
    use crate::test::TestWindowExt as _;

    actions!(probe, [Open, Save]);

    struct Probe {
        state: Entity<CommandState>,
        confirmed: Rc<RefCell<Vec<IndexPath>>>,
        cancelled: Rc<RefCell<usize>>,
    }

    impl Probe {
        fn new(query: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
            // Shortcuts are written as the system writes them: ⌘O here, on every system the test runs on.
            crate::test::system(cx, gpui::OperatingSystem::Mac);
            cx.bind_keys([gpui::KeyBinding::new("cmd-o", Open, None)]);
            let state = cx.new(|cx| CommandState::new(window, cx));
            if !query.is_empty() {
                state.update(cx, |state, cx| {
                    state.set_query(query.to_owned(), window, cx);
                });
            }
            Self {
                state,
                confirmed: Rc::default(),
                cancelled: Rc::default(),
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let confirmed = self.confirmed.clone();
            let cancelled = self.cancelled.clone();
            div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                Command::new(&self.state)
                    .placeholder("Type a command")
                    .group(
                        CommandGroup::new()
                            .label("File")
                            .item(
                                CommandItem::new()
                                    .label("Open")
                                    .icon(IconName::Folder)
                                    .action(Box::new(Open)),
                            )
                            .item(CommandItem::new().label("Save").action(Box::new(Save)))
                            .item(CommandItem::new().label("Print").disabled(true)),
                    )
                    .separator()
                    .group(
                        CommandGroup::new()
                            .label("View")
                            .item(CommandItem::new().label("Sidebar").checked(true))
                            .item(
                                CommandItem::new()
                                    .label("Zoom in")
                                    .keywords(["bigger", "larger"]),
                            ),
                    )
                    .on_confirm(move |path, _, _| confirmed.borrow_mut().push(path))
                    .on_cancel(move |_, _| *cancelled.borrow_mut() += 1),
            )
        }
    }

    crate::test::states!(
        |window, cx| Probe::new("", window, cx),
        (320., 300.),
        ["command", "commands", "command-0-0", "command-1-0"]
    );

    mod searched {
        use super::*;

        crate::test::states!(
            |window, cx| Probe::new("big", window, cx),
            (320., 160.),
            ["command", "commands", "command-1-1"]
        );
    }

    mod nothing {
        use super::*;

        crate::test::states!(
            |window, cx| Probe::new("xyz", window, cx),
            (320., 120.),
            ["command", "commands"]
        );
    }

    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, gpui::VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, mut window) = crate::test::open(cx, |window, cx| Probe::new("", window, cx));
        window.run_until_parked();
        let state = probe.read_with(&window, |probe, _| probe.state.clone());
        window.update(|window, cx| {
            let focus = state.read(cx).focus_handle(cx);
            focus.focus(window, cx);
        });
        window.run_until_parked();
        (probe, window)
    }

    /// The arrows skip a command that cannot be chosen and go round from the ends; Return runs the one they are on.
    #[gpui::test]
    fn the_arrows_move_and_return_runs(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let state = probe.read_with(&window, |probe, _| probe.state.clone());
        let opened = Rc::new(RefCell::new(0));
        let count = opened.clone();
        window.update(|_, cx| {
            cx.on_action(move |_: &Open, _| *count.borrow_mut() += 1);
        });
        for key in ["down", "down", "down", "down", "enter"] {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
        }
        // Open, Save, (Print cannot be chosen), Sidebar, Zoom in, round to Open.
        assert_eq!(
            state.read_with(&window, |state, _| state.selected_index()),
            Some(IndexPath::new(0).section(0))
        );
        assert_eq!(*opened.borrow(), 1, "the action ran");
        assert_eq!(
            *probe
                .read_with(&window, |probe, _| probe.confirmed.clone())
                .borrow(),
            [IndexPath::new(0).section(0)]
        );
        window.update(|window, cx| window.press("up", cx));
        window.run_until_parked();
        assert_eq!(
            state.read_with(&window, |state, _| state.selected_index()),
            Some(IndexPath::new(1).section(1))
        );
    }

    /// A search keeps the commands whose words or keywords hold it and puts the arrows on the first; Escape empties
    /// the search, then lets the palette go.
    #[gpui::test]
    fn a_search_narrows_and_escape_lets_go(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let state = probe.read_with(&window, |probe, _| probe.state.clone());
        window.simulate_input("larg");
        window.run_until_parked();
        assert_eq!(
            state.read_with(&window, |state, _| state.matched_count()),
            1
        );
        assert!(window.debug_bounds("command-0-0").is_none());
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(
            *probe
                .read_with(&window, |probe, _| probe.confirmed.clone())
                .borrow(),
            [IndexPath::new(1).section(1)]
        );
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert_eq!(
            *probe
                .read_with(&window, |probe, _| probe.cancelled.clone())
                .borrow(),
            0
        );
        assert_eq!(state.read_with(&window, CommandState::query), "");
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert_eq!(
            *probe
                .read_with(&window, |probe, _| probe.cancelled.clone())
                .borrow(),
            1
        );
    }
}
