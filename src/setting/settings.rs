//! The settings: a sidebar of pages beside the page on display, and their state.

use std::ops::Range;
use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Axis, Context, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    StyleRefinement, Styled as _, Subscription, Task, Window, container_query, div,
    prelude::FluentBuilder as _, px, relative, svg,
};
use gpui_base::StyledExt as _;

use super::SettingPage;
use crate::empty::{
    Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
use crate::group_box::GroupBoxVariant;
use crate::icon::IconName;
use crate::input::{Escape, Input, InputEvent, InputState};
use crate::live_region::LiveRegion;
use crate::resizable::{h_resizable, resizable_panel};
use crate::sidebar::{Sidebar, SidebarGroup, SidebarItem, SidebarMenu, SidebarMenuItem};
use crate::theme::ActiveTheme as _;
use crate::theme::unit;
use crate::{Collapsible, Sizable, component::Size};

/// A page narrower than this sets each setting's title over its field.
const STACKED_LAYOUT_MAX_WIDTH: Pixels = px(480.);

/// How long a revealed setting stays tinted at most.
const HIGHLIGHT_MAX_HOLD: Duration = Duration::from_secs(10);

/// An app's settings, GPUI Kit's `Settings`: a sidebar of pages, under headings when they are in a
/// [`SettingSection`], with a search over them, beside the page on display, a divider between the two to resize the
/// sidebar.
///
/// ```text
/// Settings
///   SettingPage       the page on display
///     SettingGroup
///       SettingItem   a title, what it says, and its SettingField
/// ```
///
/// A search keeps the settings whose title, description or keywords hold it, and the groups and pages that have one;
/// Escape in the search empties it. A page narrower than 480px sets each setting's title over its field.
#[derive(IntoElement)]
pub struct Settings {
    id: ElementId,
    pages: Vec<SettingPage>,
    /// The sidebar's headings, each with the range of its pages.
    sections: Vec<(Range<usize>, SharedString)>,
    group_variant: GroupBoxVariant,
    size: Size,
    sidebar_width: Pixels,
    sidebar_size_range: Range<Pixels>,
    sidebar_style: StyleRefinement,
    default_selected_index: SelectIndex,
    header_style: StyleRefinement,
    searchable: bool,
    state: Option<Entity<SettingsState>>,
}

impl Settings {
    /// Settings of no pages, under a stable `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pages: Vec::new(),
            sections: Vec::new(),
            group_variant: GroupBoxVariant::default(),
            size: Size::default(),
            sidebar_width: px(250.),
            sidebar_size_range: px(160.)..px(360.),
            sidebar_style: StyleRefinement::default(),
            default_selected_index: SelectIndex::default(),
            header_style: StyleRefinement::default(),
            searchable: true,
            state: None,
        }
    }

    /// Whether the sidebar has the search field; `true` unless set. Without it a query set through
    /// [`SettingsState::set_query`] still filters the pages.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// The sidebar's width at first, 250px unless set.
    #[must_use]
    pub fn sidebar_width(mut self, width: impl Into<Pixels>) -> Self {
        self.sidebar_width = width.into();
        self
    }

    /// How narrow and how wide the sidebar can be dragged, 160px to 360px unless set.
    #[must_use]
    pub fn sidebar_size_range(mut self, range: impl Into<Range<Pixels>>) -> Self {
        self.sidebar_size_range = range.into();
        self
    }

    /// Puts `page` after its pages, without a heading.
    #[must_use]
    pub fn page(mut self, page: SettingPage) -> Self {
        self.pages.push(page);
        self
    }

    /// Puts `pages` after its pages, without a heading.
    #[must_use]
    pub fn pages(mut self, pages: impl IntoIterator<Item = SettingPage>) -> Self {
        self.pages.extend(pages);
        self
    }

    /// Puts the pages of `section` after its pages, under the section's heading, which hides while a search leaves
    /// none of them.
    #[must_use]
    pub fn section(mut self, section: SettingSection) -> Self {
        let start = self.pages.len();
        self.pages.extend(section.pages);
        self.sections
            .push((start..self.pages.len(), section.heading));
        self
    }

    /// The variant of every group that does not set its own.
    #[must_use]
    pub fn with_group_variant(mut self, variant: GroupBoxVariant) -> Self {
        self.group_variant = variant;
        self
    }

    /// The style of the sidebar.
    #[must_use]
    pub fn sidebar_style(mut self, style: &StyleRefinement) -> Self {
        self.sidebar_style = style.clone();
        self
    }

    /// The page shown at first, unless [`Self::state`] gives a state, which holds its own.
    #[must_use]
    pub fn default_selected_index(mut self, index: SelectIndex) -> Self {
        self.default_selected_index = index;
        self
    }

    /// The style of the sidebar's header, round the search field.
    #[must_use]
    pub fn header_style(mut self, style: &StyleRefinement) -> Self {
        self.header_style = style.clone();
        self
    }

    /// A state the app holds, to choose a page, reveal a setting or search from outside, and to read the page on
    /// display. Without one the settings keep their own.
    #[must_use]
    pub fn state(mut self, state: &Entity<SettingsState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The pages a search leaves, in runs under one heading or none: the heading's index and its pages.
    fn sidebar_sections(&self, filter: &SettingsFilter) -> Vec<(Option<usize>, Vec<usize>)> {
        let mut sections: Vec<(Option<usize>, Vec<usize>)> = Vec::new();
        for page_ix in filter.visible_pages() {
            let section = self
                .sections
                .iter()
                .position(|(range, _)| range.contains(&page_ix));
            match sections.last_mut() {
                Some((last, pages)) if *last == section => pages.push(page_ix),
                _ => sections.push((section, vec![page_ix])),
            }
        }
        sections
    }

    fn page_item(
        &self,
        page_ix: usize,
        state: &Entity<SettingsState>,
        selected: SelectIndex,
        unfold_page: Option<usize>,
        filter: &SettingsFilter,
    ) -> SidebarMenuItem {
        let page = &self.pages[page_ix];
        let groups = &filter.groups[page_ix];
        let shown = selected.page_ix == page_ix;
        let select = |index: SelectIndex| {
            let state = state.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| state.set_selected_index(index, cx));
            }
        };
        let item = SidebarMenuItem::new(page.title.clone());
        let item = match page.icon.clone() {
            Some(icon) => item.icon(icon),
            None => item,
        };
        item.id(SharedString::from(format!("page-{page_ix}")))
            // Going to a page opens its groups; a press on the page on display folds or unfolds them.
            .click_to_open(!shown)
            .click_to_toggle(shown)
            .default_open(page.default_open)
            .request_open(unfold_page == Some(page_ix))
            .active(shown && (selected.group_ix.is_none() || groups.len() == 1))
            .on_click(select(SelectIndex {
                page_ix,
                group_ix: None,
            }))
            // A page of one group lists none under it.
            .children(
                groups
                    .iter()
                    .copied()
                    .filter(|_| groups.len() > 1)
                    .filter_map(|group_ix| {
                        page.groups[group_ix]
                            .title
                            .clone()
                            .map(|title| (group_ix, title))
                    })
                    .map(|(group_ix, title)| {
                        SidebarMenuItem::new(title)
                            .id(SharedString::from(format!("page-{page_ix}-{group_ix}")))
                            .active(shown && selected.group_ix == Some(group_ix))
                            .on_click(select(SelectIndex {
                                page_ix,
                                group_ix: Some(group_ix),
                            }))
                    }),
            )
    }

    fn render_sidebar(
        &self,
        state: &Entity<SettingsState>,
        selected: SelectIndex,
        unfold_page: Option<usize>,
        filter: &SettingsFilter,
        cx: &App,
    ) -> AnyElement {
        let search_input = state.read(cx).search_input.clone();
        let theme = *cx.theme();
        let sections =
            self.sidebar_sections(filter)
                .into_iter()
                .map(|(section, pages)| SidebarSection {
                    heading: section.map(|ix| self.sections[ix].1.clone()),
                    menu: SidebarMenu::new().children(pages.into_iter().map(|page_ix| {
                        self.page_item(page_ix, state, selected, unfold_page, filter)
                    })),
                });
        Sidebar::new("settings-sidebar")
            .w(relative(1.))
            .refine_style(&self.sidebar_style)
            .collapsible(false)
            .collapsed(false)
            .when(self.searchable, |this| {
                this.header(
                    div()
                        .w_full()
                        .refine_style(&self.header_style)
                        // Escape empties a search; with none it goes on, to a dialog round the settings.
                        .on_action({
                            let search_input = search_input.clone();
                            move |_: &Escape, window, cx| {
                                if search_input.read(cx).value().is_empty() {
                                    cx.propagate();
                                    return;
                                }
                                search_input.update(cx, |input, cx| input.clean(window, cx));
                            }
                        })
                        .child(
                            Input::new(&search_input)
                                .aria_label("Search settings")
                                .with_size(self.size)
                                .prefix(
                                    svg()
                                        .path(IconName::Search.path())
                                        .size(unit(16.))
                                        .text_color(theme.muted()),
                                ),
                        ),
                )
            })
            .children(sections)
            .into_any_element()
    }

    /// Finds the setting a [`SettingsState::reveal_item`] asks for, and carries the request out after this frame,
    /// which draws what it will leave.
    fn pending_reveal(
        &self,
        state: &Entity<SettingsState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<PendingReveal> {
        let id = state.read(cx).reveal_request.clone()?;
        let query = state.read(cx).search_input.read(cx).value();
        let found = self.pages.iter().enumerate().find_map(|(page_ix, page)| {
            page.groups
                .iter()
                .enumerate()
                .find_map(|(group_ix, group)| {
                    group
                        .items
                        .iter()
                        .find(|item| item.item_id() == Some(&id))
                        .map(|item| PendingReveal {
                            id: id.clone(),
                            selected_index: SelectIndex {
                                page_ix,
                                group_ix: Some(group_ix),
                            },
                            clear_query: !item.is_match(&query, cx),
                            announcement: item
                                .title()
                                .map_or_else(|| page.title.clone(), Clone::clone),
                        })
                })
        });
        let state = state.clone();
        let Some(pending) = found else {
            window.defer(cx, move |_, cx| {
                state.update(cx, |state, _| {
                    if state.reveal_request.as_ref() == Some(&id) {
                        state.reveal_request = None;
                    }
                });
            });
            return None;
        };
        window.defer(cx, {
            let pending = pending.clone();
            move |window, cx| {
                state.update(cx, |state, cx| state.carry_out_reveal(pending, window, cx));
            }
        });
        Some(pending)
    }
}

impl Sizable for Settings {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Pages under one heading in the sidebar, GPUI Kit's `SettingSection`.
///
/// ```
/// use saseon::setting::{SettingPage, SettingSection, Settings};
///
/// Settings::new("app-settings")
///     .page(SettingPage::new("General"))
///     .section(SettingSection::new("Editor").page(SettingPage::new("Font")));
/// ```
pub struct SettingSection {
    heading: SharedString,
    pages: Vec<SettingPage>,
}

impl SettingSection {
    /// A section of no pages under `heading`.
    pub fn new(heading: impl Into<SharedString>) -> Self {
        Self {
            heading: heading.into(),
            pages: Vec::new(),
        }
    }

    /// Puts `page` after its pages.
    #[must_use]
    pub fn page(mut self, page: SettingPage) -> Self {
        self.pages.push(page);
        self
    }

    /// Puts `pages` after its pages.
    #[must_use]
    pub fn pages(mut self, pages: impl IntoIterator<Item = SettingPage>) -> Self {
        self.pages.extend(pages);
        self
    }
}

/// A run of pages in the sidebar, under a heading or none.
#[derive(Clone)]
struct SidebarSection {
    heading: Option<SharedString>,
    menu: SidebarMenu,
}

impl Collapsible for SidebarSection {
    fn is_collapsed(&self) -> bool {
        self.menu.is_collapsed()
    }

    fn collapsed(mut self, collapsed: bool) -> Self {
        self.menu = self.menu.collapsed(collapsed);
        self
    }
}

impl SidebarItem for SidebarSection {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let collapsed = self.menu.is_collapsed();
        match self.heading {
            Some(heading) => SidebarGroup::new(heading)
                .child(self.menu)
                .collapsed(collapsed)
                .render(id, window, cx)
                .into_any_element(),
            None => self.menu.render(id, window, cx).into_any_element(),
        }
    }
}

/// The groups a search leaves on each page, by their indices as added.
struct SettingsFilter {
    groups: Vec<Vec<usize>>,
}

impl SettingsFilter {
    fn new(pages: &[SettingPage], query: &str, cx: &App) -> Self {
        Self {
            groups: pages
                .iter()
                .map(|page| {
                    page.groups
                        .iter()
                        .enumerate()
                        .filter_map(|(ix, group)| group.is_match(query, cx).then_some(ix))
                        .collect()
                })
                .collect(),
        }
    }

    fn visible_pages(&self) -> impl Iterator<Item = usize> + '_ {
        self.groups
            .iter()
            .enumerate()
            .filter_map(|(ix, groups)| (!groups.is_empty()).then_some(ix))
    }

    /// The page and group to show for `selected`: it, or the first page left when the search hid it. With nothing
    /// left it is kept, so emptying the search brings it back.
    fn selected_index(&self, selected: SelectIndex) -> SelectIndex {
        let Some(page_ix) = self
            .visible_pages()
            .find(|&ix| ix == selected.page_ix)
            .or_else(|| self.visible_pages().next())
        else {
            return selected;
        };
        SelectIndex {
            page_ix,
            group_ix: selected
                .group_ix
                .filter(|ix| page_ix == selected.page_ix && self.groups[page_ix].contains(ix)),
        }
    }
}

/// A reveal found in a frame, to carry out after it.
#[derive(Clone)]
struct PendingReveal {
    id: ElementId,
    selected_index: SelectIndex,
    clear_query: bool,
    announcement: SharedString,
}

/// A setting on display tinted after a reveal, and what was said of it.
#[derive(Clone)]
struct Revealed {
    id: ElementId,
    announcement: SharedString,
    generation: usize,
}

/// The state of [`Settings`], GPUI Kit's `SettingsState`: the page on display and the search. Hold one to open the
/// settings at a page or a setting, or search them, from outside, and give it to [`Settings::state`]. Its focus is the
/// search field's.
pub struct SettingsState {
    pub(super) selected_index: SelectIndex,
    /// The group to scroll to when the page is next drawn.
    pub(super) deferred_scroll_group_ix: Option<usize>,
    search_input: Entity<InputState>,
    focus_handle: FocusHandle,
    searchable: bool,
    reveal_request: Option<ElementId>,
    revealed: Option<Revealed>,
    reveal_generation: usize,
    /// The page the sidebar last showed, `None` before the first frame.
    sidebar_page_ix: Option<usize>,
    /// Takes the tint off a revealed setting when its time is up.
    highlight: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for SettingsState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if self.searchable {
            self.search_input.focus_handle(cx)
        } else {
            self.focus_handle.clone()
        }
    }
}

impl SettingsState {
    /// A state with the first page on display and nothing searched.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_selected_index(SelectIndex::default(), window, cx)
    }

    fn with_selected_index(
        selected_index: SelectIndex,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let mut state = Self::with_search_input(search_input, cx);
        state.selected_index = selected_index;
        state
    }

    /// Share a search field with the host, keeping its query, focus and IME composition.
    pub fn with_search_input(search_input: Entity<InputState>, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![cx.subscribe(&search_input, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })];
        Self {
            selected_index: SelectIndex::default(),
            deferred_scroll_group_ix: None,
            search_input,
            focus_handle: cx.focus_handle(),
            searchable: true,
            reveal_request: None,
            revealed: None,
            reveal_generation: 0,
            sidebar_page_ix: None,
            highlight: None,
            _subscriptions: subscriptions,
        }
    }

    /// The page on display, and the group the sidebar marks on it, by their indices as added, whatever the search
    /// shows.
    #[must_use]
    pub fn selected_index(&self) -> SelectIndex {
        self.selected_index
    }

    /// Shows a page, scrolled to its group if `index` names one. While a search hides it, the first page left shows.
    pub fn set_selected_index(&mut self, index: SelectIndex, cx: &mut Context<Self>) {
        self.selected_index = index;
        self.deferred_scroll_group_ix = index.group_ix;
        cx.notify();
    }

    /// Shows the setting with the [id](super::SettingItem::id) `id`: its page, scrolled to its group, the setting
    /// tinted and named to assistive technology, a search that hides it emptied. The focus stays where it is. The
    /// tint goes at a key, a press, or after 10 seconds. It is carried out when the settings are next drawn, so it can
    /// be asked as soon as the state is made; an id no setting has is ignored, and a later request takes the place of
    /// one not yet carried out.
    pub fn reveal_item(&mut self, id: impl Into<ElementId>, cx: &mut Context<Self>) {
        self.reveal_request = Some(id.into());
        cx.notify();
    }

    fn carry_out_reveal(
        &mut self,
        pending: PendingReveal,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.reveal_request.as_ref() != Some(&pending.id) {
            return;
        }
        self.reveal_request = None;
        if pending.clear_query {
            self.search_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.selected_index = pending.selected_index;
        self.deferred_scroll_group_ix = pending.selected_index.group_ix;
        self.reveal_generation += 1;
        let generation = self.reveal_generation;
        self.revealed = Some(Revealed {
            id: pending.id,
            announcement: pending.announcement,
            generation,
        });
        self.highlight = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HIGHLIGHT_MAX_HOLD).await;
            _ = this.update(cx, |this, cx| {
                if this
                    .revealed
                    .as_ref()
                    .is_some_and(|item| item.generation == generation)
                {
                    this.clear_highlight(cx);
                }
            });
        }));
        cx.notify();
    }

    /// Takes the tint off a revealed setting.
    fn clear_highlight(&mut self, cx: &mut Context<Self>) {
        if self.revealed.take().is_some() {
            self.highlight.take();
            cx.notify();
        }
    }

    /// Whether the sidebar unfolds the page of `selected` in this frame: the selection went to another page, or the
    /// first frame marks a group. A page the user folds stays folded until then.
    fn unfolds_in_sidebar(&mut self, selected: SelectIndex) -> bool {
        let unfold = match self.sidebar_page_ix {
            Some(page_ix) => page_ix != selected.page_ix,
            None => selected.group_ix.is_some(),
        };
        self.sidebar_page_ix = Some(selected.page_ix);
        unfold
    }

    /// What the search field holds: typed, or set by [`Self::set_query`].
    #[must_use]
    pub fn query(&self, cx: &App) -> SharedString {
        self.search_input.read(cx).value()
    }

    /// Searches the settings for `query`, as if it were typed in the search field.
    pub fn set_query(
        &mut self,
        query: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = query.into();
        self.search_input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        cx.notify();
    }
}

/// What a setting is drawn in, GPUI Kit's `RenderOptions`: its place in the settings, its size, its group's variant,
/// its layout and whether it is disabled. Each `with_` gives a copy with one changed.
#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    page_ix: usize,
    group_ix: usize,
    item_ix: usize,
    size: Size,
    group_variant: GroupBoxVariant,
    layout: Axis,
    disabled: bool,
}

impl RenderOptions {
    /// The first setting of the first group of the first page, at the default size, laid across, enabled.
    #[must_use]
    pub fn new() -> Self {
        Self {
            page_ix: 0,
            group_ix: 0,
            item_ix: 0,
            size: Size::default(),
            group_variant: GroupBoxVariant::default(),
            layout: Axis::Horizontal,
            disabled: false,
        }
    }

    /// On page `page_ix`.
    #[must_use]
    pub fn with_page_ix(mut self, page_ix: usize) -> Self {
        self.page_ix = page_ix;
        self
    }

    /// In group `group_ix`.
    #[must_use]
    pub fn with_group_ix(mut self, group_ix: usize) -> Self {
        self.group_ix = group_ix;
        self
    }

    /// The setting `item_ix` of its group.
    #[must_use]
    pub fn with_item_ix(mut self, item_ix: usize) -> Self {
        self.item_ix = item_ix;
        self
    }

    /// At `size`.
    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// In a group drawn as `group_variant`.
    #[must_use]
    pub fn with_group_variant(mut self, group_variant: GroupBoxVariant) -> Self {
        self.group_variant = group_variant;
        self
    }

    /// Laid along `layout`: its title beside its field or over it.
    #[must_use]
    pub fn with_layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
        self
    }

    /// Disabled or not.
    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its page.
    #[must_use]
    pub fn page_ix(&self) -> usize {
        self.page_ix
    }

    /// Its group.
    #[must_use]
    pub fn group_ix(&self) -> usize {
        self.group_ix
    }

    /// Its place in its group.
    #[must_use]
    pub fn item_ix(&self) -> usize {
        self.item_ix
    }

    /// Its size.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// Its group's variant.
    #[must_use]
    pub fn group_variant(&self) -> GroupBoxVariant {
        self.group_variant
    }

    /// Its layout.
    #[must_use]
    pub fn layout(&self) -> Axis {
        self.layout
    }

    /// Whether it is disabled.
    #[must_use]
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// A page of the [`Settings`], and a group on it or none, by the order they were added in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectIndex {
    /// The page.
    pub page_ix: usize,
    /// The group on it, if any.
    pub group_ix: Option<usize>,
}

impl RenderOnce for Settings {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = match self.state.clone() {
            Some(state) => state,
            None => window.use_keyed_state(self.id.clone(), cx, |window, cx| {
                SettingsState::with_selected_index(self.default_selected_index, window, cx)
            }),
        };
        state.update(cx, |state, _| state.searchable = self.searchable);
        let pending = self.pending_reveal(&state, window, cx);

        // A frame that finds a revealed setting draws what carrying it out will leave.
        let query = match &pending {
            Some(pending) if pending.clear_query => SharedString::default(),
            _ => state.read(cx).query(cx),
        };
        let filter = SettingsFilter::new(&self.pages, &query, cx);
        let previous = pending
            .as_ref()
            .map_or(state.read(cx).selected_index, |pending| {
                pending.selected_index
            });
        let selected = filter.selected_index(previous);
        if pending.is_none() && selected != previous {
            state.update(cx, |state, _| {
                state.selected_index = selected;
                state.deferred_scroll_group_ix = None;
            });
            // A view that read the selection earlier in this frame shows the page the search went to.
            window.defer(cx, {
                let state = state.clone();
                move |_, cx| state.update(cx, |_, cx| cx.notify())
            });
        }
        if let Some(pending) = &pending {
            state.update(cx, |state, _| {
                state.deferred_scroll_group_ix = pending.selected_index.group_ix;
            });
        }

        let revealed = state.read(cx).revealed.clone();
        let marked = pending
            .as_ref()
            .map(|pending| pending.id.clone())
            .or_else(|| revealed.as_ref().map(|item| item.id.clone()));
        let options = RenderOptions::new()
            .with_size(self.size)
            .with_group_variant(self.group_variant);
        let unfold_page = state
            .update(cx, |state, _| state.unfolds_in_sidebar(selected))
            .then_some(selected.page_ix);
        let sidebar = self.render_sidebar(&state, selected, unfold_page, &filter, cx);
        let focus_handle = state.read(cx).focus_handle.clone();
        let sidebar_width = self.sidebar_width;
        let sidebar_size_range = self.sidebar_size_range.clone();
        let id = self.id.clone();

        div()
            .id(self.id.clone())
            .relative()
            .size_full()
            .track_focus(&focus_handle)
            .when(revealed.is_some(), |this| {
                let state = state.clone();
                let on_key = state.clone();
                this.capture_key_down(move |_, _, cx| {
                    on_key.update(cx, SettingsState::clear_highlight);
                })
                .capture_any_mouse_down(move |_, _, cx| {
                    state.update(cx, SettingsState::clear_highlight);
                })
            })
            .child(
                h_resizable(id)
                    .child(
                        resizable_panel()
                            .size(sidebar_width)
                            .size_range(sidebar_size_range)
                            .child(sidebar),
                    )
                    .child(resizable_panel().child(container_query({
                        let state = state.clone();
                        move |size, window, cx| {
                            let options =
                                options.with_layout(if size.width <= STACKED_LAYOUT_MAX_WIDTH {
                                    Axis::Vertical
                                } else {
                                    Axis::Horizontal
                                });
                            let page = match self.pages.get(selected.page_ix) {
                                Some(page) if !filter.groups[selected.page_ix].is_empty() => page
                                    .render(
                                        selected.page_ix,
                                        &filter.groups[selected.page_ix],
                                        &state,
                                        &query,
                                        marked.as_ref(),
                                        &options,
                                        window,
                                        cx,
                                    ),
                                _ if filter.visible_pages().next().is_none() => no_results(cx),
                                _ => div().into_any_element(),
                            };
                            let mut slide = crate::motion::PageSlide::new(
                                "settings-travel",
                                selected.page_ix,
                                Axis::Vertical,
                                page,
                            )
                            .paired(window, cx);
                            if let Some(old) = slide.previous_index()
                                && let Some(previous) = self.pages.get(old)
                                && !filter.groups[old].is_empty()
                            {
                                slide = slide.outgoing(previous.render(
                                    old,
                                    &filter.groups[old],
                                    &state,
                                    &query,
                                    None,
                                    &options,
                                    window,
                                    cx,
                                ));
                            }
                            slide.into_any_element()
                        }
                    }))),
            )
            // Said once by assistive technology, not seen.
            .when_some(revealed, |this, revealed| {
                this.child(
                    div()
                        .absolute()
                        .size_0()
                        .overflow_hidden()
                        .child(LiveRegion::new(
                            ElementId::Name(
                                format!("settings-revealed-{}", revealed.generation).into(),
                            ),
                            revealed.announcement,
                        )),
                )
            })
    }
}

/// What the page says when a search finds nothing.
fn no_results(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .size_full()
        .debug_selector(|| "settings-no-results".into())
        .child(
            Empty::new().header(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(
                                svg()
                                    .path(IconName::Search.path())
                                    .size(unit(20.))
                                    .text_color(theme.muted()),
                            ),
                    )
                    .title(EmptyTitle::new().child("No results"))
                    .description(EmptyDescription::new().child("No settings match the search.")),
            ),
        )
        .into_any_element()
}
