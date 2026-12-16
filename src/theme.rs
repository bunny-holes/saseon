//! The colours of saseon's line language, in [Skeleton](https://www.skeleton.dev)'s colour system as it is: the crate
//! `saseon-theme`, where every colour is made, re-exported here. A [`Scheme`] is Skeleton's theme: for each of seven
//! roles a palette of eleven OKLCH shades, and the colour text takes on each; an app makes its own with [`Scheme::new`].
//! `web/themes/` writes saseon's schemes in the same numbers. A [`Theme`] is what the parts draw with: tokens paired out
//! of one scheme for light or for dark, the way `web/line.css` pairs them, so light and dark are two looks of one scheme,
//! not two schemes.
//!
//! After [`crate::init`] the behaviour layer under the parts (GPUI Kit's `gpui-base`) draws in the theme too: each time
//! a theme is set it takes its look and its colours, so what that layer draws itself is saseon's, never Kit's.

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Window,
};
pub use saseon_theme::{
    ActiveTheme, DISPLAY, Danger, Fill, MONO, Oklch, Pairing, Palette, Role, SANS, Scheme, Shade,
    Theme, ThemeMode, Token, Tone, kit, oklch, palettes,
};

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
    // The shades `signal` takes.
    colors.primary_foreground = theme.on_pair(Role::Primary, Shade::S700, Shade::S400);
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
    let (appearance, colors) = (base_appearance(theme), base_colors(theme));
    let Some(base) = cx.try_global::<gpui_base::Theme>() else {
        return;
    };
    if base.appearance == appearance && base.tokens.colors == colors {
        return;
    }
    let base = cx.global_mut::<gpui_base::Theme>();
    base.appearance = appearance;
    base.tokens.colors = colors;
}

/// Keeps the behaviour layer in the app's theme from now on: in the one set now, if any, and in each one set after,
/// however it is set ([`Theme::sync_system_appearance`], [`Theme::change`], or the app's own `set_global`). [`crate::init`] calls it once.
pub(crate) fn keep_base_in_theme(cx: &mut App) {
    if let Some(theme) = cx.try_global::<Theme>().copied() {
        hand_to_base(&theme, cx);
    }
    cx.observe_global::<Theme>(|cx| {
        if let Some(theme) = cx.try_global::<Theme>().copied() {
            hand_to_base(&theme, cx);
        }
    })
    .detach();
}

/// Draws `element` and everything in it in `mode`, whatever the app's: a player or a picture-in-picture that stays dark
/// in a light window. The scheme stays the app's.
///
/// Every part reads the theme from the app's global while it is laid out and drawn; the wrapper puts the theme of
/// `mode` there for that time, and the app's back after. So a part inside takes the colours of `mode` at rest, under
/// the pointer and in the commands it runs; one that reads the global later, outside a frame, finds the app's. The
/// behaviour layer under the parts takes `mode` for that time too. An app that observes the theme global hears each
/// change of a frame; it can watch its look instead.
///
/// ```
/// # use gpui::{IntoElement, ParentElement as _, div};
/// use saseon::theme::{ThemeMode, in_mode};
/// use saseon::button::{Button, ButtonVariants as _};
///
/// # fn view() -> impl IntoElement {
/// div().child(in_mode(ThemeMode::Dark, Button::new("play", "Play").plate()))
/// # }
/// ```
pub fn in_mode<E: IntoElement>(mode: ThemeMode, element: E) -> InMode<E::Element> {
    InMode {
        mode,
        element: element.into_element(),
    }
}

/// An element drawn in a look of its own: see [`in_mode`].
pub struct InMode<E> {
    mode: ThemeMode,
    element: E,
}

impl<E> InMode<E> {
    /// Runs `draw` with the theme of this look in the app's global, and puts the app's back after.
    fn within<R>(
        &mut self,
        window: &mut Window,
        cx: &mut App,
        draw: impl FnOnce(&mut E, &mut Window, &mut App) -> R,
    ) -> R {
        let outer = *cx.theme();
        if outer.mode() == self.mode {
            return draw(&mut self.element, window, cx);
        }
        let inner = Theme::new(outer.scheme(), self.mode);
        cx.set_global(inner);
        hand_to_base(&inner, cx);
        let drawn = draw(&mut self.element, window, cx);
        cx.set_global(outer);
        hand_to_base(&outer, cx);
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
                .child(Button::new("before", "Before").on_click(|_, _, _| {}))
                .child(in_mode(
                    ThemeMode::Dark,
                    div()
                        .id("player")
                        .relative()
                        .p(px(8.))
                        .child(Player)
                        .child(Button::new("play", "Play").plate().on_click(|_, _, _| {})),
                ))
                .child(Button::new("after", "After").on_click(|_, _, _| {}))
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::draw::FAINT_RING;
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

    const INK: &str = "ink on panel: text, the switch's line while on, the live ring, a window control's line and sign";
    const INK_HOVER: &str = "ink on panel2: a control under the pointer";
    const INK_PAGE: &str = "ink on ground: the page";
    const MUTED: &str = "muted on panel: details, micro lines, an option's icon while off";
    const ONPLATE: &str =
        "onplate on plate: tips and toasts, a window control's sign under the pointer";
    const ONACCENT: &str = "onaccent on accent: the button that goes ahead, icons on the accent, a switch's knob while on, a window control's sign while held down";
    const HAIR: &str = "hair on panel: a switch's line and knob while off";
    const ACCENT: &str = "accent on panel: the new ring";
    const RING: &str = "ring on panel: the focus ring";
    const RING_HOVER: &str =
        "ring on panel2: the focus ring round a control under the pointer or chosen";
    const FAINT_RINGS: &str = "muted at 75% on panel: the offline and empty rings";
    const SIGNAL: &str = "signal on panel: a link, what is under way";
    const SIGNAL_HOVER: &str = "signal on panel2: a link or a chosen mark under the pointer";
    const SUCCESS: &str = "success on panel: what went well";
    const WARNING: &str = "warning on panel: what asks for a look";
    const ERROR: &str = "error on panel: what failed";
    const ON_SUCCESS: &str = "onsuccess on success: a notice of what went well";
    const ON_WARNING: &str = "onwarning on warning: a notice of what asks for a look";
    const ON_ERROR: &str = "onerror on error: a notice of what failed";
    const SELECTION: &str = "ink on selection: what is chosen in a field";
    const ON_VEIL: &str = "on_veil on veil over white: text on a picture";
    const ONPLATE_HOVER: &str =
        "onplate on the plate lightened: a plate button or chosen chip under the pointer";
    const SUCCESS_HOVER: &str = "success on panel2: a chip in that tone under the pointer";
    const WARNING_HOVER: &str = "warning on panel2: a chip in that tone under the pointer";
    const ERROR_HOVER: &str = "error on panel2: a chip in that tone under the pointer";
    const DANGER: &str = "danger tone on panel: a danger button's words, icon and line at rest";
    const DANGER_RAISED: &str = "danger tone on panel2: a danger ghost on a raised box, a danger choice off under the pointer";
    const DANGER_GROUND: &str =
        "danger tone on ground: a danger ghost on the page, a danger choice off held down";
    const ON_DANGER: &str = "onplate on the danger fill: a danger button filled, on or under the pointer, an armed guard, a close key under the pointer";
    const ON_DANGER_LIT: &str = "onplate on the danger fill lit: a filled danger button or a danger choice on, under the pointer";
    const ON_DANGER_HELD: &str = "onplate on the danger fill held: a danger button held down";
    const THUMB: &str = "muted on panel: a message list's scrollbar thumb";
    const THUMB_HELD: &str = "ink on panel: the thumb under the pointer or held";

    /// The pairs saseon's parts draw, in the colours the draft gives them.
    fn pairs_drawn(theme: &Theme) -> [Pair; 33] {
        let pair = |what, fore, back, need| Pair {
            what,
            fore,
            back,
            need,
        };
        // The veil is drawn over a picture; over white it is at its lightest and its text at its least contrast.
        let veil = gpui::white().blend(Theme::VEIL);
        [
            pair(INK, theme.ink(), theme.panel(), Need::Text),
            pair(INK_HOVER, theme.ink(), theme.panel2(), Need::Text),
            pair(INK_PAGE, theme.ink(), theme.ground(), Need::Text),
            pair(MUTED, theme.muted(), theme.panel(), Need::Text),
            pair(ONPLATE, theme.onplate(), theme.plate(), Need::Text),
            pair(ONACCENT, theme.onaccent(), theme.accent(), Need::Text),
            pair(HAIR, theme.hair(), theme.panel(), Need::Graphic),
            pair(ACCENT, theme.accent(), theme.panel(), Need::Graphic),
            pair(RING, theme.ring(), theme.panel(), Need::Graphic),
            pair(RING_HOVER, theme.ring(), theme.panel2(), Need::Graphic),
            pair(
                FAINT_RINGS,
                theme.muted().opacity(FAINT_RING),
                theme.panel(),
                Need::Graphic,
            ),
            pair(SIGNAL, theme.signal(), theme.panel(), Need::Text),
            pair(SIGNAL_HOVER, theme.signal(), theme.panel2(), Need::Text),
            pair(SUCCESS, theme.success(), theme.panel(), Need::Text),
            pair(WARNING, theme.warning(), theme.panel(), Need::Text),
            pair(ERROR, theme.error(), theme.panel(), Need::Text),
            pair(ON_SUCCESS, theme.onsuccess(), theme.success(), Need::Text),
            pair(ON_WARNING, theme.onwarning(), theme.warning(), Need::Text),
            pair(ON_ERROR, theme.onerror(), theme.error(), Need::Text),
            pair(SELECTION, theme.ink(), theme.selection(), Need::Text),
            pair(ON_VEIL, Theme::ON_VEIL, veil, Need::Text),
            pair(
                ONPLATE_HOVER,
                theme.onplate(),
                theme.hover(theme.plate()),
                Need::Text,
            ),
            pair(SUCCESS_HOVER, theme.success(), theme.panel2(), Need::Text),
            pair(WARNING_HOVER, theme.warning(), theme.panel2(), Need::Text),
            pair(ERROR_HOVER, theme.error(), theme.panel2(), Need::Text),
            pair(
                DANGER,
                theme.danger(Danger::Tone),
                theme.panel(),
                Need::Text,
            ),
            pair(
                DANGER_RAISED,
                theme.danger(Danger::Tone),
                theme.panel2(),
                Need::Text,
            ),
            pair(
                DANGER_GROUND,
                theme.danger(Danger::Tone),
                theme.ground(),
                Need::Text,
            ),
            pair(
                ON_DANGER,
                theme.onplate(),
                theme.danger(Danger::Fill),
                Need::Text,
            ),
            pair(
                ON_DANGER_LIT,
                theme.onplate(),
                theme.danger(Danger::Lit),
                Need::Text,
            ),
            pair(
                ON_DANGER_HELD,
                theme.onplate(),
                theme.danger(Danger::Held),
                Need::Text,
            ),
            pair(THUMB, theme.muted(), theme.panel(), Need::Graphic),
            pair(THUMB_HELD, theme.ink(), theme.panel(), Need::Graphic),
        ]
    }

    /// The pairs under what they need, by scheme and look, each with the issue that is to bring it up: none since #10.
    /// A pair that falls under its need fails the test, and so does one of these once it passes.
    const UNDER: [(&str, ThemeMode, &str); 0] = [];

    #[test]
    fn every_pair_the_parts_draw_has_the_contrast_it_needs_or_is_known_not_to() {
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let pairs = pairs_drawn(&Theme::new(scheme, look));
                insta::assert_snapshot!(
                    format!("contrast_{}_{look_name}", scheme.name()),
                    test::contrast_table(&pairs)
                );
                let under: BTreeSet<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(|pair| pair.what)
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
        let pair = |what, fore, back, need| Pair {
            what,
            fore,
            back,
            need,
        };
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
        let colors = base_colors(&theme);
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
                    .map(|pair| pair.what)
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
        window.update(|window, cx| Theme::change(Some(ThemeMode::Dark), window, cx));
        assert_eq!(now(window), base_in(&Scheme::SILSEON, ThemeMode::Dark));
        // An app, or its test, that sets a theme itself.
        window.update(|_, cx| cx.set_global(Theme::new(&Scheme::GWANGSEON, ThemeMode::Light)));
        assert_eq!(now(window), base_in(&Scheme::GWANGSEON, ThemeMode::Light));
    }
}
