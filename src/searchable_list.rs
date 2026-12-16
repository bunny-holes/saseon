//! What a [`crate::select::Select`] or a [`crate::combobox::Combobox`] lists: items with a title and a value, from a
//! delegate that can narrow them to a search.

use gpui::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, DismissEvent, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable as _, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, anchored, canvas, deferred, div,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base::IndexPath;

use crate::button::{Button, ButtonVariants as _, height};
use crate::draw::{self, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::popover::{GAP, floating};
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::{ActiveTheme as _, SANS, Theme, Tone};
use crate::{Sizable as _, component::Size};

/// The height of an item's row.
const ROW: f32 = 28.;
/// The side of the check before a chosen item.
const MARK: f32 = 16.;
/// How tall the list grows before it scrolls.
const MAX_HEIGHT: f32 = 320.;

/// GPUI Kit's `SearchableListItem`: an item of a list, with the words it shows and the value it stands for.
pub trait SearchableListItem: Clone + 'static {
    /// What the item stands for, which the app is given when it is chosen.
    type Value: Clone + PartialEq;

    /// The words the item shows.
    fn title(&self) -> SharedString;

    /// The value it stands for.
    fn value(&self) -> &Self::Value;

    /// Whether it is kept by a search for `query`: its title holds the query, by any case.
    fn matches(&self, query: &str) -> bool {
        self.title().to_lowercase().contains(&query.to_lowercase())
    }

    /// Whether it cannot be chosen.
    fn disabled(&self) -> bool {
        false
    }
}

impl SearchableListItem for String {
    type Value = Self;

    fn title(&self) -> SharedString {
        self.clone().into()
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

impl SearchableListItem for SharedString {
    type Value = Self;

    fn title(&self) -> SharedString {
        self.clone()
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

impl SearchableListItem for &'static str {
    type Value = Self;

    fn title(&self) -> SharedString {
        SharedString::new_static(self)
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

/// GPUI Kit's `SearchableListDelegate`: the items of a list, as many as there are now, and the search that narrows them.
/// A `Vec` lists all of its items and does not search; a [`SearchableVec`] does.
pub trait SearchableListDelegate: Sized + 'static {
    /// An item.
    type Item: SearchableListItem;

    /// How many items `section` has now. Every list here has one section.
    fn items_count(&self, section: usize) -> usize;

    /// The item at `ix`.
    fn item(&self, ix: IndexPath) -> Option<&Self::Item>;

    /// Narrow the items to those `query` keeps; an empty query keeps every one.
    fn perform_search(&mut self, _query: &str) {}
}

impl<T: SearchableListItem> SearchableListDelegate for Vec<T> {
    type Item = T;

    fn items_count(&self, _: usize) -> usize {
        self.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&T> {
        self.get(ix.row)
    }
}

/// GPUI Kit's `SearchableVec`: items that a search narrows to those it keeps.
pub struct SearchableVec<T> {
    items: Vec<T>,
    matched: Vec<usize>,
}

impl<T: SearchableListItem> SearchableVec<T> {
    /// Every one of `items`, until a search.
    pub fn new(items: impl Into<Vec<T>>) -> Self {
        let items = items.into();
        let matched = (0..items.len()).collect();
        Self { items, matched }
    }
}

impl<T: SearchableListItem> From<Vec<T>> for SearchableVec<T> {
    fn from(items: Vec<T>) -> Self {
        Self::new(items)
    }
}

impl<T: SearchableListItem> SearchableListDelegate for SearchableVec<T> {
    type Item = T;

    fn items_count(&self, _: usize) -> usize {
        self.matched.len()
    }

    fn item(&self, ix: IndexPath) -> Option<&T> {
        self.matched.get(ix.row).and_then(|&at| self.items.get(at))
    }

    fn perform_search(&mut self, query: &str) {
        let query = query.trim();
        self.matched = (0..self.items.len())
            .filter(|&at| query.is_empty() || self.items[at].matches(query))
            .collect();
    }
}

/// The part a select and a combobox share: the delegate, whether the list is open, the row the arrows are on, the
/// trigger's and the list's focus, and the search.
pub(crate) struct Picker<D: SearchableListDelegate> {
    pub(crate) delegate: D,
    pub(crate) open: bool,
    pub(crate) highlighted: Option<usize>,
    pub(crate) focus: FocusHandle,
    pub(crate) list_focus: FocusHandle,
    pub(crate) searchable: bool,
    pub(crate) query: Option<Entity<InputState>>,
    pub(crate) bounds: Bounds<Pixels>,
    searching: Option<Subscription>,
}

impl<D: SearchableListDelegate> Picker<D> {
    pub(crate) fn new(delegate: D, cx: &mut App) -> Self {
        Self {
            delegate,
            open: false,
            highlighted: None,
            focus: cx.focus_handle().tab_stop(true),
            list_focus: cx.focus_handle(),
            searchable: false,
            query: None,
            bounds: Bounds::default(),
            searching: None,
        }
    }

    pub(crate) fn rows(&self) -> usize {
        self.delegate.items_count(0)
    }

    pub(crate) fn item(&self, row: usize) -> Option<&D::Item> {
        self.delegate.item(IndexPath::default().row(row))
    }

    /// The row of the item that stands for `value`, among those listed now.
    pub(crate) fn row_of(&self, value: &<D::Item as SearchableListItem>::Value) -> Option<usize> {
        (0..self.rows()).find(|&row| self.item(row).is_some_and(|item| item.value() == value))
    }

    fn reachable(&self, row: usize) -> bool {
        self.item(row).is_some_and(|item| !item.disabled())
    }

    /// Move the arrows' row `step` along the items that can be chosen, round from the ends.
    pub(crate) fn step(&mut self, step: isize) {
        let reachable: Vec<usize> = (0..self.rows())
            .filter(|&row| self.reachable(row))
            .collect();
        let (Some(&first), Some(&last)) = (reachable.first(), reachable.last()) else {
            self.highlighted = None;
            return;
        };
        let place = self
            .highlighted
            .and_then(|row| reachable.iter().position(|&at| at == row));
        self.highlighted = Some(match place {
            Some(place) => {
                let len = reachable.len().cast_signed();
                reachable[(place.cast_signed() + step).rem_euclid(len) as usize]
            }
            None if step > 0 => first,
            None => last,
        });
    }

    /// The list as it opens: every item, the arrows on `row` or the first that can be chosen.
    pub(crate) fn opened(&mut self, row: Option<usize>, window: &mut Window, cx: &mut App) {
        self.open = true;
        if let Some(query) = &self.query {
            query.update(cx, |query, cx| query.set_value("", window, cx));
        }
        self.delegate.perform_search("");
        self.highlighted = row.filter(|&row| self.reachable(row));
        if self.highlighted.is_none() {
            self.step(1);
        }
    }

    /// The focus the list takes as it opens: the search's when there is one.
    pub(crate) fn content_focus(&self, cx: &App) -> FocusHandle {
        self.query.as_ref().map_or_else(
            || self.list_focus.clone(),
            |query| query.read(cx).focus_handle(cx),
        )
    }

    /// Make the search the first time a searchable list is drawn, which narrows the items as it changes.
    pub(crate) fn ensure_search<S: 'static>(
        state: &Entity<S>,
        picker: impl Fn(&mut S) -> &mut Self + Clone + 'static,
        placeholder: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        let made = state.update(cx, |state, _| {
            let picker = picker(state);
            picker.searchable && picker.query.is_none()
        });
        if !made {
            return;
        }
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let weak = state.downgrade();
        let narrow = picker.clone();
        let search = window.subscribe(&query, cx, move |query, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                let text = query.read(cx).value().to_string();
                _ = weak.update(cx, |state, cx| {
                    let picker = narrow(state);
                    picker.delegate.perform_search(&text);
                    picker.highlighted = None;
                    picker.step(1);
                    cx.notify();
                });
            }
        });
        state.update(cx, |state, _| {
            let picker = picker(state);
            picker.query = Some(query);
            picker.searching = Some(search);
        });
    }
}

/// How a list's rows are drawn: whether each is chosen, and what a press on one does.
/// What a row does when the pointer comes onto it or leaves.
pub(crate) type OnHover = Box<dyn Fn(&bool, &mut Window, &mut App)>;
/// What a row does when it is pressed.
pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// What the list shows when it holds nothing.
pub(crate) type Empty = Box<dyn Fn(&mut Window, &App) -> AnyElement>;

pub(crate) struct Rows<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) chosen: &'a dyn Fn(usize) -> bool,
    pub(crate) on_hover: &'a dyn Fn(usize) -> OnHover,
    pub(crate) on_click: &'a dyn Fn(usize) -> OnClick,
    pub(crate) empty: Option<AnyElement>,
    pub(crate) label: Option<SharedString>,
}

/// The floating list under a trigger: the search, if any, then the items, each a listbox option.
pub(crate) fn list<D: SearchableListDelegate>(
    picker: &Picker<D>,
    rows: Rows<'_>,
    width: Option<Pixels>,
    on_mouse_down_out: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let theme = rows.theme;
    let count = picker.rows();
    let options: Vec<AnyElement> = (0..count)
        .filter_map(|row| picker.item(row).map(|item| (row, item)))
        .map(|(row, item)| {
            let chosen = (rows.chosen)(row);
            let highlighted = picker.highlighted == Some(row);
            let disabled = item.disabled();
            div()
                .id(("option", row))
                .role(gpui::Role::ListBoxOption)
                .aria_label(item.title())
                .aria_selected(chosen)
                .when(
                    highlighted,
                    gpui::StatefulInteractiveElement::aria_active_descendant,
                )
                .h(px(ROW))
                .flex_none()
                .flex()
                .items_center()
                .gap(px(Space::Near.px()))
                .pad_x(Space::Near)
                .step(Step::Body)
                .tone(Tone::Ink, theme)
                .when(highlighted && !disabled, |option| option.bg(theme.panel2()))
                .when(disabled, |option| option.opacity(0.45))
                .child(div().size(px(MARK)).flex_none().when(chosen, |slot| {
                    slot.child(
                        svg()
                            .path(IconName::Check.path())
                            .size(px(MARK))
                            .text_color(theme.ink()),
                    )
                }))
                .child(
                    div()
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(item.title()),
                )
                .when(!disabled, |option| {
                    option
                        .on_hover((rows.on_hover)(row))
                        .on_click((rows.on_click)(row))
                })
                .into_any_element()
        })
        .collect();
    let empty = count == 0;
    let surface = floating(theme).when_some(width, gpui::Styled::min_w).child(
        div()
            .id("listbox")
            .debug_selector(|| "listbox".to_owned())
            .relative()
            .role(gpui::Role::ListBox)
            .when_some(rows.label, gpui::StatefulInteractiveElement::aria_label)
            .track_focus(&picker.list_focus)
            .occlude()
            .on_mouse_down_out(move |_, window, cx| on_mouse_down_out(window, cx))
            .flex()
            .flex_col()
            .p(px(Space::Tight.px()))
            .when_some(picker.query.clone(), |list, query| {
                list.child(
                    div().pb(px(Space::Tight.px())).child(
                        Input::new(&query)
                            .prefix(IconName::Search)
                            .with_size(Size::Small),
                    ),
                )
            })
            .child(
                div()
                    .id("options")
                    .flex()
                    .flex_col()
                    .max_h(px(MAX_HEIGHT))
                    .overflow_y_scroll()
                    .children(options)
                    .when(empty, |list| {
                        list.child(
                            div()
                                .h(px(ROW))
                                .flex()
                                .items_center()
                                .pad_x(Space::Near)
                                .step(Step::Body)
                                .tone(Tone::Muted, theme)
                                .child(
                                    rows.empty
                                        .unwrap_or_else(|| "Nothing found".into_any_element()),
                                ),
                        )
                    }),
            ),
    );
    div()
        .absolute()
        .top_full()
        .left_0()
        .child(
            deferred(
                anchored()
                    .snap_to_window_with_margin(px(8.))
                    .child(div().mt(px(GAP)).child(surface)),
            )
            .with_priority(1),
        )
        .into_any_element()
}

/// A canvas the size of what holds it, that writes where that is into `store`.
pub(crate) fn measure(store: impl Fn(Bounds<Pixels>, &mut App) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, cx| store(bounds, cx), |_, (), _, _| {})
        .absolute()
        .size_full()
}

/// What a select and a combobox give their field.
pub(crate) trait Chooser: EventEmitter<DismissEvent> + Sized + 'static {
    /// The items' delegate.
    type D: SearchableListDelegate;
    /// The field's id when the app gives none, with the state's.
    const NAME: &'static str;
    fn picker(&self) -> &Picker<Self::D>;
    fn picker_mut(&mut self) -> &mut Picker<Self::D>;
    /// Open or close the list.
    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>);
    /// Choose the item at `row` of the list.
    fn choose(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>);
    /// Clear the choice.
    fn clear(&mut self, cx: &mut Context<Self>);
    /// The words the field shows for what is chosen.
    fn shown(&self) -> Option<SharedString>;
    /// The rows of the list that are chosen.
    fn chosen_rows(&self) -> Vec<usize>;
}

/// How the app asks a field to be drawn.
pub(crate) struct Field {
    pub(crate) id: Option<ElementId>,
    pub(crate) placeholder: Option<SharedString>,
    pub(crate) name: Option<SharedString>,
    pub(crate) icon: Option<SharedString>,
    pub(crate) cleanable: bool,
    pub(crate) disabled: bool,
    pub(crate) size: Size,
    pub(crate) menu_width: Option<Pixels>,
    pub(crate) empty: Option<Empty>,
    pub(crate) search_placeholder: Option<SharedString>,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            id: None,
            placeholder: None,
            name: None,
            icon: None,
            cleanable: false,
            disabled: false,
            size: Size::Medium,
            menu_width: None,
            empty: None,
            search_placeholder: None,
        }
    }
}

/// The field of a select or a combobox: the behaviour layer's select root, the trigger drawn as an input is, and the
/// list under it while it is open.
pub(crate) fn field<S: Chooser>(
    state: &Entity<S>,
    field: Field,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let this = field;
    let theme = *cx.theme();
    Picker::ensure_search(
        state,
        |state: &mut S| state.picker_mut(),
        this.search_placeholder.unwrap_or_else(|| "Search".into()),
        window,
        cx,
    );
    let (open, focus, content, title, chosen, bounds) = {
        let read = state.read(cx);
        (
            read.picker().open && !this.disabled,
            read.picker().focus.clone(),
            read.picker().content_focus(cx),
            read.shown(),
            read.chosen_rows(),
            read.picker().bounds,
        )
    };
    let id = this
        .id
        .unwrap_or_else(|| (S::NAME, state.entity_id()).into());
    let selector = id.to_string();
    let height = height(this.size);
    let small = height < 36.;
    let keyboard = focus_visible(&focus, window);
    let focused = focus.is_focused(window) || open;
    let name = this.name.or_else(|| this.placeholder.clone());
    let clear = (this.cleanable && title.is_some() && !this.disabled).then(|| {
        let state = state.clone();
        Button::icon_only(
            ElementId::Name(format!("{id}-clear").into()),
            IconName::Close,
            "Clear",
        )
        .ghost()
        .tab_stop(false)
        .with_size(if small { Size::XSmall } else { Size::Small })
        .on_click(move |_, _, cx| state.update(cx, Chooser::clear))
    });
    let toggle = state.clone();
    let trigger = div()
        .id("trigger")
        .debug_selector(move || selector)
        .relative()
        .flex()
        .items_center()
        .gap(px(8.))
        .w_full()
        .h(px(height))
        .pl(px(if small { 8. } else { 12. }))
        .pr(px(if small { 4. } else { 8. }))
        .bg(theme.panel())
        .border_1()
        .border_color(if focused { theme.ink() } else { theme.hair() })
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(if small { 12. } else { 14. }))
        .line_height(px(if small { 16. } else { 20. }))
        .when(keyboard, |field| {
            field.child(focus_ring(draw::Cut::default(), theme.ring()))
        })
        .when(!this.disabled, |field| {
            field
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    toggle.update(cx, |state, cx| {
                        // A press outside the open list has closed it already: this press does not open it again.
                        if state.picker_mut().open == open {
                            state.set_open(!open, window, cx);
                        }
                        // After the press has focused the field, as a press on what has a focus does.
                        let focus = if state.picker_mut().open {
                            state.picker_mut().content_focus(cx)
                        } else {
                            state.picker_mut().focus.clone()
                        };
                        window.defer(cx, move |window, cx| focus.focus(window, cx));
                    });
                })
        })
        .when(this.disabled, |field| field.opacity(0.45))
        .when_some(this.icon, |field, icon| {
            field.child(
                svg()
                    .flex_none()
                    .path(icon)
                    .size(px(16.))
                    .text_color(theme.muted()),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(if title.is_some() {
                    theme.ink()
                } else {
                    theme.muted()
                })
                .children(title.clone().or_else(|| this.placeholder.clone())),
        )
        .children(clear)
        .child(
            svg()
                .flex_none()
                .path(
                    if open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    }
                    .path(),
                )
                .size(px(16.))
                .text_color(theme.muted()),
        )
        .child(measure({
            let state = state.downgrade();
            move |bounds, cx| {
                _ = state.update(cx, |state, _| state.picker_mut().bounds = bounds);
            }
        }));
    let empty = open
        .then(|| this.empty.as_ref().map(|empty| empty(window, cx)))
        .flatten();
    let popup = open.then(|| {
        let hover = |row: usize| -> OnHover {
            let state = state.clone();
            Box::new(move |hovered, _, cx| {
                if *hovered {
                    state.update(cx, |state, cx| {
                        state.picker_mut().highlighted = Some(row);
                        cx.notify();
                    });
                }
            })
        };
        let click = |row: usize| -> OnClick {
            let state = state.clone();
            Box::new(move |_, window, cx| {
                state.update(cx, |state, cx| state.choose(row, window, cx));
            })
        };
        let outside = state.clone();
        let rows = Rows {
            theme: &theme,
            chosen: &|row| chosen.contains(&row),
            on_hover: &hover,
            on_click: &click,
            empty,
            label: name.clone(),
        };
        let width = this.menu_width.unwrap_or(bounds.size.width);
        list(
            state.read(cx).picker(),
            rows,
            Some(width),
            move |window, cx| {
                outside.update(cx, |state, cx| state.set_open(false, window, cx));
            },
        )
    });
    let opening = state.clone();
    let confirming = state.clone();
    let up = state.clone();
    let down = state.clone();
    gpui_base::Select::new(id)
        .open(open)
        .disabled(this.disabled)
        .focus_handle(&focus)
        .content_focus_handle(&content)
        .when_some(name, gpui_base::Select::accessibility_label)
        .when_some(title, gpui_base::Select::accessibility_value)
        .on_open_change(move |open, window, cx| {
            opening.update(cx, |state, cx| state.set_open(open, window, cx));
        })
        .on_confirm(move |window, cx| {
            confirming.update(cx, |state, cx| {
                if let Some(row) = state.picker_mut().highlighted {
                    state.choose(row, window, cx);
                }
            });
        })
        .relative()
        .w_full()
        .child(trigger)
        .children(popup.map(|popup| {
            div()
                .on_action(move |_: &gpui_base::actions::SelectUp, _, cx| {
                    up.update(cx, |state, cx| {
                        state.picker_mut().step(-1);
                        cx.notify();
                    });
                })
                .on_action(move |_: &gpui_base::actions::SelectDown, _, cx| {
                    down.update(cx, |state, cx| {
                        state.picker_mut().step(1);
                        cx.notify();
                    });
                })
                .child(popup)
        }))
        .into_any_element()
}
