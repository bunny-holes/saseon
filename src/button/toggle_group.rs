//! A segmented choice fills the chosen cell up to the hairlines of its box.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, FocusHandle, FontWeight, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, Window, div, px, svg,
};
use gpui_base as base;
use gpui_base::StyledExt as _;

use crate::button::{Toggle, ToggleVariant, ToggleVariants, height};
use crate::callback::Callback;
use crate::draw::{Chamfer, Cut, Fade, Outline, Stroke, focus_visible, plate};
use crate::theme::sized;
use crate::theme::unit;

use crate::theme::{ActiveTheme as _, SANS, Theme, turned};
use crate::tooltip::{Placement, with_tooltip};
use crate::{Disableable, Sizable, component::Size};

/// Toggles that belong together, as GPUI Kit's `ToggleGroup`: by itself any number of them on at once, each cell
/// standing apart in its own hair box. [`Self::single`] makes it a choice of one, and [`Self::segmented`] draws it as one
/// box with a hair line around it and between its cells. Only the outer ends follow the case’s cuts. Each cell is
/// a [`Toggle`], [`Toggle::checked`] when it is the choice: its label, or its icon alone in a square cell, named by its
/// tooltip. It is a radio group, the behaviour layer's `RadioGroup` of `Radio`s, one stop in the tab order: the arrow
/// keys choose the next or the previous cell, wrapping, and take the focus to it, and Home and End choose the first and
/// the last, as the WAI-ARIA radio group pattern has it. A cell chosen again is reported again. Tabs that show pages
/// are [`crate::tab::TabBar`], as in GPUI Kit. The host owns the choice and gives it again on the next
/// render. Without [`Self::on_click`] it is a disabled specimen. With
/// [`Self::wrap`] the cells stand apart, each in its own hair box, and run onto more lines when the row is narrow.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    name: SharedString,
    items: Vec<Toggle>,
    size: Size,
    /// Each cell in its own hair box, running onto more lines; else one box.
    apart: bool,
    multiple: bool,
    variant: ToggleVariant,
    style: StyleRefinement,
    disabled: bool,
    select: Option<Callback<Vec<bool>>>,
}

impl ToggleGroup {
    /// A group with a stable id. Name it with [`Self::accessibility_label`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: SharedString::default(),
            items: Vec::new(),
            size: Size::Medium,
            apart: true,
            multiple: true,
            variant: ToggleVariant::default(),
            style: StyleRefinement::default(),
            disabled: false,
            select: None,
        }
    }

    /// The name assistive technology says for the group: what its cells choose ("Look", "View").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Add a cell. The first that is [`Toggle::checked`] is the choice.
    #[must_use]
    pub fn child(mut self, toggle: impl Into<Toggle>) -> Self {
        self.items.push(toggle.into());
        self
    }

    /// Add cells.
    #[must_use]
    pub fn children(mut self, toggles: impl IntoIterator<Item = impl Into<Toggle>>) -> Self {
        self.items.extend(toggles.into_iter().map(Into::into));
        self
    }

    /// Draw the group as one box with a hair line round it and between its cells, as GPUI Kit's `segmented` does.
    #[must_use]
    pub fn segmented(mut self) -> Self {
        self.apart = false;
        self
    }

    /// Make the group a choice of one, as GPUI Kit's `single` does: a radio group, see [`ToggleGroup`].
    #[must_use]
    pub fn single(mut self) -> Self {
        self.multiple = false;
        self
    }

    /// Set the cells apart, each in its own hair box, 4px between them, so that a long choice runs onto more lines
    /// in a narrow row instead of overflowing it: the group as it is unless [`Self::segmented`], which this undoes.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.apart = true;
        self
    }

    /// Let any number of cells be on at once, as the group is unless made [`Self::single`]: each cell is the behaviour
    /// layer's `Toggle`, in its `ToggleGroup`, a toolbar to assistive technology, and every cell [`Toggle::checked`] is
    /// on. A press turns its cell on or off, and [`Self::on_click`] reports every cell's state after it. Each cell is a
    /// stop in the tab order.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Report the cells' state once one is chosen with the pointer or the keyboard, as GPUI Kit's group does: one
    /// `bool` a cell, `true` for the cell chosen and `false` for the rest. A cell chosen again is reported again, still
    /// chosen: the group always holds a choice.
    #[must_use]
    pub fn on_click(
        mut self,
        select: impl Fn(&Vec<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.select = Some(Box::new(select));
        self
    }
}

/// The variant of every cell, as GPUI Kit's group passes it on; see [`ToggleVariant`].
impl ToggleVariants for ToggleGroup {
    fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Style the group's box, as a div is styled.
impl Styled for ToggleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Draw the group at a size: 36px or 28px high, as a button of that size.
impl Sizable for ToggleGroup {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Dim the group and take it out of the tab order, even with a callback.
impl Disableable for ToggleGroup {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Where Home and End move a radio group's choice: the layer's group takes the arrows itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    /// Home: the first cell.
    First,
    /// End: the last cell.
    Last,
}

impl Move {
    /// The move of a plain key the bindings leave to the view: Home and End.
    fn of_key(key: &str) -> Option<Self> {
        match key {
            "home" => Some(Self::First),
            "end" => Some(Self::Last),
            _ => None,
        }
    }

    /// The cell this moves to among `count`, or `None` when there are none.
    fn among(self, count: usize) -> Option<usize> {
        let last = count.checked_sub(1)?;
        Some(match self {
            Self::First => 0,
            Self::Last => last,
        })
    }
}

impl RenderOnce for ToggleGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            !self.name.is_empty(),
            "a toggle group is read by its accessibility_label"
        );
        let theme = *cx.theme();
        let count = self.items.len();
        let handles = window.use_keyed_state(
            ElementId::Name(format!("{}-focus", self.id).into()),
            cx,
            |_, _| Vec::<FocusHandle>::new(),
        );
        let focus: Vec<FocusHandle> = handles.update(cx, |handles, cx| {
            while handles.len() < count {
                handles.push(cx.focus_handle());
            }
            handles[..count].to_vec()
        });
        let on: Vec<bool> = self.items.iter().map(|item| item.checked).collect();
        let multiple = self.multiple;
        let disabled = self.disabled;
        let select: Option<Select> = self.select.take().filter(|_| !disabled).map(|select| {
            Rc::new(move |at: &usize, window: &mut Window, cx: &mut App| {
                let cells: Vec<bool> = if multiple {
                    // The pressed cell turns over; the others stay as they are.
                    on.iter()
                        .enumerate()
                        .map(|(each, &was)| if each == *at { !was } else { was })
                        .collect()
                } else {
                    (0..count).map(|each| each == *at).collect()
                };
                select(&cells, window, cx);
            }) as Select
        });
        if multiple {
            return self.draw_multiple(&focus, select.as_ref(), window, cx);
        }
        let selected = self.items.iter().position(|item| item.checked);
        let look = Look::new(self.size, self.apart, count, cx);
        let group_id = self.id.clone();
        let cells = self
            .items
            .into_iter()
            .enumerate()
            .map(|(at, choice)| {
                let chosen = selected == Some(at);
                let face = Face::of(&choice);
                debug_assert!(
                    !face.spoken.is_empty(),
                    "each toggle of a group is read by its accessibility_label, its label or its tooltip"
                );
                let handle = focus[at].clone();
                let cell = Cell {
                    at,
                    chosen,
                    face,
                    handle: handle.clone(),
                    select: select.clone(),
                    // Home and End choose the first and the last cell, and take the focus to it.
                    go: Some({
                        let focus = focus.clone();
                        let select = select.clone();
                        Rc::new(move |to: Move, window: &mut Window, cx: &mut App| {
                            let (Some(select), Some(to)) = (select.as_ref(), to.among(count)) else {
                                return;
                            };
                            focus[to].focus(window, cx);
                            select(&to, window, cx);
                        })
                    }),
                };
                // The behaviour layer's radio, in the group's registry: it takes the pointer, Space, the arrows and the
                // one stop in the tab order, and tells assistive technology it is chosen.
                let radio = base::Radio::new(choice.id)
                    .checked(chosen)
                    .accessibility_label(cell.face.spoken.clone())
                    .set_position(at + 1, count)
                    .track_focus(&handle);
                cell.draw(radio, &look, &theme, window, cx)
            })
            .collect::<Vec<_>>();
        let group = base::RadioGroup::new(self.id.clone())
            .axis(Axis::Horizontal)
            .aria_label(self.name);
        look.group(group, &theme, group_id)
            .refine_style(&self.style)
            .children(cells)
            .into_any_element()
    }
}

impl ToggleGroup {
    /// The group of [`Self::multiple`]: the behaviour layer's toolbar of toggles, each on or off by itself.
    fn draw_multiple(
        self,
        focus: &[FocusHandle],
        select: Option<&Select>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let look = Look::new(self.size, self.apart, self.items.len(), cx);
        let group_id = self.id.clone();
        let cells = self
            .items
            .into_iter()
            .enumerate()
            .map(|(at, choice)| {
                let on = choice.checked;
                let face = Face::of(&choice);
                debug_assert!(
                    !face.spoken.is_empty(),
                    "each toggle of a group is read by its accessibility_label, its label or its tooltip"
                );
                let handle = focus[at].clone();
                let toggle = base::Toggle::new(choice.id)
                    .pressed(on)
                    .accessibility_label(face.spoken.clone())
                    .track_focus(&handle);
                Cell {
                    at,
                    chosen: on,
                    face,
                    handle,
                    select: select.cloned(),
                    go: None,
                }
                .draw(toggle, &look, &theme, window, cx)
            })
            .collect::<Vec<_>>();
        let group = base::ToggleGroup::new(self.id.clone())
            .axis(Axis::Horizontal)
            .aria_label(self.name);
        look.group(group, &theme, group_id)
            .refine_style(&self.style)
            .children(cells)
            .into_any_element()
    }
}

/// Joined cells share a case. Only the cells at its ends follow its cuts.
pub(crate) struct Look {
    size: Size,
    wrap: bool,
    count: usize,
    case: Cut,
    framed: bool,
    rtl: bool,
    /// The radius of the case, when the style is rounded. What is chosen lies in it, clear of its edge.
    radius: f32,
}

/// Between the edge of a rounded case and what is chosen in it.
const CLEAR: f32 = 2.;

impl Look {
    pub(crate) fn new(size: Size, wrap: bool, count: usize, cx: &App) -> Self {
        let case = if !wrap && count > 0 {
            super::group_cut(cx)
        } else {
            Cut::default()
        };
        Self {
            size,
            wrap,
            count,
            case,
            framed: true,
            rtl: false,
            radius: match Outline::current(cx, Chamfer::Key, true) {
                Outline::Rounded(radius) if !wrap => radius,
                _ => 0.,
            },
        }
    }

    /// Only default and segmented tabs share a frame. Match the physical ends of
    /// the bar to the logical order the keyboard and drop targets follow.
    #[cfg(feature = "parts")]
    pub(crate) fn for_tabs(mut self, framed: bool, rtl: bool) -> Self {
        self.framed = framed;
        self.rtl = rtl;
        if !framed {
            self.case = Cut::default();
        }
        self
    }

    /// A tab bar can put another element between a tab and the end of the case.
    #[cfg(any(feature = "parts", test))]
    pub(crate) fn with_extras(mut self, prefix: bool, suffix: bool) -> Self {
        let (left, right) = if self.rtl {
            (suffix, prefix)
        } else {
            (prefix, suffix)
        };
        if left {
            self.case.bottom_left = 0.;
        }
        if right {
            self.case.top_right = 0.;
        }
        self
    }

    /// Whether the case is rounded, so that no cell of it has a cut.
    #[cfg(feature = "parts")]
    pub(crate) fn is_rounded(&self) -> bool {
        self.radius > 0.
    }

    pub(crate) fn cell_cut(&self, at: usize) -> Cut {
        let first = at == 0;
        let last = at + 1 == self.count;
        let (left, right) = if self.rtl {
            (last, first)
        } else {
            (first, last)
        };
        super::end_cut(self.case, left, right).grown(-Stroke::Hair.px())
    }

    /// Draws the group's box on `group`.
    pub(crate) fn group<E: Styled + InteractiveElement + ParentElement + IntoElement>(
        &self,
        group: E,
        theme: &Theme,
        id: ElementId,
    ) -> E {
        let group = group.debug_selector(move || id.to_string()).flex();
        let group = if self.rtl {
            group.flex_row_reverse()
        } else {
            group
        };
        let group = if self.wrap {
            group.flex_wrap().gap(unit(4.))
        } else if !self.framed {
            group
                .flex_initial()
                .min_w_0()
                .max_w_full()
                .h(sized(self.size, height(self.size)))
        } else {
            let group = group
                .flex_initial()
                .min_w_0()
                .max_w_full()
                .h(sized(self.size, height(self.size)))
                .border_1();
            if self.radius > 0. {
                group
                    .rounded(px(self.radius))
                    .border_color(theme.hair())
                    .bg(theme.panel())
            } else if self.case == Cut::default() {
                group.border_color(theme.hair()).bg(theme.panel())
            } else {
                group
                    .relative()
                    .border_color(gpui::transparent_black())
                    .child(div().absolute().inset(px(-Stroke::Hair.px())).child(plate(
                        self.case,
                        Some(theme.panel()),
                        Some(theme.hair()),
                    )))
            }
        };
        group
            .font_family(SANS)
            .font_weight(if theme.is_quiet() {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_size(unit(if height(self.size) < 36. { 12. } else { 14. }))
            .line_height(unit(14.))
            .text_color(theme.ink())
    }
}

/// The side of a cell's icon.
const ICON: f32 = 16.;

/// The room on each side of a cell's words at `size`: a button's, and 2px less at the default.
fn padding(size: Size) -> f32 {
    match size {
        Size::XSmall => 8.,
        size if height(size) < 36. => 10.,
        _ => 14.,
    }
}

/// What a group's cell is drawn on: the behaviour layer's `Tab` for a tab, its `Radio` for a choice. Each takes the
/// action its own way.
pub(crate) trait Host:
    Styled + ParentElement + StatefulInteractiveElement + IntoElement + 'static
{
    /// Runs `select` on the pointer and Space, and for a radio on the arrow keys too. A cell `chosen` already is
    /// reported again when it is pressed.
    fn acting(self, select: Select, at: usize, chosen: bool) -> Self;
    /// Says to assistive technology that it does nothing.
    fn off(self) -> AnyElement;
}

impl Host for base::Tab {
    fn acting(self, select: Select, at: usize, _chosen: bool) -> Self {
        self.on_click(move |_, window, cx| select(&at, window, cx))
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

impl Host for base::Toggle {
    fn acting(self, select: Select, at: usize, _chosen: bool) -> Self {
        self.on_change(move |_, _, window, cx| select(&at, window, cx))
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

impl Host for base::Radio {
    fn acting(self, select: Select, at: usize, chosen: bool) -> Self {
        if chosen {
            // The layer's radio does nothing when the one already chosen is pressed; saseon's group reports it again.
            StatefulInteractiveElement::on_click(self, move |_, window, cx| select(&at, window, cx))
        } else {
            self.on_change(move |_, _, window, cx| select(&at, window, cx))
        }
    }

    fn off(self) -> AnyElement {
        self.disabled(true).into_any_element()
    }
}

/// Chooses the cell at an index: what the group reports, from the pointer or the keys.
pub(crate) type Select = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Moves the choice and the focus to the first or the last cell.
pub(crate) type Go = Rc<dyn Fn(Move, &mut Window, &mut App)>;

/// What a cell shows and is read by: its id, its label or its icon, its tooltip, and the name assistive technology says.
pub(crate) struct Face {
    pub(crate) id: ElementId,
    pub(crate) label: Option<SharedString>,
    pub(crate) icon: Option<SharedString>,
    pub(crate) tip: Option<SharedString>,
    pub(crate) spoken: SharedString,
    /// What stands before and after its words, and the style the app lays over it: a tab's.
    pub(crate) extra: Extra,
}

/// A tab's own: what stands before and after its words, and the style the app lays over it.
#[derive(Default)]
pub(crate) struct Extra {
    pub(crate) prefix: Option<AnyElement>,
    pub(crate) suffix: Option<AnyElement>,
    pub(crate) style: gpui::StyleRefinement,
    pub(crate) mark: Option<CellMark>,
    pub(crate) overlay: Option<AnyElement>,
    pub(crate) badge: Option<Badged>,
}

/// Lays a tab's badge on its icon.
pub(crate) type Badged = Box<dyn FnOnce(AnyElement) -> AnyElement>;

/// A tab's own selection mark and the ink and focus outline that go with it.
pub(crate) struct CellMark {
    pub(crate) layer: AnyElement,
    pub(crate) outline: Outline,
    pub(crate) inverted: bool,
}

impl Face {
    /// The face of a group's toggle.
    fn of(toggle: &Toggle) -> Self {
        Self {
            id: toggle.id.clone(),
            label: toggle.label.clone(),
            icon: toggle.icon.clone(),
            tip: toggle.tip.clone(),
            spoken: toggle.spoken(),
            extra: Extra::default(),
        }
    }
}

/// One cell of a group or a tab bar, before it is drawn.
pub(crate) struct Cell {
    pub(crate) at: usize,
    pub(crate) chosen: bool,
    pub(crate) face: Face,
    pub(crate) handle: FocusHandle,
    pub(crate) select: Option<Select>,
    /// Home and End for a radio group, which leaves them to saseon; `None` where the host takes them.
    pub(crate) go: Option<Go>,
}

impl Cell {
    /// Draws the cell on `cell`, which already has its id, role, name and state.
    pub(crate) fn draw<H: Host>(
        self,
        cell: H,
        look: &Look,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self {
            at,
            chosen,
            face,
            handle,
            select,
            go,
        } = self;
        let height = height(look.size);
        let id = face.id.clone();
        let inverted = chosen && face.extra.mark.as_ref().is_none_or(|mark| mark.inverted);
        let fore = if inverted {
            theme.onplate()
        } else {
            theme.ink()
        };
        // In a room too narrow for them all the words give way, ending in an ellipsis: never the count beside them, an
        // icon or the room round them. A group that wraps has another line for them.
        let gives = !look.wrap && face.icon.is_none();
        let cell = cell.debug_selector(|| id.to_string()).relative();
        let cell = if gives {
            cell.flex_initial().min_w_0()
        } else {
            cell.flex_none()
        };
        let cell = cell.flex().items_center().justify_center().gap(unit(6.));
        let cell = if look.wrap {
            let cell = cell.h(sized(look.size, height)).border_1();
            if chosen {
                cell.border_color(gpui::transparent_black())
            } else {
                cell.border_color(theme.hair()).bg(theme.panel())
            }
        } else {
            cell.h_full()
        };
        let square = height + 2.;
        let cell = if face.icon.is_none() {
            cell.px(unit(padding(look.size)))
        } else if face.extra.prefix.is_none() && face.extra.suffix.is_none() {
            cell.w(sized(look.size, square))
        } else {
            // As much room as the square has beside the icon, round the icon and what stands beside it.
            cell.px(sized(look.size, (square - ICON) / 2.))
        };
        let cell = if at > 0 && !look.wrap && look.framed && look.radius <= 0. {
            let cell = if look.rtl {
                cell.border_r_1()
            } else {
                cell.border_l_1()
            };
            cell.border_color(theme.hair())
        } else {
            cell
        };
        let shape = if let Some(mark) = &face.extra.mark {
            mark.outline
        } else if look.wrap {
            Outline::current(cx, Chamfer::Key, chosen)
        } else if look.radius > 0. {
            Outline::Rounded(look.radius - CLEAR)
        } else {
            Outline::Cut(look.cell_cut(at))
        };
        let cell = if let Some(mark) = face.extra.mark {
            cell.child(mark.layer)
        } else if chosen {
            // The plate lies over the line of a cell that has one of its own.
            let over = match look.wrap {
                true => -Stroke::Hair.px(),
                false if look.radius > 0. => CLEAR - 1.,
                false => 0.,
            };
            cell.child(
                div()
                    .absolute()
                    .inset(unit(over))
                    .child(shape.plate(Some(theme.plate()), None)),
            )
        } else {
            cell
        };
        let cut_hover = !chosen && look.cell_cut(at) != Cut::default();
        let enabled = select.is_some() || face.extra.overlay.is_some();
        let cell = if cut_hover && enabled {
            let group: SharedString = format!("cell-{id}").into();
            cell.group(group.clone()).child(
                div()
                    .absolute()
                    .inset_0()
                    .invisible()
                    .group_hover(group, StyleRefinement::visible)
                    .child(shape.plate(Some(theme.panel2()), None)),
            )
        } else {
            cell
        };
        let cell = cell.text_color(fore);
        let Extra {
            prefix,
            suffix,
            style,
            overlay,
            badge,
            ..
        } = face.extra;
        let cell = cell
            .refine_style(&style)
            .children(prefix.map(|prefix| turned(inverted, prefix)));
        let cell = match face.icon {
            Some(icon) => {
                let icon = svg().path(icon).size(unit(ICON)).text_color(fore);
                match badge {
                    Some(badge) => cell.child(turned(inverted, badge(icon.into_any_element()))),
                    None => cell.child(icon),
                }
            }
            None => cell.child(
                div()
                    .min_w_0()
                    // Not clipped: a line as low as its letters would lose what hangs under them.
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(face.label.clone().unwrap_or_else(|| face.spoken.clone())),
            ),
        };
        let cell = cell
            .children(suffix.map(|suffix| turned(inverted, suffix)))
            .children(overlay);
        if !enabled {
            let cell = cell.opacity(Fade::Disabled.share());
            // One that does nothing still tells what it is, or nobody would know an icon.
            return match face.tip {
                Some(tip) => {
                    with_tooltip(cell, id, tip, Placement::Bottom, false, window, cx).off()
                }
                None => cell.off(),
            };
        }
        let keyboard = focus_visible(&handle, window);
        let cell = cell.cursor_pointer();
        let cell = if chosen || cut_hover {
            cell
        } else {
            cell.hover(move |style| style.bg(theme.panel2()))
        };
        let cell = if keyboard {
            cell.child(shape.focus(theme.ring()))
        } else {
            cell
        };
        let cell = match select {
            Some(select) => cell.acting(select, at, chosen),
            None => cell,
        };
        let cell = match go {
            Some(go) => cell.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if let Some(to) = Move::of_key(&event.keystroke.key) {
                    cx.stop_propagation();
                    go(to, window, cx);
                }
            }),
            None => cell,
        };
        match face.tip {
            Some(tip) => with_tooltip(cell, id, tip, Placement::Bottom, keyboard, window, cx)
                .into_any_element(),
            None => cell.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, MouseMoveEvent, PlatformInput, Render, Role,
        TestAppContext, div, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    #[gpui::test]
    fn joined_cells_follow_only_their_outer_corners(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let row = Look::new(Size::Medium, false, 3, cx);
            let depth = Chamfer::Key.px();
            let inset = -Stroke::Hair.px();
            assert_eq!(row.case, Cut::top_right_and_bottom_left(depth));
            assert_eq!(row.cell_cut(0), Cut::bottom_left(depth).grown(inset));
            assert_eq!(row.cell_cut(1), Cut::default());
            assert_eq!(row.cell_cut(2), Cut::top_right(depth).grown(inset));
            let single = Look::new(Size::Medium, false, 1, cx);
            assert_eq!(single.cell_cut(0), row.case.grown(inset));
            let with_suffix = row.with_extras(false, true);
            assert_eq!(with_suffix.cell_cut(2), Cut::default());
        });
    }

    struct Probe {
        look: usize,
        view: usize,
        speed: usize,
        /// How many times the look group has reported a choice.
        heard: usize,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.))
                .p(px(10.))
                .child(
                    ToggleGroup::new("look")
                        .segmented()
                        .single()
                        .accessibility_label("Look")
                        .children(["System", "Light", "Dark"].into_iter().enumerate().map(
                            |(at, label)| {
                                Toggle::new(("look", at))
                                    .label(label)
                                    .checked(at == self.look)
                            },
                        ))
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.look = chosen(cells);
                            this.heard += 1;
                            cx.notify();
                        })),
                )
                .child(
                    ToggleGroup::new("view")
                        .segmented()
                        .single()
                        .accessibility_label("View")
                        .with_size(Size::Small)
                        .children(
                            [
                                (IconName::Grid, "Grid"),
                                (IconName::Large, "Large"),
                                (IconName::List, "List"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(at, (icon, name))| {
                                Toggle::new(("view", at))
                                    .icon(icon)
                                    .tooltip(name)
                                    .checked(at == self.view)
                            }),
                        )
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.view = chosen(cells);
                            cx.notify();
                        })),
                )
                .child(
                    div().w(px(150.)).child(
                        ToggleGroup::new("speed")
                            .single()
                            .accessibility_label("Speed")
                            .with_size(Size::Small)
                            .wrap()
                            .children(
                                ["0.5×", "1×", "1.5×", "2×", "3×"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(at, label)| {
                                        Toggle::new(("speed", at))
                                            .label(label)
                                            .checked(at == self.speed)
                                    }),
                            )
                            .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                                this.speed = chosen(cells);
                                cx.notify();
                            })),
                    ),
                )
        }
    }

    /// The place of the cell a group reports chosen.
    fn chosen(cells: &[bool]) -> usize {
        assert_eq!(
            cells.iter().filter(|on| **on).count(),
            1,
            "one cell is chosen"
        );
        cells.iter().position(|on| *on).expect("one cell is chosen")
    }

    const BOXES: [&str; 11] = [
        "look", "look-0", "look-1", "look-2", "view", "view-0", "speed", "speed-0", "speed-3",
        "speed-4", "tip",
    ];

    #[gpui::test]
    fn the_pointer_and_the_arrow_keys_choose_a_cell(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        let (probe, mut window) = test::open(cx, |_, _| Probe {
            look: 0,
            view: 0,
            speed: 1,
            heard: 0,
        });
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_idle",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // What the behaviour layer records of a cell: its role, name, position and whether it is chosen (#59).
        let first = window.update(|window, _| window.find(("look", 0usize)));
        assert_eq!(first.role(), Some(Role::RadioButton));
        assert_eq!(first.label(), Some("System"));
        assert_eq!(first.checked(), Some(true));
        assert_eq!(first.selected(), Some(true));
        assert_eq!(first.focused(), Some(false));
        let at = window.debug_bounds("look-2").expect("drawn").center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        let third = window.update(|window, _| window.find(("look", 2usize)));
        assert_eq!(third.checked(), Some(true));
        assert_eq!(third.focused(), Some(true));
        assert_eq!(
            window.update(|window, _| window.find(("look", 0usize)).checked()),
            Some(false)
        );
        // The keyboard: the chosen cell is the group's one stop; the arrows move the choice and the focus, and wrap.
        window.simulate_keystrokes("right");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 0);
        window.simulate_keystrokes("left");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        window.simulate_keystrokes("home");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 0);
        window.simulate_keystrokes("end");
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        // Space on the chosen cell reports it again.
        let heard = probe.read_with(&window, |p, _| p.heard);
        window.update(|window, cx| window.press("space", cx));
        assert_eq!(probe.read_with(&window, |p, _| p.heard), heard + 1);
        assert_eq!(probe.read_with(&window, |p, _| p.look), 2);
        // Tab leaves the group for the next one, landing on its chosen cell.
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("down");
        assert_eq!(probe.read_with(&window, |p, _| p.view), 1);
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_keyboard",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &BOXES)
            )
        );
        // A wrapped group is one stop too, and its arrows run past the line's end onto the next line.
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("right right right");
        assert_eq!(probe.read_with(&window, |p, _| p.speed), 4);
        window.simulate_keystrokes("right");
        assert_eq!(probe.read_with(&window, |p, _| p.speed), 0);
    }

    #[test]
    fn home_and_end_reach_the_ends() {
        assert_eq!(Move::Last.among(3), Some(2));
        assert_eq!(Move::First.among(3), Some(0));
        assert_eq!(Move::of_key("a"), None);
        assert_eq!(Move::Last.among(0), None);
    }

    #[test]
    fn the_cells_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(260.), px(220.)),
                |_, cx| {
                    cx.new(|_| Probe {
                        look: 1,
                        view: 2,
                        speed: 3,
                        heard: 0,
                    })
                },
                |window, cx| {
                    // Under the pointer: "System", a cell not chosen.
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(40.), px(28.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }

    /// A group given no name: assistive technology cannot say what it chooses, so a debug build stops at it.
    struct UnnamedGroup;

    impl Render for UnnamedGroup {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ToggleGroup::new("unnamed")
                    .segmented()
                    .single()
                    .child(Toggle::new("one").label("One").checked(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "a toggle group is read by its accessibility_label")]
    fn a_toggle_group_without_its_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedGroup);
        window.run_until_parked();
    }

    /// A group whose toggle has neither name, label nor tooltip: a debug build stops at it.
    struct UnnamedCell;

    impl Render for UnnamedCell {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(
                ToggleGroup::new("group")
                    .segmented()
                    .single()
                    .accessibility_label("Look")
                    .child(Toggle::new("bare").icon(IconName::Pulse).checked(true)),
            )
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(
        expected = "each toggle of a group is read by its accessibility_label, its label or its tooltip"
    )]
    fn a_toggle_without_a_name_in_a_group_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedCell);
        window.run_until_parked();
    }

    /// A toggle on its own with neither name, label nor tooltip: a debug build stops at it.
    struct UnnamedToggle;

    impl Render for UnnamedToggle {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(Toggle::new("bare").icon(IconName::Pulse))
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(
        expected = "a toggle is read by its accessibility_label, its label or its tooltip"
    )]
    fn a_toggle_without_a_name_stops_a_debug_build(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| UnnamedToggle);
        window.run_until_parked();
    }

    /// A group as GPUI Kit makes it by default: any number on at once, each cell apart, here outlined and sized.
    mod kit_default {
        use gpui::{
            Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
        };

        use super::super::{Toggle, ToggleGroup};
        use crate::Sizable as _;
        use crate::button::ToggleVariants as _;

        struct Filters;

        impl Render for Filters {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().p(px(10.)).child(
                    ToggleGroup::new("filters")
                        .accessibility_label("Filters")
                        .outline()
                        .small()
                        .child(Toggle::new("open").label("Open").checked(true))
                        .child(Toggle::new("closed").label("Closed"))
                        .child(Toggle::new("draft").label("Draft").checked(true))
                        .on_click(|_, _, _| {}),
                )
            }
        }

        crate::test::states!(
            |_, _| Filters,
            (300., 60.),
            ["filters", "open", "closed", "draft"]
        );
    }

    /// A group of [`ToggleGroup::multiple`]: each cell on or off by itself.
    mod multiple {
        use gpui::{
            Context, IntoElement, Modifiers, ParentElement as _, Render, Styled as _,
            TestAppContext, Window, div, px,
        };

        use super::super::{Toggle, ToggleGroup};
        use crate::theme::{Scheme, Theme, ThemeMode};

        struct Marks {
            on: Vec<bool>,
        }

        impl Render for Marks {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div().p(px(10.)).child(
                    ToggleGroup::new("marks")
                        .segmented()
                        .accessibility_label("Marks")
                        .multiple(true)
                        .children(["Bold", "Italic", "Underline"].into_iter().enumerate().map(
                            |(at, label)| Toggle::new(label).label(label).checked(self.on[at]),
                        ))
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.on.clone_from(cells);
                            cx.notify();
                        })),
                )
            }
        }

        crate::test::states!(
            |_, _| Marks {
                on: vec![true, false, true]
            },
            (300., 60.),
            ["marks", "Bold", "Italic", "Underline"]
        );

        /// A press turns its cell over and leaves the others as they were.
        #[gpui::test]
        fn a_press_turns_only_its_cell(cx: &mut TestAppContext) {
            cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            let (marks, mut window) = crate::test::open(cx, |_, _| Marks {
                on: vec![true, false, true],
            });
            window.run_until_parked();
            let italic = window.debug_bounds("Italic").expect("drawn").center();
            window.simulate_click(italic, Modifiers::none());
            window.run_until_parked();
            assert_eq!(
                marks.read_with(&window, |marks, _| marks.on.clone()),
                vec![true, true, true]
            );
            let bold = window.debug_bounds("Bold").expect("drawn").center();
            window.simulate_click(bold, Modifiers::none());
            window.run_until_parked();
            assert_eq!(
                marks.read_with(&window, |marks, _| marks.on.clone()),
                vec![false, true, true]
            );
        }
    }
}
