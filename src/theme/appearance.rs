//! The tokens as GPUI draws them: [`Theme`], one scheme's tokens in one look, set as the app's global, and set again as
//! the system's look changes.

use std::borrow::BorrowMut;
use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{App, Global, Hsla, Subscription, Window, WindowId};

use crate::theme::form::Edges;
use crate::theme::notification::NotificationSettings;
use crate::theme::scheme::{Role, Scheme, Shade};
use crate::theme::token::{ThemeMode, Token};
use crate::theme::tone::{Fill, Tone};

/// The colours every part draws with: one scheme's tokens in one look. Set one as a GPUI global, and a new one when the
/// look changes. Each token is read by its accessor ([`Theme::ink`]) or by what it does ([`Theme::tone`],
/// [`Theme::fill`]); [`Theme::pair`] gives the rest of the scheme.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    scheme: &'static Scheme,
    mode: ThemeMode,
    tokens: [Hsla; Token::ALL.len()],
    /// The look of the window under the fill this is the theme on: see [`Theme::on`]. None when it is on none.
    under: Option<ThemeMode>,
    /// Whether it is the theme on a colour, where every mark is drawn in the one for text on it.
    on_colour: bool,
    /// Where the notifications over a window stand, as GPUI Kit's theme keeps it. A new look keeps it.
    pub notification: NotificationSettings,
    /// How loud the edges of boxes and controls are. A scheme says nothing of it, and a new look keeps it.
    pub edges: Edges,
    /// The colour of what floats over the window and of a dialog ([`Self::floating`]), when it is a step nearer than the
    /// panel. None keeps the panel's. A new look needs its own.
    pub raised: Option<Hsla>,
}

impl Global for Theme {}

type Tokens = [Hsla; Token::ALL.len()];

/// Schemes are immutable and live for the program. Remember both looks of the built-ins and
/// leave room for an application palette. Never retain a scoped override or notification settings.
fn tokens(scheme: &'static Scheme, mode: ThemeMode) -> Tokens {
    struct Entry {
        scheme: &'static Scheme,
        mode: ThemeMode,
        colors: Tokens,
    }
    const LIMIT: usize = (Scheme::ALL.len() + 1) * ThemeMode::ALL.len();
    thread_local! {
        static CACHE: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    }
    CACHE.with_borrow_mut(|cache| {
        if let Some(entry) = cache
            .iter()
            .rev()
            .find(|entry| entry.mode == mode && std::ptr::eq(entry.scheme, scheme))
        {
            return entry.colors;
        }
        let colors = Token::ALL.map(|token| scheme.token(token, mode).to_hsla());
        if cache.len() == LIMIT {
            cache.remove(0);
        }
        cache.push(Entry {
            scheme,
            mode,
            colors,
        });
        colors
    })
}

/// One accessor for each token, reading its place in the theme's table.
macro_rules! accessors {
    ($($(#[$doc:meta])* $name:ident => $token:ident,)*) => {
        impl Theme {
            $(
                $(#[$doc])*
                pub const fn $name(&self) -> Hsla {
                    self.tokens[Token::$token as usize]
                }
            )*
        }
    };
}

accessors! {
    /// What lies under the window: the page around it.
    ground => Ground,
    /// The surface of a window and its boxes.
    panel => Panel,
    /// A step off the panel: what a control on the panel fills with under the pointer.
    panel2 => Panel2,
    /// Text and lines that matter: the strongest colour on the panel.
    ink => Ink,
    /// The draft's `--muted` (surface 600 in light, 400 in dark): icons and the text that matters less.
    muted => Muted,
    /// A thin line that divides or edges a box, and a control's line while it is off: surface 500 in both looks, so it
    /// stands 3:1 off the panel in every scheme.
    hair => Hair,
    /// The draft's `--faint`: the line of a box that only says something, quieter than `hair`.
    faint => Faint,
    /// The one colour that calls the eye: what is on, new or this one. What is chosen of several is the plate.
    accent => Accent,
    /// What is chosen, and the filled surface of a notice: the ink colour, so it stands out from the panel.
    plate => Plate,
    /// Text and lines on the plate.
    onplate => OnPlate,
    /// Text and lines on the accent.
    onaccent => OnAccent,
    /// The accent dark enough in light, and light enough in dark, to be read as text on the panel and to stand 3:1 as a
    /// line on `panel2`, where the accent itself is too light: a link, what is under way.
    signal => Signal,
    /// The focus ring, the keyboard's mark round the control it is on: the accent, a step darker in light, so it stands
    /// 3:1 on `panel2` as well as on the panel in every scheme.
    ring => Ring,
    /// What went well, as text or a line on the panel, and the fill of a notice that says so.
    success => Success,
    /// Text and lines on `success`.
    onsuccess => OnSuccess,
    /// What asks for a look, as text or a line on the panel, and the fill of a notice that says so.
    warning => Warning,
    /// Text and lines on `warning`.
    onwarning => OnWarning,
    /// What failed, as text or a line on the panel, and the fill of a notice that says so.
    error => Error,
    /// Text and lines on `error`.
    onerror => OnError,
    /// What is chosen in a text field, behind the ink.
    selection => Selection,
}

/// Black that lets what is under it through, all but `share` of it.
const fn black(share: f32) -> Hsla {
    Hsla {
        h: 0.,
        s: 0.,
        l: 0.,
        a: share,
    }
}

impl Theme {
    /// What covers a filled cell under the pointer while something is being placed, and the scrim under a dialog: black
    /// at 60%, the same in both looks.
    pub const VEIL: Hsla = black(0.6);

    /// The cross drawn on the veil: white, the same in both looks.
    pub const ON_VEIL: Hsla = Hsla {
        h: 0.,
        s: 0.,
        l: 1.,
        a: 1.,
    };

    /// What a floating box casts in light: a clear step down, through which what is under it is still read.
    const SHADOW: Hsla = black(0.15);

    /// What a dialog casts in light, on a page the veil has darkened already.
    const DEEP_SHADOW: Hsla = black(0.35);

    /// What both cast in dark: the panels are near black there, and less would not be seen on them.
    const DARK_SHADOW: Hsla = black(0.6);

    /// The tokens of `scheme` in `mode`, paired the way `web/line.css` pairs them: each takes its first shade in light
    /// and its second in dark ([`Token::pairing`]).
    pub fn new(scheme: &'static Scheme, mode: ThemeMode) -> Self {
        Self {
            scheme,
            mode,
            tokens: tokens(scheme, mode),
            under: None,
            on_colour: false,
            notification: NotificationSettings::default(),
            edges: Edges::default(),
            raised: None,
        }
    }

    /// Compares scoped colours without walking the scheme's palettes or comparing notification settings.
    pub(super) fn same_colors(&self, other: &Self) -> bool {
        std::ptr::eq(self.scheme, other.scheme)
            && self.mode == other.mode
            && self.under == other.under
            && self.on_colour == other.on_colour
            && self.edges == other.edges
            && self.raised == other.raised
            && self.tokens == other.tokens
    }

    /// Changes the app's theme with `edit`, as GPUI Kit's `Theme::update`, and draws every window again.
    pub fn update<R>(cx: &mut App, edit: impl FnOnce(&mut Theme) -> R) -> R {
        let result = edit(cx.global_mut::<Theme>());
        cx.refresh_windows();
        result
    }

    /// The theme of what stands on the plate: the scheme's other look, with this look's plate for its panel. What is
    /// chosen turns over, so its muted words, its lines and its marks are drawn in these and keep the contrast they have
    /// on the panel.
    ///
    /// ```
    /// use saseon::theme::{Scheme, Theme, ThemeMode};
    ///
    /// let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
    /// assert_eq!(theme.inverted().panel(), theme.plate());
    /// assert_eq!(theme.inverted().ink(), theme.onplate());
    /// ```
    #[must_use]
    pub fn inverted(&self) -> Self {
        if self.on_colour {
            return self.on_colour(self.plate(), self.onplate());
        }
        // Among quiet edges the plate is a step of the panel, so what stands on it keeps the look round it.
        if self.is_quiet() {
            let mut stands = *self;
            stands.under = Some(self.under.unwrap_or(self.mode));
            stands.tokens[Token::Panel as usize] = self.plate();
            stands.tokens[Token::Panel2 as usize] = self.hover(self.plate());
            stands.tokens[Token::Ink as usize] = self.onplate();
            return stands;
        }
        let other = match self.mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        let mut inverted = Self {
            under: Some(self.under.unwrap_or(self.mode)),
            notification: self.notification,
            edges: self.edges,
            raised: self.raised,
            ..Self::new(self.scheme, other)
        };
        // An imported palette may not mirror the two modes. Keep precisely
        // the ink supplied for this surface, including on a second inversion.
        inverted.tokens[Token::Panel as usize] = self.plate();
        inverted.tokens[Token::Ink as usize] = self.onplate();
        inverted.tokens[Token::Plate as usize] = self.onplate();
        inverted.tokens[Token::OnPlate as usize] = self.plate();
        inverted
    }

    /// The theme of what stands on a box filled with `fill`. On the plate it is [`Self::inverted`]. On the accent and on
    /// a status colour every word, line and mark is drawn in the colour for text on it, the only one that reads there: the
    /// muted words and the lines nearer to the fill, a filled button turned over. On the panel and the ground it is this
    /// theme.
    ///
    /// ```
    /// use saseon::theme::{Fill, Scheme, Theme, ThemeMode};
    ///
    /// let theme = Theme::new(&Scheme::SASEON, ThemeMode::Dark);
    /// let on = theme.on(Fill::Accent);
    /// assert_eq!((on.panel(), on.ink()), (theme.accent(), theme.onaccent()));
    /// assert_eq!((on.plate(), on.onplate()), (theme.onaccent(), theme.accent()));
    /// ```
    #[must_use]
    pub fn on(&self, fill: Fill) -> Self {
        match fill {
            Fill::Plate => return self.inverted(),
            Fill::Accent | Fill::Success | Fill::Warning | Fill::Error => {}
            _ => return *self,
        }
        let (back, fore) = self.fill(fill);
        self.on_colour(back, fore)
    }

    /// The theme on a box of `back`, all of it drawn from `fore`, the one colour that reads there.
    fn on_colour(&self, back: Hsla, fore: Hsla) -> Self {
        let toward = |share: f32| back.blend(fore.opacity(share));
        // Under the pointer a control steps away from its words, which then stand out more and not less.
        let away = if fore.l < back.l {
            gpui::white()
        } else {
            gpui::black()
        };
        Self {
            under: Some(self.under.unwrap_or(self.mode)),
            on_colour: true,
            tokens: Token::ALL.map(|token| match token {
                Token::Ground
                | Token::Panel
                | Token::OnPlate
                | Token::OnAccent
                | Token::OnSuccess
                | Token::OnWarning
                | Token::OnError => back,
                Token::Panel2 | Token::Selection => back.blend(away.opacity(0.2)),
                // How near to the fill words may be and keep 4.5:1, and a line 3:1, in every scheme.
                Token::Muted => toward(0.95),
                Token::Hair => toward(0.7),
                Token::Faint => toward(0.35),
                _ => fore,
            }),
            ..*self
        }
    }

    /// The theme of what floats over the window: the one round the plate for what stands on one ([`Self::inverted`]),
    /// and this one for the rest. A menu opened from a chosen row is not on the plate, so it looks as any other row's.
    #[must_use]
    pub fn floating(&self) -> Self {
        let mut floating = match self.under {
            Some(mode) => Self {
                notification: self.notification,
                edges: self.edges,
                raised: self.raised,
                ..Self::new(self.scheme, mode)
            },
            None => *self,
        };
        if let Some(raised) = self.raised {
            floating.tokens[Token::Panel as usize] = raised;
            floating.tokens[Token::Panel2 as usize] = raised.blend(floating.ink().opacity(0.07));
            floating.tokens[Token::Hair as usize] = raised.blend(floating.ink().opacity(0.12));
            floating.tokens[Token::Plate as usize] = raised.blend(floating.ink().opacity(0.18));
        }
        floating
    }

    /// Runs `draw` with this theme as `cx.theme()`, and the app's again after: for a part of a window that is made or
    /// drawn in a look of its own. It is no change of the app's theme, so nothing that observes that hears of it.
    ///
    /// `saseon::theme::in_mode` and `on_plate` do it for an element, which is laid out and drawn after it is made.
    pub fn scope<C: BorrowMut<App>, R>(self, cx: &mut C, draw: impl FnOnce(&mut C) -> R) -> R {
        cx.borrow_mut().default_global::<Drawn>().0.push(self);
        let drawn = draw(cx);
        cx.borrow_mut().default_global::<Drawn>().0.pop();
        drawn
    }

    /// The line round a box or a control, as [`Self::edges`] says.
    pub const fn edge(&self) -> Hsla {
        match self.edges {
            Edges::Ink => self.ink(),
            Edges::Quiet => self.hair(),
        }
    }

    /// The line round a field while it has the focus.
    pub(crate) const fn field_edge(&self, focused: bool) -> Hsla {
        match (self.edges, focused) {
            (_, false) => self.hair(),
            (Edges::Ink, true) => self.ink(),
            (Edges::Quiet, true) => self.ring(),
        }
    }

    /// Whether the edges are quiet.
    pub(crate) const fn is_quiet(&self) -> bool {
        matches!(self.edges, Edges::Quiet)
    }

    /// The scheme the tokens are paired out of.
    pub const fn scheme(&self) -> &'static Scheme {
        self.scheme
    }

    /// Which shade of each pair the tokens took.
    pub const fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// The colour of `token` in this theme.
    pub const fn token(&self, token: Token) -> Hsla {
        self.tokens[token as usize]
    }

    /// What a box that floats casts on what is under it: black at 15% in light and at 60% in dark, the same in every
    /// scheme. It falls as far as a [`Lift`](crate::theme::Lift) says, with a hard edge.
    pub const fn shadow(&self) -> Hsla {
        match self.mode {
            ThemeMode::Light => Self::SHADOW,
            ThemeMode::Dark => Self::DARK_SHADOW,
        }
    }

    /// What a dialog casts on the page the veil has darkened: black at 35% in light and at 60% in dark, the same in every
    /// scheme.
    pub const fn deep_shadow(&self) -> Hsla {
        match self.mode {
            ThemeMode::Light => Self::DEEP_SHADOW,
            ThemeMode::Dark => Self::DARK_SHADOW,
        }
    }

    /// Every colour of the theme by name, in the order of [`Token::ALL`], then the four that are the same in every
    /// scheme: `shadow`, `deep_shadow`, `veil` and `on_veil`. What a table of the theme lists.
    pub fn tokens(&self) -> [(&'static str, Hsla); Token::ALL.len() + 4] {
        let mut all = [("", Self::VEIL); Token::ALL.len() + 4];
        for (slot, token) in all.iter_mut().zip(Token::ALL) {
            *slot = (token.name(), self.token(token));
        }
        let extra = [
            ("shadow", self.shadow()),
            ("deep_shadow", self.deep_shadow()),
            ("veil", Self::VEIL),
            ("on_veil", Self::ON_VEIL),
        ];
        all[Token::ALL.len()..].copy_from_slice(&extra);
        all
    }

    /// A colour that follows the look, Skeleton's pairing `--color-{role}-{light}-{dark}`: the `light` shade in light
    /// and the `dark` shade in dark. It is for what no token names, a status for one:
    /// `theme.pair(Role::Error, Shade::S600, Shade::S400)`.
    pub fn pair(&self, role: Role, light: Shade, dark: Shade) -> Hsla {
        self.scheme.color(role, self.pick(light, dark))
    }

    /// The colour of text on [`Theme::pair`] of the same shades: Skeleton's `--color-{role}-contrast-{shade}` for the
    /// shade the look takes.
    pub fn on_pair(&self, role: Role, light: Shade, dark: Shade) -> Hsla {
        self.scheme.contrast(role, self.pick(light, dark))
    }

    const fn pick(&self, light: Shade, dark: Shade) -> Shade {
        match self.mode {
            ThemeMode::Light => light,
            ThemeMode::Dark => dark,
        }
    }

    /// The hover colour of a filled control: a clear step, not a hint. Colour moves toward the ink (darker in light,
    /// lighter in dark); the plate, which is the ink, moves toward the panel instead.
    pub fn hover(&self, color: Hsla) -> Hsla {
        if self.is_quiet() {
            return color.blend(self.ink().opacity(0.1));
        }
        if color == self.plate() {
            // On a colour the plate and its words have less between them to give.
            let share = if self.on_colour { 0.05 } else { 0.22 };
            color.blend(self.panel().opacity(share))
        } else {
            color.blend(self.ink().opacity(0.18))
        }
    }

    /// What a field of dots is drawn in, where nothing stands: the hair at a third. It is a decoration, under the 3:1 a
    /// mark that says something needs, so nothing is told by it alone.
    pub fn field(&self) -> Hsla {
        self.hair().opacity(0.34)
    }

    /// The colour `tone` names in this theme.
    pub const fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Ink => self.ink(),
            Tone::Muted => self.muted(),
            Tone::Hair => self.hair(),
            Tone::Faint => self.faint(),
            Tone::Accent => self.ring(),
            Tone::Signal => self.signal(),
            Tone::Success => self.success(),
            Tone::Warning => self.warning(),
            Tone::Error => self.error(),
            Tone::OnPlate => self.onplate(),
            Tone::OnAccent => self.onaccent(),
            Tone::OnVeil => Self::ON_VEIL,
        }
    }

    /// The colour of `fill` in this theme, and the colour of text on it.
    pub const fn fill(&self, fill: Fill) -> (Hsla, Hsla) {
        match fill {
            Fill::Ground => (self.ground(), self.ink()),
            Fill::Panel => (self.panel(), self.ink()),
            Fill::Panel2 => (self.panel2(), self.ink()),
            Fill::Plate => (self.plate(), self.onplate()),
            Fill::Accent => (self.accent(), self.onaccent()),
            Fill::Success => (self.success(), self.onsuccess()),
            Fill::Warning => (self.warning(), self.onwarning()),
            Fill::Error => (self.error(), self.onerror()),
            Fill::Selection => (self.selection(), self.ink()),
            Fill::Veil => (Self::VEIL, Self::ON_VEIL),
        }
    }
}

/// The colours of a command that destroys, as saseon's danger button draws it: shades of the error role that follow the
/// look, read with [`Theme::danger`]. The words on a fill are `onplate`.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Danger {
    /// The words, icon and line of one that is not filled: error 800 in light and 400 in dark, so they read on the panel,
    /// `panel2` and the ground alike, where `error` (700) is too light on the ground.
    Tone,
    /// The fill: error 800 and 200. An outlined one fills with it under the pointer, a filled one or one that is on at
    /// rest; a guard armed and a close key under the pointer too.
    Fill,
    /// The fill under the pointer, a step toward the panel as the plate's is: error 700 and 400.
    Lit,
    /// The fill held down, toward the ink as a held button's plate is: error 950 and 50.
    Held,
}

impl Theme {
    /// The colour `danger` names in this theme.
    pub fn danger(&self, danger: Danger) -> Hsla {
        match danger {
            // Red does not read on a colour: there it is the fill's own ink, and what a command does is said by its words.
            _ if self.on_colour => self.ink(),
            // Quiet edges go with the scheme's own red, which its words are made for.
            Danger::Tone | Danger::Fill if self.is_quiet() => self.error(),
            Danger::Lit | Danger::Held if self.is_quiet() => self.hover(self.error()),
            Danger::Tone => self.pair(Role::Error, Shade::S800, Shade::S400),
            Danger::Fill => self.pair(Role::Error, Shade::S800, Shade::S200),
            Danger::Lit => self.pair(Role::Error, Shade::S700, Shade::S400),
            Danger::Held => self.pair(Role::Error, Shade::S950, Shade::S50),
        }
    }

    /// The words on the fill of [`Self::danger`].
    pub const fn on_danger(&self) -> Hsla {
        if self.is_quiet() && !self.on_colour {
            self.onerror()
        } else {
            self.onplate()
        }
    }
}

/// The themes parts of a window are drawn in now, over the app's, the last begun at the end: see [`Theme::scope`]. A
/// global of its own, since one that is changed tells whoever observes it, and an app that draws its windows again when
/// its theme changes would do so in every frame.
#[derive(Default)]
struct Drawn(Vec<Theme>);

impl Global for Drawn {}

/// The look the app holds whatever the system's, set by [`Theme::sync_system_appearance`] and [`Theme::change`]; `None`
/// follows the system.
struct Held(Option<ThemeMode>);

impl Global for Held {}

#[derive(Default)]
struct Following(HashMap<WindowId, Subscription>);

impl Global for Following {}

/// Only the window is fixed. A later choice of palette must also apply to windows
/// that were already open when it changed.
fn follow(window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    if !cx.has_global::<Following>() {
        cx.set_global(Following::default());
        cx.on_window_closed(|cx, id| {
            cx.global_mut::<Following>().0.remove(&id);
        })
        .detach();
    }
    if cx.global::<Following>().0.contains_key(&id) {
        return;
    }
    let change = window.observe_window_appearance(|window, cx| {
        let scheme = cx.global::<Theme>().scheme;
        if set_theme(scheme, window, cx) {
            cx.refresh_windows();
        }
    });
    cx.global_mut::<Following>().0.insert(id, change);
}

/// Sets `scheme`'s theme for the look held, or for the window's when none is.
pub(super) fn set_theme(scheme: &'static Scheme, window: &Window, cx: &mut App) -> bool {
    set_theme_in(scheme, window.appearance(), cx)
}

/// Sets `scheme`'s theme for the look held, or else for `appearance`, the system's.
fn set_theme_in(scheme: &'static Scheme, appearance: gpui::WindowAppearance, cx: &mut App) -> bool {
    let mode = cx
        .try_global::<Held>()
        .and_then(|held| held.0)
        .unwrap_or_else(|| appearance.into());
    if let Some(theme) = cx.try_global::<Theme>()
        && theme.mode == mode
        && std::ptr::eq(scheme, theme.scheme)
        && theme.under.is_none()
    {
        return false;
    }
    let notification = cx
        .try_global::<Theme>()
        .map_or_default(|theme| theme.notification);
    cx.set_global(Theme {
        notification,
        ..Theme::new(scheme, mode)
    });
    true
}

/// Setting the theme, by GPUI Kit's names: from the system's look and as it changes, or held in a look of the app's.
impl Theme {
    /// Sets `scheme`'s theme for the window's look now, and again each time the system's look changes, drawing the
    /// window again. `hold` is the look the app holds whatever the system's, `None` to follow the system;
    /// [`Theme::change`] changes it later.
    pub fn sync_system_appearance(
        scheme: &'static Scheme,
        hold: Option<ThemeMode>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if cx.try_global::<Held>().is_none_or(|held| held.0 != hold) {
            cx.set_global(Held(hold));
        }
        Self::set_scheme(scheme, window, cx);
    }

    /// Selects a palette while keeping the current appearance setting. Following
    /// the system continues after a palette change, including in other windows.
    pub fn set_scheme(scheme: &'static Scheme, window: &mut Window, cx: &mut App) {
        follow(window, cx);
        if set_theme(scheme, window, cx) {
            cx.refresh_windows();
        }
    }

    /// Holds `mode` whatever the system's, as GPUI Kit's `Theme::change(mode, window, cx)`, or with `None` lets go so
    /// the theme follows the system's look again (the look of `window` when given, else the app's), and draws every
    /// window again. It keeps the scheme [`Theme::sync_system_appearance`] set, for an app that lets its people choose
    /// light, dark or the system's look while it runs.
    ///
    /// # Panics
    ///
    /// Before a theme has been set.
    pub fn change(mode: impl Into<Option<ThemeMode>>, window: Option<&mut Window>, cx: &mut App) {
        let scheme = cx.global::<Theme>().scheme;
        let mode = mode.into();
        if cx.try_global::<Held>().is_none_or(|held| held.0 != mode) {
            cx.set_global(Held(mode));
        }
        let appearance =
            window.map_or_else(|| cx.window_appearance(), |window| window.appearance());
        if set_theme_in(scheme, appearance, cx) {
            cx.refresh_windows();
        }
    }
}

/// The theme the app has set, read from anywhere the app is: `cx.theme()`. GPUI Kit's name for reading it.
pub trait ActiveTheme {
    /// The theme set as the app's global, or the one of the look a part of a window is drawn in while it is drawn
    /// ([`Theme::scope`]).
    ///
    /// # Panics
    ///
    /// Before the app has set a theme.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    #[inline]
    fn theme(&self) -> &Theme {
        self.try_global::<Drawn>()
            .and_then(|drawn| drawn.0.last())
            .unwrap_or_else(|| self.global::<Theme>())
    }
}
