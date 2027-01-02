//! Commands with the primary, outlined and ghost treatments of the web buttons, and the danger treatment of a command
//! that destroys: [`Button`], drawn as [`ButtonVariants`] says, pressed or, for what is hard to take back, held
//! ([`Button::on_hold`]). A [`Toggle`] stays on or off, and a [`ToggleGroup`] is a row of choices of which one is on, as
//! GPUI Kit's `button` module has them.

mod button_group;
mod dropdown_button;
mod hold;
mod toggle;
pub(crate) mod toggle_group;

pub use button_group::ButtonGroup;
pub use dropdown_button::DropdownButton;
pub use toggle::{Toggle, ToggleVariant, ToggleVariants};
pub use toggle_group::ToggleGroup;

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, WindowControlArea,
    prelude::FluentBuilder as _, px, svg,
};

use saseon_core::guard::Guard;

use crate::callback::Callback;
use crate::draw::{Chamfer, Cut, Face, Faces, Fade, Outline, Stroke, focus_circle, focus_visible};
use crate::icon::{Icon, IconName};
use crate::live_region::LiveRegion;
use crate::progress_circle::ProgressCircle;
use crate::spinner::Spinner;
use crate::styled::{RoleOverride, ThemeStyled};
use crate::styles::{ButtonStyle, StyleSheet};
use crate::theme::sized;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Danger, Fill, Role, SANS, Shade, Theme};
use crate::tooltip::{Placement, Tooltip};
use crate::{Disableable, Selectable, Sizable, component::Size};
use gpui_base as base;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Label {
    Visible,
    IconOnly,
    PanelKey,
    Dial,
}

/// GPUI Kit's extras: half the room, a caret, and whether its work is under way with the glyph that turns meanwhile.
#[derive(Default)]
struct Trim {
    compact: bool,
    caret: bool,
    loading: bool,
    loading_icon: Option<SharedString>,
    hover: Option<Callback<bool>>,
}

struct Interaction {
    focus: FocusHandle,
    guard: Guard,
    /// The pointer holds it down: known only of a button with cut corners, which paints that itself.
    held: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Line,
    Primary,
    Plate,
    Ghost,
    /// Words in the signal tone, underlined under the pointer, with no line and no room round them.
    Link,
    /// Words in the ink with no line and no room round them.
    Text,
    /// The colours the app gave.
    Custom(ButtonCustomVariant),
}

/// The height of a control drawn at `size`, and the side of one that shows only its icon: 36px at the default, the
/// draft's `.cmd`; 28px small, a command among other small things, such as on a card or in a player; 24px extra small,
/// an icon button inside a small field or a dense row. saseon has no larger control: `Large` is drawn as the default.
pub fn height(size: Size) -> f32 {
    match size {
        Size::Medium | Size::Large => 36.,
        // A size given in pixels is the height, and the side of an icon button, as GPUI Kit's.
        Size::Size(given) => f32::from(given),
        Size::Small => 28.,
        Size::XSmall => 24.,
    }
}

/// A panel key and a dial occupy the same space at each size.
const fn panel_measures(size: Size) -> (f32, f32) {
    match size {
        Size::XSmall | Size::Small => (36., 16.),
        Size::Medium | Size::Size(_) => (48., 20.),
        Size::Large => (56., 24.),
    }
}

/// The room on each side of a button's label at `size`.
fn padding(size: Size) -> f32 {
    match size {
        Size::Medium | Size::Large => 16.,
        // A fifth of a size given in pixels, as GPUI Kit's.
        Size::Size(given) => f32::from(given) * 0.2,
        Size::Small => 10.,
        Size::XSmall => 8.,
    }
}

/// The room on each side of a compact button's label at `size`, half the usual.
fn compact_padding(size: Size) -> f32 {
    padding(size) / 2.
}

/// The size of a button's label at `size`: 14px at the default, 12px smaller. Its icon is 16px at every size.
const fn text(size: Size) -> f32 {
    match size {
        // GPUI Kit sets no text size for a size given in pixels: its words stay the default's.
        Size::Medium | Size::Size(_) | Size::Large => 14.,
        Size::Small | Size::XSmall => 12.,
    }
}

/// How a button is drawn, as GPUI Kit's `ButtonVariant` names it. A button is one of them, the last it was given, and
/// [`Button::outline`] draws it with its line in place of its fill.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ButtonVariant {
    /// The line round it, as the line language draws a command: outlined with or without [`Button::outline`].
    #[default]
    Default,
    /// Filled with the accent.
    Primary,
    /// Filled with the plate: the one command of a view that goes ahead. saseon's own.
    Plate,
    /// The line only under the pointer or the keyboard focus.
    Ghost,
    /// A command that destroys: one that removes, deletes or ends something. Filled red, or outlined red with
    /// [`Button::outline`].
    Danger,
    /// A command that destroys, drawn as a ghost: red words and no line until the pointer or the keyboard is on it.
    /// saseon's own: GPUI Kit's ghost takes no colour, and its danger is filled or outlined.
    DangerGhost,
    /// GPUI Kit's second command: in the line language, outlined as the default is.
    Secondary,
    /// A command that tells: drawn as a danger one is, in the secondary role.
    Info,
    /// A command that succeeds or confirms: drawn as a danger one is, in the success role.
    Success,
    /// A command that warns: drawn as a danger one is, in the warning role.
    Warning,
    /// Words in the signal tone with no line and no room round them, underlined under the pointer.
    Link,
    /// Words in the ink with no line and no room round them.
    Text,
    /// The colours the app gives in a [`ButtonCustomVariant`].
    Custom(ButtonCustomVariant),
}

/// GPUI Kit's own colours for a button, the one place an app paints a button itself: at rest it is filled with
/// [`Self::color`] at a fifth and lined with it, its words in [`Self::foreground`]; under the pointer and held down it
/// fills with [`Self::hover`] and [`Self::active`]. The app checks its own contrast.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ButtonCustomVariant {
    color: Hsla,
    foreground: Hsla,
    hover_foreground: Option<Hsla>,
    shadow: bool,
    hover: Hsla,
    active: Hsla,
}

impl ButtonCustomVariant {
    /// No fill and no line, its words in the ink.
    pub fn new(cx: &App) -> Self {
        let clear = cx.theme().panel().opacity(0.);
        Self {
            color: clear,
            foreground: cx.theme().ink(),
            hover_foreground: None,
            shadow: false,
            hover: clear,
            active: clear,
        }
    }

    /// The colour it is lined with, and filled with at a fifth at rest.
    #[must_use]
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    /// The colour of its words and icon.
    #[must_use]
    pub fn foreground(mut self, color: Hsla) -> Self {
        self.foreground = color;
        self
    }

    /// The colour of its words and icon under the pointer, [`Self::foreground`] unless told.
    #[must_use]
    pub fn hover_foreground(mut self, color: Hsla) -> Self {
        self.hover_foreground = Some(color);
        self
    }

    /// Its fill under the pointer.
    #[must_use]
    pub fn hover(mut self, color: Hsla) -> Self {
        self.hover = color;
        self
    }

    /// Its fill held down.
    #[must_use]
    pub fn active(mut self, color: Hsla) -> Self {
        self.active = color;
        self
    }

    /// GPUI Kit's shadow: only what floats over the window casts one here, so it is kept and not drawn.
    #[must_use]
    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }
}

/// A control drawn in one of the [`ButtonVariant`]s, by GPUI Kit's names, and saseon's plate and ghost that destroys.
pub trait ButtonVariants: Sized {
    /// Draws it as `variant`, in place of the one it had.
    #[must_use]
    fn with_variant(self, variant: ButtonVariant) -> Self;

    /// Fills it with the accent.
    #[must_use]
    fn primary(self) -> Self {
        self.with_variant(ButtonVariant::Primary)
    }

    /// Fills it with the plate: the one command of a view that goes ahead, as the line language draws it. Under the
    /// pointer the plate lightens toward the panel.
    #[must_use]
    fn plate(self) -> Self {
        self.with_variant(ButtonVariant::Plate)
    }

    /// Shows the line only on hover or keyboard focus.
    #[must_use]
    fn ghost(self) -> Self {
        self.with_variant(ButtonVariant::Ghost)
    }

    /// Marks a command that destroys: one that removes, deletes or ends something. Filled red; with
    /// [`Button::outline`], outlined red.
    #[must_use]
    fn danger(self) -> Self {
        self.with_variant(ButtonVariant::Danger)
    }

    /// Marks a command that destroys, drawn as a ghost: red words, and the line only on hover or keyboard focus.
    #[must_use]
    fn danger_ghost(self) -> Self {
        self.with_variant(ButtonVariant::DangerGhost)
    }

    /// GPUI Kit's second command, outlined as the default is.
    #[must_use]
    fn secondary(self) -> Self {
        self.with_variant(ButtonVariant::Secondary)
    }

    /// A command that tells, in the secondary role.
    #[must_use]
    fn info(self) -> Self {
        self.with_variant(ButtonVariant::Info)
    }

    /// A command that succeeds or confirms, in the success role.
    #[must_use]
    fn success(self) -> Self {
        self.with_variant(ButtonVariant::Success)
    }

    /// A command that warns, in the warning role.
    #[must_use]
    fn warning(self) -> Self {
        self.with_variant(ButtonVariant::Warning)
    }

    /// Words in the signal tone, underlined under the pointer.
    #[must_use]
    fn link(self) -> Self {
        self.with_variant(ButtonVariant::Link)
    }

    /// Words in the ink, with no line and no room round them.
    #[must_use]
    fn text(self) -> Self {
        self.with_variant(ButtonVariant::Text)
    }

    /// The colours the app gives.
    #[must_use]
    fn custom(self, style: ButtonCustomVariant) -> Self {
        self.with_variant(ButtonVariant::Custom(style))
    }
}

/// What a button runs: on a press, or once it has been held for a time.
enum Action {
    Click(Callback<ClickEvent>),
    Hold(Duration, hold::Action),
}

/// What a button does when a hold on it ends early.
#[derive(Default)]
struct EndedEarly {
    /// What it says for a moment.
    words: Option<SharedString>,
    /// What the app hears.
    listener: Option<hold::Action>,
}

/// How a button takes focus: its own handle or the host's, whether Tab stops at it, and whether it takes focus at mount.
struct Focusing {
    shared: Option<FocusHandle>,
    tab_stop: bool,
    autofocus: bool,
}

/// What [`Button::icon`] takes, as GPUI Kit's `ButtonIcon`: a glyph (anything that is an [`Icon`]), a [`Spinner`]
/// or a [`ProgressCircle`].
pub struct ButtonIcon(ButtonIconVariant);

impl<T: Into<ButtonIconVariant>> From<T> for ButtonIcon {
    fn from(icon: T) -> Self {
        Self(icon.into())
    }
}

/// The kinds of a button's icon, as GPUI Kit's.
pub enum ButtonIconVariant {
    /// A glyph, drawn in the button's ink.
    Icon(Icon),
    /// A spinner, turning as it does on its own.
    Spinner(Spinner),
    /// A progress circle, filled to its value.
    Progress(ProgressCircle),
}

impl<T: Into<Icon>> From<T> for ButtonIconVariant {
    fn from(icon: T) -> Self {
        Self::Icon(icon.into())
    }
}

impl From<Spinner> for ButtonIconVariant {
    fn from(spinner: Spinner) -> Self {
        Self::Spinner(spinner)
    }
}

impl From<ProgressCircle> for ButtonIconVariant {
    fn from(progress: ProgressCircle) -> Self {
        Self::Progress(progress)
    }
}

/// A labelled command. As GPUI Kit's, it is live unless [`Disableable::disabled`]: it responds to the pointer, Enter
/// and Space and takes part in tab order, running [`Self::on_click`] when it has one.
///
/// Under it is the behaviour layer's `Button`, which takes the pointer, Enter and Space, the focus and the Tab order, and
/// tells assistive technology its role, its name and whether it is disabled. saseon draws it, names it by its words (or
/// [`Self::accessibility_label`]), and adds what the layer has not: the variants, the sizes, the danger steps,
/// [`Self::guarded`] and [`Self::on_hold`].
#[derive(IntoElement)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a builder of its own, as GPUI Kit names them"
)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    variant: ButtonVariant,
    outline: bool,
    size: Size,
    icon: Option<SharedString>,
    shown: Option<ButtonIconVariant>,
    display: Label,
    /// In a row of a group: its words give way in a room too narrow for them all.
    pub(super) gives: bool,
    tip: Option<Tooltip>,
    tip_delay: Option<std::time::Duration>,
    tip_at: Placement,
    selected: Option<bool>,
    aria_selected: Option<bool>,
    toggled: Option<bool>,
    role: RoleOverride,
    accessibility_id: Option<SharedString>,
    selector: Option<String>,
    expanded: Option<bool>,
    focus: Focusing,
    confirm: Option<SharedString>,
    area: Option<WindowControlArea>,
    disabled: bool,
    action: Option<Action>,
    ended_early: EndedEarly,
    trim: Trim,
    cut: Option<Cut>,
    /// Where it stands in a joined group of rounded buttons.
    ends: Option<Ends>,
    held: Option<StyleRefinement>,
    focus_style: Option<Box<StyleRefinement>>,
    ring: bool,
    appearance: ButtonStyle,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Button {
    /// An outlined button with a stable id, as GPUI Kit's: its words come with [`Self::label`], its picture with
    /// [`Self::icon`]. One with an icon and no words is drawn square, named by its tip or its icon.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            name: None,
            variant: ButtonVariant::Default,
            outline: false,
            size: Size::Medium,
            icon: None,
            shown: None,
            display: Label::Visible,
            tip: None,
            tip_delay: None,
            tip_at: Placement::Top,
            selected: None,
            aria_selected: None,
            toggled: None,
            role: RoleOverride::default(),
            accessibility_id: None,
            selector: None,
            expanded: None,
            focus: Focusing {
                shared: None,
                tab_stop: true,
                autofocus: false,
            },
            confirm: None,
            area: None,
            disabled: false,
            action: None,
            ended_early: EndedEarly::default(),
            trim: Trim::default(),
            cut: None,
            ends: None,
            gives: false,
            held: None,
            focus_style: None,
            ring: true,
            appearance: ButtonStyle::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Override the sheet for this primary or ordinary command. The sheet never
    /// takes over a toggle, guard, destructive command, window key or dial.
    #[must_use]
    pub fn appearance(mut self, style: ButtonStyle) -> Self {
        self.appearance = style.over(self.appearance);
        self
    }

    fn appearance_in(&self, cx: &App) -> ButtonStyle {
        if self.display == Label::Dial
            || self.confirm.is_some()
            || self.area.is_some()
            || self.selected.is_some()
        {
            return ButtonStyle::default();
        }
        let sheet = StyleSheet::current(cx);
        match self.variant {
            ButtonVariant::Default | ButtonVariant::Secondary => {
                let mut style = self.appearance.over(sheet.command);
                // When a line becomes a fill, don't carry that fill's foreground onto
                // the pale hover surface. Its icon and label must still agree.
                if style.fill.is_some() && style.hover.is_none() {
                    style.hover = Some(crate::theme::Fill::Panel2);
                }
                style
            }
            ButtonVariant::Primary => self.appearance.over(sheet.primary),
            _ => ButtonStyle::default(),
        }
    }

    /// A square button. Its name is both its accessible label and its default tip.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: impl Into<crate::icon::Icon>,
        name: impl Into<SharedString>,
    ) -> Self {
        let mut button = Self::new(id).label(name).icon(icon);
        button.display = Label::IconOnly;
        button.tip = Some(Tooltip::new(button.label.clone()));
        button
    }

    /// A single large icon command on a panel. The face follows the same
    /// edges as a filled button, in the same space as [`Self::dial`]. Its
    /// name is both the accessible label and the default tip.
    pub fn panel_key(
        id: impl Into<ElementId>,
        icon: impl Into<crate::icon::Icon>,
        name: impl Into<SharedString>,
    ) -> Self {
        let mut button = Self::icon_only(id, icon, name).plate();
        button.display = Label::PanelKey;
        button
    }

    /// A round key, a ring round an icon, for the one thing a panel does, such as to switch it on. Its name is both its
    /// accessible label and its default tip. With [`Self::on_hold`] a mark stands at its top and its own ring fills from
    /// there while it is held, in place of the one at the pointer. It is 36, 48 (the default) or 56px across.
    pub fn dial(
        id: impl Into<ElementId>,
        icon: impl Into<crate::icon::Icon>,
        name: impl Into<SharedString>,
    ) -> Self {
        let mut button = Self::icon_only(id, icon, name);
        button.display = Label::Dial;
        button
    }

    /// Its words, which are its accessible name too unless [`Self::accessibility_label`] gives another.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Show that its work is under way, as GPUI Kit's: a turning glyph in place of its icon, and no press taken until it
    /// is done. It keeps its look, as a disabled one does not.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.trim.loading = loading;
        self
    }

    /// The glyph that turns while [`Self::loading`], [`IconName::Loader`] unless told.
    #[must_use]
    pub fn loading_icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.trim.loading_icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Hear the pointer come onto it (`true`) and leave it (`false`), as GPUI Kit's; not while it is disabled or
    /// loading.
    #[must_use]
    pub fn on_hover(mut self, hover: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.trim.hover = Some(Box::new(hover));
        self
    }

    /// Half the room on each side of its words.
    #[must_use]
    pub fn compact(mut self) -> Self {
        self.trim.compact = true;
        self
    }

    /// A caret after its words: it opens a menu.
    #[must_use]
    pub fn dropdown_caret(mut self, caret: bool) -> Self {
        self.trim.caret = caret;
        self
    }

    /// Draw the outer focus ring. Turn it off only when the button draws an
    /// equivalent indicator inside its bounds with [`Self::focus_visible`].
    #[must_use]
    pub fn focus_ring(mut self, enabled: bool) -> Self {
        self.ring = enabled;
        self
    }

    /// Style the button's surface while keyboard navigation has focused it.
    #[must_use]
    pub fn focus_visible(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.focus_style = Some(Box::new(style(StyleRefinement::default())));
        self
    }

    /// The style laid over it while it is held down, as GPUI Kit's; never while it is disabled or loading.
    #[must_use]
    pub fn active(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.held = Some(style(StyleRefinement::default()));
        self
    }

    /// How long to wait before this button's tooltip fades in.
    #[must_use]
    pub fn tooltip_show_delay(mut self, delay: std::time::Duration) -> Self {
        self.tip_delay = Some(delay);
        self
    }

    /// Show the currently bound shortcut beside the tooltip.
    #[must_use]
    pub fn tooltip_with_action(
        mut self,
        tooltip: impl Into<SharedString>,
        action: &dyn gpui::Action,
        context: Option<&str>,
    ) -> Self {
        self.tip = Some(Tooltip::new(tooltip).action(action, context));
        self
    }

    /// Supply the pointer and keyboard hint independently of the accessible name.
    #[must_use]
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(Tooltip::new(text));
        self
    }

    /// Prefer this side for the tooltip. It starts above the button by default and
    /// tries the opposite side and then the other axis when space is short.
    #[must_use]
    pub fn tooltip_placement(mut self, at: Placement) -> Self {
        self.tip_at = at;
        self
    }

    /// Give assistive technology `name` instead of the visible label, when the label alone does not say what the
    /// button does: a count, a sign, or the same word on every row ("Remove" on each, named "Remove Ann").
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Its id, for a menu it opens.
    pub(crate) fn id(&self) -> ElementId {
        self.id.clone()
    }

    /// Tell assistive technology it is `role` in place of a button (or a link), as GPUI Kit's `role`: a tree item, an
    /// option of a list. `None` takes its role away.
    #[must_use]
    pub fn role(mut self, role: impl Into<RoleOverride>) -> Self {
        self.role = role.into();
        self
    }

    /// The identifier assistive technology and tests find it by, as GPUI Kit's `accessibility_id`.
    #[must_use]
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Say whether it is the chosen one of a set, as GPUI Kit's `aria_selected`: apart from
    /// [`Selectable::selected`], which draws it chosen and says so unless this says otherwise.
    #[must_use]
    pub fn aria_selected(mut self, selected: bool) -> Self {
        self.aria_selected = Some(selected);
        self
    }

    /// Tell assistive technology it is a toggle, pressed while `toggled`, as GPUI Kit's `toggled`. It changes nothing
    /// drawn: [`Selectable::selected`] draws it on.
    #[must_use]
    pub fn toggled(mut self, toggled: bool) -> Self {
        self.toggled = Some(toggled);
        self
    }

    /// The name a test finds it by, as GPUI's `debug_selector`, in place of its id.
    #[must_use]
    pub fn debug_selector(mut self, selector: impl FnOnce() -> String) -> Self {
        self.selector = Some(selector());
        self
    }

    /// Report whether the content this button discloses is visible.
    #[must_use]
    pub fn aria_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Share the host's focus handle, for example inside a dialog, or so the host can move focus to the button.
    /// The button keeps its place in the Tab order whatever the handle was made with.
    #[must_use]
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus.shared = Some(focus.clone());
        self
    }

    /// Whether Tab stops at the button: `true` unless set. Leave out only a button whose work a key on what holds it
    /// does too, as a field's clear button, whose work Escape in the field does.
    #[must_use]
    pub fn tab_stop(mut self, stop: bool) -> Self {
        self.focus.tab_stop = stop;
        self
    }

    /// Focus once when the enabled button first mounts.
    #[must_use]
    pub fn autofocus(mut self) -> Self {
        self.focus.autofocus = true;
        self
    }

    /// Require a second activation with a visible confirmation label.
    /// Escape, clicking elsewhere or losing focus cancels. Use a distinct id per target.
    #[must_use]
    pub fn guarded(mut self, confirm: impl Into<SharedString>) -> Self {
        self.confirm = Some(confirm.into());
        self
    }

    /// Draw its line in place of its fill, as GPUI Kit's `outline` does: a [`ButtonVariant::Danger`] is outlined red, at
    /// rest on the panel. The default is outlined already; the line language has no outlined accent, plate or ghost,
    /// so it leaves them as they are.
    #[must_use]
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Which corners are cut. Unless told, a filled button, a plate, has the cut of [`Chamfer::Key`] at its top right and
    /// one that is only a line has none. Its fill, its line and its focus ring go along the cut, in every state.
    /// Its colours are its variant's then ([`ButtonVariants::custom`] for an app's own): a ground or a border that a
    /// style sets is a rectangle, and shows in the corners.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// Register a platform hit area. The host supplies the action.
    #[must_use]
    pub fn window_control(mut self, area: WindowControlArea) -> Self {
        self.area = Some(area);
        self
    }

    /// Draw an icon before the label: a glyph, or a [`Spinner`] or a [`ProgressCircle`] as they are, as GPUI Kit's.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        match icon.into().0 {
            ButtonIconVariant::Icon(icon) => {
                self.icon = Some(crate::icon::glyph(icon));
                self.shown = None;
            }
            other => {
                self.icon = None;
                self.shown = Some(other);
            }
        }
        self
    }

    /// Run an action once on activation. It takes the place of [`Self::on_hold`]: a button has one action, the last it
    /// is given.
    #[must_use]
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Action::Click(Box::new(action)));
        self
    }

    /// Run `action` only once the button has been held down for `time`, for a command that is hard to take back. The
    /// pointer, a finger or Space or Return on the focused button holds it; let go before `time` is up and nothing
    /// runs.
    ///
    /// A ring stands in for the pointer on it, as the line language draws a hold: a circle of the panel with an ink line
    /// and dot, and an arc of the accent that fills it clockwise from the top over `time`. Held by the keys, the ring
    /// stands in the middle of the button, and the button looks held down as under the pointer. Let go early, the
    /// pointer's ring empties and the keys' goes; the hold ends too when the pointer or the finger leaves the button,
    /// when the focus leaves it while the keys hold it, or when the window goes to the back. Done, the ring goes until
    /// the pointer moves again. Under reduced motion
    /// ([`follow_system_reduce_motion`](crate::motion::follow_system_reduce_motion)) it still asks for the hold, but the
    /// arc is full at once. A finger holds it from when the system takes the touch for a long press. GPUI cannot hide
    /// the pointer, so the arrow stays under the ring.
    ///
    /// Assistive technology reads its [`Self::tooltip`] after its name: say there what holding does ("Hold to stop").
    /// While it is held, its value is how far the hold has come, from 0 to 100. It offers no press of its own, as a
    /// press cannot be held. It takes the place of [`Self::on_click`], as the last action given does, and asks no second
    /// press: [`Self::guarded`] is left out.
    #[must_use]
    pub fn on_hold(
        mut self,
        time: Duration,
        action: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Action::Hold(time, Rc::new(action)));
        self
    }

    /// Say `words` for a moment, in place of the tooltip, when a hold on it ends early: "Keep holding". Its icon swings
    /// meanwhile, except under reduced motion, and assistive technology hears the words. It says nothing without them.
    #[must_use]
    pub fn hold_hint(mut self, words: impl Into<SharedString>) -> Self {
        self.ended_early.words = Some(words.into());
        self
    }

    /// Run `listener` when a hold on it ends early: let go, or the pointer, the finger or the focus gone from the button.
    /// A button that goes disabled and a window that goes to the back end a hold too, and nobody is told.
    #[must_use]
    pub fn on_let_go(mut self, listener: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.ended_early.listener = Some(Rc::new(listener));
        self
    }
}

/// Draws the button at a size: 36px high at the default, 28px small, 24px extra small (see [`height`]).
/// As GPUI Kit's, what a button holds is drawn in place of its words, which stay its accessible name.
impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// As GPUI Kit's, what the app styles is laid over how the button is drawn: a width, a margin, its words' colour.
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Sizable for Button {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Draw this choice as the plate, whatever its variant, and expose selection (checked for radio and check controls).
impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.selected == Some(true)
    }

    /// A popover, a menu or a select puts this on the button that opens it, for as long as what it opens shows: the
    /// button says whether that is shown, as [`Button::aria_expanded`] does.
    fn open(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    fn is_open(&self) -> bool {
        self.expanded == Some(true)
    }
}

/// Dim the button and suppress focus, hover and activation even if it has an action.
impl Disableable for Button {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Outlined unless told: filled with the accent or the plate, or a ghost. A command that destroys, one that removes,
/// deletes or ends something, is [`ButtonVariant::Danger`], filled, outlined ([`Button::outline`]) or a ghost
/// ([`ButtonVariant::DangerGhost`]). At rest its words, its icon and its line are red (error 800 in light, 400 in dark,
/// which read on the panel, `panel2` and the ground), and a filled one takes the error fill. Under the pointer an
/// outlined one or a ghost fills, and a filled one takes a step toward the panel; held down, any takes a step toward the
/// ink. A choice ([`Selectable::selected`]) is the plate only while it is on: off, it steps to `panel2`
/// under the pointer and to the ground held down, and stays red. Disabled, it has no red: an outlined one is the
/// default's disabled look, a filled one the plate's, a ghost a ghost's. With [`Button::guarded`] it is red at rest
/// and armed as any guard is.
impl ButtonVariants for Button {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// The two outside corners of a joined group, independent of selection.
fn group_cut(cx: &App) -> Cut {
    match Outline::current(cx, Chamfer::Key, true) {
        Outline::Cut(cut) => Cut::top_right_and_bottom_left(cut.top_right),
        Outline::Rounded(_) => Cut::default(),
    }
}

/// Which ends of a joined, rounded group a button stands at. It is rounded there alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ends {
    horizontal: bool,
    first: bool,
    last: bool,
}

impl Ends {
    fn round<E: Styled>(self, button: E, radius: gpui::Pixels) -> E {
        let none = px(0.);
        let (first, last) = (
            if self.first { radius } else { none },
            if self.last { radius } else { none },
        );
        if self.horizontal {
            button.rounded_l(first).rounded_r(last)
        } else {
            button.rounded_t(first).rounded_b(last)
        }
    }
}

/// Keep only the corners that meet the outside of the group.
fn end_cut(mut cut: Cut, bottom_left: bool, top_right: bool) -> Cut {
    if !bottom_left {
        cut.bottom_left = 0.;
    }
    if !top_right {
        cut.top_right = 0.;
    }
    cut
}

impl Button {
    /// Whether it is drawn filled at rest: a plate. A few of them side by side are cut as one.
    fn fills(&self) -> bool {
        self.selected == Some(true) || matches!(self.kind().0, Kind::Primary | Kind::Plate)
    }

    /// Stands it among buttons joined to it: square, but for the one at the `corner` of a group that is one `plate`. A
    /// cut the app gave stays.
    fn stand_in(&mut self, plate: bool, corner: bool) {
        if !plate || !corner {
            self.cut.get_or_insert_with(Cut::default);
        }
    }

    /// How the button is drawn when it is not a choice that is on, and the role it is toned in, if any: error for a
    /// command that destroys.
    fn kind(&self) -> (Kind, Option<Role>) {
        let toned = |role| {
            if self.outline {
                (Kind::Line, Some(role))
            } else {
                (Kind::Plate, Some(role))
            }
        };
        match self.variant {
            ButtonVariant::Default | ButtonVariant::Secondary => (Kind::Line, None),
            ButtonVariant::Primary => (Kind::Primary, None),
            ButtonVariant::Plate => (Kind::Plate, None),
            ButtonVariant::Ghost => (Kind::Ghost, None),
            ButtonVariant::Danger => toned(Role::Error),
            ButtonVariant::Info => toned(Role::Secondary),
            ButtonVariant::Success => toned(Role::Success),
            ButtonVariant::Warning => toned(Role::Warning),
            ButtonVariant::DangerGhost => (Kind::Ghost, Some(Role::Error)),
            ButtonVariant::Link => (Kind::Link, None),
            ButtonVariant::Text => (Kind::Text, None),
            ButtonVariant::Custom(custom) => (Kind::Custom(custom), None),
        }
    }
}

/// The name of the icon at `path`, its file's stem: `icons/plus.svg` is "plus".
fn icon_name(path: &SharedString) -> SharedString {
    let stem = path.rsplit('/').next().unwrap_or(path);
    SharedString::from(stem.strip_suffix(".svg").unwrap_or(stem).replace('-', " "))
}

/// What a danger button is painted with in one state: its fill (none for a ghost at rest), its line, and its words and
/// icon.
#[derive(Clone, Copy)]
struct Paint {
    fill: Option<Hsla>,
    line: Hsla,
    words: Hsla,
}

/// What a button is painted with in one state; what is not given stays as it is at rest.
#[derive(Clone, Copy, Default)]
struct Look {
    fill: Option<Hsla>,
    line: Option<Hsla>,
    words: Option<Hsla>,
}

impl From<Paint> for Look {
    fn from(paint: Paint) -> Self {
        Self {
            fill: paint.fill,
            line: Some(paint.line),
            words: Some(paint.words),
        }
    }
}

impl Look {
    /// A supplied face changes its words and icon together, including on a cut plate.
    fn filled(self, fill: Option<crate::theme::Fill>, theme: &Theme) -> Self {
        let Some(fill) = fill else { return self };
        let (back, fore) = theme.fill(fill);
        Self {
            fill: Some(back),
            line: Some(back),
            words: Some(fore),
        }
    }

    fn on<S: Styled>(self, mut style: S) -> S {
        if let Some(fill) = self.fill {
            style = style.bg(fill);
        }
        if let Some(line) = self.line {
            style = style.border_color(line);
        }
        if let Some(words) = self.words {
            style = style.text_color(words);
        }
        style
    }

    /// With what it does not give as `rest` has it.
    fn over(self, rest: Self) -> Self {
        Self {
            fill: self.fill.or(rest.fill),
            line: self.line.or(rest.line),
            words: self.words.or(rest.words),
        }
    }

    /// As the plate of a button with cut corners, over one that is `rest`.
    fn face(self, rest: Self) -> Face {
        let Self { fill, line, .. } = self.over(rest);
        Face { fill, line }
    }

    /// Of a button in no role, at rest.
    fn rest(kind: Kind, theme: &Theme) -> Self {
        let (fill, line, words) = match kind {
            Kind::Line => (Some(theme.panel()), Some(theme.edge()), None),
            Kind::Primary => (
                Some(theme.accent()),
                Some(theme.accent()),
                Some(theme.onaccent()),
            ),
            Kind::Plate => (
                Some(theme.plate()),
                Some(theme.plate()),
                Some(theme.onplate()),
            ),
            Kind::Ghost | Kind::Text => (None, Some(theme.panel().opacity(0.)), None),
            Kind::Link => (None, Some(theme.panel().opacity(0.)), Some(theme.signal())),
            Kind::Custom(custom) => (
                Some(custom.color.opacity(custom.color.a * 0.2)),
                Some(custom.color),
                Some(custom.foreground),
            ),
        };
        Self { fill, line, words }
    }

    /// Of a button in no role, under the pointer.
    fn hover(kind: Kind, theme: &Theme) -> Self {
        let (fill, line, words) = match kind {
            Kind::Line => (Some(theme.panel2()), None, None),
            Kind::Ghost if theme.is_quiet() => (Some(theme.panel2()), Some(theme.panel2()), None),
            Kind::Ghost => (None, Some(theme.ink()), None),
            Kind::Primary if theme.is_quiet() => {
                let lit = Some(theme.hover(theme.accent()));
                (lit, lit, None)
            }
            Kind::Primary => (
                Some(theme.hover(theme.plate())),
                Some(theme.hover(theme.plate())),
                Some(theme.onplate()),
            ),
            Kind::Plate => (
                Some(theme.hover(theme.plate())),
                Some(theme.hover(theme.plate())),
                None,
            ),
            Kind::Link | Kind::Text => (None, None, None),
            Kind::Custom(custom) => (
                Some(custom.hover),
                None,
                Some(custom.hover_foreground.unwrap_or(custom.foreground)),
            ),
        };
        Self { fill, line, words }
    }

    /// Of a button in no role, held down.
    fn held(kind: Kind, theme: &Theme) -> Self {
        match kind {
            Kind::Link | Kind::Text => Self::default(),
            Kind::Custom(custom) => Self {
                fill: Some(custom.active),
                ..Self::default()
            },
            Kind::Primary if theme.is_quiet() => Self {
                fill: Some(theme.accent()),
                line: Some(theme.accent()),
                ..Self::default()
            },
            Kind::Line | Kind::Ghost | Kind::Primary | Kind::Plate => Self {
                fill: Some(theme.plate()),
                line: Some(theme.plate()),
                words: Some(theme.onplate()),
            },
        }
    }
}

/// How a danger button is painted at rest, under the pointer and held down.
#[derive(Clone, Copy)]
struct Steps {
    rest: Paint,
    hover: Paint,
    held: Paint,
}

impl Steps {
    /// A filled danger button (primary, plate, a choice that is on) and an armed guard stay filled: a step toward the
    /// panel under the pointer, toward the ink held down, as the plate steps. An outlined one fills under the pointer,
    /// unless it is a choice that is off: a fill would say it is on, so it steps off the panel instead (`panel2`, then
    /// the ground) and keeps its words and line red.
    fn toned(theme: &Theme, role: Role, kind: Kind, armed: bool, off: bool) -> Self {
        let quiet = theme.is_quiet().then(|| match role {
            Role::Success => theme.fill(Fill::Success),
            Role::Warning => theme.fill(Fill::Warning),
            Role::Error => theme.fill(Fill::Error),
            _ => theme.fill(Fill::Accent),
        });
        let tone = quiet.map_or_else(
            || theme.pair(role, Shade::S800, Shade::S400),
            |(tone, _)| tone,
        );
        let words = quiet.map_or(theme.onplate(), |(_, words)| words);
        let (fill, held, lit) = if let Some((fill, _)) = quiet {
            (fill, fill, theme.hover(fill))
        } else if armed {
            (
                theme.danger(Danger::Fill),
                theme.danger(Danger::Held),
                theme.danger(Danger::Lit),
            )
        } else {
            (
                theme.pair(role, Shade::S800, Shade::S200),
                theme.pair(role, Shade::S950, Shade::S50),
                theme.pair(role, Shade::S700, Shade::S400),
            )
        };
        // Ink sets what is under the pointer off; among quiet edges its fill does.
        let over = |fill| if quiet.is_some() { fill } else { theme.ink() };
        let filled = |fill, line| Paint {
            fill: Some(fill),
            line,
            words,
        };
        let outlined = |fill, line| Paint {
            fill,
            line,
            words: tone,
        };
        if armed {
            return Self {
                rest: filled(fill, fill),
                hover: filled(if quiet.is_some() { lit } else { fill }, over(lit)),
                held: filled(held, held),
            };
        }
        if matches!(kind, Kind::Primary | Kind::Plate) && !off {
            return Self {
                rest: filled(fill, fill),
                hover: filled(lit, over(lit)),
                held: filled(held, held),
            };
        }
        let rest = if matches!(kind, Kind::Ghost) {
            outlined(None, theme.panel().opacity(0.))
        } else {
            let line = if quiet.is_some() { theme.edge() } else { tone };
            outlined(Some(theme.panel()), line)
        };
        if off {
            Self {
                rest,
                hover: outlined(Some(theme.panel2()), rest.line),
                held: outlined(Some(theme.ground()), rest.line),
            }
        } else {
            Self {
                rest,
                hover: filled(fill, over(fill)),
                held: filled(held, held),
            }
        }
    }
}

impl RenderOnce for Button {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // As GPUI Kit's, a button with an icon and no words is square; it is named by its tip, or else by its icon.
        if self.label.is_empty()
            && self.children.is_empty()
            && self.display == Label::Visible
            && (self.icon.is_some() || self.shown.is_some())
        {
            self.display = Label::IconOnly;
            self.label = self
                .tip
                .as_ref()
                .map(|tip| tip.text.clone())
                .or_else(|| self.icon.as_ref().map(icon_name))
                .unwrap_or_default();
        }
        let dial = self.display == Label::Dial;
        let appearance = self.appearance_in(cx);
        let (kind, role) = self.kind();
        let id = self.id;
        // As GPUI Kit's, a button is live unless disabled, with an action or without: one without is pressed for what
        // holds it, such as a dialog's `DialogAction` or a popup that takes the press as it passes the button by.
        let loading = self.trim.loading && !self.disabled;
        let holds = matches!(self.action, Some(Action::Hold(..)));
        let action = (!self.disabled && !self.trim.loading).then(|| {
            self.action.unwrap_or_else(|| {
                Action::Click(Box::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}))
            })
        });
        let tab_stop = self.focus.tab_stop;
        let state = window.use_keyed_state(id.clone(), cx, |window, cx| {
            let focus = self
                .focus
                .shared
                .clone()
                .unwrap_or_else(|| cx.focus_handle().tab_stop(true));
            if self.focus.autofocus && action.is_some() {
                focus.focus(window, cx);
            }
            Interaction {
                focus,
                guard: Guard::default(),
                held: false,
            }
        });
        // GPUI takes a handle's own flag for the Tab order, and a shared one was made by the host: the button says.
        let focus = self
            .focus
            .shared
            .unwrap_or_else(|| state.read(cx).focus.clone())
            .tab_stop(tab_stop);
        let armed = state.update(cx, |state, _| {
            state.held &= action.is_some();
            state.guard.keep(
                self.confirm.is_some(),
                matches!(action, Some(Action::Click(_))),
                focus.is_focused(window),
                &self.label,
            )
        });
        // A button that holds keeps the hold under way and where the pointer is on it.
        let holding = holds.then(|| hold::Hold::of(&id, window, cx));
        if let Some(holding) = &holding {
            hold::settle(
                holding,
                action.is_some(),
                focus.is_focused(window),
                self.ended_early.listener.as_ref(),
                window,
                cx,
            );
        }
        let ended_early = holding
            .as_ref()
            .and_then(|holding| hold::hinting(holding, cx))
            .filter(|_| self.ended_early.words.is_some());
        let said = self
            .ended_early
            .words
            .clone()
            .filter(|_| ended_early.is_some());
        let hold_under_way = holding
            .as_ref()
            .and_then(|holding| hold::under_way(holding, cx));
        // GPUI draws a button held down only under the pointer: held by the keys or a finger, the button says so itself.
        let held_by_hand = hold_under_way.is_some_and(|(by, _)| by != hold::By::Pointer);
        let kind = if self.selected == Some(true) {
            Kind::Plate
        } else {
            kind
        };
        let danger = theme.danger(Danger::Fill);
        let close = self.area == Some(WindowControlArea::Close);
        // A danger button says so at rest too, unless it is disabled. A choice that is off keeps from filling.
        let steps = role
            .filter(|_| action.is_some() || loading)
            .map(|role| Steps::toned(&theme, role, kind, armed, self.selected == Some(false)));
        // While the keyboard is on it, a button's line is its words' colour where it is filled with danger, so it shows
        // on the fill, and the danger tone where it is not; the ink on any other.
        let edge = match steps {
            Some(steps) => steps.rest.words,
            None if armed => theme.onplate(),
            None => theme.ink(),
        };
        let label = self
            .confirm
            .as_ref()
            .filter(|_| armed)
            .unwrap_or(&self.label)
            .clone();
        let name = if armed {
            label.clone()
        } else {
            self.name.clone().unwrap_or_else(|| label.clone())
        };
        // A button that holds is read with its tip after its name, unless the tip is its name: what holding it does.
        let hint = self
            .tip
            .as_ref()
            .filter(|tip| holds && tip.text != name)
            .map(|tip| tip.text.clone());
        // GPUI draws an icon only in the colour set on the icon itself, so the icon takes the colour the label has in each
        // state: at rest, under the pointer and while pressed.
        let group = SharedString::from(format!("button-{id}"));
        let (icon_color, icon_hover, icon_held) = if let Some(steps) = steps {
            (steps.rest.words, steps.hover.words, steps.held.words)
        } else {
            let rest = match kind {
                _ if armed => theme.onplate(),
                Kind::Plate => theme.onplate(),
                Kind::Primary => theme.onaccent(),
                Kind::Link => theme.signal(),
                Kind::Custom(custom) => custom.foreground,
                Kind::Line | Kind::Ghost | Kind::Text => theme.ink(),
            };
            let hover = match kind {
                _ if close || armed => theme.onplate(),
                Kind::Primary | Kind::Plate => theme.onplate(),
                Kind::Custom(custom) => custom.hover_foreground.unwrap_or(custom.foreground),
                Kind::Line | Kind::Ghost | Kind::Link | Kind::Text => rest,
            };
            let held = match kind {
                Kind::Link | Kind::Text => rest,
                Kind::Custom(custom) => custom.hover_foreground.unwrap_or(custom.foreground),
                Kind::Line | Kind::Ghost | Kind::Primary | Kind::Plate => theme.onplate(),
            };
            (rest, hover, held)
        };
        let icon_color = appearance
            .fill
            .map_or(icon_color, |fill| theme.fill(fill).1);
        let icon_hover = appearance
            .hover
            .map_or(icon_hover, |fill| theme.fill(fill).1);
        let icon_held = appearance
            .pressed
            .map_or(icon_held, |fill| theme.fill(fill).1);
        // A hold on a round key fills its ring and not its face, so its icon stays in the ink that reads there.
        let ring_fills = dial && holds && steps.is_none() && !armed;
        let icon_held = if ring_fills { icon_hover } else { icon_held };
        let (icon_color, icon_hover) = if held_by_hand {
            (icon_held, icon_held)
        } else {
            (icon_color, icon_hover)
        };
        let bare = matches!(kind, Kind::Link | Kind::Text);
        let (side, icon_side) = if matches!(self.display, Label::Dial | Label::PanelKey) {
            panel_measures(self.size)
        } else {
            (height(self.size), 16.)
        };
        let side = appearance
            .label
            .map_or(side, |step| side.max(step.line_height() + 2.));
        let icon_side = appearance
            .icon
            .map_or(icon_side, |size| size.px().min(side - 2.));
        let room = if bare {
            0.
        } else if self.trim.compact {
            compact_padding(self.size)
        } else {
            appearance
                .padding
                .map_or_else(|| padding(self.size), crate::space::Space::px)
        };
        // A spinner or a progress circle shows its own work, so it stays while the button is loading.
        let shown = self.shown.filter(|_| !armed);
        let glyph = if loading && shown.is_none() {
            Some(
                self.trim
                    .loading_icon
                    .clone()
                    .unwrap_or_else(|| IconName::Loader.path().into()),
            )
        } else if armed {
            Some(IconName::Warn.path().into())
        } else if shown.is_some() {
            None
        } else {
            self.icon.clone()
        };
        let keyboard = focus_visible(&focus, window);
        // A guard that is armed and the key that closes a window are red under the pointer.
        let (rest, over, held) = match steps {
            Some(steps) => (steps.rest.into(), steps.hover.into(), steps.held.into()),
            None => (
                Look::rest(kind, &theme).filled(appearance.fill, &theme),
                Look::hover(kind, &theme).filled(appearance.hover, &theme),
                Look::held(kind, &theme).filled(appearance.pressed, &theme),
            ),
        };
        let red = Look {
            fill: Some(danger),
            line: Some(danger),
            words: Some(theme.onplate()),
        };
        let rest = if armed { red } else { rest };
        let over = if steps.is_none() && (close || armed) {
            Look {
                line: Some(theme.ink()),
                ..red
            }
        } else {
            over
        };
        // A round key's line is quiet at rest, so that its mark and the ring that fills stand out.
        let (rest, over, held) = if dial && steps.is_none() && !armed {
            let rest = Look {
                line: rest.line.map(|_| theme.hair()),
                ..rest
            };
            (rest, over, if ring_fills { over } else { held })
        } else {
            (rest, over, held)
        };
        let (rest, over) = if held_by_hand {
            (held.over(rest), held.over(rest))
        } else {
            (rest, over)
        };
        // What a fill and a border would paint on a rectangle, plates paint where a corner is cut.
        let filled =
            armed || matches!(kind, Kind::Primary | Kind::Plate) || appearance.fill.is_some();
        let shape = if dial {
            Outline::Cut(Cut::default())
        } else if let Some(cut) = self.cut {
            Outline::Cut(cut)
        } else {
            appearance
                .corner
                .unwrap_or_else(|| StyleSheet::current(cx).corner(Chamfer::Key, filled))
                .into()
        };
        let cut = match shape {
            Outline::Cut(cut) if cut != Cut::default() => Some(cut),
            _ => None,
        };
        let plates = cut.map(|cut| {
            let live = action.is_some();
            let at_rest = Face {
                line: if keyboard && live {
                    Some(edge)
                } else {
                    rest.line
                },
                ..rest.face(rest)
            };
            Faces {
                rest: at_rest,
                hover: over.face(rest),
                held: held.face(rest),
            }
            .plates(cut, &group, live, state.read(cx).held)
        });
        // The behaviour layer's button takes the pointer, Enter and Space, the focus and the Tab order, and tells assistive
        // technology its role, its name and whether it is disabled. Its words are not its name, so it is always given one.
        let button = base::Button::new(id.clone())
            .debug_selector(|| self.selector.unwrap_or_else(|| id.to_string()))
            .accessibility_label(name)
            .when_some(hint, gpui::StatefulInteractiveElement::aria_description)
            // How far a hold has come, as the behaviour layer's progress tells it: 0 to 100.
            .when_some(hold_under_way, |button, (_, share)| {
                button
                    .aria_numeric_value(f64::from((share * 100.).round()))
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
            })
            .when_some(
                self.aria_selected.or(self.selected),
                gpui::StatefulInteractiveElement::aria_selected,
            )
            .when_some(self.toggled, |b, toggled| {
                b.aria_toggled(if toggled {
                    gpui::accesskit::Toggled::True
                } else {
                    gpui::accesskit::Toggled::False
                })
            })
            .when_some(
                self.accessibility_id.clone(),
                gpui::StatefulInteractiveElement::accessibility_id,
            )
            .role(self.role)
            .when_some(
                self.expanded,
                gpui::StatefulInteractiveElement::aria_expanded,
            )
            .map(|button| {
                if self.gives {
                    button.flex_initial().min_w_0()
                } else {
                    button.flex_none()
                }
            })
            .flex()
            .items_center()
            .justify_center()
            .gap(unit(appearance.gap.map_or(6., crate::space::Space::px)))
            .h(sized(self.size, side))
            .map(|button| match (shape, self.ends) {
                (Outline::Rounded(radius), None) => button.rounded(px(radius)),
                (Outline::Rounded(radius), Some(ends)) => ends.round(button, px(radius)),
                (Outline::Cut(_), _) => button,
            })
            .map(|b| {
                if self.display != Label::Visible && !armed {
                    b.w(sized(self.size, side))
                } else {
                    b.px(sized(self.size, room))
                }
            })
            .map(|b| {
                if dial {
                    b.border(px(Stroke::Line.px())).rounded_full()
                } else {
                    b.border_1()
                }
            })
            .font_family(SANS)
            .font_weight(if theme.is_quiet() {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_size(unit(text(self.size)))
            // A label that gives way is clipped to its line, which must hold what hangs under the letters.
            .line_height(unit(
                text(self.size) + if theme.is_quiet() { 5. } else { 0. },
            ))
            .when_some(appearance.label, ThemeStyled::step)
            .whitespace_nowrap()
            .text_color(theme.ink())
            .when_some(plates, |button, plates| button.relative().child(plates))
            .when_some(glyph, |row, icon| {
                let glyph = svg()
                    .path(icon)
                    .size(unit(icon_side))
                    .flex_none()
                    .text_color(icon_color);
                if loading {
                    row.child(crate::spinner::turning(glyph, None, cx))
                } else {
                    let held_group = group.clone();
                    let glyph = glyph
                        .id(ElementId::Name(format!("{id}-icon").into()))
                        .group_hover(group.clone(), move |style| style.text_color(icon_hover))
                        .group_active(held_group, move |style| style.text_color(icon_held));
                    match ended_early {
                        Some(number) if !cx.reduce_motion() => {
                            row.child(hold::swinging(glyph, number))
                        }
                        _ => row.child(glyph),
                    }
                }
            })
            .when_some(shown, |row, shown| {
                row.child(match shown {
                    ButtonIconVariant::Icon(icon) => icon.with_size(Size::Small).into_any_element(),
                    ButtonIconVariant::Spinner(spinner) => {
                        spinner.with_size(Size::Small).into_any_element()
                    }
                    ButtonIconVariant::Progress(progress) => {
                        progress.with_size(Size::Small).into_any_element()
                    }
                })
            })
            .map(|b| {
                if self.gives && self.display == Label::Visible && self.children.is_empty() {
                    b.child(
                        gpui::div()
                            .min_w_0()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(label),
                    )
                } else if armed || (self.display == Label::Visible && self.children.is_empty()) {
                    b.child(label)
                } else {
                    b.children(self.children)
                }
            })
            .when(self.trim.caret, |row| {
                let held_group = group.clone();
                row.child(
                    svg()
                        .path(IconName::ChevronDown.path())
                        .size(unit(16.))
                        .flex_none()
                        .text_color(icon_color)
                        .id(ElementId::Name(format!("{id}-caret").into()))
                        .group_hover(group.clone(), move |style| style.text_color(icon_hover))
                        .group_active(held_group, move |style| style.text_color(icon_held)),
                )
            });
        // The plates of a button with cut corners have its fill and its line in every state; it keeps the words' colour.
        let on_plates = move |look: Look| {
            if cut.is_some() {
                Look {
                    fill: None,
                    line: Some(gpui::transparent_black()),
                    ..look
                }
            } else {
                look
            }
        };
        let unlined = theme.is_quiet();
        let button = on_plates(rest).on(button);
        let button = base::StyledExt::refine_style(button, &self.style);
        let held_style = self.held;
        #[cfg(feature = "test-support")]
        let trace_id = id.clone();
        #[cfg(feature = "test-support")]
        let button =
            crate::test::ControlTrace::watch(button, id.to_string(), Some(focus.clone()), cx);
        let tip = said.clone().map(Tooltip::new).or(self.tip);
        let tip = tip.filter(|_| !armed).map(|tip| {
            let tip = match self.tip_delay {
                Some(delay) => tip.show_delay(delay),
                None => tip,
            };
            tip.placement(self.tip_at)
        });
        let Some(action) = action else {
            let button = button.disabled(true);
            let button = if loading {
                button
            } else {
                button.opacity(Fade::Disabled.share())
            };
            // One that does nothing still tells what it is, or nobody would know an icon.
            return match tip {
                Some(tip) => tip.attach(button, id, false, window, cx).into_any_element(),
                None => button.into_any_element(),
            };
        };
        let focus_style = self.focus_style;
        let button = button.when(keyboard && self.ring, |b| {
            b.relative().map(|b| {
                if dial {
                    b.child(focus_circle(theme.ring()))
                } else {
                    b.child(shape.focus(theme.ring()))
                }
            })
        });
        let button = match holding.as_ref().filter(|_| dial) {
            Some(holding) => button
                .relative()
                .child(hold::dial(holding, &id, side, &theme, window, cx)),
            None => button,
        };
        let ring = holding
            .as_ref()
            .filter(|_| !dial)
            .and_then(|holding| hold::ring(holding, &id, window, cx));

        let button = button.when(self.ended_early.words.is_some(), |button| {
            // It is there before it says anything, or nobody hears it change.
            let hint = ElementId::Name(format!("{id}-hint").into());
            button.child(
                LiveRegion::new(hint, said.clone().unwrap_or_default())
                    .absolute()
                    .size_0()
                    .overflow_hidden(),
            )
        });
        let shown = keyboard || said.is_some();
        let button = match tip {
            Some(tip) => tip.attach(button, id.clone(), shown, window, cx),
            None => button,
        };
        let button = button
            .group(group)
            .track_focus(&focus)
            .tab_stop(tab_stop)
            .when_some(self.area, gpui::InteractiveElement::window_control_area)
            .when(armed, |b| {
                let outside = state.clone();
                let escape = state.clone();
                on_plates(red)
                    .on(b)
                    .on_mouse_down_out(move |_, _, cx| {
                        outside.update(cx, |s, cx| {
                            s.guard.disarm();
                            cx.notify();
                        });
                    })
                    .on_key_down(move |event, _, cx| {
                        if event.keystroke.key == "escape" {
                            escape.update(cx, |s, cx| {
                                s.guard.disarm();
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
            })
            .when(cut.is_some(), |button| {
                let is_down = |down: bool| {
                    let state = state.clone();
                    move |cx: &mut App| {
                        state.update(cx, |state, cx| {
                            state.held = down;
                            cx.notify();
                        });
                    }
                };
                let (press, release, release_out) = (is_down(true), is_down(false), is_down(false));
                button
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| press(cx))
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| release(cx))
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release_out(cx))
            })
            .when_some(self.trim.hover, |button, hover| {
                button.on_hover(move |hovered, window, cx| hover(hovered, window, cx))
            })
            .hover(move |style| {
                let style = on_plates(over).on(style);
                if matches!(kind, Kind::Link) && steps.is_none() && !close && !armed {
                    style.underline()
                } else {
                    style
                }
            })
            .focus_visible(move |style| {
                let edge = Look {
                    line: Some(edge),
                    ..Look::default()
                };
                // Among quiet edges the line round it is enough.
                let style = if unlined { style } else { style.underline() };
                let mut style = on_plates(edge).on(style);
                if let Some(custom) = &focus_style {
                    gpui::Refineable::refine(&mut style, custom.as_ref());
                }
                style
            })
            .active(move |style| {
                let mut style = on_plates(held).on(style);
                if let Some(held) = &held_style {
                    gpui::Refineable::refine(&mut style, held);
                }
                style
            });
        let (time, run) = match action {
            Action::Hold(time, run) => (time, run),
            Action::Click(action) => {
                return button
                    .cursor_pointer()
                    .on_click(move |event, window, cx| {
                        if self.confirm.is_some() {
                            if event.click_count() > 1 {
                                return;
                            }
                            focus.focus(window, cx);
                            let confirmed = state.update(cx, |s, cx| {
                                cx.notify();
                                s.guard.press(armed, self.label.clone())
                            });
                            if !confirmed {
                                return;
                            }
                        }
                        #[cfg(feature = "test-support")]
                        crate::test::ControlTrace::activated(&trace_id, window, cx);
                        action(event, window, cx);
                    })
                    .into_any_element();
            }
        };
        // The ring stands in for the pointer, so the pointer takes no hand.
        let holding = holding.expect("a button that holds made its hold's state above");
        hold::listen(
            button,
            &holding,
            time,
            run,
            self.ended_early.listener,
            id.to_string().into(),
        )
        .children(ring)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, ThemeMode};
    use gpui::{
        AppContext as _, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
        PlatformInput, Render, TestAppContext, VisualTestContext, point, size,
    };
    use gpui::{Role, div};
    use std::collections::BTreeSet;

    /// An icon that does nothing for now.
    struct Off;

    impl Render for Off {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let button = Button::icon_only("off", IconName::Plus, "Add a row");
            let button = button.disabled(true).on_click(|_, _, _| unreachable!());
            div().p(px(40.)).child(button)
        }
    }

    #[gpui::test]
    fn a_disabled_button_does_nothing_and_still_tells_its_name(cx: &mut TestAppContext) {
        let (_, mut window) = test::open(cx, |_, _| Off);
        let at = window.debug_bounds("off").expect("it is drawn").center();
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.run_until_parked();
        assert!(
            window.debug_bounds("tip").is_some(),
            "nobody knows the icon"
        );
        window.simulate_click(at, Modifiers::none());
    }

    #[gpui::test]
    fn a_command_inherits_only_what_it_did_not_set(cx: &mut TestAppContext) {
        use crate::space::Space;
        use crate::theme::Fill;

        cx.update(|cx| {
            let app = StyleSheet::default()
                .primary(ButtonStyle::default().fill(Fill::Plate).hover(Fill::Panel))
                .command(ButtonStyle::default().fill(Fill::Accent));
            app.install(cx);
            let section = StyleSheet::default().primary(
                ButtonStyle::default()
                    .hover(Fill::Accent)
                    .icon(Space::Inset),
            );
            section.within(cx, |cx| {
                let button = Button::new("one")
                    .primary()
                    .appearance(ButtonStyle::default().icon(Space::Section))
                    .appearance(ButtonStyle::default().pressed(Fill::Panel2));
                assert_eq!(
                    button.appearance_in(cx),
                    ButtonStyle::default()
                        .fill(Fill::Plate)
                        .hover(Fill::Accent)
                        .pressed(Fill::Panel2)
                        .icon(Space::Section)
                );
                let line = Button::new("line").appearance_in(cx);
                assert_eq!(line.hover, Some(Fill::Panel2));
                // An action's ink is always supplied by the surface it is on.
                for mode in ThemeMode::ALL {
                    let theme = Theme::new(&Scheme::SASEON, mode);
                    let hover = Look::hover(Kind::Line, &theme).filled(line.hover, &theme);
                    assert_eq!(hover.words, Some(theme.ink()));
                    assert_eq!(hover.fill, Some(theme.panel2()));
                }
            });
            assert_eq!(StyleSheet::current(cx), app);
            StyleSheet::default().install(cx);
            assert_eq!(
                Button::new("two").primary().appearance_in(cx),
                ButtonStyle::default()
            );
        });
    }

    #[gpui::test]
    fn style_overrides_leave_the_state_of_special_commands_alone(cx: &mut TestAppContext) {
        use crate::theme::Fill;
        cx.update(|cx| {
            let style = ButtonStyle::default()
                .fill(Fill::Accent)
                .hover(Fill::Success);
            StyleSheet::default()
                .command(style)
                .primary(style)
                .install(cx);
            for protected in [
                Button::new("delete").danger(),
                Button::new("confirm").primary().guarded("Sure?"),
                Button::new("choice").selected(true),
                Button::dial("run", IconName::Power, "Run"),
            ] {
                assert_eq!(
                    protected.appearance(style).appearance_in(cx),
                    ButtonStyle::default()
                );
            }
        });
    }

    #[derive(Default)]
    struct Probe(usize);

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("primary")
                        .label("Apply")
                        .primary()
                        .on_click(count()),
                )
                .child(Button::new("line").label("Edit").on_click(count()))
                .child(
                    Button::new("ghost")
                        .label("Undo")
                        .ghost()
                        .icon(IconName::Undo)
                        .on_click(count()),
                )
                .child(
                    Button::new("disabled")
                        .label("Locked")
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn only_enabled_buttons_activate(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let ids = ["primary", "line", "ghost", "disabled"];
        for (step, id) in ids.iter().enumerate() {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            insta::assert_snapshot!(
                format!("structure_{id}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(&mut window, &ids)
                )
            );
            window.simulate_click(at, Modifiers::none());
            assert_eq!(
                probe.read_with(&window, |probe, _| probe.0),
                (step + 1).min(3)
            );
        }
        window.update(Window::focus_next);
        window.run_until_parked();
        for key in ["enter", "space"] {
            // GPUI's keystroke helper simulates only key-down. Activation happens on release.
            window.simulate_keystrokes(key);
            window.update(|window, cx| {
                window.dispatch_event(
                    PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse(key)
                            .expect("Enter and Space are key names"),
                    }),
                    cx,
                );
            });
        }
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 5);
    }

    /// What the behaviour layer records of each button: its role and name, whether it has the focus and whether it is
    /// disabled (#59).
    #[gpui::test]
    fn the_behaviour_layer_reads_each_button(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, cx) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let find = |window: &mut VisualTestContext, id: &'static str| {
            window.update(|window, _| window.find(id))
        };
        let line = find(&mut window, "line");
        assert_eq!(line.role(), Some(Role::Button));
        assert_eq!(line.label(), Some("Edit"), "its words name it");
        assert_eq!(line.disabled(), None);
        assert_eq!(line.focused(), Some(false));
        let locked = find(&mut window, "disabled");
        assert_eq!(locked.disabled(), Some(true));
        assert_eq!(locked.focused(), None, "it takes no focus");
        // Tab goes through the three that can be used and passes the disabled one by.
        for id in ["primary", "line", "ghost", "primary"] {
            window.update(Window::focus_next);
            window.run_until_parked();
            assert_eq!(find(&mut window, id).focused(), Some(true), "{id}");
        }
    }

    struct Roles;

    impl Render for Roles {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(4.))
                .child(
                    Button::new("chosen")
                        .label("Library")
                        .selected(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("menu")
                        .label("More")
                        .aria_expanded(false)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn a_button_tells_its_role_and_state(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_roles, cx) = cx.add_window_view(|_, _| Roles);
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let chosen = window.update(|window, _| window.find("chosen"));
        assert_eq!(chosen.role(), Some(Role::Button));
        assert_eq!(chosen.selected(), Some(true));
        let menu = window.update(|window, _| window.find("menu"));
        assert_eq!(menu.expanded(), Some(false));
    }

    /// A host that shares a plain focus handle with its button, as a view does to focus the button later.
    struct SharedProbe(FocusHandle);

    impl Render for SharedProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(4.))
                .child(Button::new("first").label("First").on_click(|_, _, _| {}))
                .child(
                    Button::new("shared")
                        .label("Shared")
                        .track_focus(&self.0)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn a_shared_focus_keeps_the_button_in_the_tab_order(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, cx| SharedProbe(cx.focus_handle()));
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        window.update(Window::focus_next);
        window.update(Window::focus_next);
        window.run_until_parked();
        let shared = probe.read_with(&window, |probe, _| probe.0.clone());
        assert!(window.update(|window, _| shared.is_focused(window)));
        window.update(Window::focus_next);
        assert!(!window.update(|window, _| shared.is_focused(window)));
    }

    #[derive(Default)]
    struct GuardProbe {
        count: usize,
        disabled: bool,
    }

    impl Render for GuardProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(
                    Button::new("remove")
                        .label("Remove")
                        .guarded("Confirm")
                        .disabled(self.disabled)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify();
                        })),
                )
                .child(
                    Button::icon_only("close", IconName::Close, "Close")
                        .ghost()
                        .window_control(WindowControlArea::Close)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    #[gpui::test]
    fn guard_requires_a_separate_activation_and_cancels_on_blur_or_disable(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (view, window) = cx.add_window_view(|_, _| GuardProbe::default());
        window.run_until_parked();
        let position = point(px(18.), px(18.));
        let activate = |window: &mut VisualTestContext| {
            window.simulate_click(position, Modifiers::none());
            window.run_until_parked();
        };
        activate(window);
        assert!(test::a11y_tree(window).contains("Confirm"));
        window.simulate_event(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        window.simulate_event(gpui::MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        window.update(Window::focus_next);
        window.run_until_parked();
        assert!(!test::a11y_tree(window).contains("Confirm"));
        activate(window);
        for disabled in [true, false] {
            view.update_in(window, |view, _, cx| {
                view.disabled = disabled;
                cx.notify();
            });
            window.run_until_parked();
        }
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 0);
        activate(window);
        assert_eq!(view.read_with(window, |v, _| v.count), 1);
    }

    /// A button has one variant, the last it is given, as in GPUI Kit, and `outline()` is a modifier wherever it stands.
    /// The CHANGELOG's silent changes rest on this: an old chain is the variant it ends in.
    #[test]
    fn the_last_variant_given_is_the_one_a_button_has() {
        let button = || Button::new("delete").label("Delete");
        let danger = (Kind::Plate, Some(crate::theme::Role::Error));

        // `.danger()` alone is filled, where it was outlined; outlined is `.outline()`, before or after it.
        assert_eq!(button().danger().kind(), danger);
        assert_eq!(
            button().danger().outline().kind(),
            (Kind::Line, Some(crate::theme::Role::Error))
        );
        assert_eq!(
            button().outline().danger().kind(),
            (Kind::Line, Some(crate::theme::Role::Error))
        );

        // `.ghost().danger()` is the one danger variant, filled, where it was a red ghost: that is `.danger_ghost()`.
        assert_eq!(button().ghost().danger().variant, ButtonVariant::Danger);
        assert_eq!(button().ghost().danger().kind(), danger);
        assert_eq!(
            button().danger_ghost().kind(),
            (Kind::Ghost, Some(crate::theme::Role::Error))
        );

        // A variant given after `.danger()` takes the red away.
        assert_eq!(button().danger().primary().kind(), (Kind::Primary, None));
        assert_eq!(button().danger().plate().kind(), (Kind::Plate, None));
        assert_eq!(button().danger().ghost().kind(), (Kind::Ghost, None));

        // One given before it is gone: `.primary().danger()` and `.plate().danger()` are `.danger()`.
        assert_eq!(button().primary().danger().kind(), danger);
        assert_eq!(button().plate().danger().kind(), danger);

        // `outline()` changes no other variant.
        assert_eq!(button().outline().kind(), (Kind::Line, None));
        assert_eq!(button().primary().outline().kind(), (Kind::Primary, None));
        assert_eq!(button().plate().outline().kind(), (Kind::Plate, None));
        assert_eq!(button().ghost().outline().kind(), (Kind::Ghost, None));
        assert_eq!(
            button().danger_ghost().outline().kind(),
            (Kind::Ghost, Some(crate::theme::Role::Error))
        );
    }

    #[test]
    fn armed_and_close_hover_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(160.), px(100.)),
                |_, cx| cx.new(|_| GuardProbe::default()),
                |window, cx| {
                    let position = point(px(15.), px(15.));
                    window.dispatch_event(
                        PlatformInput::MouseDown(MouseDownEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseUp(gpui::MouseUpEvent {
                            position,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: point(px(18.), px(62.)),
                            ..Default::default()
                        }),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("guard_{name}"), frame);
        }
    }

    /// A guard armed from the keyboard, Tab then Space: its line takes the colour of its words, so it shows on the fill
    /// as the ink does not in dark.
    #[test]
    fn a_guard_armed_by_the_keyboard_keeps_its_line_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let mut scene = SceneTest::new(Assets);
            scene.app().update(|cx| cx.set_global(theme));
            let frame = scene.draw_after(
                size(px(160.), px(100.)),
                |_, cx| cx.new(|_| GuardProbe::default()),
                |window, cx| {
                    window.focus_next(cx);
                    let space = gpui::Keystroke::parse("space").expect("a key GPUI knows");
                    window.dispatch_keystroke(space.clone(), cx);
                    window.dispatch_event(
                        PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: space }),
                        cx,
                    );
                },
            );
            // The armed button is a plate: its fill, and its line round it.
            let at_corner = |drawn_as: &str| {
                frame.lines().find_map(|line| {
                    let words: Vec<&str> = line.split_whitespace().collect();
                    (words.len() >= 5
                        && words[0] == "path"
                        && words[2] == "0,0"
                        && words[4] == drawn_as)
                        .then(|| words[1].to_owned())
                })
            };
            let fill = theme.danger(Danger::Fill);
            assert_eq!(
                at_corner("corners"),
                Some(test::hex(fill)),
                "{name}: armed\n{frame}"
            );
            assert_eq!(
                at_corner("edges"),
                Some(test::hex(theme.onplate())),
                "{name}: the line takes the words' colour\n{frame}"
            );
            assert!(test::contrast(theme.onplate(), fill) >= 3., "{name}");
            insta::assert_snapshot!(format!("guard_keyboard_{name}"), frame);
        }
    }

    #[test]
    fn button_states_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, y) in [
                ("idle", 170.),
                ("primary", 15.),
                ("line", 55.),
                ("ghost", 95.),
                ("disabled", 135.),
                ("pressed", 15.),
            ] {
                let frame = scene.draw_after(
                    size(px(140.), px(180.)),
                    |_, cx| cx.new(|_| Probe::default()),
                    |window, cx| {
                        let position = point(px(10.), px(y));
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position,
                                ..Default::default()
                            }),
                            cx,
                        );
                        if state == "pressed" {
                            window.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_{name}"), frames);
        }
    }

    /// A button painted each way a button is, with corners cut or square.
    struct CutProbe {
        cut: bool,
    }

    impl Render for CutProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let button = |id: &'static str, label: &'static str, cut: Cut| {
                Button::new(id)
                    .label(label)
                    .cut(if self.cut { cut } else { Cut::default() })
                    .on_click(|_, _, _| {})
            };
            let corner = Cut::bottom_right(9.);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(button("line", "Edit", corner))
                .child(button("primary", "Apply", Cut::top_right_and_bottom_left(9.)).primary())
                .child(button("ghost", "Undo", corner).ghost())
                .child(button("danger", "Remove", corner).danger().outline())
                .child(button("disabled", "Save", corner).disabled(true))
        }
    }

    /// What the pointer does to one of the buttons.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Touch {
        Away,
        Over,
        Held,
        LetGo,
    }

    fn cut_scene(look: ThemeMode, cut: bool, row: usize, touch: Touch) -> String {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
        scene.draw_after(
            size(px(140.), px(240.)),
            move |_, cx| cx.new(|_| CutProbe { cut }),
            move |window, cx| {
                let position = match touch {
                    Touch::Away => point(px(130.), px(230.)),
                    _ => point(px(10.), px(40. * row as f32 + 15.)),
                };
                let mut send = |event| window.dispatch_event(event, cx);
                send(PlatformInput::MouseMove(MouseMoveEvent {
                    position,
                    ..Default::default()
                }));
                if matches!(touch, Touch::Held | Touch::LetGo) {
                    send(PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }));
                }
                if touch == Touch::LetGo {
                    send(PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }));
                }
            },
        )
    }

    /// The colours of the fill, the line and the words of the button in `row`: the last of each that is drawn there, as
    /// one over another hides it.
    fn colours_in(frame: &str, row: usize) -> [Option<String>; 3] {
        let mut colours = [const { None }; 3];
        let top = row * 40;
        for line in frame.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [kind, colour, at, size, rest @ ..] = &words[..] else {
                continue;
            };
            let place = match (*kind, rest.first()) {
                ("path", Some(&"corners")) if *at == format!("0,{top}") => 0,
                ("path", Some(&"edges")) if *at == format!("0,{top}") => 1,
                ("quad", _) if *at == format!("0,{top}") && size.ends_with("x36") => 0,
                ("quad", _) if *at == format!("0,{top}") && size.ends_with("x1") => 1,
                ("text", _) if *at == format!("17,{}", top + 17) => 2,
                _ => continue,
            };
            // What is wholly clear is not seen.
            let seen =
                (!(colour.len() == 9 && colour.ends_with("00"))).then(|| (*colour).to_owned());
            // A plate draws no line of its fill's own colour.
            if place == 0 && *kind == "path" {
                colours[1].clone_from(&seen);
            }
            colours[place] = seen;
        }
        colours
    }

    /// In every state a button with cut corners has the colours it has when it is square, and nothing of it is a
    /// rectangle.
    #[test]
    fn a_cut_button_is_painted_as_a_square_one_along_its_cut() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut frames = String::new();
            for (row, id) in ["line", "primary", "ghost", "danger", "disabled"]
                .into_iter()
                .enumerate()
            {
                for touch in [Touch::Away, Touch::Over, Touch::Held, Touch::LetGo] {
                    let frame = cut_scene(look, true, row, touch);
                    let state = format!("{id}, {touch:?}");
                    assert!(!frame.contains("quad"), "{state}\n{frame}");
                    assert_eq!(
                        colours_in(&frame, row),
                        colours_in(&cut_scene(look, false, row, touch), row),
                        "{state}\n{frame}"
                    );
                    if id == "line" {
                        frames.push_str(&state);
                        frames.push('\n');
                        frames.push_str(&frame);
                    }
                }
            }
            insta::assert_snapshot!(format!("scene_cut_{name}"), frames);
        }
    }

    /// The ring goes along the cut, and the line takes the colour it has on a square button.
    #[test]
    fn a_cut_button_has_its_ring_along_the_cut() {
        let mut scene = SceneTest::new(Assets);
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        scene.app().update(|cx| cx.set_global(theme));
        let frame = scene.draw_after(
            size(px(140.), px(240.)),
            |_, cx| cx.new(|_| CutProbe { cut: true }),
            |window, cx| {
                // To the second: the ring round the first goes past the window's edge.
                for _ in 0..2 {
                    let tab = gpui::Keystroke::parse("tab").expect("a key GPUI knows");
                    window.dispatch_keystroke(tab, cx);
                }
            },
        );
        let ring = test::hex(theme.ring());
        let ring = frame.lines().find(|line| line.contains(&ring));
        // A square one has 17 edges, and this one two corners cut.
        assert!(
            ring.is_some_and(|ring| ring.ends_with("edges 25")),
            "{frame}"
        );
        assert_eq!(colours_in(&frame, 1)[1], Some(test::hex(theme.ink())));
    }

    /// The trigger of an open menu: chosen, with its icon, its words and its caret.
    struct Trigger;

    impl Render for Trigger {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().p(px(8.)).child(
                Button::new("trigger")
                    .label("Sort")
                    .icon(IconName::Folder)
                    .dropdown_caret(true)
                    .selected(true)
                    .on_click(|_, _, _| {}),
            )
        }
    }

    /// The caret has the icon's colour at rest, under the pointer and held down.
    #[test]
    fn a_caret_follows_the_icon_through_the_states() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, x) in [("idle", 300.), ("hover", 20.), ("held", 20.)] {
                let frame = scene.draw_after(
                    size(px(320.), px(60.)),
                    |_, cx| cx.new(|_| Trigger),
                    |window, cx| {
                        let position = point(px(x), px(20.));
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position,
                                ..Default::default()
                            }),
                            cx,
                        );
                        if state == "held" {
                            window.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("caret_{name}"), frames);
        }
    }

    /// A plate button, a small one with its own name, and a small icon button with its tip over it.
    #[derive(Default)]
    struct SizeProbe(usize);

    impl Render for SizeProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .p(px(8.))
                .child(Button::new("plate").label("Keep").plate().on_click(count()))
                .child(
                    Button::new("small")
                        .label("3")
                        .small()
                        .icon(IconName::Folder)
                        .accessibility_label("In three folders")
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("small-icon", IconName::Play, "Play")
                        .small()
                        .ghost()
                        .tooltip_placement(Placement::Top)
                        .on_click(count()),
                )
        }
    }

    #[gpui::test]
    fn plate_and_small_buttons_keep_their_names_and_sizes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| SizeProbe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        let ids = ["plate", "small", "small-icon", "tip"];
        let mut last = None;
        for id in ["plate", "small", "small-icon"] {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
            last = Some(at);
        }
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 3);
        // The press put the small icon button's tip away; it comes again with the pointer, over the button.
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_none(), "pressed, no tip");
        window.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        window.simulate_mouse_move(
            last.expect("the small icon button was clicked"),
            None,
            Modifiers::none(),
        );
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_sizes",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &ids)
            )
        );
        assert_eq!(
            window
                .debug_bounds("small")
                .map(|b| f32::from(b.size.height)),
            Some(28.)
        );
        assert_eq!(
            window
                .debug_bounds("small-icon")
                .map(|b| (f32::from(b.size.width), f32::from(b.size.height))),
            Some((28., 28.))
        );
        let (icon, tip) = (
            window.debug_bounds("small-icon").expect("drawn"),
            window.debug_bounds("tip").expect("the tip shows"),
        );
        assert!(
            tip.bottom() <= icon.top(),
            "the tip floats over: {tip:?} {icon:?}"
        );
        // Enter on the focused plate button activates it.
        window.update(Window::focus_next);
        window.run_until_parked();
        window.simulate_keystrokes("enter");
        window.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: gpui::Keystroke::parse("enter").expect("Enter is a key name"),
                }),
                cx,
            );
        });
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 4);
    }

    /// Commands that destroy, a row each, 40px apart: labelled, icon only, ghost, primary, plate, guarded, a choice off
    /// and one on, and one disabled.
    #[derive(Default)]
    struct DangerProbe(usize);

    impl Render for DangerProbe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let count = || cx.listener(|this, _: &ClickEvent, _, _| this.0 += 1);
            let choice = |id, on| {
                Button::new(id)
                    .label("Replace")
                    .icon(IconName::Trash)
                    .selected(on)
                    .danger()
                    .outline()
            };
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("remove")
                        .label("Remove")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("trash", IconName::Trash, "Remove")
                        .danger()
                        .outline()
                        .on_click(count()),
                )
                .child(
                    Button::icon_only("ghost-trash", IconName::Trash, "Delete")
                        .danger_ghost()
                        .on_click(count()),
                )
                .child(Button::new("end").label("End").danger().on_click(count()))
                .child(
                    // The variant given last is the one, as in GPUI Kit.
                    Button::new("clear")
                        .label("Clear")
                        .plate()
                        .danger()
                        .on_click(count()),
                )
                .child(
                    Button::new("guarded")
                        .label("Forget")
                        .danger()
                        .outline()
                        .guarded("Confirm")
                        .on_click(count()),
                )
                .child(choice("replace-off", false).on_click(count()))
                .child(choice("replace-on", true).on_click(count()))
                .child(
                    Button::new("dimmed")
                        .label("Remove")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .disabled(true)
                        .on_click(count()),
                )
        }
    }

    const DANGER_IDS: [&str; 9] = [
        "remove",
        "trash",
        "ghost-trash",
        "end",
        "clear",
        "guarded",
        "replace-off",
        "replace-on",
        "dimmed",
    ];

    /// Where the row of `id` starts in the danger probe.
    fn danger_row(id: &str) -> f32 {
        let place = DANGER_IDS
            .iter()
            .position(|each| *each == id)
            .expect("a button of the probe");
        #[expect(clippy::cast_precision_loss, reason = "nine rows")]
        let place = place as f32;
        place * 40.
    }

    /// Commands that destroy and cannot be used, a row each, 40px apart: filled, outlined and a ghost, each disabled,
    /// and a filled one with nothing to do. They have no red: each is drawn as its kind is, the filled one on the
    /// plate.
    struct DangerOffProbe;

    impl Render for DangerOffProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(4.))
                .child(
                    Button::new("off-filled")
                        .label("Delete")
                        .icon(IconName::Trash)
                        .danger()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("off-outlined")
                        .label("Delete")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::icon_only("off-ghost", IconName::Trash, "Delete")
                        .danger_ghost()
                        .disabled(true)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("inert-filled")
                        .label("Delete")
                        .danger()
                        .disabled(true),
                )
        }
    }

    const DANGER_OFF_IDS: [&str; 4] = ["off-filled", "off-outlined", "off-ghost", "inert-filled"];

    #[gpui::test]
    fn a_danger_button_that_cannot_be_used_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, cx) = cx.add_window_view(|_, _| DangerOffProbe);
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_danger_off",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &DANGER_OFF_IDS)
            )
        );
    }

    #[gpui::test]
    fn a_danger_button_acts_and_is_read_as_any_other(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, cx) = cx.add_window_view(|_, _| DangerProbe::default());
        let mut window: VisualTestContext = cx.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_danger",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &DANGER_IDS)
            )
        );
        for id in DANGER_IDS.into_iter().filter(|id| *id != "guarded") {
            let at = window
                .debug_bounds(id)
                .expect("each button is drawn")
                .center();
            window.simulate_click(at, Modifiers::none());
        }
        assert_eq!(
            probe.read_with(&window, |probe, _| probe.0),
            7,
            "all but the disabled one"
        );
        // Guarded, it asks first.
        let at = window
            .debug_bounds("guarded")
            .expect("the guarded button is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(test::a11y_tree(&mut window).contains("Confirm"));
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 7);
        window.simulate_click(at, Modifiers::none());
        assert_eq!(probe.read_with(&window, |probe, _| probe.0), 8);
    }

    /// What a scene test does to the danger probe before it draws.
    #[derive(Clone, Copy)]
    enum Input {
        /// The pointer off every button.
        Idle,
        /// The pointer on a button.
        Hover(&'static str),
        /// A button pressed and held.
        Hold(&'static str),
        /// A button pressed and let go, and the pointer off it again: a guard armed by the pointer.
        Arm(&'static str),
        /// Tab so many times; with `true`, Space then, which arms a guard.
        Keys(usize, bool),
    }

    /// The point in the middle of the row of `id`'s left part, which every button of its row covers.
    fn danger_point(id: &str) -> gpui::Point<gpui::Pixels> {
        point(px(10.), px(danger_row(id) + 18.))
    }

    fn mouse(window: &mut Window, cx: &mut App, at: gpui::Point<gpui::Pixels>, down: Option<bool>) {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: at,
                ..Default::default()
            }),
            cx,
        );
        if let Some(down) = down {
            let event = if down {
                PlatformInput::MouseDown(MouseDownEvent {
                    position: at,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                })
            } else {
                PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position: at,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                })
            };
            window.dispatch_event(event, cx);
        }
    }

    impl Input {
        fn apply(self, window: &mut Window, cx: &mut App) {
            let away = point(px(155.), px(358.));
            match self {
                Self::Idle => mouse(window, cx, away, None),
                Self::Hover(id) => mouse(window, cx, danger_point(id), None),
                Self::Hold(id) => mouse(window, cx, danger_point(id), Some(true)),
                Self::Arm(id) => {
                    mouse(window, cx, danger_point(id), Some(true));
                    mouse(window, cx, danger_point(id), Some(false));
                    mouse(window, cx, away, None);
                }
                Self::Keys(tabs, space) => {
                    for _ in 0..tabs {
                        window.focus_next(cx);
                    }
                    let key = if space { "space" } else { "shift" };
                    let keystroke = gpui::Keystroke::parse(key).expect("a key GPUI knows");
                    // A key, so the focus shows as the keyboard's; Space presses on its way up.
                    window.dispatch_keystroke(keystroke.clone(), cx);
                    window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
                }
            }
        }
    }

    /// Each state the danger probe is drawn in. The keyboard's stops are the rows in order, the disabled one left out.
    const DANGER_STATES: [(&str, Input); 20] = [
        ("idle", Input::Idle),
        ("remove hover", Input::Hover("remove")),
        ("trash hover", Input::Hover("trash")),
        ("ghost hover", Input::Hover("ghost-trash")),
        ("end hover", Input::Hover("end")),
        ("clear hover", Input::Hover("clear")),
        ("replace-off hover", Input::Hover("replace-off")),
        ("replace-on hover", Input::Hover("replace-on")),
        ("dimmed hover", Input::Hover("dimmed")),
        ("remove held", Input::Hold("remove")),
        ("end held", Input::Hold("end")),
        ("clear held", Input::Hold("clear")),
        ("replace-off held", Input::Hold("replace-off")),
        ("replace-on held", Input::Hold("replace-on")),
        ("remove keyboard", Input::Keys(1, false)),
        ("end keyboard", Input::Keys(4, false)),
        ("replace-off keyboard", Input::Keys(7, false)),
        ("replace-on keyboard", Input::Keys(8, false)),
        ("guarded armed by the keyboard", Input::Keys(6, true)),
        ("guarded armed", Input::Arm("guarded")),
    ];

    /// The danger probe drawn in each state, in `look`.
    fn danger_frames(look: ThemeMode) -> Vec<(&'static str, String)> {
        DANGER_STATES
            .into_iter()
            .map(|(state, input)| {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
                let frame = scene.draw_after(
                    size(px(160.), px(360.)),
                    |_, cx| cx.new(|_| DangerProbe::default()),
                    move |window, cx| input.apply(window, cx),
                );
                (state, frame)
            })
            .collect()
    }

    /// How a row of the danger probe is painted in a scene: the button's fill and its top line, where it has them, and
    /// the colours of its words and icon.
    #[derive(Debug, PartialEq)]
    struct Painted {
        fill: Option<String>,
        line: Option<String>,
        words: BTreeSet<String>,
    }

    fn painted(frame: &str, id: &str) -> Painted {
        painted_row(frame, danger_row(id))
    }

    /// How the row that starts at `top` is painted.
    fn painted_row(frame: &str, top: f32) -> Painted {
        // Each line of the scene: what, colour, x,y, the height, and of a path whether it is a fill (its corners) or a
        // line.
        type Drawn<'a> = (&'a str, &'a str, f32, f32, f32, Option<&'a str>);
        let drawn: Vec<Drawn> = frame
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let (what, colour) = (words.next()?, words.next()?);
                let (x, y) = words.next()?.split_once(',')?;
                let (_, h) = words.next()?.split_once('x')?;
                Some((
                    what,
                    colour,
                    x.parse().ok()?,
                    y.parse().ok()?,
                    h.parse().ok()?,
                    words.next(),
                ))
            })
            .collect();
        let at_corner = |kind: &str, drawn_as: Option<&str>, height: f32| {
            drawn
                .iter()
                .rfind(|(what, _, x, y, h, how)| {
                    *what == kind
                        && (kind == "quad" || *how == drawn_as)
                        && x.abs() < 0.5
                        && (y - top).abs() < 0.5
                        && (h - height).abs() < 0.5
                })
                .map(|(_, colour, ..)| (*colour).to_owned())
        };
        // A plate draws no line of its fill's own colour.
        let plate = at_corner("path", Some("corners"), 36.);
        Painted {
            fill: at_corner("quad", None, 36.).or_else(|| plate.clone()),
            line: at_corner("quad", None, 1.)
                .or_else(|| at_corner("path", Some("edges"), 36.))
                .or(plate),
            words: drawn
                .iter()
                .filter(|(what, _, _, y, ..)| {
                    matches!(*what, "icon" | "text") && (top..top + 36.).contains(y)
                })
                .map(|(_, colour, ..)| (*colour).to_owned())
                .collect(),
        }
    }

    fn paint(fill: Option<&str>, line: Option<&str>, words: &str) -> Painted {
        Painted {
            fill: fill.map(str::to_owned),
            line: line.map(str::to_owned),
            words: BTreeSet::from([words.to_owned()]),
        }
    }

    #[test]
    fn a_danger_button_is_red_at_rest_steps_when_used_and_plain_when_disabled() {
        for look in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let hex = |colour| test::hex(colour);
            let (tone, fill, lit, held) = (
                hex(theme.danger(Danger::Tone)),
                hex(theme.danger(Danger::Fill)),
                hex(theme.danger(Danger::Lit)),
                hex(theme.danger(Danger::Held)),
            );
            let (panel, panel2, ground, ink, onplate) = (
                hex(theme.panel()),
                hex(theme.panel2()),
                hex(theme.ground()),
                hex(theme.ink()),
                hex(theme.onplate()),
            );
            let frames: std::collections::BTreeMap<_, _> =
                danger_frames(look).into_iter().collect();
            let at = |state: &str, id: &str| painted(&frames[state], id);
            let outlined = paint(Some(&panel), Some(&tone), &tone);
            let filled = paint(Some(&fill), Some(&fill), &onplate);
            for id in ["remove", "trash", "guarded", "replace-off"] {
                assert_eq!(at("idle", id), outlined, "{look:?} {id} at rest");
            }
            assert_eq!(
                at("idle", "ghost-trash"),
                paint(None, None, &tone),
                "{look:?} ghost at rest"
            );
            for id in ["end", "clear", "replace-on"] {
                assert_eq!(at("idle", id), filled, "{look:?} {id} at rest");
            }
            // Outlined, it fills under the pointer and darkens toward the ink held down.
            for (state, id) in [
                ("remove hover", "remove"),
                ("trash hover", "trash"),
                ("ghost hover", "ghost-trash"),
            ] {
                assert_eq!(
                    at(state, id),
                    paint(Some(&fill), Some(&ink), &onplate),
                    "{look:?} {state}"
                );
            }
            assert_eq!(
                at("remove held", "remove"),
                paint(Some(&held), Some(&held), &onplate)
            );
            // Filled, it takes a step under the pointer and another held down: three fills.
            for id in ["end", "clear", "replace-on"] {
                assert_eq!(
                    at(&format!("{id} hover"), id),
                    paint(Some(&lit), Some(&ink), &onplate),
                    "{look:?} {id} under the pointer"
                );
                assert_eq!(
                    at(&format!("{id} held"), id),
                    paint(Some(&held), Some(&held), &onplate),
                    "{look:?} {id} held"
                );
            }
            assert_eq!(
                BTreeSet::from([&fill, &lit, &held]).len(),
                3,
                "{look:?}: three steps"
            );
            // A choice that is off never fills: it steps off the panel instead, red.
            assert_eq!(
                at("replace-off hover", "replace-off"),
                paint(Some(&panel2), Some(&tone), &tone)
            );
            assert_eq!(
                at("replace-off held", "replace-off"),
                paint(Some(&ground), Some(&tone), &tone)
            );
            // Off and on differ in every state.
            for (off_state, on_state) in [
                ("idle", "idle"),
                ("replace-off hover", "replace-on hover"),
                ("replace-off held", "replace-on held"),
                ("replace-off keyboard", "replace-on keyboard"),
            ] {
                let (off, on) = (at(off_state, "replace-off"), at(on_state, "replace-on"));
                assert!(
                    off.fill != on.fill && off.words != on.words,
                    "{look:?} {off_state}: {off:?} against {on_state}: {on:?}"
                );
            }
            // With the keyboard on it: red where it is outlined, its words' colour on a fill, so the line shows.
            assert_eq!(at("remove keyboard", "remove"), outlined);
            assert_eq!(at("replace-off keyboard", "replace-off"), outlined);
            let keyboard_filled = paint(Some(&fill), Some(&onplate), &onplate);
            assert_eq!(at("end keyboard", "end"), keyboard_filled);
            assert_eq!(at("replace-on keyboard", "replace-on"), keyboard_filled);
            let armed = at("guarded armed by the keyboard", "guarded");
            assert_eq!(armed.fill.as_ref(), Some(&fill));
            assert_eq!(
                armed.line.as_ref(),
                Some(&onplate),
                "{look:?}: the armed line shows"
            );
            assert!(test::contrast(theme.onplate(), theme.danger(Danger::Fill)) >= 3.);
            assert_eq!(at("guarded armed", "guarded").fill.as_ref(), Some(&fill));
            // Disabled, no red at rest or under the pointer.
            for state in ["idle", "dimmed hover"] {
                let dimmed = at(state, "dimmed");
                let colours = dimmed
                    .fill
                    .iter()
                    .chain(dimmed.line.iter())
                    .chain(dimmed.words.iter());
                for colour in colours {
                    for red in [&tone, &fill, &lit, &held] {
                        assert!(
                            !colour.starts_with(red.as_str()),
                            "{look:?} {state}: {dimmed:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn danger_buttons_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut frames = String::new();
            for (state, frame) in danger_frames(look) {
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_danger_{name}"), frames);
        }
    }

    /// The probe of danger buttons that cannot be used, drawn in `look`.
    fn danger_off_frame(look: ThemeMode) -> String {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
        scene.draw(size(px(160.), px(160.)), |_, cx| cx.new(|_| DangerOffProbe))
    }

    #[test]
    fn danger_buttons_that_cannot_be_used_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            insta::assert_snapshot!(format!("scene_danger_off_{name}"), danger_off_frame(look));
        }
    }

    /// A filled danger button that cannot be used is the plate, whatever variant it had before: GPUI Kit's one variant
    /// leaves no accent under it. An outlined one keeps its line and a ghost stays bare, none of them red.
    #[test]
    fn a_danger_button_that_cannot_be_used_is_drawn_as_its_kind_without_red() {
        for look in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = Theme::new(&Scheme::SASEON, look);
            let hex = |colour| test::hex(colour);
            let frame = danger_off_frame(look);
            let row = |at: usize| {
                #[expect(clippy::cast_precision_loss, reason = "four rows")]
                let top = at as f32 * 40.;
                painted_row(&frame, top)
            };
            let starts = |colour: &Option<String>, with: Hsla| {
                colour
                    .as_ref()
                    .is_some_and(|colour| colour.starts_with(&hex(with)))
            };
            for (at, id) in [(0, "off-filled"), (3, "inert-filled")] {
                let filled = row(at);
                assert!(
                    starts(&filled.fill, theme.plate()),
                    "{look:?} {id}: {filled:?}"
                );
                assert!(!starts(&filled.fill, theme.accent()), "{look:?} {id}");
            }
            let outlined = row(1);
            assert!(
                starts(&outlined.line, theme.ink()),
                "{look:?}: {outlined:?}"
            );
            assert_eq!(row(2).fill, None, "{look:?}: the ghost has no fill");
            let reds = [Danger::Tone, Danger::Fill, Danger::Lit, Danger::Held]
                .map(|red| hex(theme.danger(red)));
            for at in 0..4 {
                let drawn = row(at);
                for colour in drawn
                    .fill
                    .iter()
                    .chain(drawn.line.iter())
                    .chain(drawn.words.iter())
                {
                    assert!(
                        reds.iter().all(|red| !colour.starts_with(red.as_str())),
                        "{look:?} row {at}: {drawn:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn plate_and_small_buttons_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let mut frames = String::new();
            for (state, y) in [("idle", 130.), ("plate hover", 26.), ("small hover", 62.)] {
                let frame = scene.draw_after(
                    size(px(140.), px(140.)),
                    |_, cx| cx.new(|_| SizeProbe::default()),
                    |window, cx| {
                        window.dispatch_event(
                            PlatformInput::MouseMove(MouseMoveEvent {
                                position: point(px(14.), px(y)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    },
                );
                frames.push_str(state);
                frames.push('\n');
                frames.push_str(&frame);
            }
            insta::assert_snapshot!(format!("scene_sizes_{name}"), frames);
        }
    }

    /// GPUI Kit's shape: words from `label`, a square button from an icon alone, and the app's style laid over it.
    mod kit_shape {
        use gpui::{
            Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
        };

        use super::super::{Button, ButtonVariants as _};
        use crate::icon::IconName;
        use crate::theme::ActiveTheme as _;

        struct Probe;

        impl Probe {
            fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                Self
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(8.))
                    .bg(cx.theme().ground())
                    .child(Button::new("save").label("Save").primary())
                    .child(Button::new("add").icon(IconName::Plus).ghost())
                    .child(Button::new("tip").icon(IconName::Plus).tooltip("Add a row"))
                    .child(Button::new("wide").label("Wide").w_full())
            }
        }

        crate::test::states!(Probe::new, (240., 200.), ["save", "add", "tip", "wide"]);

        /// The pointer coming onto a button and leaving it is heard, as GPUI Kit's `on_hover` hears it.
        #[gpui::test]
        fn on_hover_hears_the_pointer_come_and_go(cx: &mut gpui::TestAppContext) {
            use std::cell::RefCell;
            use std::rc::Rc;

            use gpui::{Modifiers, point};

            cx.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
            });
            let heard = Rc::new(RefCell::new(Vec::new()));
            let log = heard.clone();
            let (_, mut window) = crate::test::open(cx, move |_, _| Hover(log));
            let at = window.debug_bounds("hover").expect("drawn").center();
            window.simulate_mouse_move(at, None, Modifiers::none());
            window.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::none());
            window.run_until_parked();
            assert_eq!(*heard.borrow(), vec![true, false]);
        }

        struct Hover(std::rc::Rc<std::cell::RefCell<Vec<bool>>>);

        impl Render for Hover {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let log = self.0.clone();
                div().size_full().p(px(8.)).child(
                    Button::new("hover")
                        .label("Hover")
                        .on_hover(move |hovered, _, _| log.borrow_mut().push(*hovered)),
                )
            }
        }

        /// GPUI Kit's icons of a button: a spinner and a progress circle as they are, and a glyph made from SVG
        /// bytes, drawn in the button's ink as saseon's own.
        mod icons {
            use gpui::{
                Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
            };

            use super::super::super::Button;
            use crate::icon::Icon;
            use crate::progress_circle::ProgressCircle;
            use crate::spinner::Spinner;
            use crate::theme::ActiveTheme as _;

            struct Probe;

            impl Probe {
                fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                    Self
                }
            }

            impl Render for Probe {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    let drawn = Icon::default().data(
                        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4h16v16H4z"/></svg>"#,
                    );
                    div()
                        .size_full()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(8.))
                        .p(px(8.))
                        .bg(cx.theme().ground())
                        .child(
                            Button::new("fetching")
                                .label("Fetching")
                                .icon(Spinner::new()),
                        )
                        .child(
                            Button::new("upload")
                                .label("Upload")
                                .icon(ProgressCircle::new("ring").value(40.)),
                        )
                        .child(Button::new("square").label("Square").icon(drawn))
                }
            }

            crate::test::states!(Probe::new, (400., 60.), ["fetching", "upload", "square"]);
        }

        /// GPUI Kit's other variants, a loading one, a compact one and one with a caret.
        mod variants {
            use gpui::{
                Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px,
            };

            use super::super::super::{Button, ButtonCustomVariant, ButtonVariants as _};
            use crate::Sizable as _;
            use crate::theme::ActiveTheme as _;

            struct Probe;

            impl Probe {
                fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                    Self
                }
            }

            impl Render for Probe {
                fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                    let custom = ButtonCustomVariant::new(cx)
                        .color(cx.theme().signal())
                        .foreground(cx.theme().signal())
                        .hover(cx.theme().signal().opacity(0.1))
                        .active(cx.theme().signal().opacity(0.2));
                    div()
                        .size_full()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(8.))
                        .p(px(8.))
                        .bg(cx.theme().ground())
                        .child(Button::new("secondary").label("Secondary").secondary())
                        .child(Button::new("info").label("Info").info())
                        .child(Button::new("success").label("Success").success())
                        .child(Button::new("warning").label("Warning").warning().outline())
                        .child(Button::new("link").label("Link").link())
                        .child(Button::new("text").label("Text").text())
                        .child(Button::new("custom").label("Custom").custom(custom))
                        .child(
                            Button::new("loading")
                                .label("Saving")
                                .primary()
                                .loading(true),
                        )
                        .child(Button::new("compact").label("Compact").compact().small())
                        .child(Button::new("caret").label("More").dropdown_caret(true))
                }
            }

            crate::test::states!(
                Probe::new,
                (400., 200.),
                [
                    "secondary",
                    "info",
                    "success",
                    "warning",
                    "link",
                    "text",
                    "custom",
                    "loading",
                    "compact",
                    "caret"
                ]
            );

            /// The words of a toned button on the panel, on `panel2` under the pointer, and the words on its fills,
            /// for every role a variant tones it in, and a link's words on the panel: in every scheme and look.
            #[test]
            fn the_toned_variants_read() {
                use crate::test::{self, Need, Pair};
                use crate::theme::{Role, Scheme, Shade, Theme, ThemeMode};

                for scheme in Scheme::ALL {
                    for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
                        let theme = Theme::new(scheme, look);
                        let mut pairs = vec![Pair::new(
                            "a link on the panel",
                            theme.signal(),
                            theme.panel(),
                            Need::Text,
                        )];
                        for (role, what) in [
                            (Role::Error, "danger"),
                            (Role::Secondary, "info"),
                            (Role::Success, "success"),
                            (Role::Warning, "warning"),
                        ] {
                            let tone = theme.pair(role, Shade::S800, Shade::S400);
                            pairs.push(Pair::new(
                                format!("{what}: words on the panel").leak(),
                                tone,
                                theme.panel(),
                                Need::Text,
                            ));
                            pairs.push(Pair::new(
                                format!("{what}: words on panel2").leak(),
                                tone,
                                theme.panel2(),
                                Need::Text,
                            ));
                            for (shades, fill) in [
                                ((Shade::S800, Shade::S200), "its fill"),
                                ((Shade::S700, Shade::S400), "its fill lit"),
                                ((Shade::S950, Shade::S50), "its fill held"),
                            ] {
                                pairs.push(Pair::new(
                                    format!("{what}: words on {fill}").leak(),
                                    theme.onplate(),
                                    theme.pair(role, shades.0, shades.1),
                                    Need::Text,
                                ));
                            }
                        }
                        insta::assert_snapshot!(
                            format!("button_tones_{}_{name}", scheme.name()),
                            test::contrast_table(&pairs)
                        );
                        let under: Vec<&str> = pairs
                            .iter()
                            .filter(|pair| !pair.passes())
                            .map(Pair::what)
                            .collect();
                        assert!(under.is_empty(), "{} {name}: {under:?}", scheme.name());
                    }
                }
            }
        }
    }
}
