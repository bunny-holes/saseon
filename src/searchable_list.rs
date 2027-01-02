//! What a [`crate::select::Select`] or a [`crate::combobox::Combobox`] lists: items with a title and a value, from a
//! delegate that can narrow them to a search.

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, DismissEvent, ElementId, Entity,
    EventEmitter, FocusHandle, Focusable as _, FontWeight, InteractiveElement as _, IntoElement,
    Length, MouseButton, ParentElement as _, Pixels, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Subscription, Task, Window, canvas, deferred, div,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{A11yDisabledExt as _, IndexPath, StyledExt as _, TestSupportExt as _};
use saseon_kit::list_rows::SectionIndex;

use crate::button::{Button, ButtonVariants as _, height};
use crate::draw::{self, Fade, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::popover::{BORDER, FloatingClip, GAP, WINDOW_MARGIN, room};
use crate::scroll::Scrollbar;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::text::Step;
use crate::theme::sized;
use crate::theme::{ActiveTheme as _, SANS, Theme, Tone, floats, making_floating};
use crate::theme::{unit, unit_in};
use crate::{Sizable as _, component::Size};

/// The height of an item's row.
const ROW: f32 = 28.;
/// The side of the check before a chosen item.
const MARK: f32 = 16.;
/// How tall the list grows before it scrolls.
const MAX_HEIGHT: f32 = 320.;

pub use saseon_kit::searchable_list::{
    MatchHighlight, SearchableGroup, SearchableListChange, SearchableListDelegate,
    SearchableListItem, SearchableVec, highlight_matches,
};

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
    /// What the search holds, for the rows to show where it matched.
    pub(crate) query_text: SharedString,
    searching: Option<Subscription>,
    index: SectionIndex,
    scroll: Option<Viewport>,
    reveal: bool,
}

#[derive(Clone)]
enum Viewport {
    Rows(gpui::ScrollHandle),
    Uniform(gpui::UniformListScrollHandle),
    Virtual(gpui::ListState),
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
            query_text: SharedString::default(),
            searching: None,
            index: SectionIndex::default(),
            scroll: None,
            reveal: false,
        }
    }

    /// How many items are listed now, in every section.
    #[cfg(test)]
    pub(crate) fn rows(&self, cx: &App) -> usize {
        (0..self.delegate.sections_count(cx))
            .map(|section| self.delegate.items_count(section))
            .sum()
    }

    /// Where the item at `row` of the whole list is, in its section.
    pub(crate) fn path(&self, row: usize, cx: &App) -> Option<IndexPath> {
        let mut left = row;
        for section in 0..self.delegate.sections_count(cx) {
            let count = self.delegate.items_count(section);
            if left < count {
                return Some(IndexPath::default().section(section).row(left));
            }
            left -= count;
        }
        None
    }

    /// The row of the whole list the item at `ix` is on.
    pub(crate) fn row_at(&self, ix: IndexPath, cx: &App) -> Option<usize> {
        (ix.section < self.delegate.sections_count(cx)
            && ix.row < self.delegate.items_count(ix.section))
        .then(|| {
            (0..ix.section)
                .map(|section| self.delegate.items_count(section))
                .sum::<usize>()
                + ix.row
        })
    }

    /// The row of the item that stands for `value`, among those listed now.
    pub(crate) fn row_of(
        &self,
        value: &<D::Item as SearchableListItem>::Value,
        cx: &App,
    ) -> Option<usize> {
        self.delegate
            .position(value)
            .and_then(|ix| self.row_at(ix, cx))
    }

    /// Whether the item at `row` can be chosen.
    pub(crate) fn reachable(&self, row: usize, cx: &App) -> bool {
        self.path(row, cx).is_some_and(|ix| {
            self.delegate
                .item(ix)
                .is_some_and(|item| self.delegate.is_item_enabled(ix, item, cx))
        })
    }

    fn sections(&self, cx: &App) -> SectionIndex {
        self.index
            .updated(self.delegate.sections_count(cx), |section| {
                self.delegate.items_count(section)
            })
    }

    /// Stop at the first enabled item in the direction of travel, wrapping once.
    pub(crate) fn step(&mut self, direction: isize, cx: &App) {
        self.index = self.sections(cx);
        let count = self.index.items_count();
        let current = self.highlighted.filter(|&row| row < count);
        let forward = direction > 0;
        let mut row = current.unwrap_or(if forward { count.saturating_sub(1) } else { 0 });
        self.highlighted = (0..count).find_map(|_| {
            row = if forward {
                (row + 1) % count
            } else if row == 0 {
                count - 1
            } else {
                row - 1
            };
            let ix = self.index.item(row)?;
            let item = self.delegate.item(ix)?;
            self.delegate.is_item_enabled(ix, item, cx).then_some(row)
        });
        self.reveal = true;
    }

    /// Reveal a new committed selection, or the first enabled choice if none is available.
    pub(crate) fn reveal_selection(&mut self, row: Option<usize>, cx: &App) {
        self.reveal = true;
        self.highlighted = row.filter(|&row| self.reachable(row, cx));
        if self.highlighted.is_none() {
            self.step(1, cx);
        }
    }

    /// Use normal flex layout for short menus. Keep just the viewport and a
    /// few neighbouring rows alive when scrolling through a long delegate.
    fn viewport(&mut self, variable: bool, window: &Window, cx: &App) -> Viewport {
        let index = self.sections(cx);
        let count = index.items_count();
        let reveal = self.highlighted.filter(|&row| self.reveal && row < count);
        let viewport = if count <= 12 {
            let scroll = match self.scroll.take() {
                Some(Viewport::Rows(scroll)) => scroll,
                _ => gpui::ScrollHandle::new(),
            };
            if let Some(row) = reveal {
                scroll.scroll_to_item(row);
            }
            Viewport::Rows(scroll)
        } else if !variable && self.delegate.uniform_rows() {
            // The extent of a flat list is known before any off-screen rows are drawn.
            let scroll = match self.scroll.take() {
                Some(Viewport::Uniform(scroll)) => scroll,
                _ => gpui::UniformListScrollHandle::new(),
            };
            if let Some(row) = reveal {
                scroll.scroll_to_item(row, gpui::ScrollStrategy::Nearest);
            }
            Viewport::Uniform(scroll)
        } else {
            let row = unit_in(window, ROW);
            let scroll = match self.scroll.take() {
                Some(Viewport::Virtual(scroll)) => scroll,
                _ => gpui::ListState::new(0, gpui::ListAlignment::Top, row * 2.),
            };
            if scroll.item_count() == 0 {
                scroll.reset_with_uniform_height(count, row);
            } else if count != scroll.item_count() {
                let old = scroll.item_count();
                let common = count.min(old);
                scroll.splice(common..old, count - common);
            } else if !self.index.same_layout(&index) {
                scroll.remeasure();
            }
            if let Some(row) = reveal {
                if scroll.viewport_bounds().size.height == px(0.) {
                    scroll.scroll_to(gpui::ListOffset {
                        item_ix: row,
                        offset_in_item: px(0.),
                    });
                } else {
                    scroll.scroll_to_reveal_item(row);
                }
            }
            Viewport::Virtual(scroll)
        };
        self.reveal = false;
        self.index = index;
        self.scroll = Some(viewport.clone());
        viewport
    }

    /// The list as it opens: every item, the arrows on `row` or the first that can be chosen. The delegate's search
    /// for every item may take a while: the task ends when it has.
    pub(crate) fn opened(
        &mut self,
        row: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<()> {
        self.open = true;
        self.scroll = None;
        if let Some(query) = &self.query {
            query.update(cx, |query, cx| query.set_value("", window, cx));
        }
        self.query_text = SharedString::default();
        let search = self.delegate.perform_search("", window, cx);
        self.reveal_selection(row, cx);
        search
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
        let search = window.subscribe(&query, cx, move |query, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                let text = query.read(cx).value().to_string();
                let narrow = narrow.clone();
                _ = weak.update(cx, |state, cx| {
                    let picker = narrow(state);
                    picker.query_text = text.clone().into();
                    let search = picker.delegate.perform_search(&text, window, cx);
                    cx.spawn(async move |this, cx| {
                        search.await;
                        _ = this.update(cx, |state, cx| {
                            let picker = narrow(state);
                            picker.scroll = None;
                            picker.highlighted = None;
                            picker.step(1, cx);
                            cx.notify();
                        });
                    })
                    .detach();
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

/// What the list shows when it holds nothing.
pub(crate) type Empty = Box<dyn Fn(&mut Window, &App) -> AnyElement>;

/// How the floating list is drawn and answers.
pub(crate) struct Rows<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) empty: Option<AnyElement>,
    pub(crate) label: Option<SharedString>,
    pub(crate) width: Option<Length>,
    pub(crate) max_height: Option<Length>,
    pub(crate) highlight_matches: bool,
    pub(crate) variable_item_height: bool,
    pub(crate) with_check: bool,
    pub(crate) check_icon: Option<SharedString>,
    pub(crate) footer: Option<AnyElement>,
}

/// The floating list under a trigger: the search, if any, then the items, each a listbox option, under their
/// sections' headers.
pub(crate) fn list<S: Chooser>(
    state: &Entity<S>,
    rows: Rows<'_>,
    on_mouse_down_out: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = rows.theme;
    let selection = state.read(cx).selection(cx);
    let scroll = state.update(cx, |state, cx| {
        state
            .picker_mut()
            .viewport(rows.variable_item_height, window, cx)
    });
    let picker = state.read(cx).picker();
    let index = picker.index.clone();
    let count = index.items_count();
    let highlighted = picker.highlighted;
    let query = picker.query.clone();
    let use_edges = query.is_none();
    let query_text = picker.query_text.clone();
    let list_focus = picker.list_focus.clone();
    let target = state.clone();
    let palette = *theme;
    let clip = FloatingClip::new();
    let row_clip = clip.clone();
    // Virtual rows are layout roots and do not inherit the flex column's stretch.
    let virtualized = !matches!(scroll, Viewport::Rows(_));
    // Opening the list or revealing a row can put it under a stationary pointer.
    // Keep the keyboard's highlight until the pointer actually moves.
    let pointer = window.mouse_position();
    let draw = move |row: usize, window: &mut Window, cx: &mut App| {
        let theme = &palette;
        let Some(ix) = index.item(row) else {
            return div().into_any_element();
        };
        target.update(cx, |state, cx| {
            let delegate = &state.picker().delegate;
            let Some(item) = delegate.item(ix) else { return div().into_any_element() };
            let header = (ix.row == 0).then(|| {
                delegate.render_section_header(ix.section, window, cx).or_else(|| {
                    #[expect(deprecated, reason = "GPUI Kit still draws the old header when no new one is given")]
                    delegate.section(ix.section).map(|header| div()
                        .flex_none()
                        .pad_x(Space::Near)
                        .pt(unit(Space::Tight.px()))
                        .pb(unit(2.))
                        .step(Step::Small)
                        .tone(Tone::Muted, theme)
                        .child(header)
                        .into_any_element())
                })
            }).flatten();
            let disabled = !delegate.is_item_enabled(ix, item, cx);
            let checked = delegate.is_item_checked(ix, item, &selection, cx);
            let content = delegate.render_item(ix, item, checked, window, cx).unwrap_or_else(|| {
                let words = if rows.highlight_matches && !query_text.is_empty() {
                    item.render_highlighted(&query_text, window, cx).into_any_element()
                } else {
                    item.render(window, cx).into_any_element()
                };
                div()
                    .flex()
                    .items_center()
                    .gap(unit(Space::Near.px()))
                    .min_w_0()
                    .flex_1()
                    .when(rows.with_check, |content| {
                        content.child(div().size(unit(MARK)).flex_none().when(checked, |slot| {
                            slot.child(
                                svg().path(rows.check_icon.clone().unwrap_or_else(|| IconName::Check.path().into()))
                                    .size(unit(MARK))
                                    .text_color(theme.ink()),
                            )
                        }))
                    })
                    .child(
                        div().flex_1().min_w_0().overflow_hidden()
                            .map(|words| if rows.variable_item_height { words.whitespace_normal() } else { words.whitespace_nowrap() })
                            .child(words),
                    )
                    .into_any_element()
            });
            let lit = highlighted == Some(row);
            let option = div()
                .id(("option", row))
                .relative()
                .role(gpui::Role::ListBoxOption)
                .aria_label(item.title())
                .aria_selected(checked)
                .when(lit, gpui::StatefulInteractiveElement::aria_active_descendant)
                .min_h(unit(ROW))
                .when(virtualized, gpui::Styled::w_full)
                .flex_none()
                .flex()
                .items_center()
                .pad_x(Space::Near)
                .step(Step::Body)
                .tone(Tone::Ink, theme)
                .when(lit && !disabled, |option| option.child(row_clip.highlight(theme.panel2())))
                .when(disabled, |option| option.fade(Fade::Disabled))
                .child(content)
                .when(!disabled, |option| {
                    let over = row_clip.clone();
                    let press = row_clip.clone();
                    option.on_mouse_move(cx.listener(move |state, event: &gpui::MouseMoveEvent, _, cx| {
                        if event.position != pointer && state.picker().highlighted != Some(row) && over.contains(event.position) {
                            state.picker_mut().highlighted = Some(row);
                            cx.notify();
                        }
                    })).on_click(cx.listener(move |state, event, window, cx| {
                        if press.accepts(event) {
                            state.choose(row, window, cx);
                        }
                    }))
                })
                .test_support()
                .a11y_disabled(disabled);
            if let Some(header) = header {
                div().flex().flex_col().flex_none()
                    .when(virtualized, gpui::Styled::w_full)
                    .child(header).child(option).into_any_element()
            } else {
                option.into_any_element()
            }
        })
    };
    let max_height = rows.max_height.unwrap_or_else(|| unit(MAX_HEIGHT).into());
    let bar = match &scroll {
        Viewport::Rows(handle) => Scrollbar::vertical(handle),
        Viewport::Uniform(handle) => Scrollbar::vertical(handle),
        Viewport::Virtual(handle) => Scrollbar::vertical(handle),
    }
    .id("options-scrollbar");
    let options = match scroll {
        Viewport::Uniform(scroll) => {
            gpui::uniform_list("options", count, move |range, window, cx| {
                range.map(|row| draw(row, window, cx)).collect()
            })
            .track_scroll(&scroll)
            .h(max_height)
            .min_h_0()
            .w_full()
            .into_any_element()
        }
        Viewport::Virtual(scroll) => gpui::list(scroll, draw)
            .h(max_height)
            .min_h_0()
            .w_full()
            .into_any_element(),
        Viewport::Rows(scroll) => div()
            .id("options")
            .flex()
            .flex_col()
            .max_h(max_height)
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children((0..count).map(|row| draw(row, window, cx)))
            .when(count == 0, |list| {
                list.child(
                    div()
                        .h(unit(ROW))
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
            })
            .into_any_element(),
    };
    let room = room(window);
    let edges = state.downgrade();
    let surface = clip
        .surface(theme, cx)
        .max_w(room.width)
        .max_h((room.height - unit_in(window, GAP)).max(px(0.)))
        .when_some(rows.width, |surface, width| {
            let width = match width {
                Length::Definite(width) => width
                    .to_pixels(room.width.into(), window.rem_size())
                    .min(room.width)
                    .into(),
                Length::Auto => Length::Auto,
            };
            if rows.variable_item_height || count > 12 {
                surface.w(width)
            } else {
                surface.min_w(width)
            }
        })
        .child(
            div()
                .id("listbox")
                .test_support()
                .debug_selector(|| "listbox".to_owned())
                .relative()
                .role(gpui::Role::ListBox)
                .when_some(rows.label, gpui::StatefulInteractiveElement::aria_label)
                .track_focus(&list_focus)
                .occlude()
                .when(use_edges, |list| {
                    list.on_key_down(move |event, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        let step = match event.keystroke.key.as_str() {
                            "home" => 1,
                            "end" => -1,
                            _ => return,
                        };
                        _ = edges.update(cx, |state, cx| {
                            state.picker_mut().highlighted = None;
                            state.picker_mut().step(step, cx);
                            cx.notify();
                        });
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                })
                .on_mouse_down_out(move |_, window, cx| on_mouse_down_out(window, cx))
                .flex()
                .flex_col()
                .min_h_0()
                .min_w_0()
                .p(unit(Space::Tight.px()))
                .when_some(query, |list, query| {
                    // The field is rectangular. Keep its top edge inside the same
                    // outline as the rows, even when the list opens at a small scale.
                    let top = unit_in(window, BORDER + Space::Tight.px());
                    let extra = (FloatingClip::right_inset(cx, top) - top).max(px(0.));
                    let rounded = matches!(
                        draw::Outline::current(cx, draw::Chamfer::Row, true),
                        draw::Outline::Rounded(_)
                    );
                    list.child(
                        div()
                            .flex_none()
                            .pb(unit(Space::Tight.px()))
                            .pr(extra)
                            .when(rounded, |field| field.pl(extra))
                            .child(
                                Input::new(&query)
                                    .prefix(IconName::Search)
                                    .with_size(Size::Small),
                            ),
                    )
                })
                .child(options)
                .child(bar)
                .when_some(rows.footer, |list, footer| {
                    list.child(
                        div()
                            .mt(unit(Space::Tight.px()))
                            .pt(unit(Space::Tight.px()))
                            .border_t_1()
                            .border_color(theme.hair())
                            .child(footer),
                    )
                }),
        );
    div()
        .absolute()
        .top_full()
        .left_0()
        .child(
            deferred(
                // Keep the search input outside the trigger's accessibility scope. Otherwise
                // it takes the field's combo box role and hides the committed value.
                gpui_base::Positioner::corner(
                    gpui::Anchor::TopLeft,
                    state.read(cx).picker().bounds.bottom_left(),
                )
                .margin(WINDOW_MARGIN)
                .child(div().mt(unit(GAP)).child(surface)),
            )
            .with_priority(1),
        )
        .into_any_element()
}

/// A canvas the size of what holds it, that writes where that is into `store`.
pub(crate) fn measure(store: impl Fn(Bounds<Pixels>, &mut App) + 'static) -> impl IntoElement {
    canvas(move |bounds, _, cx| store(bounds, cx), |_, (), _, _| {})
        .absolute()
        .top_0()
        .left_0()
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
    /// The words the field shows for what is chosen, which assistive technology reads as its value.
    fn shown(&self) -> Option<SharedString>;
    /// What the field draws for what is chosen, when the item draws more than its words.
    fn display(&self) -> Option<AnyElement> {
        None
    }
    /// The items chosen, with where each is listed now.
    fn selection(&self, cx: &App) -> Vec<(IndexPath, <Self::D as SearchableListDelegate>::Item)>;
}

/// How the app asks a field to be drawn.
#[expect(
    clippy::struct_excessive_bools,
    reason = "one switch for each of GPUI Kit's builders"
)]
pub(crate) struct Field {
    pub(crate) id: Option<ElementId>,
    pub(crate) placeholder: Option<SharedString>,
    pub(crate) name: Option<SharedString>,
    pub(crate) icon: Option<SharedString>,
    pub(crate) cleanable: bool,
    pub(crate) disabled: bool,
    pub(crate) size: Size,
    pub(crate) menu_width: Option<Length>,
    pub(crate) menu_max_h: Option<Length>,
    pub(crate) empty: Option<Empty>,
    pub(crate) search_placeholder: Option<SharedString>,
    pub(crate) title_prefix: Option<SharedString>,
    pub(crate) highlight_matches: bool,
    pub(crate) variable_item_height: bool,
    pub(crate) appearance: bool,
    pub(crate) focus_ring: bool,
    pub(crate) with_check: bool,
    pub(crate) style: StyleRefinement,
    /// Drawn in place of the chosen item's words.
    pub(crate) trigger: Option<AnyElement>,
    /// The icon that marks a chosen item, a check unless told.
    pub(crate) check_icon: Option<SharedString>,
    /// Drawn at the foot of the open list.
    pub(crate) footer: Option<AnyElement>,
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
            menu_max_h: None,
            empty: None,
            search_placeholder: None,
            title_prefix: None,
            highlight_matches: false,
            variable_item_height: false,
            appearance: true,
            focus_ring: true,
            with_check: true,
            style: StyleRefinement::default(),
            trigger: None,
            check_icon: None,
            footer: None,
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
    let mut this = field;
    let theme = *cx.theme();
    Picker::ensure_search(
        state,
        |state: &mut S| state.picker_mut(),
        this.search_placeholder.unwrap_or_else(|| "Search".into()),
        window,
        cx,
    );
    let (open, focus, content, title, display, bounds) = {
        let read = state.read(cx);
        (
            read.picker().open && !this.disabled,
            read.picker().focus.clone(),
            read.picker().content_focus(cx),
            read.shown(),
            read.display(),
            read.picker().bounds,
        )
    };
    let id = this
        .id
        .unwrap_or_else(|| (S::NAME, state.entity_id()).into());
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
        .debug_selector(|| id.to_string())
        .relative()
        .flex()
        .items_center()
        .gap(unit(8.))
        .w_full()
        .h(sized(this.size, height))
        .pl(unit(if small { 8. } else { 12. }))
        .pr(unit(if small { 4. } else { 8. }))
        .when(this.appearance, |field| {
            field
                .bg(theme.panel())
                .rounded(draw::field_radius(cx))
                .border_1()
                .border_color(theme.field_edge(focused))
        })
        .font_family(SANS)
        .font_weight(FontWeight::NORMAL)
        .text_size(unit(if small { 12. } else { 14. }))
        .line_height(unit(if small { 16. } else { 20. }))
        .when(keyboard && this.focus_ring && !theme.is_quiet(), |field| {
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
        .when(this.disabled, |field| field.fade(Fade::Disabled))
        .when_some(this.icon, |field, icon| {
            field.child(
                svg()
                    .flex_none()
                    .path(icon)
                    .size(unit(16.))
                    .text_color(theme.muted()),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_color(if title.is_some() || this.trigger.is_some() {
                    theme.ink()
                } else {
                    theme.muted()
                })
                .map(|words| match (this.trigger, display, title.clone()) {
                    (Some(trigger), _, _) => words.child(trigger),
                    (None, Some(display), _) => words.children(this.title_prefix).child(display),
                    (None, None, Some(title)) => words.children(this.title_prefix).child(title),
                    (None, None, None) => words.children(this.placeholder.clone()),
                }),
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
                .size(unit(16.))
                .text_color(theme.muted()),
        );
    let empty = open
        .then(|| {
            this.empty
                .as_ref()
                .map(|empty| making_floating(cx, |cx| empty(window, cx)))
        })
        .flatten();
    let popup = open.then(|| {
        let outside = state.clone();
        let theme = theme.floating();
        let rows = Rows {
            theme: &theme,
            empty,
            label: name.clone(),
            // The popup starts at the outer edge and keeps the trigger's inner width.
            width: Some(this.menu_width.unwrap_or_else(|| {
                let border = if this.appearance { px(1.) } else { px(0.) };
                bounds.inset(border).size.width.max(px(0.)).into()
            })),
            max_height: this.menu_max_h,
            highlight_matches: this.highlight_matches,
            variable_item_height: this.variable_item_height,
            with_check: this.with_check,
            check_icon: this.check_icon.clone(),
            footer: this.footer.take(),
        };
        floats(making_floating(cx, |cx| {
            list(
                state,
                rows,
                move |window, cx| {
                    outside.update(cx, |state, cx| state.set_open(false, window, cx));
                },
                window,
                cx,
            )
        }))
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
        .refine_style(&this.style)
        .child(trigger)
        .child(measure({
            let state = state.downgrade();
            move |bounds, cx| {
                _ = state.update(cx, |state, cx| {
                    let picker = state.picker_mut();
                    if picker.bounds != bounds {
                        picker.bounds = bounds;
                        if picker.open {
                            cx.notify();
                        }
                    }
                });
            }
        }))
        .children(popup.map(|popup| {
            div()
                .on_action(move |_: &gpui_base::actions::SelectUp, _, cx| {
                    up.update(cx, |state, cx| {
                        state.picker_mut().step(-1, cx);
                        cx.notify();
                    });
                })
                .on_action(move |_: &gpui_base::actions::SelectDown, _, cx| {
                    down.update(cx, |state, cx| {
                        state.picker_mut().step(1, cx);
                        cx.notify();
                    });
                })
                .child(popup)
        }))
        .into_any_element()
}
