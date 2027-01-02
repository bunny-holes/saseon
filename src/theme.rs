//! The colours and steps of saseon's line language. A [`Scheme`] follows [Skeleton](https://www.skeleton.dev).
//! It has seven roles, each with eleven OKLCH shades and the text colours that go with them.
//! An app can use a built-in scheme or inject its own through [`Scheme::new`].
//! [`Theme`] pairs a scheme's shades into light and dark tokens. The same shades and pairings
//! are used by the web themes in `web/themes/` and `web/line.css`.
//!
//! After [`crate::init`] the behaviour layer under the parts (GPUI Kit's `gpui-base`) draws in the theme too: each time
//! a theme is set it takes its look and its colours, so what that layer draws itself is saseon's, never Kit's.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};
mod appearance;
mod color;
mod form;
pub mod kit;
mod notification;
pub mod palettes;
mod scheme;
#[cfg(feature = "shadcn")]
pub mod shadcn;
pub mod space;
mod step;
mod token;
mod tone;

pub use appearance::{ActiveTheme, Danger, Theme};
pub use color::{Oklch, oklch};
pub use form::{Chamfer, Dot, Edges, Fade, Hatch, Lift, Pace, Stroke};
pub use gpui_base::TypographyTokens;
pub use notification::{NotificationDelivery, NotificationSettings};

/// An application may leave its window's font and rem under its own control.
pub(crate) struct UseTypography;
impl gpui::Global for UseTypography {}

impl Theme {
    /// Set the default font families and sizes for every window and for the
    /// editor. The body size becomes the window's rem unit. This survives
    /// changes of palette and light/dark mode.
    pub fn set_typography(typography: TypographyTokens, cx: &mut App) {
        let active = cx.has_global::<UseTypography>();
        if active && cx.global::<gpui_base::Theme>().tokens.typography == typography {
            return;
        }
        gpui_base::Theme::global_mut(cx).tokens.typography = typography;
        if !active {
            cx.set_global(UseTypography);
        }
        cx.refresh_windows();
    }
}
pub use scheme::{Palette, Role, Scheme, Shade};
pub use space::{Space, unit};
pub(crate) use space::{sized, unit_in};
pub use step::{DISPLAY, MONO, SANS, STENCIL, Step};
pub use token::{Pairing, ThemeMode, Token};
pub use tone::{Color, Fill, Tone};

#[cfg(test)]
mod checks;

/// The theme as the behaviour layer under the parts (GPUI Kit's `gpui-base`) takes it: light or dark. With
/// [`base_colors`], the look and the eighteen colours the layer draws with, each given the token of saseon's that does
/// the same work.
fn base_appearance(theme: &Theme) -> gpui_base::ThemeAppearance {
    match theme.mode() {
        ThemeMode::Light => gpui_base::ThemeAppearance::Light,
        ThemeMode::Dark => gpui_base::ThemeAppearance::Dark,
    }
}

/// The behaviour layer's colours, named as shadcn names them; it draws a few itself (text, a link, a line, the focus
/// ring, a selection) and leaves the rest to the parts drawn on it. The panel is its ground and its raised surface, with
/// the ink on it; a step off the panel, `panel2`, is its quieter fills (secondary, muted, accent: a control under the
/// pointer); `muted` its quieter text; `signal` its primary, which it draws a link in, with the colour of text on those
/// shades; the danger fill its destructive, with `onplate`; `hair` its lines; `ring` its focus ring, as saseon draws
/// one; and `selection`.
fn base_colors(theme: &Theme) -> gpui_base::ColorTokens {
    // Kit's own colours for the look under saseon's, so a colour a later Kit adds is the look's.
    let mut colors = match theme.mode() {
        ThemeMode::Light => gpui_base::ColorTokens::light(),
        ThemeMode::Dark => gpui_base::ColorTokens::dark(),
    };
    colors.background = theme.panel();
    colors.foreground = theme.ink();
    colors.surface = theme.panel();
    colors.surface_foreground = theme.ink();
    colors.primary = theme.signal();
    // An external primary pair can replace the palette shades together.
    colors.primary_foreground = if theme.signal() == theme.accent() {
        theme.onaccent()
    } else {
        theme.on_pair(Role::Primary, Shade::S700, Shade::S400)
    };
    colors.secondary = theme.panel2();
    colors.secondary_foreground = theme.ink();
    colors.muted = theme.panel2();
    colors.muted_foreground = theme.muted();
    colors.accent = theme.panel2();
    colors.accent_foreground = theme.ink();
    colors.destructive = theme.danger(Danger::Fill);
    colors.destructive_foreground = theme.onplate();
    colors.border = theme.hair();
    colors.input = theme.hair();
    colors.ring = theme.ring();
    colors.selection = theme.selection();
    colors
}

/// Hands `theme` to the behaviour layer, which then draws in its look and colours. It changes nothing where the layer
/// has them already, or where [`crate::init`] has not started it.
fn hand_to_base(theme: &Theme, cx: &mut App) {
    gpui_base::TextViewDefaults::new()
        .with_style(crate::text::text_view_style(theme))
        .install(cx);
    #[cfg(feature = "chart")]
    cx.set_global(crate::plot::colors(theme));
    #[cfg(feature = "diff")]
    cx.set_global(crate::diff::theme(theme));
    let (appearance, colors) = (base_appearance(theme), base_colors(theme));
    if !cx.has_global::<gpui_base::Theme>() {
        return;
    }
    #[cfg(feature = "chart")]
    {
        cx.global_mut::<gpui_base::Theme>().plot = crate::plot::motion();
    }
    let base = cx.global::<gpui_base::Theme>();
    if base.appearance == appearance && base.tokens.colors == colors {
        return;
    }
    let base = cx.global_mut::<gpui_base::Theme>();
    base.appearance = appearance;
    base.tokens.colors = colors;
}

/// The defaults used in a subtree. Layout, prepaint and paint visit it separately.
/// Swap with the actual outer defaults so an application override survives the subtree.
struct Defaults {
    theme: Theme,
    appearance: gpui_base::ThemeAppearance,
    colors: gpui_base::ColorTokens,
    text: gpui_base::TextViewDefaults,
    #[cfg(feature = "chart")]
    plot: crate::plot::PlotColors,
    #[cfg(feature = "diff")]
    diff: saseon_kit::diff::DiffTheme,
}

impl Defaults {
    fn new(theme: &Theme) -> Self {
        Self {
            appearance: base_appearance(theme),
            colors: base_colors(theme),
            text: gpui_base::TextViewDefaults::new()
                .with_style(crate::text::text_view_style(theme)),
            #[cfg(feature = "chart")]
            plot: crate::plot::colors(theme),
            #[cfg(feature = "diff")]
            diff: crate::diff::theme(theme),
            theme: *theme,
        }
    }

    fn swap(&mut self, cx: &mut App) {
        use std::mem::swap;
        let base = cx.global_mut::<gpui_base::Theme>();
        swap(&mut self.appearance, &mut base.appearance);
        swap(&mut self.colors, &mut base.tokens.colors);
        swap(&mut self.text, cx.global_mut());
        #[cfg(feature = "chart")]
        swap(&mut self.plot, cx.global_mut());
        #[cfg(feature = "diff")]
        swap(&mut self.diff, cx.global_mut());
    }
}

/// A few recently used fills and looks, shared by controls in this app. Remove an entry
/// during a draw so nesting never holds a borrow of the cache across application code.
#[derive(Default)]
struct ScopedDefaults(std::cell::RefCell<Vec<Defaults>>);

impl gpui::Global for ScopedDefaults {}

impl ScopedDefaults {
    fn take(&self, theme: &Theme) -> Defaults {
        let mut unused = self.0.borrow_mut();
        if let Some(index) = unused
            .iter()
            .rposition(|entry| entry.theme.same_colors(theme))
        {
            unused.swap_remove(index)
        } else {
            Defaults::new(theme)
        }
    }

    fn put(&self, defaults: Defaults) {
        const LIMIT: usize = 8;
        let mut unused = self.0.borrow_mut();
        if unused.len() == LIMIT {
            unused.swap_remove(0);
        }
        unused.push(defaults);
    }
}

/// Keeps the behaviour layer in the app's theme from now on: in the one set now, if any, and in each one set after,
/// however it is set ([`Theme::sync_system_appearance`], [`Theme::change`], or the app's own `set_global`). [`crate::init`] calls it once.
pub(crate) fn keep_base_in_theme(cx: &mut App) {
    // The first window can draw before the theme observer runs. A browser has
    // only the bundled faces, including for inline code and the diff.
    cx.global_mut::<gpui_base::Theme>().tokens.typography.mono = MONO.into();
    // A Kit-style app calls only init before rendering. Preserve an explicit theme and
    // make the first frame use the same scheme in both layers, before observers run.
    let initial = cx.try_global::<Theme>().copied().unwrap_or_else(|| {
        let theme = Theme::new(&Scheme::SASEON, cx.window_appearance().into());
        cx.set_global(theme);
        theme
    });
    hand_to_base(&initial, cx);
    cx.set_global(ScopedDefaults::default());
    cx.observe_global::<Theme>(|cx| {
        if let Some(theme) = cx.try_global::<Theme>().copied() {
            hand_to_base(&theme, cx);
        }
    })
    .detach();
    // GPUI coalesces writes in one update and activates observers at its end. An app may
    // choose another scheme immediately after init, before this observer becomes active.
    cx.defer(move |cx| {
        if let Some(theme) = cx.try_global::<Theme>().copied()
            && theme != initial
        {
            hand_to_base(&theme, cx);
        }
    });
}

/// Draws a subtree with `scheme` in the current light or dark mode. Like [`in_mode`],
/// this affects tokens read while drawing the subtree, including the behaviour layer.
/// Colours read by an app before it builds the subtree are already resolved.
pub fn in_scheme<E: IntoElement>(scheme: &'static Scheme, element: E) -> InMode<E::Element> {
    InMode {
        look: Look::Scheme(scheme),
        element: element.into_element(),
    }
}

/// Draws `element` and everything in it in `mode`, whatever the app's: a player or a picture-in-picture that stays dark
/// in a light window. The scheme stays the app's.
///
/// Every part reads `cx.theme()` while it is laid out and drawn; the wrapper has it be the theme of `mode` for that time
/// ([`Theme::scope`]). So a part inside takes the colours of `mode` at rest, under the pointer and in the commands it
/// runs; one that reads the theme later, outside a frame, finds the app's. The behaviour layer under the parts takes
/// `mode` for that time too. It is no change of the app's theme: what observes that hears nothing.
///
/// ```
/// # use saseon::{IntoElement, ParentElement as _, div};
/// use saseon::theme::{ThemeMode, in_mode};
/// use saseon::button::{Button, ButtonVariants as _};
///
/// # fn view() -> impl IntoElement {
/// div().child(in_mode(ThemeMode::Dark, Button::new("play").label("Play").plate()))
/// # }
/// ```
pub fn in_mode<E: IntoElement>(mode: ThemeMode, element: E) -> InMode<E::Element> {
    InMode {
        look: Look::Mode(mode),
        element: element.into_element(),
    }
}

/// Draws `element` and everything in it as it stands on the plate, in [`Theme::inverted`]: what a chosen row holds. Its
/// words, its lines and its marks keep the contrast they have on the panel. The plate itself is drawn in the app's own
/// theme, as one of saseon's parts or with [`crate::draw::plate`].
///
/// Like [`in_mode`] it reaches what is read while the element is laid out and drawn. A colour the app put on an element
/// before that stays: take it from [`Theme::inverted`] there.
///
/// ```
/// # use saseon::{App, IntoElement, ParentElement as _, Styled as _, div};
/// use saseon::draw::{Chamfer, cut, plate};
/// use saseon::label::Label;
/// use saseon::theme::{ActiveTheme as _, on_plate};
///
/// # fn view(cx: &App) -> impl IntoElement {
/// div()
///     .relative()
///     .child(plate(cut(Chamfer::Row), Some(cx.theme().plate()), None))
///     .child(on_plate(Label::new("Archive").secondary("12 of 80")))
/// # }
/// ```
pub fn on_plate<E: IntoElement>(element: E) -> InMode<E::Element> {
    on_fill(Fill::Plate, element)
}

/// Draws `element` and everything in it as it stands on a box filled with `fill`, in [`Theme::on`]: the lines of a button
/// on the accent are then in the dark ink that reads there. [`crate::plate::Plate`] does it for what it holds.
///
/// ```
/// # use saseon::{App, IntoElement, ParentElement as _, Styled as _, div};
/// use saseon::button::Button;
/// use saseon::theme::{ActiveTheme as _, Fill, on_fill};
///
/// # fn view(cx: &App) -> impl IntoElement {
/// div()
///     .bg(cx.theme().accent())
///     .child(on_fill(Fill::Accent, Button::new("stop").label("Stop")))
/// # }
/// ```
pub fn on_fill<E: IntoElement>(fill: Fill, element: E) -> InMode<E::Element> {
    InMode {
        look: Look::On(fill),
        element: element.into_element(),
    }
}

/// Draws `element`, a box that floats over the window, as the window is drawn: the menu a button on a chosen row opens
/// does not stand on the row's plate.
pub(crate) fn floats<E: IntoElement>(element: E) -> InMode<E::Element> {
    InMode {
        look: Look::Floating,
        element: element.into_element(),
    }
}

/// Runs `make`, which makes a box that floats over the window, with the theme [`floats`] draws it in.
pub(crate) fn making_floating<C: std::borrow::BorrowMut<App>, R>(
    cx: &mut C,
    make: impl FnOnce(&mut C) -> R,
) -> R {
    let app: &App = std::borrow::Borrow::borrow(&*cx);
    let theme = *app.theme();
    let floating = theme.floating();
    if floating == theme {
        make(cx)
    } else {
        floating.scope(cx, make)
    }
}

/// `element` as it stands on the plate while it is `chosen`, and as it is while it is not.
pub(crate) fn turned(chosen: bool, element: impl IntoElement) -> AnyElement {
    if chosen {
        on_plate(element).into_any_element()
    } else {
        element.into_any_element()
    }
}

/// Runs `make`, which makes what a thing holds, with the theme it will be drawn in as `cx.theme()`: the one turned over
/// while the thing is `chosen`. An app's delegate then takes the right colours for a chosen row without being told.
pub(crate) fn making<C: std::borrow::BorrowMut<App>, R>(
    chosen: bool,
    cx: &mut C,
    make: impl FnOnce(&mut C) -> R,
) -> R {
    if chosen {
        let app: &App = std::borrow::Borrow::borrow(&*cx);
        let theme = app.theme().inverted();
        theme.scope(cx, make)
    } else {
        make(cx)
    }
}

/// The look an element is drawn in, by what it is of the one round it.
#[derive(Clone, Copy, Debug)]
enum Look {
    Scheme(&'static Scheme),
    Styles(crate::styles::StyleSheet),
    Isolated(crate::styles::StyleSheet),
    /// Light or dark, whatever is round it.
    Mode(ThemeMode),
    /// That of what stands on this fill of the one round it.
    On(Fill),
    /// The window's, where the one round it is that of a plate.
    Floating,
}

/// An element drawn in a look of its own: see [`in_mode`] and [`on_plate`].
pub struct InMode<E> {
    look: Look,
    element: E,
}

impl<E> InMode<E> {
    pub(crate) fn styled(styles: crate::styles::StyleSheet, element: E) -> Self {
        Self {
            look: Look::Styles(styles),
            element,
        }
    }

    pub(crate) fn isolated(styles: crate::styles::StyleSheet, element: E) -> Self {
        Self {
            look: Look::Isolated(styles),
            element,
        }
    }

    /// Runs `draw` in this look, and puts the one round it back after.
    fn within<R>(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        draw: impl FnOnce(&mut E, &mut Window, &mut App) -> R,
    ) -> R {
        let outer = *cx.theme();
        let inner = match self.look {
            Look::Styles(styles) => {
                return styles.within(cx, |cx| draw(&mut self.element, window, cx));
            }
            Look::Isolated(styles) => {
                return styles.alone(cx, |cx| draw(&mut self.element, window, cx));
            }
            Look::Scheme(scheme) => {
                let mut inner = Theme::new(scheme, outer.mode());
                inner.notification = outer.notification;
                inner.edges = outer.edges;
                inner
            }
            Look::Mode(mode) if mode == outer.mode() => {
                return draw(&mut self.element, window, cx);
            }
            Look::Mode(mode) => {
                let mut inner = Theme::new(outer.scheme(), mode);
                inner.notification = outer.notification;
                inner.edges = outer.edges;
                inner
            }
            Look::On(fill) => match outer.on(fill) {
                same if same.same_colors(&outer) => return draw(&mut self.element, window, cx),
                on => on,
            },
            Look::Floating => match outer.floating() {
                same if same.same_colors(&outer) => return draw(&mut self.element, window, cx),
                floating => floating,
            },
        };
        let Some(cache) = cx.try_global::<ScopedDefaults>() else {
            hand_to_base(&inner, cx);
            let drawn = inner.scope(cx, |cx| draw(&mut self.element, window, cx));
            hand_to_base(&outer, cx);
            return drawn;
        };
        let mut defaults = cache.take(&inner);
        defaults.swap(cx);
        let drawn = inner.scope(cx, |cx| draw(&mut self.element, window, cx));
        defaults.swap(cx);
        cx.global::<ScopedDefaults>().put(defaults);
        drawn
    }
}

impl<E: Element> Element for InMode<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.element.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.element.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.within(window, cx, |element, window, cx| {
            element.request_layout(id, inspector_id, window, cx)
        })
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.within(window, cx, |element, window, cx| {
            element.prepaint(id, inspector_id, bounds, request_layout, window, cx)
        })
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, cx, |element, window, cx| {
            element.paint(
                id,
                inspector_id,
                bounds,
                request_layout,
                prepaint,
                window,
                cx,
            );
        });
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.element.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.element.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut gpui::A11ySubtreeBuilder,
    ) {
        self.element.a11y_synthetic_children(prepaint, builder);
    }
}

#[cfg(test)]
mod in_mode_tests {
    use gpui::{
        AppContext as _, Context, InteractiveElement as _, ParentElement as _, Render, Styled as _,
        TestAppContext, VisualTestContext, div, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::button::Button;
    use crate::button::ButtonVariants as _;
    use crate::styled::ThemeStyled as _;
    use crate::test::{self, SceneTest};

    /// A light window with a dark player in it, and a button after it that is light again.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .fill(Fill::Ground, &theme)
                .child(Button::new("before").label("Before").on_click(|_, _, _| {}))
                .child(in_mode(
                    ThemeMode::Dark,
                    div().id("player").relative().p(px(8.)).child(Player).child(
                        Button::new("play")
                            .label("Play")
                            .plate()
                            .on_click(|_, _, _| {}),
                    ),
                ))
                .child(Button::new("after").label("After").on_click(|_, _, _| {}))
        }
    }

    /// Reads the theme when it renders, as every part does: the player's ground.
    #[derive(gpui::IntoElement)]
    struct Player;

    impl gpui::RenderOnce for Player {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            let theme = *cx.theme();
            div().absolute().inset_0().fill(Fill::Ground, &theme)
        }
    }

    #[test]
    fn a_subtree_draws_dark_in_a_light_window_and_the_rest_stays_light() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let frame = scene.draw(size(px(300.), px(68.)), |_, cx| cx.new(|_| Probe));
        insta::assert_snapshot!("scene_dark_in_light", frame);
        assert_eq!(
            scene.app().update(|cx| cx.theme().mode()),
            ThemeMode::Light,
            "the app's theme is back after the frame"
        );
    }

    /// What the behaviour layer drew in, as each canvas found it while laid out and while drawn.
    type Seen = std::rc::Rc<std::cell::RefCell<Vec<(&'static str, gpui_base::ThemeAppearance)>>>;

    /// A canvas outside a dark subtree and one inside, each writing down the behaviour layer's look as it draws.
    struct BaseProbe {
        seen: Seen,
    }

    impl BaseProbe {
        fn canvas(&self, prepaint: &'static str, paint: &'static str) -> impl IntoElement {
            let (laid, drawn) = (self.seen.clone(), self.seen.clone());
            gpui::canvas(
                move |_, _, cx| {
                    laid.borrow_mut()
                        .push((prepaint, gpui_base::Theme::global(cx).appearance));
                },
                move |_, (), _, cx| {
                    drawn
                        .borrow_mut()
                        .push((paint, gpui_base::Theme::global(cx).appearance));
                },
            )
            .size(px(10.))
        }
    }

    impl Render for BaseProbe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .child(self.canvas("before laid out", "before drawn"))
                .child(in_mode(
                    ThemeMode::Dark,
                    div().child(self.canvas("inside laid out", "inside drawn")),
                ))
                .child(self.canvas("after laid out", "after drawn"))
        }
    }

    #[gpui::test]
    fn the_behaviour_layer_takes_the_subtrees_look_and_the_apps_after(cx: &mut TestAppContext) {
        use gpui_base::ThemeAppearance::{Dark, Light};

        cx.update(crate::init);
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let seen = Seen::default();
        let (_probe, window) = cx.add_window_view({
            let seen = seen.clone();
            move |_, _| BaseProbe { seen }
        });
        window.run_until_parked();
        let mut seen = seen.take();
        seen.sort_unstable_by_key(|(what, _)| *what);
        seen.dedup();
        assert_eq!(
            seen,
            [
                ("after drawn", Light),
                ("after laid out", Light),
                ("before drawn", Light),
                ("before laid out", Light),
                ("inside drawn", Dark),
                ("inside laid out", Dark),
            ]
        );
        let light = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        assert_eq!(
            window.update(|_, cx| {
                let base = gpui_base::Theme::global(cx);
                (base.appearance, base.tokens.colors)
            }),
            (base_appearance(&light), base_colors(&light)),
            "the app's look is back after the frame"
        );
    }

    #[gpui::test]
    fn a_subtree_in_its_own_look_reads_as_before(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure_dark_in_light",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["before", "play", "after"])
            )
        );
    }
}

/// What stands on a chosen row, and what floats over the window from it.
#[cfg(test)]
mod on_plate_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, ParentElement as _, Render, Styled as _, TestAppContext, div, px,
        size,
    };

    use super::*;
    use crate::Sizable as _;
    use crate::assets::Assets;
    use crate::badge::Badge;
    use crate::button::{Button, ButtonVariants as _, Toggle};
    use crate::icon::{Icon, IconName};
    use crate::link::Link;
    use crate::list::ListItem;
    use crate::popover::Popover;
    use crate::styled::ThemeStyled as _;
    use crate::switch::Switch;
    use crate::test::SceneTest;

    /// A row, a chosen one with a control of each kind and an open box, and a chosen one out of reach.
    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(8.))
                .fill(Fill::Ground, &theme)
                .child(ListItem::new("drafts").title("Drafts").meta("Today"))
                .child(
                    ListItem::new("archive")
                        .title("Archive")
                        .meta("Yesterday")
                        .selected(true)
                        .new_mark(true)
                        .leading(Icon::new(IconName::Folder))
                        .suffix(|_, cx| div().text_color(cx.theme().muted()).child("80"))
                        .action(Link::new("open").label("Open").on_click(|_, _, _| {}))
                        .action(
                            Toggle::new("pin")
                                .label("Pin")
                                .checked(true)
                                .on_click(|_, _, _| {}),
                        )
                        .action(Switch::new("on").checked(true).on_click(|_, _, _| {}))
                        .action(Button::new("go").label("Go").small().primary())
                        .action(
                            Popover::new("more")
                                .default_open(true)
                                .trigger(Button::new("more-button").label("More").small())
                                .content(|_, _, cx| {
                                    div()
                                        .text_color(cx.theme().muted())
                                        .child("As the window is")
                                        .child(Button::new("rename").label("Rename").small())
                                }),
                        ),
                )
                .child(
                    ListItem::new("away")
                        .title("Away")
                        .meta("Not here")
                        .offline(true)
                        .selected(true)
                        .action(Badge::new().count(3).child(div().size(px(16.)))),
                )
        }
    }

    #[test]
    fn a_chosen_row_and_what_it_holds_turn_over_but_not_what_floats_from_it() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            insta::assert_snapshot!(
                format!("scene_chosen_{name}"),
                scene.draw(size(px(480.), px(300.)), |_, cx| cx.new(|_| Probe))
            );
        }
    }

    /// The looks parts found as they were made, by where they stand.
    type Found = Rc<RefCell<Vec<(&'static str, Theme)>>>;

    /// Writes down the theme it is made in.
    #[derive(gpui::IntoElement)]
    struct Reader(&'static str, Found);

    impl gpui::RenderOnce for Reader {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            self.1.borrow_mut().push((self.0, *cx.theme()));
            div()
        }
    }

    struct Reading(Found);

    impl Render for Reading {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let found = &self.0;
            div().child(Reader("window", found.clone())).child(on_plate(
                div()
                    .child(Reader("plate", found.clone()))
                    .child(floats(Reader("floating", found.clone())))
                    .child(on_plate(Reader("plate on the plate", found.clone()))),
            ))
        }
    }

    #[gpui::test]
    fn each_part_finds_the_look_it_stands_in(cx: &mut TestAppContext) {
        let light = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        cx.update(|cx| cx.set_global(light));
        let found = Found::default();
        let (_probe, window) = cx.add_window_view({
            let found = found.clone();
            move |_, _| Reading(found)
        });
        window.run_until_parked();
        let found = found.borrow();
        assert_eq!(
            found[..4],
            [
                ("window", light),
                ("plate", light.inverted()),
                ("floating", light),
                ("plate on the plate", light.inverted().inverted()),
            ]
        );
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::test::{self, Need, Pair};

    const LOOKS: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];

    #[test]
    fn every_scheme_and_look_keeps_its_colour_table() {
        for scheme in Scheme::ALL {
            insta::assert_snapshot!(
                format!("palette_{}", scheme.name()),
                test::palette_table(scheme)
            );
            for (look, look_name) in LOOKS {
                insta::assert_snapshot!(
                    format!("tokens_{}_{look_name}", scheme.name()),
                    test::token_table(&Theme::new(scheme, look))
                );
            }
        }
    }

    /// The pairs under what they need, by scheme and look, each with the issue that is to bring it up: none since #10.
    /// A pair that falls under its need fails the test, and so does one of these once it passes.
    const UNDER: [(&str, ThemeMode, &str); 0] = [];

    #[test]
    fn every_pair_the_parts_draw_has_the_contrast_it_needs_or_is_known_not_to() {
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let pairs = test::pairs(&Theme::new(scheme, look));
                insta::assert_snapshot!(
                    format!("contrast_{}_{look_name}", scheme.name()),
                    test::contrast_table(&pairs)
                );
                let under: BTreeSet<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(crate::test::Pair::what)
                    .collect();
                let known: BTreeSet<&str> = UNDER
                    .into_iter()
                    .filter(|(name, known_look, _)| *name == scheme.name() && *known_look == look)
                    .map(|(_, _, what)| what)
                    .collect();
                assert_eq!(
                    under,
                    known,
                    "{} {look_name}: the pairs under what they need",
                    scheme.name()
                );
                // Every part may stand on any fill, as on the panel, and be chosen there.
                for fill in [
                    Fill::Plate,
                    Fill::Accent,
                    Fill::Success,
                    Fill::Warning,
                    Fill::Error,
                ] {
                    let on = Theme::new(scheme, look).on(fill);
                    for (on, what) in [(on, "on"), (on.inverted(), "chosen on")] {
                        // What is chosen holds words and marks, but no board with its cells.
                        let held = |pair: &crate::test::Pair| {
                            what == "on" || !pair.what().contains("cell")
                        };
                        let under: Vec<_> = test::pairs(&on)
                            .into_iter()
                            .filter(|pair| held(pair) && !pair.passes())
                            .collect();
                        assert!(
                            under.is_empty(),
                            "{} {look_name}, {what} {fill:?}:\n{}",
                            scheme.name(),
                            test::contrast_table(&under)
                        );
                    }
                }
            }
        }
    }

    const BASE_TEXT: &str = "foreground on background: the behaviour layer's text";
    const BASE_SURFACE: &str = "surface_foreground on surface: its text on a raised box";
    const BASE_QUIET: &str = "muted_foreground on background: its quieter text";
    const BASE_QUIET_FILL: &str = "muted_foreground on muted: its quieter text on a quieter fill";
    const BASE_LINK: &str = "primary on background: a link";
    const BASE_ON_PRIMARY: &str = "primary_foreground on primary: text on its primary fill";
    const BASE_ON_SECONDARY: &str = "secondary_foreground on secondary: text on its secondary fill";
    const BASE_ON_ACCENT: &str = "accent_foreground on accent: text on a control under the pointer";
    const BASE_ON_DESTRUCTIVE: &str =
        "destructive_foreground on destructive: text on the danger fill";
    const BASE_BORDER: &str = "border on background: its lines";
    const BASE_INPUT: &str = "input on background: the line of a field";
    const BASE_RING: &str = "ring on background: its focus ring";
    const BASE_RING_ON_FILL: &str =
        "ring on accent, secondary and muted (panel2): its focus ring round a quieter fill";
    const BASE_SELECTION: &str = "foreground on selection: chosen text";

    /// The pairs the behaviour layer can draw with the colours it is handed, and what each needs.
    fn base_pairs(colors: &gpui_base::ColorTokens) -> [Pair; 14] {
        let pair = |what, fore, back, need| Pair::new(what, fore, back, need);
        [
            pair(BASE_TEXT, colors.foreground, colors.background, Need::Text),
            pair(
                BASE_SURFACE,
                colors.surface_foreground,
                colors.surface,
                Need::Text,
            ),
            pair(
                BASE_QUIET,
                colors.muted_foreground,
                colors.background,
                Need::Text,
            ),
            pair(
                BASE_QUIET_FILL,
                colors.muted_foreground,
                colors.muted,
                Need::Text,
            ),
            pair(BASE_LINK, colors.primary, colors.background, Need::Text),
            pair(
                BASE_ON_PRIMARY,
                colors.primary_foreground,
                colors.primary,
                Need::Text,
            ),
            pair(
                BASE_ON_SECONDARY,
                colors.secondary_foreground,
                colors.secondary,
                Need::Text,
            ),
            pair(
                BASE_ON_ACCENT,
                colors.accent_foreground,
                colors.accent,
                Need::Text,
            ),
            pair(
                BASE_ON_DESTRUCTIVE,
                colors.destructive_foreground,
                colors.destructive,
                Need::Text,
            ),
            pair(BASE_BORDER, colors.border, colors.background, Need::Graphic),
            pair(BASE_INPUT, colors.input, colors.background, Need::Graphic),
            pair(BASE_RING, colors.ring, colors.background, Need::Graphic),
            pair(BASE_RING_ON_FILL, colors.ring, colors.accent, Need::Graphic),
            pair(
                BASE_SELECTION,
                colors.foreground,
                colors.selection,
                Need::Text,
            ),
        ]
    }

    /// The behaviour layer's colours by the names it gives them, then the contrast of each pair it can draw.
    fn base_table(theme: &Theme) -> String {
        let colors = base_colors(theme);
        let named = [
            ("background", colors.background),
            ("foreground", colors.foreground),
            ("surface", colors.surface),
            ("surface_foreground", colors.surface_foreground),
            ("primary", colors.primary),
            ("primary_foreground", colors.primary_foreground),
            ("secondary", colors.secondary),
            ("secondary_foreground", colors.secondary_foreground),
            ("muted", colors.muted),
            ("muted_foreground", colors.muted_foreground),
            ("accent", colors.accent),
            ("accent_foreground", colors.accent_foreground),
            ("destructive", colors.destructive),
            ("destructive_foreground", colors.destructive_foreground),
            ("border", colors.border),
            ("input", colors.input),
            ("ring", colors.ring),
            ("selection", colors.selection),
        ];
        let appearance = match base_appearance(theme) {
            gpui_base::ThemeAppearance::Light => "light",
            gpui_base::ThemeAppearance::Dark => "dark",
        };
        let lines: Vec<String> = named
            .iter()
            .map(|(name, color)| format!("{name:<24}{}", test::hex(*color)))
            .collect();
        format!(
            "{} {appearance}\n{}\n\n{}",
            theme.scheme().name(),
            lines.join("\n"),
            test::contrast_table(&base_pairs(&colors))
        )
    }

    #[test]
    fn the_behaviour_layer_takes_every_scheme_and_look_with_the_contrast_it_needs() {
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let theme = Theme::new(scheme, look);
                insta::assert_snapshot!(
                    format!("base_{}_{look_name}", scheme.name()),
                    base_table(&theme)
                );
                let under: Vec<&str> = base_pairs(&base_colors(&theme))
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(crate::test::Pair::what)
                    .collect();
                assert!(
                    under.is_empty(),
                    "{} {look_name}: the behaviour layer's pairs under what they need: {under:?}",
                    scheme.name()
                );
                // One focus ring in a window, whichever layer draws it (#59).
                assert_eq!(
                    base_colors(&theme).ring,
                    theme.ring(),
                    "{} {look_name}: the behaviour layer's ring is saseon's",
                    scheme.name()
                );
            }
        }
    }

    /// What the behaviour layer draws in now: its look and its colours.
    fn base_now(cx: &App) -> (gpui_base::ThemeAppearance, gpui_base::ColorTokens) {
        let base = gpui_base::Theme::global(cx);
        (base.appearance, base.tokens.colors)
    }

    /// What it draws in when it has `scheme` in `look`.
    fn base_in(
        scheme: &'static Scheme,
        look: ThemeMode,
    ) -> (gpui_base::ThemeAppearance, gpui_base::ColorTokens) {
        let theme = Theme::new(scheme, look);
        (base_appearance(&theme), base_colors(&theme))
    }

    #[gpui::test]
    fn code_uses_the_bundled_face_before_the_first_theme_notification(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(|cx| {
            crate::init(cx);
            assert_eq!(cx.global::<gpui_base::Theme>().tokens.typography.mono, MONO);
            #[cfg(feature = "diff")]
            assert_eq!(
                cx.global::<saseon_kit::diff::DiffTheme>().mono_font_family,
                MONO
            );
        });
    }

    #[gpui::test]
    fn init_supplies_the_first_theme_and_keeps_an_app_override(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let mode = ThemeMode::from(cx.window_appearance());
            crate::init(cx);
            assert_eq!(cx.theme().scheme().name(), Scheme::SASEON.name());
            assert_eq!(cx.theme().mode(), mode);
            assert_eq!(base_now(cx), base_in(&Scheme::SASEON, mode));
            cx.set_global(Theme::new(&Scheme::SILSEON, ThemeMode::Dark));
            crate::init(cx);
            assert_eq!(cx.theme().scheme().name(), Scheme::SILSEON.name());
            assert_eq!(cx.theme().mode(), ThemeMode::Dark);
        });
        cx.update(|cx| assert_eq!(base_now(cx), base_in(&Scheme::SILSEON, ThemeMode::Dark)));
    }

    #[gpui::test]
    fn the_behaviour_layer_draws_in_each_theme_the_app_sets(cx: &mut gpui::TestAppContext) {
        // A theme set before `init` is handed over as it starts.
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Dark)));
        cx.update(crate::init);
        assert_eq!(
            cx.update(|cx| base_now(cx)),
            base_in(&Scheme::SASEON, ThemeMode::Dark)
        );
        let window = cx.add_empty_window();
        let now = |window: &mut gpui::VisualTestContext| {
            window.run_until_parked();
            window.update(|_, cx| base_now(cx))
        };
        // The test window's look is light.
        window
            .update(|window, cx| Theme::sync_system_appearance(&Scheme::SILSEON, None, window, cx));
        assert_eq!(now(window), base_in(&Scheme::SILSEON, ThemeMode::Light));
        window.update(|window, cx| Theme::change(ThemeMode::Dark, Some(window), cx));
        assert_eq!(now(window), base_in(&Scheme::SILSEON, ThemeMode::Dark));
        // An app, or its test, that sets a theme itself.
        window.update(|_, cx| cx.set_global(Theme::new(&Scheme::GWANGSEON, ThemeMode::Light)));
        assert_eq!(now(window), base_in(&Scheme::GWANGSEON, ThemeMode::Light));
    }
}
