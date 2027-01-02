//! Tabs that show pages: GPUI Kit's `tab::{TabBar, Tab}`. Along a row they are drawn as one box with a hair between the
//! tabs, as a [`ToggleGroup`](crate::button::ToggleGroup) is, and down the side of a window ([`TabBar::axis`]) as a
//! column of icons. A row shares one outline across its tabs.

mod reorder;
mod variant;

use std::any::type_name;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px, svg,
};
use gpui_base as base;

use self::reorder::{MoveTab, Reorder};
use crate::button::height;
use crate::button::toggle_group::{Cell, Extra, Face, Host as _, Look, Select};
use crate::callback::Callback;
use crate::draw::{Chamfer, Fade, Outline, focus_visible};
use crate::styled::StyledExt as _;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Theme, turned};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Selectable, Sizable, component::Size};

/// One tab of a [`TabBar`]: its label, or its icon alone in a square cell, named by its tooltip. GPUI Kit's `Tab`, which
/// takes no id: the bar gives each tab its own from the bar's id and the tab's place.
#[derive(Default)]
pub struct Tab {
    label: Option<SharedString>,
    icon: Option<SharedString>,
    name: Option<SharedString>,
    tip: Option<SharedString>,
    selected: bool,
    disabled: bool,
    dot: bool,
    size: Option<Size>,
    variant: Option<TabVariant>,
    extra: Extra,
}

/// The selection mark for a tab, a whole bar or a dock's tab strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    /// Kit's default.
    #[default]
    Tab,
    /// Kit's outlined tabs.
    Outline,
    /// Kit's pills.
    Pill,
    /// Kit's segmented control.
    Segmented,
    /// Kit's underlined tabs.
    Underline,
    /// Kit's folder tabs.
    Folder,
}

/// Set the look of a whole [`TabBar`] or override it for one [`Tab`].
pub trait TabVariants: Sized {
    /// Takes `variant`.
    #[must_use]
    fn with_variant(self, variant: TabVariant) -> Self;

    /// Kit's pills.
    #[must_use]
    fn pill(self) -> Self {
        self.with_variant(TabVariant::Pill)
    }

    /// Kit's outlined tabs.
    #[must_use]
    fn outline(self) -> Self {
        self.with_variant(TabVariant::Outline)
    }

    /// Kit's segmented control.
    #[must_use]
    fn segmented(self) -> Self {
        self.with_variant(TabVariant::Segmented)
    }

    /// Kit's underlined tabs.
    #[must_use]
    fn underline(self) -> Self {
        self.with_variant(TabVariant::Underline)
    }

    /// Kit's folder tabs.
    #[must_use]
    fn folder(self) -> Self {
        self.with_variant(TabVariant::Folder)
    }
}

/// A tab of these words, as GPUI Kit's.
impl From<&'static str> for Tab {
    fn from(label: &'static str) -> Self {
        Self::new().label(label)
    }
}

/// A tab of these words, as GPUI Kit's.
impl From<String> for Tab {
    fn from(label: String) -> Self {
        Self::new().label(label)
    }
}

/// A tab of these words, as GPUI Kit's.
impl From<SharedString> for Tab {
    fn from(label: SharedString) -> Self {
        Self::new().label(label)
    }
}

/// A tab of this icon alone, as GPUI Kit's.
impl From<crate::icon::Icon> for Tab {
    fn from(icon: crate::icon::Icon) -> Self {
        Self::new().icon(icon)
    }
}

/// A tab of this glyph alone, as GPUI Kit's.
impl From<crate::icon::IconName> for Tab {
    fn from(icon: crate::icon::IconName) -> Self {
        Self::new().icon(icon)
    }
}

impl TabVariants for Tab {
    fn with_variant(mut self, variant: TabVariant) -> Self {
        self.variant = Some(variant);
        self
    }
}

impl TabVariants for TabBar {
    fn with_variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// As GPUI Kit's, what the app styles is laid over the tab: its room, or a share of the bar's width.
impl gpui::prelude::FluentBuilder for Tab {}

impl gpui::Styled for Tab {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.extra.style
    }
}

impl Tab {
    /// Set the selection mark with a value chosen at runtime.
    #[must_use]
    pub fn with_variant(self, variant: TabVariant) -> Self {
        TabVariants::with_variant(self, variant)
    }

    /// Mark the selected tab with a pill.
    #[must_use]
    pub fn pill(self) -> Self {
        TabVariants::pill(self)
    }

    /// Kit's outlined tabs.
    #[must_use]
    pub fn outline(self) -> Self {
        TabVariants::outline(self)
    }

    /// Kit's segmented control.
    #[must_use]
    pub fn segmented(self) -> Self {
        TabVariants::segmented(self)
    }

    /// Kit's underlined tabs.
    #[must_use]
    pub fn underline(self) -> Self {
        TabVariants::underline(self)
    }

    /// Kit's folder tabs.
    #[must_use]
    pub fn folder(self) -> Self {
        TabVariants::folder(self)
    }

    /// A tab with nothing on it yet: give it a [`Self::label`], or an [`Self::icon`] and a [`Self::tooltip`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The words on the tab, which assistive technology reads too.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Show `icon` alone in a square tab, named by [`Self::tooltip`] or [`Self::accessibility_label`].
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// The name assistive technology says, in place of the label or the tooltip: GPUI Kit's `aria_label`.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Name the tab for assistive technology, as in GPUI Kit.
    #[must_use]
    pub fn aria_label(self, name: impl Into<SharedString>) -> Self {
        self.accessibility_label(name)
    }

    /// Show a tooltip under the pointer and the keyboard focus. A tab with only an icon is named by it too.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// A tab that cannot be chosen, drawn faint, as GPUI Kit's.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the tab with a square of the accent in its top right corner: something new waits on its page. The mark goes
    /// while the tab is chosen, its page then shown. Assistive technology is not told of it: put it in the tab's
    /// [`Self::accessibility_label`] where it matters. Only a tab down the side of a window ([`TabBar::axis`]) has the
    /// room for it.
    #[must_use]
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    /// Lay `badge`, a count or a dot, on the corner of its [`Self::icon`]. It takes no room: the tab is as wide as
    /// without it. Say what it counts in the tab's name.
    #[must_use]
    pub fn badge(mut self, badge: crate::badge::Badge) -> Self {
        self.extra.badge = Some(Box::new(|icon| badge.child(icon).into_any_element()));
        self
    }

    /// What stands before its words, as GPUI Kit's.
    #[must_use]
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.extra.prefix = Some(prefix.into_any_element());
        self
    }

    /// What stands after its words, such as a count or a close button, as GPUI Kit's.
    #[must_use]
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.extra.suffix = Some(suffix.into_any_element());
        self
    }

    /// What assistive technology reads for the tab: its name, else its label, else its tip.
    fn spoken(&self) -> SharedString {
        self.name
            .clone()
            .or_else(|| self.label.clone())
            .or_else(|| self.tip.clone())
            .unwrap_or_default()
    }
}

/// The tab that shows the page now, when the bar is given no [`TabBar::selected_index`].
impl Selectable for Tab {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

/// A row of [`Tab`]s that show pages, one of them chosen, or a column of them down the side of a window
/// ([`Self::axis`]): GPUI Kit's `TabBar`. It is the behaviour layer's `Tabs` of `Tab`s, a tab list that is one stop in
/// the tab order, entered on the chosen tab: the arrow keys along the bar and Home and End take only the focus, wrapping,
/// and Space or Return chooses the tab the focus is on, as the WAI-ARIA tabs pattern has it with manual activation; the
/// pointer chooses at once. A tab chosen again is reported again. The host owns the choice and gives it again on the
/// next render. Without either [`Self::on_click`] or [`Self::on_reorder`] it is a disabled specimen.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    name: SharedString,
    tabs: Vec<Tab>,
    selected: Option<usize>,
    size: Size,
    axis: Axis,
    select: Option<Callback<usize>>,
    reorder: Option<MoveTab>,
    variant: TabVariant,
    prefix: Option<gpui::AnyElement>,
    suffix: Option<gpui::AnyElement>,
    scroll: Option<gpui::ScrollHandle>,
    style: gpui::StyleRefinement,
    context_menu: Option<TabMenu>,
}

type TabMenu = Rc<
    dyn Fn(
        usize,
        crate::menu::PopupMenu,
        &mut Window,
        &mut gpui::Context<crate::menu::PopupMenu>,
    ) -> crate::menu::PopupMenu,
>;

impl TabBar {
    /// Set the selection mark with a value chosen at runtime.
    #[must_use]
    pub fn with_variant(self, variant: TabVariant) -> Self {
        TabVariants::with_variant(self, variant)
    }

    /// Mark the selected tab with a pill.
    #[must_use]
    pub fn pill(self) -> Self {
        TabVariants::pill(self)
    }

    /// Kit's outlined tabs.
    #[must_use]
    pub fn outline(self) -> Self {
        TabVariants::outline(self)
    }

    /// Kit's segmented control.
    #[must_use]
    pub fn segmented(self) -> Self {
        TabVariants::segmented(self)
    }

    /// Kit's underlined tabs.
    #[must_use]
    pub fn underline(self) -> Self {
        TabVariants::underline(self)
    }

    /// Kit's folder tabs.
    #[must_use]
    pub fn folder(self) -> Self {
        TabVariants::folder(self)
    }

    /// The width the bar takes at most, its tabs scrolling past it, as GPUI Kit's.
    #[must_use]
    pub fn max_width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        gpui::Styled::style(&mut self).max_size.width = Some(width.into().into());
        self
    }

    /// A bar with a stable id, along a row. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            tabs: Vec::new(),
            selected: None,
            size: Size::Medium,
            axis: Axis::Horizontal,
            select: None,
            reorder: None,
            variant: TabVariant::default(),
            prefix: None,
            suffix: None,
            scroll: None,
            style: gpui::StyleRefinement::default(),
            context_menu: None,
        }
    }

    /// The name assistive technology says for the bar: what its tabs show ("Pages", "Library").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Lay the tabs along a row ([`Axis::Horizontal`], as a bar starts) or down the side of a window
    /// ([`Axis::Vertical`]). It is the behaviour layer's `Tabs::axis`: the arrows follow the bar, Left and Right along a
    /// row and Up and Down down the side, and assistive technology is told which way it runs. GPUI Kit's own `TabBar`
    /// runs along a row only.
    ///
    /// Down the side the bar is a column of icons, 64px wide on the panel with a hair down its right edge: each tab is a
    /// 48px square showing its [`Tab::icon`] alone, its name in a tooltip at its right, and the chosen one is a plate, cut
    /// at its top right. The column has one size, and as many tabs as fit its height, unless it scrolls
    /// ([`Self::track_scroll`]).
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Add a tab.
    #[must_use]
    pub fn child(mut self, tab: impl Into<Tab>) -> Self {
        self.tabs.push(tab.into());
        self
    }

    /// Add tabs: [`Tab`]s, or their labels or icons, as GPUI Kit's.
    #[must_use]
    pub fn children(mut self, tabs: impl IntoIterator<Item = impl Into<Tab>>) -> Self {
        self.tabs.extend(tabs.into_iter().map(Into::into));
        self
    }

    /// What stands before the tabs, as GPUI Kit's.
    #[must_use]
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// What stands after the tabs, such as a button that adds one, as GPUI Kit's.
    #[must_use]
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// Opens the menu `f` makes for a tab, from its place, on a press of the right button on it, as GPUI Kit's.
    #[must_use]
    pub fn context_menu<F>(mut self, f: F) -> Self
    where
        F: Fn(
                usize,
                crate::menu::PopupMenu,
                &mut Window,
                &mut gpui::Context<crate::menu::PopupMenu>,
            ) -> crate::menu::PopupMenu
            + 'static,
    {
        self.context_menu = Some(Rc::new(f));
        self
    }

    /// Scroll the tabs along the bar with `handle`, which the app holds to bring a tab into view, as GPUI Kit's.
    #[must_use]
    pub fn track_scroll(mut self, handle: &gpui::ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }

    /// GPUI Kit's menu of the tabs that do not fit: saseon's bar scrolls them instead, so it is taken and not drawn.
    #[must_use]
    pub fn menu(self, _menu: bool) -> Self {
        self
    }

    /// The tab chosen, by its place: GPUI Kit's `selected_index`. Without it, the first tab [`Tab::selected`] is.
    #[must_use]
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// Let a tab be dragged within this bar. The caller owns the order. Remove the tab at
    /// `from`, then insert it at `to`. Dropping it back in place leaves the order alone.
    #[must_use]
    pub fn on_reorder(
        mut self,
        reorder: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.reorder = Some(Rc::new(reorder));
        self
    }

    /// Report the place of the tab chosen with the pointer or the keyboard, as GPUI Kit's bar does.
    #[must_use]
    pub fn on_click(mut self, select: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Box::new(select));
        self
    }
}

/// A tab at a size. A bar draws its tabs at one height, so a size given to its tabs is the bar's: the largest of them,
/// over the bar's own [`TabBar::with_size`].
impl Sizable for Tab {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

/// Draw a bar along a row at a size: 36px or 28px high, as a button of that size. A bar down the side has one size.
impl Sizable for TabBar {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for TabBar {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a tab bar is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let count = self.tabs.len();
        let selected = self
            .selected
            .or_else(|| self.tabs.iter().position(|tab| tab.selected));
        let select: Option<Select> = self.select.map(|select| Rc::new(select) as Select);
        let size = self
            .tabs
            .iter()
            .filter_map(|tab| tab.size)
            .max_by(|a, b| height(*a).total_cmp(&height(*b)))
            .unwrap_or(self.size);
        let framed = matches!(self.variant, TabVariant::Tab | TabVariant::Segmented);
        let look = Look::new(size, false, count, cx)
            .for_tabs(framed, base::LayoutDirection::global(cx).is_rtl())
            .with_extras(self.prefix.is_some(), self.suffix.is_some());
        let bar = self.id.clone();
        let axis = self.axis;
        let selected_variant = selected
            .and_then(|index| self.tabs.get(index)?.variant)
            .unwrap_or(self.variant);
        let menu = self.context_menu;
        let reorder = self
            .reorder
            .map(|callback| Reorder::new(bar.clone(), axis, count, callback, window, cx));
        let cells = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(at, tab)| {
                let chosen = selected == Some(at);
                let id = ElementId::NamedInteger(format!("{bar}-tab").into(), at as u64);
                let (disabled, dot) = (tab.disabled, tab.dot);
                let spoken = tab.spoken();
                let variant = tab.variant.unwrap_or(self.variant);
                let Tab {
                    label,
                    icon,
                    tip,
                    mut extra,
                    ..
                } = tab;
                if chosen {
                    let extent = if axis == Axis::Vertical {
                        SIDE_TAB
                    } else {
                        height(size)
                    };
                    let joined = (axis == Axis::Horizontal && framed && !look.is_rounded())
                        .then(|| look.cell_cut(at));
                    extra.mark = variant.mark(axis, extent, joined, cx);
                }
                let tab = base::Tab::new(id.clone())
                    .selected(chosen)
                    .accessibility_label(spoken.clone())
                    .set_position(at + 1, count);
                let tab = if let Some(reorder) = reorder.as_ref().filter(|_| !disabled) {
                    let (tab, targets) = reorder.attach(tab, at, spoken.clone());
                    extra.overlay = Some(targets);
                    tab
                } else {
                    tab
                };
                let face = Face {
                    id: id.clone(),
                    label,
                    icon,
                    tip,
                    spoken,
                    extra,
                };
                debug_assert!(
                    !face.spoken.is_empty(),
                    "each tab is read by its accessibility_label, its label or its tooltip"
                );
                // The behaviour layer's tab, in the list's registry: it takes the pointer, Space and Return, the arrows,
                // Home and End, and the one stop in the tab order, and tells assistive technology it is chosen. Its focus
                // is its own: read it for the ring.
                let cell = Cell {
                    at,
                    chosen,
                    handle: tab_focus(&bar, &id, window, cx),
                    face,
                    select: select.clone().filter(|_| !disabled),
                    go: None,
                };
                let drawn = match axis {
                    Axis::Horizontal => {
                        debug_assert!(
                            !dot,
                            "a tab is marked with a dot only down the side of a window"
                        );
                        cell.draw(tab, &look, &theme, window, cx)
                    }
                    Axis::Vertical => side_tab(tab, cell, dot, &theme, window, cx),
                };
                match &menu {
                    Some(menu) => {
                        use crate::menu::ContextMenuExt as _;
                        let menu = Rc::clone(menu);
                        div()
                            .id(ElementId::NamedInteger(
                                format!("{bar}-menu").into(),
                                at as u64,
                            ))
                            .flex()
                            .child(drawn)
                            .context_menu(move |popup, window, cx| menu(at, popup, window, cx))
                            .into_any_element()
                    }
                    None => drawn,
                }
            })
            .collect::<Vec<_>>();
        let list = base::Tabs::new(self.id.clone())
            .axis(axis)
            .aria_label(self.name);
        let list = match (self.scroll, axis) {
            (Some(handle), Axis::Horizontal) => list.overflow_x_scroll().track_scroll(&handle),
            (Some(handle), Axis::Vertical) => list.overflow_y_scroll().track_scroll(&handle),
            (None, _) => list,
        };
        let list = match axis {
            Axis::Horizontal => look.group(list, &theme, bar),
            Axis::Vertical => side(list, &theme, bar),
        };
        // The pointer and keyboard select immediately. A travelling index
        // connects the old tab to the new one without flashing the panel.
        let index = selected
            .filter(|_| {
                axis == Axis::Vertical
                    && selected_variant == TabVariant::Tab
                    && self.prefix.is_none()
                    && crate::styles::StyleSheet::current(cx).outline_selection == Some(true)
            })
            .map(|at| {
                let y = gpui_base::motion::transition(
                    (self.id, "index"),
                    px(SIDE_END + (SIDE_TAB + SIDE_GAP) * at as f32),
                    gpui_base::motion::Transition::new(crate::motion::Pace::Slide.duration())
                        .ease(crate::motion::standard),
                    window,
                    cx,
                );
                div()
                    .absolute()
                    .left_0()
                    .top(y)
                    .w(unit(3.))
                    .h(unit(SIDE_TAB))
                    .bg(theme.signal())
            });
        list.refine_style(&self.style)
            .children(index)
            .children(self.prefix)
            .children(cells)
            .children(self.suffix)
    }
}

/// A tab down the side of a window, and its icon.
const SIDE_TAB: f32 = 48.;
const SIDE_ICON: f32 = 22.;
/// The room round the tabs down the side, 8px from the column's sides and 16px from its ends, and between them.
const SIDE_INSET: f32 = 8.;
const SIDE_END: f32 = 16.;
const SIDE_GAP: f32 = 4.;
/// The hair down the column's right edge, which takes its pixel from the room beside the tabs.
const SIDE_LINE: f32 = 1.;
/// The dot of a tab whose page has something new, in from the tab's top and right edges.
const DOT: f32 = 8.;
const DOT_INSET: f32 = 8.;

/// Draws the column of a bar down the side on `list`.
fn side(list: base::Tabs, theme: &Theme, id: ElementId) -> base::Tabs {
    list.debug_selector(move || id.to_string())
        .flex()
        .flex_col()
        .flex_none()
        .items_start()
        .gap(unit(SIDE_GAP))
        .w(unit(SIDE_TAB + 2. * SIDE_INSET))
        .py(unit(SIDE_END))
        .pl(unit(SIDE_INSET))
        .pr(unit(SIDE_INSET - SIDE_LINE))
        .border_r(px(SIDE_LINE))
        .border_color(theme.hair())
        .bg(theme.panel())
}

/// Draws `cell` on `host` as a tab down the side: its icon alone, muted until the pointer is on it, when the tab is a
/// step off the panel too; the chosen tab a plate; the `dot` while another tab is chosen; and its name in a tip at its
/// right, its tooltip or else what assistive technology reads.
fn side_tab(
    host: base::Tab,
    cell: Cell,
    dot: bool,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Cell {
        at,
        chosen,
        face,
        handle,
        select,
        go: _,
    } = cell;
    debug_assert!(
        face.icon.is_some(),
        "a tab down the side of a window shows an icon"
    );
    let name: SharedString = face.id.to_string().into();
    let part = |part: &str| div().debug_selector(|| format!("{name}-{part}")).absolute();
    let shape = face.extra.mark.as_ref().map_or_else(
        || Outline::current(cx, Chamfer::Key, chosen),
        |mark| mark.outline,
    );
    let outlined = face.extra.mark.is_none()
        && crate::styles::StyleSheet::current(cx).outline_selection == Some(true);
    let inverted = chosen && !outlined && face.extra.mark.as_ref().is_none_or(|mark| mark.inverted);
    let mark = chosen.then(|| {
        if let Some(mark) = face.extra.mark {
            return part("mark").inset_0().child(mark.layer);
        }
        let (fill, border) = if outlined {
            (
                theme.panel2(),
                Some(crate::draw::Border::Solid(theme.signal())),
            )
        } else {
            (theme.plate(), None)
        };
        part("mark")
            .inset_0()
            .child(shape.plate(Some(fill), border))
    });
    let dot = (dot && !chosen).then(|| {
        part("dot")
            .top(unit(DOT_INSET))
            .right(unit(DOT_INSET))
            .size(unit(DOT))
            .bg(theme.ring())
    });
    let enabled = select.is_some() || face.extra.overlay.is_some();
    let icon = face.icon.map(|icon| {
        let icon = svg()
            .path(icon)
            .flex_none()
            .size(unit(SIDE_ICON))
            .text_color(if chosen && outlined {
                theme.signal()
            } else if inverted {
                theme.onplate()
            } else if chosen {
                theme.ink()
            } else {
                theme.muted()
            });
        // The icon is what turns to the ink under the pointer, so the hover is the tab's but the style is the icon's.
        if chosen || !enabled {
            icon
        } else {
            let ink = theme.ink();
            icon.group_hover(name.clone(), move |style| style.text_color(ink))
        }
    });
    let Extra {
        prefix,
        suffix,
        style,
        overlay,
        badge,
        ..
    } = face.extra;
    let icon = icon.map(|icon| match badge {
        Some(badge) => turned(inverted, badge(icon.into_any_element())),
        None => icon.into_any_element(),
    });
    let tab = host
        .debug_selector(|| name.to_string())
        .group(name)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(unit(SIDE_TAB))
        .refine_style(&style)
        .children(mark)
        .children(prefix.map(|prefix| turned(inverted, prefix)))
        .children(icon)
        .children(suffix.map(|suffix| turned(inverted, suffix)))
        .children(dot)
        .children(overlay);
    let tip = face.tip.unwrap_or(face.spoken);
    if !enabled {
        // One that does nothing still tells what it is, or nobody would know an icon.
        let tab = tab.opacity(Fade::Disabled.share());
        return with_tooltip(tab, face.id, tip, Placement::Right, false, window, cx).off();
    }
    let keyboard = focus_visible(&handle, window);
    let tab = tab.cursor_pointer();
    let tab = if chosen {
        tab
    } else {
        let raised = theme.panel2();
        tab.hover(move |style| style.bg(raised))
    };
    let tab = if keyboard {
        tab.child(shape.focus(theme.ring()))
    } else {
        tab
    };
    let tab = match select {
        Some(select) => tab.acting(select, at, chosen),
        None => tab,
    };
    with_tooltip(tab, face.id, tip, Placement::Right, keyboard, window, cx).into_any_element()
}

/// The focus of the behaviour layer's tab `tab` in the list `list`, which the tab keeps for itself. The tab keeps it as
/// element state under its own id, where GPUI renders it: under the list's component and the list's id, then the tab's
/// component, each component scoped by its type's name. Read from there it is the same handle, which the tab list's test
/// shows by the ring following the focus.
fn tab_focus(list: &ElementId, tab: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    let path = [
        ElementId::from(type_name::<base::Tabs>()),
        list.clone(),
        ElementId::from(type_name::<base::Tab>()),
    ];
    within(&path, window, |window| {
        window
            .use_keyed_state(tab.clone(), cx, |_, cx| cx.focus_handle().tab_stop(false))
            .read(cx)
            .clone()
    })
}

/// Runs `f` with the ids of `path` on the element id stack.
fn within<R>(path: &[ElementId], window: &mut Window, f: impl FnOnce(&mut Window) -> R) -> R {
    match path.split_first() {
        Some((id, rest)) => window.with_id(id.clone(), |window| within(rest, window, f)),
        None => f(window),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Keystroke, Modifiers, MouseMoveEvent, PlatformInput, Render,
        Role, TestAppContext, VisualTestContext, div, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::badge::Badge;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// Four filters, two with a count, in a room of a width.
    struct Narrow(f32);

    impl Render for Narrow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let count = |number: &'static str| div().ml(px(4.)).child(number);
            div().w(px(self.0)).flex().child(
                TabBar::new("filters")
                    .accessibility_label("Filter")
                    .segmented()
                    .with_size(Size::XSmall)
                    .selected_index(0)
                    .on_click(|_, _, _| {})
                    .child(Tab::new().label("All"))
                    .child(Tab::new().label("News").suffix(count("3")))
                    .child(Tab::new().label("Failed").suffix(count("99+")))
                    .child(Tab::new().label("Finished")),
            )
        }
    }

    /// Icons that cannot be chosen.
    struct Off;

    impl Render for Off {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bar = TabBar::new("off").accessibility_label("Filter");
            div().child(bar.child(Tab::new().icon(IconName::Inbox).tooltip("All")))
        }
    }

    #[gpui::test]
    fn a_disabled_tab_still_tells_its_name(cx: &mut TestAppContext) {
        let (_, mut window) = test::open(cx, |_, _| Off);
        let at = window.debug_bounds("off-tab-0").expect("it is drawn");
        window.simulate_mouse_move(at.center(), None, Modifiers::none());
        window.run_until_parked();
        assert!(
            window.debug_bounds("tip").is_some(),
            "nobody knows the icon"
        );
    }

    /// Icons with and without a badge, along a row and down the side.
    struct Badged;

    impl Render for Badged {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bar = |id: &'static str, axis| {
                let badge = Badge::new().small().max(9).count(37);
                let tab = || Tab::new().icon(IconName::Bell).tooltip("News");
                let bar = TabBar::new(id).accessibility_label("Filter").axis(axis);
                let bar = bar.child(tab()).child(tab().badge(badge));
                bar.on_click(|_, _, _| {})
            };
            div()
                .child(div().flex().child(bar("row", Axis::Horizontal)))
                .child(bar("side", Axis::Vertical))
        }
    }

    #[gpui::test]
    fn a_badge_on_an_icon_takes_no_room(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, window) = cx.add_window_view(|_, _| Badged);
        window.run_until_parked();
        for [plain, badged] in [["row-tab-0", "row-tab-1"], ["side-tab-0", "side-tab-1"]] {
            let mut at = |name| window.debug_bounds(name).expect("it is drawn");
            assert_eq!(at(plain).size.height, at(badged).size.height);
            assert!((at(plain).size.width - at(badged).size.width).abs() <= px(1.));
        }
        // The last one drawn, on the tab down the side.
        let badge = window.debug_bounds("badge").expect("it is drawn");
        let tab = window.debug_bounds("side-tab-1").expect("it is drawn");
        assert!(tab.contains(&badge.center()), "{badge:?} on {tab:?}");
    }

    /// An icon alone, and one with a count beside it.
    struct Counted;

    impl Render for Counted {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let count = div().debug_selector(|| "count".into()).child("99+");
            div().flex().child(
                TabBar::new("filters")
                    .accessibility_label("Filter")
                    .segmented()
                    .with_size(Size::XSmall)
                    .on_click(|_, _, _| {})
                    .child(Tab::new().icon(IconName::Inbox).tooltip("All"))
                    .child(
                        Tab::new()
                            .icon(IconName::Bell)
                            .tooltip("News")
                            .suffix(count),
                    ),
            )
        }
    }

    #[gpui::test]
    fn an_icon_makes_room_for_the_count_beside_it(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, window) = cx.add_window_view(|_, _| Counted);
        window.run_until_parked();
        let mut at = |name| window.debug_bounds(name).expect("it is drawn");
        let (alone, both, count) = (at("filters-tab-0"), at("filters-tab-1"), at("count"));
        assert_eq!(alone.size.width, px(26.));
        assert_eq!(
            both.right() - count.right(),
            px(5.),
            "{count:?} in {both:?}"
        );
        let before = both.size.width - count.size.width;
        assert_eq!(before, px(1. + 5. + 16. + 6. + 5.), "{count:?} in {both:?}");
    }

    /// The tabs share a room too narrow for their words, and with larger text they are taller: the bar never reaches
    /// past its parent and no tab is lost.
    #[gpui::test]
    fn a_bar_gives_way_to_a_narrow_room_and_grows_with_the_text(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let mut heights = Vec::new();
        for (room, text) in [(400., 16.), (200., 16.), (200., 24.)] {
            let (_, window) = cx.add_window_view(move |window, _| {
                window.set_rem_size(px(text));
                Narrow(room)
            });
            window.simulate_resize(size(px(500.), px(200.)));
            window.run_until_parked();
            let bar = window.debug_bounds("filters").expect("the bar is drawn");
            assert!(bar.right() <= px(room), "{bar:?} in {room} at {text}");
            for at in [
                "filters-tab-0",
                "filters-tab-1",
                "filters-tab-2",
                "filters-tab-3",
            ] {
                let tab = window.debug_bounds(at).expect("each tab is drawn");
                assert!(tab.size.width >= px(16.), "{at}: {tab:?}");
                assert!(tab.right() <= bar.right(), "{at}: {tab:?} past {bar:?}");
            }
            heights.push(bar.size.height);
        }
        assert_eq!(heights, [px(24.), px(24.), px(36.)]);
    }

    /// A tab bar the keyboard and the pointer work, and one with icons, small.
    struct Pages {
        page: usize,
        view: usize,
        /// How many times the bar has reported a choice.
        heard: usize,
    }

    impl Render for Pages {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(10.))
                .child(
                    TabBar::new("pages")
                        .accessibility_label("Pages")
                        .selected_index(self.page)
                        .children(["One", "Two", "Three"].map(|label| Tab::new().label(label)))
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.page = *at;
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("views")
                        .accessibility_label("View")
                        .small()
                        .children(
                            [
                                (IconName::Grid, "Grid"),
                                (IconName::Large, "Large"),
                                (IconName::List, "List"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(at, (icon, name))| {
                                Tab::new()
                                    .icon(icon)
                                    .tooltip(name)
                                    .selected(at == self.view)
                            }),
                        )
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.view = *at;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("specimen")
                        .accessibility_label("Specimen")
                        .child(Tab::new().label("One"))
                        .child(Tab::new().label("Two").selected(true)),
                )
        }
    }

    const BOXES: [&str; 8] = [
        "pages",
        "pages-tab-0",
        "pages-tab-1",
        "pages-tab-2",
        "views",
        "views-tab-0",
        "specimen",
        "specimen-tab-1",
    ];

    fn open(cx: &mut TestAppContext, page: usize) -> (gpui::Entity<Pages>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, move |_, _| Pages {
            page,
            view: 0,
            heard: 0,
        })
    }

    #[gpui::test]
    fn the_keyboard_moves_the_focus_along_the_tabs_and_space_chooses(cx: &mut TestAppContext) {
        let (pages, mut window) = open(cx, 1);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        let page = |window: &mut VisualTestContext, at: u64| {
            window.update(|window, _| window.find(ElementId::NamedInteger("pages-tab".into(), at)))
        };
        let ring = |window: &mut VisualTestContext| window.debug_bounds("focus-ring").is_some();
        let second = page(&mut window, 1);
        assert_eq!(second.role(), Some(Role::Tab));
        assert_eq!(second.label(), Some("Two"));
        assert_eq!(second.selected(), Some(true));
        assert_eq!(page(&mut window, 0).selected(), Some(false));
        assert!(!ring(&mut window));
        // Tab enters the bar on the chosen tab, and the ring shows where the focus is.
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(page(&mut window, 1).focused(), Some(true));
        assert!(ring(&mut window), "the focused tab draws the ring");
        // The arrows take only the focus, wrapping; the choice stays.
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(page(&mut window, 2).focused(), Some(true));
        assert!(ring(&mut window), "the ring follows the focus");
        window.simulate_keystrokes("right");
        assert_eq!(page(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(page(&mut window, 2).focused(), Some(true));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (1, 0));
        // Space chooses the tab the focus is on; chosen again, it is reported again.
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (2, 1));
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(pages.read_with(&window, |p, _| (p.page, p.heard)), (2, 2));
        window.simulate_keystrokes("home");
        assert_eq!(page(&mut window, 0).focused(), Some(true));
        assert_eq!(pages.read_with(&window, |p, _| p.page), 2);
        // The pointer chooses at once.
        let at = window.debug_bounds("pages-tab-1").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(pages.read_with(&window, |p, _| p.page), 1);
        assert_eq!(page(&mut window, 1).selected(), Some(true));
        // An icon tab is named by its tooltip, and chosen by `Tab::selected` when the bar has no index.
        let grid =
            window.update(|window, _| window.find(ElementId::NamedInteger("views-tab".into(), 0)));
        assert_eq!(grid.label(), Some("Grid"));
        assert_eq!(grid.selected(), Some(true));
    }

    #[gpui::test]
    fn a_tab_bar_without_a_callback_is_a_disabled_specimen(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 0);
        window.run_until_parked();
        let two = window
            .update(|window, _| window.find(ElementId::NamedInteger("specimen-tab".into(), 1)));
        assert_eq!(two.role(), Some(Role::Tab));
        assert_eq!(two.selected(), Some(true));
        assert_eq!(two.disabled(), Some(true));
    }

    #[test]
    fn the_tabs_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(260.), px(150.)),
                |_, cx| {
                    cx.new(|_| Pages {
                        page: 1,
                        view: 2,
                        heard: 0,
                    })
                },
                |window, cx| {
                    // Under the pointer: "One", a tab not chosen.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(30.), px(28.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }

    /// A bar down the side of a window that the keyboard and the pointer work, its last tab marked with a dot, and a
    /// specimen beside it whose tabs are named by their accessibility labels alone.
    struct Side {
        page: usize,
        /// How many times the bar has reported a choice.
        heard: usize,
    }

    impl Render for Side {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .h(px(200.))
                .child(
                    TabBar::new("side")
                        .accessibility_label("Sections")
                        .axis(Axis::Vertical)
                        .child(Tab::new().icon(IconName::Layout).tooltip("Layout"))
                        .child(Tab::new().icon(IconName::Settings).tooltip("Settings"))
                        .child(
                            Tab::new()
                                .icon(IconName::Log)
                                .tooltip("Log")
                                .accessibility_label("Log, new lines")
                                .dot(true),
                        )
                        .selected_index(self.page)
                        .on_click(cx.listener(|this, at: &usize, _, cx| {
                            this.page = *at;
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    TabBar::new("still")
                        .accessibility_label("Specimen")
                        .axis(Axis::Vertical)
                        .child(Tab::new().icon(IconName::Grid).accessibility_label("Grid"))
                        .child(
                            Tab::new()
                                .icon(IconName::List)
                                .accessibility_label("List")
                                .selected(true),
                        ),
                )
        }
    }

    const SIDE_BOXES: [&str; 9] = [
        "side",
        "side-tab-0",
        "side-tab-0-mark",
        "side-tab-1",
        "side-tab-2",
        "side-tab-2-dot",
        "still",
        "still-tab-1",
        "still-tab-1-mark",
    ];

    fn open_side(cx: &mut TestAppContext) -> (gpui::Entity<Side>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, |_, _| Side { page: 0, heard: 0 })
    }

    #[gpui::test]
    fn up_and_down_move_the_focus_down_the_side_and_space_chooses(cx: &mut TestAppContext) {
        let (side, mut window) = open_side(cx);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_side",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &SIDE_BOXES)
            )
        );
        let tab = |window: &mut VisualTestContext, at: u64| {
            window.update(|window, _| window.find(ElementId::NamedInteger("side-tab".into(), at)))
        };
        let drawn = |window: &mut VisualTestContext, selector: &'static str| {
            window.debug_bounds(selector).is_some()
        };
        // Each tab is named by its tooltip, or by its accessibility label where it has one.
        assert_eq!(tab(&mut window, 0).label(), Some("Layout"));
        assert_eq!(tab(&mut window, 2).label(), Some("Log, new lines"));
        assert_eq!(tab(&mut window, 0).selected(), Some(true));
        // Tab enters the bar on the chosen tab; the ring shows, and its name at its right.
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        assert!(
            drawn(&mut window, "focus-ring"),
            "the focused tab draws the ring"
        );
        let at = window.debug_bounds("side-tab-0").expect("drawn");
        let tip = window
            .debug_bounds("tip")
            .expect("the focused tab shows its name");
        assert!(
            tip.left() >= at.right() && tip.top() < at.bottom() && tip.bottom() > at.top(),
            "the name stands at the tab's right: {tip:?} beside {at:?}"
        );
        // Left and Right are not the column's: they leave the focus where it is.
        window.simulate_keystrokes("right");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        // Down and Up take only the focus, wrapping; the choice stays.
        window.simulate_keystrokes("down");
        assert_eq!(tab(&mut window, 1).focused(), Some(true));
        window.simulate_keystrokes("down down");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("up");
        assert_eq!(tab(&mut window, 2).focused(), Some(true));
        window.simulate_keystrokes("home");
        assert_eq!(tab(&mut window, 0).focused(), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(tab(&mut window, 2).focused(), Some(true));
        assert_eq!(side.read_with(&window, |s, _| (s.page, s.heard)), (0, 0));
        assert!(
            drawn(&mut window, "side-tab-2-dot"),
            "news waits on the last page"
        );
        // Space chooses the tab the focus is on: its page shows, so its dot goes, and the bar moves to it.
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(side.read_with(&window, |s, _| (s.page, s.heard)), (2, 1));
        assert_eq!(tab(&mut window, 2).selected(), Some(true));
        assert!(
            !drawn(&mut window, "side-tab-2-dot"),
            "the chosen tab has no dot"
        );
        assert!(drawn(&mut window, "side-tab-2-mark"));
        assert!(!drawn(&mut window, "side-tab-0-mark"));
        // The pointer chooses at once.
        let at = window.debug_bounds("side-tab-1").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(side.read_with(&window, |s, _| s.page), 1);
        assert_eq!(tab(&mut window, 1).selected(), Some(true));
        // A bar without a callback is a disabled specimen, its tabs named by their labels.
        let list =
            window.update(|window, _| window.find(ElementId::NamedInteger("still-tab".into(), 1)));
        assert_eq!(list.label(), Some("List"));
        assert_eq!(list.selected(), Some(true));
        assert_eq!(list.disabled(), Some(true));
    }

    /// Two frames in each look: the pointer on a tab, then the keyboard's focus, which GPUI draws without the pointer's
    /// hover.
    #[test]
    fn the_tabs_down_the_side_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let room = size(px(200.), px(200.));
            // Under the pointer: "Settings", a tab not chosen, whose icon turns to the ink.
            let pointer = scene.draw_after(
                room,
                |_, cx| cx.new(|_| Side { page: 0, heard: 0 }),
                |window, cx| {
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(32.), px(92.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            // The keyboard's focus on the chosen tab: its ring, and its name at its right.
            let keyboard = scene.draw_after(
                room,
                |_, cx| cx.new(|_| Side { page: 0, heard: 0 }),
                |window, cx| {
                    window
                        .dispatch_keystroke(Keystroke::parse("tab").expect("a key GPUI knows"), cx);
                },
            );
            insta::assert_snapshot!(
                format!("scene_side_{name}"),
                format!("the pointer on Settings\n{pointer}\nthe keyboard on Layout\n{keyboard}")
            );
        }
    }

    /// A bar given no name: assistive technology cannot say what its tabs show, so a debug build stops at it.
    struct Unnamed;

    impl Render for Unnamed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(TabBar::new("unnamed").child(Tab::new().label("One")))
        }
    }

    #[gpui::test]
    #[should_panic(expected = "a tab bar is read by its accessibility_label")]
    fn a_tab_bar_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| Unnamed);
        window.run_until_parked();
    }

    /// A tab down the side with words and no icon: the column has room for an icon alone, so a debug build stops at it.
    struct Worded;

    impl Render for Worded {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                TabBar::new("worded")
                    .accessibility_label("Sections")
                    .axis(Axis::Vertical)
                    .child(Tab::new().label("One")),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a tab down the side of a window shows an icon")]
    fn a_tab_down_the_side_without_an_icon_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| Worded);
        window.run_until_parked();
    }

    /// A dot on a tab along a row, which has no room for it: a debug build stops at it.
    struct DotAlong;

    impl Render for DotAlong {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                TabBar::new("along")
                    .accessibility_label("Pages")
                    .child(Tab::new().label("One").dot(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a tab is marked with a dot only down the side of a window")]
    fn a_dot_on_a_tab_along_a_row_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = test::open(cx, |_, _| DotAlong);
        window.run_until_parked();
    }
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::{Tab, TabBar};
    use crate::assets::Assets;
    use crate::test::SceneTest;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Sizable as _, component::Size};

    /// The part at each size, from the smallest.
    struct Sizes;

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(240.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            TabBar::new(("size", at))
                                .accessibility_label("Views")
                                .child(Tab::new().label("All").with_size(size))
                                .child(Tab::new().label("Kept"))
                                .selected_index(0)
                        }),
                )
        }
    }

    #[test]
    fn each_size_in_the_light_look() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "sizes",
            scene.draw(size(px(256.), px(200.)), |_, cx| cx.new(|_| Sizes))
        );
    }

    /// GPUI Kit's shape: a segmented bar with a tab that cannot be chosen, a count after a tab's words, and a button
    /// after the tabs.
    mod kit_shape {
        use gpui::{
            Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
        };

        use super::super::{Tab, TabBar};
        use crate::button::Button;
        use crate::theme::ActiveTheme as _;

        struct Probe;

        impl Probe {
            fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                Self
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                    TabBar::new("pages")
                        .accessibility_label("Pages")
                        .segmented()
                        .menu(true)
                        .selected_index(0)
                        .on_click(|_, _, _| {})
                        .child(Tab::new().label("Account").suffix(div().child("3")))
                        .child(Tab::new().label("Profile").disabled(true))
                        .child(Tab::new().label("Billing").px(px(24.)))
                        .suffix(Button::new("add-page").label("Add"))
                        .context_menu(|ix, menu, _, _| {
                            menu.item(crate::menu::PopupMenuItem::new(format!("Close tab {ix}")))
                        }),
                )
            }
        }

        crate::test::states!(
            Probe::new,
            (420., 60.),
            [
                "pages",
                "pages-tab-0",
                "pages-tab-1",
                "pages-tab-2",
                "add-page"
            ]
        );

        /// As GPUI Kit's, a tab bar takes the words or the glyph of a tab in place of the tab.
        #[test]
        fn words_and_glyphs_are_tabs() {
            let bar = TabBar::new("bar")
                .children(vec!["Appearance", "About"])
                .child(String::from("License"))
                .child(crate::icon::IconName::Copy);
            let labels: Vec<_> = bar.tabs.iter().map(|tab| tab.label.clone()).collect();
            assert_eq!(
                labels,
                [
                    Some("Appearance".into()),
                    Some("About".into()),
                    Some("License".into()),
                    None
                ]
            );
            assert!(bar.tabs[3].icon.is_some());
        }

        #[gpui::test]
        fn the_right_button_opens_the_tabs_menu(cx: &mut gpui::TestAppContext) {
            cx.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
                crate::menu::init(cx);
            });
            let (_, mut window) = crate::test::open(cx, Probe::new);
            let tab = window.debug_bounds("pages-tab-2").expect("drawn").center();
            window.simulate_mouse_down(tab, gpui::MouseButton::Right, gpui::Modifiers::none());
            window.simulate_mouse_up(tab, gpui::MouseButton::Right, gpui::Modifiers::none());
            window.run_until_parked();
            let tree = crate::test::a11y_tree(&mut window);
            assert!(tree.contains("Close tab 2"), "{tree}");
        }
    }
}
