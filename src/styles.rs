//! Styles supplied by an app. Install a sheet once, put another round a group with
//! [`StyleSheet::scope`], or give one command its own [`ButtonStyle`]. Each layer
//! supplies just the properties it names. A style contains no events or focus state.
//!
//! A colour scheme is independent of the shape of a part. Combine a scope with
//! [`crate::theme::in_scheme`] or [`crate::theme::in_mode`] for local colours.
//!
//! ```
//! use saseon::button::{Button, ButtonVariants as _};
//! use saseon::styles::{ButtonStyle, Preset};
//! use saseon::theme::{Fill, Scheme, in_scheme};
//!
//! let style = Preset::Industrial.sheet().primary(ButtonStyle::default().hover(Fill::Plate));
//! let connect = Button::new("connect").primary().label("Connect");
//! let panel = in_scheme(&Scheme::SILSEON, style.scope(connect));
//! ```

use crate::draw::Chamfer;
use crate::space::Space;
use crate::text::Step;
#[cfg(feature = "parts")]
use crate::theme::Tone;
use crate::theme::{Fill, InMode};
use gpui::{App, Global, IntoElement};

/// A filled panel or command. Round keys and the window keep their own outline.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// A cut at the top right.
    Cut(Chamfer),
    /// A square corner.
    Square,
    /// A radius on the spacing scale.
    Rounded(Space),
    /// A radius in pixels.
    Radius(u8),
}

/// How a switch, a checkbox and a radio are made. The three of one kind are one family; which one an app has is its choice,
/// for all of it or for a region ([`StyleSheet::controls`]).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Controls {
    /// A dark case with a cell lit in it, as on an instrument. A switch is marked with a ring for off and a bar for on.
    #[default]
    Instrument,
    /// A block in an ink line, which stands out over a hard shadow while it is on and goes in while it is pressed.
    Block,
    /// Round and full.
    Round,
}

/// One family of edges for a window's controls, rows, panels and board pieces.
/// A locally specified corner still takes precedence. An actual dial stays round.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corners {
    /// Saseon's diagonal on the top right of a fill. Outlined commands are square.
    #[default]
    Cut,
    /// Straight sides, including on filled controls.
    Square,
    /// Small radii on controls, larger ones on panels.
    Rounded,
    /// Tight radii, as on the controls and sheets of a desktop: 6px on controls, 8px on rows and what floats, 10px on
    /// dialogs.
    Soft,
}

impl Corners {
    /// The edge at a given scale. An outline without a fill has no cut.
    pub(crate) fn at(self, scale: Chamfer, filled: bool) -> Corner {
        match self {
            Self::Cut if filled => Corner::Cut(scale),
            Self::Rounded => Corner::Rounded(match scale {
                Chamfer::Key => Space::Near,
                Chamfer::Row => Space::Gap,
                _ => Space::Inset,
            }),
            Self::Soft => Corner::Radius(match scale {
                Chamfer::Key => 6,
                Chamfer::Row => 8,
                _ => 10,
            }),
            Self::Square | Self::Cut => Corner::Square,
        }
    }
}

// A sheet is sparse. Never let the default of an inner sheet erase an outer choice.
macro_rules! properties {
    ($(#[$doc:meta])* $name:ident { $($(#[$note:meta])* $field:ident: $ty:ty),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $name {
            $(pub(crate) $field: Option<$ty>,)*
        }
        impl $name {
            $(
                $(#[$note])*
                #[must_use]
                pub const fn $field(mut self, value: $ty) -> Self {
                    self.$field = Some(value);
                    self
                }
            )*
            pub(crate) fn over(self, parent: Self) -> Self {
                Self { $($field: self.$field.or(parent.$field),)* }
            }
        }
    }
}

properties! {
    /// A command's face. Fills include the matching ink for both its icon and its label.
    /// The keyboard ring, destructive commands, confirmation and disabled state stay with the control.
    ButtonStyle {
        /// Its face at rest.
        fill: Fill,
        /// Its face under the pointer.
        hover: Fill,
        /// Its face while held.
        pressed: Fill,
        /// The outline, unless the button or its group sets one.
        corner: Corner,
        /// The step for the words of the command.
        label: Step,
        /// Icon side on the spacing scale, bounded by the height of the button.
        icon: Space,
        /// Space between the icon and label.
        gap: Space,
        /// Horizontal padding for a button with words.
        padding: Space,
    }
}

#[cfg(feature = "parts")]
properties! {
    /// The shape and space of a panel. The panel still names its own fill.
    PlateStyle {
        /// The shape of its corners.
        corner: Corner,
        /// The space inside it.
        padding: Space,
        /// The space between its children.
        gap: Space,
    }
}

#[cfg(feature = "parts")]
properties! {
    /// The three lines of type in a reading. Units align to the baseline of the figures.
    ReadoutStyle {
        /// The label above the value.
        label: Step,
        /// The value, unless its size was given explicitly.
        value: Step,
        /// Its unit and age.
        unit: Step,
        /// Ink of a current value. Old and absent values stay muted.
        tone: Tone,
        /// Space between label and value.
        gap: Space,
    }
}

#[cfg(feature = "parts")]
properties! {
    /// Defaults for instruments and rows. Explicit choices on the parts take priority.
    Instruments {
        /// The board and shelf, unless given their own variant.
        board: crate::board::BoardVariant,
        /// Lit strokes below the limit. The warning still uses the warning token.
        meter: Tone,
        /// The step of a lamp's words.
        lamp: Step,
        /// Space between a lamp and its words.
        lamp_gap: Space,
        /// Use the tall status bar.
        large_status: bool,
        /// Use the large strip of facts.
        large_strip: bool,
    }
}

/// The part defaults of one app or one region. An empty sheet inherits everything.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleSheet {
    corners: Option<Corners>,
    controls: Option<Controls>,
    pub(crate) outline_selection: Option<bool>,
    pub(crate) command: ButtonStyle,
    pub(crate) primary: ButtonStyle,
    pub(crate) large_rows: Option<bool>,
    #[cfg(feature = "parts")]
    pub(crate) plate: PlateStyle,
    #[cfg(feature = "parts")]
    pub(crate) readout: ReadoutStyle,
    #[cfg(feature = "parts")]
    pub(crate) instruments: Instruments,
}

impl StyleSheet {
    /// Mark selected list items and vertical tabs with an outline on the panel.
    #[must_use]
    pub const fn outline_selection(mut self, enabled: bool) -> Self {
        self.outline_selection = Some(enabled);
        self
    }

    /// Give commands, choices, panels and the things on a board the same edges.
    #[must_use]
    pub const fn corners(mut self, corners: Corners) -> Self {
        self.corners = Some(corners);
        self
    }

    /// Make switches, checkboxes and radios in one of saseon's ways.
    #[must_use]
    pub const fn controls(mut self, controls: Controls) -> Self {
        self.controls = Some(controls);
        self
    }

    pub(crate) fn made(self) -> Controls {
        self.controls.unwrap_or_default()
    }

    pub(crate) fn corner(self, scale: Chamfer, filled: bool) -> Corner {
        self.corners.unwrap_or_default().at(scale, filled)
    }

    /// The board variant supplied by this sheet, if any.
    #[cfg(feature = "parts")]
    pub const fn board_variant(self) -> Option<crate::board::BoardVariant> {
        self.instruments.board
    }

    /// Defaults for ordinary outlined commands.
    #[must_use]
    pub fn command(mut self, style: ButtonStyle) -> Self {
        self.command = style.over(self.command);
        self
    }

    /// Defaults for primary commands.
    #[must_use]
    pub fn primary(mut self, style: ButtonStyle) -> Self {
        self.primary = style.over(self.primary);
        self
    }

    /// Give list items the height for a name and a second line.
    #[must_use]
    pub const fn large_rows(mut self, large: bool) -> Self {
        self.large_rows = Some(large);
        self
    }

    /// Defaults for filled panels.
    #[cfg(feature = "parts")]
    #[must_use]
    pub fn plate(mut self, style: PlateStyle) -> Self {
        self.plate = style.over(self.plate);
        self
    }

    /// Defaults for readouts.
    #[cfg(feature = "parts")]
    #[must_use]
    pub fn readout(mut self, style: ReadoutStyle) -> Self {
        self.readout = style.over(self.readout);
        self
    }

    /// Defaults for instruments and rows.
    #[cfg(feature = "parts")]
    #[must_use]
    pub fn instruments(mut self, style: Instruments) -> Self {
        self.instruments = style.over(self.instruments);
        self
    }

    /// Takes any property not set here from `parent`.
    #[must_use]
    pub fn over(self, parent: Self) -> Self {
        Self {
            corners: self.corners.or(parent.corners),
            controls: self.controls.or(parent.controls),
            outline_selection: self.outline_selection.or(parent.outline_selection),
            command: self.command.over(parent.command),
            primary: self.primary.over(parent.primary),
            large_rows: self.large_rows.or(parent.large_rows),
            #[cfg(feature = "parts")]
            plate: self.plate.over(parent.plate),
            #[cfg(feature = "parts")]
            readout: self.readout.over(parent.readout),
            #[cfg(feature = "parts")]
            instruments: self.instruments.over(parent.instruments),
        }
    }

    /// Set the defaults for all windows and repaint. Install the empty sheet to reset them.
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }

    /// The sheet in effect where the part is drawn.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Scopes>()
            .and_then(|scopes| scopes.0.last())
            .or_else(|| cx.try_global::<Self>())
            .copied()
            .unwrap_or_default()
    }

    /// Give a whole window, one group or just one part these overrides.
    pub fn scope<E: IntoElement>(self, element: E) -> InMode<E::Element> {
        InMode::styled(self, element.into_element())
    }

    /// Draw a subtree with just this sheet, ignoring the surrounding sheet.
    /// Inner scopes inherit from this one as usual. Use an empty sheet to show
    /// the library defaults beside an app's customised controls.
    pub fn isolated<E: IntoElement>(self, element: E) -> InMode<E::Element> {
        InMode::isolated(self, element.into_element())
    }

    pub(crate) fn within<R>(self, cx: &mut App, draw: impl FnOnce(&mut App) -> R) -> R {
        self.over(Self::current(cx)).alone(cx, draw)
    }

    pub(crate) fn alone<R>(self, cx: &mut App, draw: impl FnOnce(&mut App) -> R) -> R {
        cx.default_global::<Scopes>().0.push(self);
        let result = draw(cx);
        cx.default_global::<Scopes>().0.pop();
        result
    }
}

impl Global for StyleSheet {}

// The stack, like Theme::scope, lives apart so a local change never notifies a global observer.
#[derive(Default)]
struct Scopes(Vec<StyleSheet>);
impl Global for Scopes {}

/// Starting points for an app's own sheet. None chooses a palette.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Preset {
    /// Soft contours, compact readings and a network of living connections.
    Neural,
    /// Cut plates, stencil readings and a dot field.
    Industrial,
    /// Small, square, quiet.
    Minimal,
    /// Rounded surfaces with generous room.
    Fluent,
    /// Square blocks with a strong contrast between neighbouring faces.
    Brutalist,
}

impl Preset {
    /// A sheet that the app can further refine.
    pub fn sheet(self) -> StyleSheet {
        let (corners, face, label, inset) = match self {
            Self::Industrial => (Corners::Cut, Fill::Accent, Step::Value, Space::Inset),
            Self::Minimal => (Corners::Square, Fill::Plate, Step::Label, Space::Near),
            Self::Neural | Self::Fluent => {
                (Corners::Rounded, Fill::Accent, Step::Strong, Space::Inset)
            }
            Self::Brutalist => (Corners::Square, Fill::Plate, Step::Name, Space::Section),
        };
        let primary = ButtonStyle::default()
            .label(label)
            .padding(inset)
            .fill(face)
            .hover(if face == Fill::Plate {
                Fill::Accent
            } else {
                Fill::Plate
            })
            .pressed(Fill::Panel2);
        let command = ButtonStyle::default().label(label).padding(inset);
        let sheet = StyleSheet::default()
            .corners(corners)
            .controls(match self {
                Self::Industrial | Self::Minimal => Controls::Instrument,
                Self::Brutalist => Controls::Block,
                Self::Neural | Self::Fluent => Controls::Round,
            })
            .outline_selection(matches!(self, Self::Industrial | Self::Neural))
            .primary(primary)
            .command(command)
            .large_rows(matches!(self, Self::Industrial | Self::Brutalist));
        #[cfg(feature = "parts")]
        let sheet = self.instruments(sheet, inset);
        sheet
    }

    #[cfg(feature = "parts")]
    fn instruments(self, sheet: StyleSheet, inset: Space) -> StyleSheet {
        use crate::board::BoardVariant;
        let (step, large, board, meter) = match self {
            Self::Neural => (Step::Strong, false, BoardVariant::Neural, Tone::Signal),
            Self::Industrial => (Step::Figure, true, BoardVariant::Dots, Tone::Signal),
            Self::Minimal => (Step::Value, false, BoardVariant::Plates, Tone::Muted),
            Self::Fluent => (Step::Heading, false, BoardVariant::Plates, Tone::Signal),
            Self::Brutalist => (Step::Sign, true, BoardVariant::Plates, Tone::Ink),
        };
        sheet
            .plate(PlateStyle::default().padding(inset))
            .readout(ReadoutStyle::default().value(step))
            .instruments(
                Instruments::default()
                    .meter(meter)
                    .board(board)
                    .lamp(if large { Step::Value } else { Step::Body })
                    .large_status(large || self == Self::Neural)
                    .large_strip(self == Self::Brutalist),
            )
    }
}
