//! A tooltip, the draft's `Tip` (`design/src/lib/components/Tip.svelte`): the name of a control, shown beside it.
//! The preferred side is gpui-base's [`Placement`]. A tip tries all four sides inside the visible window.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, AvailableSpace, Bounds, ElementId, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement, Pixels, Point, RenderOnce, SharedString,
    Size, StatefulInteractiveElement, Styled, Window, canvas, deferred, div, point,
    prelude::FluentBuilder as _, px, size,
};

use crate::a11y::static_text;
use crate::draw::{Chamfer, Outline};
use crate::hover::Hover;
use crate::motion::{self, Pace};
use crate::text::spaced_line;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, MONO, SANS, floats};

pub use gpui_base::Placement;

/// Puts a tooltip on `host`, any element with an id: `text` shows `at` its side while the pointer rests on it, and while
/// `keyboard` says the keyboard focus is on it ([`focus_visible`](crate::draw::focus_visible) of its handle). It takes no
/// room, so nothing moves when it shows. It goes when the pointer leaves, when the host is pressed (until the pointer
/// comes again) and when the window stops being the active one, as when it is minimised. `id` keeps the pointer's state
/// apart from other tips': give each host its own.
///
/// ```
/// # use saseon::{App, InteractiveElement as _, IntoElement, ParentElement as _, Window, div};
/// use saseon::tooltip::{Placement, with_tooltip};
///
/// # fn view(window: &mut Window, cx: &mut App) -> impl IntoElement {
/// with_tooltip(div().id("latency").child("12 ms"), "latency-tip", "Latency", Placement::Bottom, false, window, cx)
/// # }
/// ```
pub fn with_tooltip<E: StatefulInteractiveElement + ParentElement + Styled>(
    host: E,
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    at: Placement,
    keyboard: bool,
    window: &mut Window,
    cx: &mut App,
) -> E {
    Tooltip::new(text)
        .placement(at)
        .attach(host, id.into(), keyboard, window, cx)
}

/// Puts the tip `text` on `host` when `shown`, which is the host's to say, as a part that already follows the pointer on
/// the host with [`Hover`] says it.
pub(crate) fn tooltip_on<E: ParentElement + Styled>(
    host: E,
    text: impl Into<SharedString>,
    at: Placement,
    shown: bool,
) -> E {
    let text = text.into();
    let host = host.relative();
    if shown {
        host.child(Tooltip::new(text).placement(at))
    } else {
        host
    }
}

/// The draft's `delay-150`: how long the pointer rests on the host before its name shows.
const TIP_WAIT: Duration = Pace::Answer.duration();

/// The draft's `transition-opacity`, whose default is the same.
const TIP_FADE: Duration = Pace::Answer.duration();

const TEXT_SIZE: f32 = 11.;

/// The draft's `tracking-[.06em]`.
const SPACING_EM: f32 = 0.06;
/// The height of a line of a quiet tip.
const LINE: f32 = 15.;

/// The gap between the host and its tip under it, as in the draft's `top-[calc(100%+6px)]`.
const GAP: f32 = 6.;

/// The gap between the host and its tip beside it, as in the draft's `left-[calc(100%+8px)]`.
const SIDE_GAP: f32 = 8.;

/// The name of a control, floating beside it without moving the layout. A standalone
/// tip prefers the bottom, centred 6px below its host. [`Self::placement`] changes
/// the first side to try. Text wider than the visible window wraps to fit.
/// The tip fades in after a short wait and goes at once.
#[derive(IntoElement)]
pub struct Tooltip {
    pub(crate) text: SharedString,
    delay: Duration,
    placement: Placement,
    action: Option<(Box<dyn gpui::Action>, Option<SharedString>)>,
}

impl Tooltip {
    /// A tip that says `text`, under its host.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            placement: Placement::Bottom,
            delay: TIP_WAIT,
            action: None,
        }
    }

    /// Wait this long before the tip fades in.
    #[must_use]
    pub fn show_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    pub(crate) fn attach<E: StatefulInteractiveElement + ParentElement + Styled>(
        self,
        host: E,
        id: ElementId,
        keyboard: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> E {
        let hover = Hover::of(id, window, cx);
        let shown = keyboard || hover.resting();
        let host = hover.listen(host).relative();
        if shown { host.child(self) } else { host }
    }

    /// A tooltip with structured content, such as a link preview. The builder runs when the
    /// tip is drawn, and can read the current theme and the size of the window.
    pub fn element<E: IntoElement>(
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> ElementTooltip {
        ElementTooltip {
            content: Box::new(move |window, cx| build(window, cx).into_any_element()),
            style: gpui::StyleRefinement::default(),
        }
    }

    /// Shows after the words the key bound to `action`, in `context` when one is given, as GPUI Kit's.
    #[must_use]
    pub fn action(mut self, action: &dyn gpui::Action, context: Option<&str>) -> Self {
        self.action = Some((action.boxed_clone(), context.map(SharedString::new)));
        self
    }

    /// The tip as a view, for GPUI's own `tooltip`, as GPUI Kit's: its box alone, where GPUI floats it.
    pub fn build(self, window: &mut Window, cx: &mut App) -> gpui::AnyView {
        let key = key_of(self.action.as_ref(), window, cx);
        gpui::AppContext::new(cx, |_| TipView {
            text: self.text,
            key,
        })
        .into()
    }

    /// The preferred side. If it is full, try the opposite side, then the other axis.
    /// The tip slides along the edge to stay inside the visible window.
    #[must_use]
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

type TipContent = dyn Fn(&mut Window, &mut App) -> gpui::AnyElement;

/// A tooltip built by [`Tooltip::element`]. Styles refine the box, so a preview that
/// draws its own padding can set [`Styled::p_0`].
pub struct ElementTooltip {
    content: Box<TipContent>,
    style: gpui::StyleRefinement,
}

impl ElementTooltip {
    /// The tooltip as a view for a window to position beside its trigger.
    pub fn build(self, _: &mut Window, cx: &mut App) -> gpui::AnyView {
        gpui::AppContext::new(cx, |_| self).into()
    }
}

impl Styled for ElementTooltip {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl gpui::Render for ElementTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        use gpui_base::StyledExt as _;
        let theme = *cx.theme();
        let content = (self.content)(window, cx);
        gpui_base::Tooltip::new("tip")
            .flex_none()
            .px(unit(8.))
            .py(unit(4.))
            .max_w(window.viewport_size().width)
            .bg(theme.plate())
            .rounded(Outline::current(cx, Chamfer::Key, true).radius())
            .text_color(theme.onplate())
            .refine_style(&self.style)
            .child(content)
    }
}

/// The key bound to a tip's action, as the system writes keys.
fn key_of(
    action: Option<&(Box<dyn gpui::Action>, Option<SharedString>)>,
    window: &Window,
    cx: &App,
) -> Option<SharedString> {
    let (action, context) = action?;
    let key = saseon_kit::kbd::binding_for_action(action.as_ref(), context.as_deref(), window)?;
    Some(saseon_kit::kbd::format(&key, saseon_core::title_bar::system(cx)).into())
}

/// A tip held as a view, which [`Tooltip::build`] makes.
struct TipView {
    text: SharedString,
    key: Option<SharedString>,
}

impl gpui::Render for TipView {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        TooltipLabel::new(self.text.clone()).key(self.key.clone())
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = key_of(self.action.as_ref(), window, cx);
        // Measure in the same frame as the host, after scrolling and before paint.
        // The absolute canvas takes no layout space. Deferring escapes the host's clip.
        let overlay = canvas(
            move |host, window, cx| {
                let visible = window.fully_visible_bounds();
                let margin = px(4.)
                    .min(visible.size.width / 2.)
                    .min(visible.size.height / 2.);
                let room = visible.inset(margin);
                let mut label = floats(TooltipLabel::new(self.text.clone()).key(key.clone()))
                    .into_any_element();
                let natural = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
                let mut measured = label.layout_as_root(natural, window, cx);
                // A single line wider than the entire window cannot fit on any side.
                // Reflow just that case, retaining the whole accessible name.
                if measured.width > room.size.width {
                    let mut wrapped = TooltipLabel::new(self.text).key(key);
                    wrapped.limit = Some(room.size);
                    label = floats(wrapped).into_any_element();
                    measured = label.layout_as_root(natural, window, cx);
                }
                let origin = tip_origin(host, measured, room, self.placement);
                label.prepaint_at(origin, window, cx);
                label
            },
            |_, mut label, window, cx| label.paint(window, cx),
        )
        .absolute()
        .inset_0();
        deferred(div().absolute().inset_0().child(overlay).with_animation(
            "tip-fade",
            Animation::new(self.delay.saturating_add(TIP_FADE)),
            move |layer, progress| layer.opacity(fade_in(progress, self.delay)),
        ))
    }
}

/// Try the requested axis first. Slide along a side before giving up its gap.
/// In a very small window choose the least overlap, keeping the earlier side on ties.
fn tip_origin(
    host: Bounds<Pixels>,
    tip: Size<Pixels>,
    room: Bounds<Pixels>,
    preferred: Placement,
) -> Point<Pixels> {
    use Placement::{Bottom, Left, Right, Top};
    let order = match preferred {
        Top => [Top, Bottom, Right, Left],
        Bottom => [Bottom, Top, Right, Left],
        Right => [Right, Left, Top, Bottom],
        Left => [Left, Right, Top, Bottom],
    };
    let x = host.center().x - tip.width / 2.;
    let y = host.center().y - tip.height / 2.;
    let last_x = (room.right() - tip.width).max(room.left());
    let last_y = (room.bottom() - tip.height).max(room.top());
    let mut best = room.origin;
    let mut least = f32::INFINITY;
    for side in order {
        let candidate = match side {
            Top => point(x, host.top() - tip.height - px(GAP)),
            Bottom => point(x, host.bottom() + px(GAP)),
            Right => point(host.right() + px(SIDE_GAP), y),
            Left => point(host.left() - tip.width - px(SIDE_GAP), y),
        };
        let origin = point(
            candidate.x.clamp(room.left(), last_x),
            candidate.y.clamp(room.top(), last_y),
        );
        let fits = match side {
            Top | Bottom => candidate.y == origin.y,
            Left | Right => candidate.x == origin.x,
        };
        if fits {
            return origin;
        }
        let overlap = Bounds::new(origin, tip).intersect(&host).size;
        let area = f32::from(overlap.width) * f32::from(overlap.height);
        if area < least {
            best = origin;
            least = area;
        }
    }
    best
}

/// How visible the label is when `progress` of the wait and the fade has passed: nothing while it waits (the draft's
/// `delay-150`), then along the curve of the draft's `transition-opacity`.
fn fade_in(progress: f32, delay: Duration) -> f32 {
    if progress >= 1. {
        return 1.;
    }
    let waited = delay.as_secs_f32() / delay.saturating_add(TIP_FADE).as_secs_f32();
    if progress <= waited {
        return 0.;
    }
    motion::standard((progress - waited) / (1. - waited))
}

/// The box of a tip on its own, as a gallery shows it beside the draft's.
#[derive(IntoElement)]
pub struct TooltipLabel {
    text: SharedString,
    key: Option<SharedString>,
    limit: Option<Size<Pixels>>,
}

impl TooltipLabel {
    /// The box of a tip that says `text`, fully shown.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            key: None,
            limit: None,
        }
    }

    /// The key that does what the tip names, after its words.
    fn key(mut self, key: Option<SharedString>) -> Self {
        self.key = key;
        self
    }
}

impl RenderOnce for TooltipLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // The behaviour layer's tooltip, GPUI Kit's, holds the tooltip's role; saseon draws the box inside it.
        // GPUI puts no text of a box in the accessibility tree, so the words are told as the tip's static text.
        let words = match &self.key {
            Some(key) => SharedString::from(format!("{} {key}", self.text)),
            None => self.text.clone(),
        };
        // Lines of words need room between them. The draft's single line has none.
        let quiet = theme.is_quiet();
        let line = if quiet { LINE } else { TEXT_SIZE };
        let label = div()
            .debug_selector(|| "tip".to_owned())
            .flex_none()
            .px(unit(8.))
            .py(unit(4.))
            .border_1()
            .border_color(if theme.is_quiet() {
                theme.edge()
            } else {
                theme.plate()
            })
            .rounded(Outline::current(cx, Chamfer::Key, true).radius())
            .bg(theme.plate())
            // Quiet tips are read as the words round them are.
            .font_family(if theme.is_quiet() { SANS } else { MONO })
            .text_size(unit(TEXT_SIZE))
            .font_weight(FontWeight::MEDIUM)
            .line_height(unit(line))
            .text_color(theme.onplate());
        let label = if let Some(limit) = self.limit {
            let lines = (f32::from(limit.height - px(10.)) / line).floor().max(1.) as usize;
            label
                .w(limit.width)
                .max_h(limit.height)
                .whitespace_normal()
                .line_clamp(lines)
                .child(words.clone())
        } else {
            label.whitespace_nowrap().flex().gap(unit(6.)).map(|label| {
                if quiet {
                    let lines = self.text.lines().map(str::to_owned).enumerate();
                    let lines = lines
                        .map(|(at, line)| div().when(at > 0, |line| line.opacity(0.7)).child(line));
                    return label
                        .child(div().flex().flex_col().children(lines))
                        .children(self.key.map(|key| div().opacity(0.7).child(key)));
                }
                label.child(spaced_line(self.text, SPACING_EM)).children(
                    self.key
                        .map(|key| div().opacity(0.7).child(spaced_line(key, SPACING_EM))),
                )
            })
        };
        gpui_base::Tooltip::new("tip")
            .flex()
            .flex_none()
            .child(static_text("tip-words", words, label))
    }
}

/// The behaviour layer's own, at the names GPUI Kit's `tooltip` gives them.
pub use gpui_base::TooltipDefaults;

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Modifiers, MouseButton, MouseExitEvent, Pixels, Render,
        TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::motion;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, Theme, ThemeMode};

    #[test]
    fn tries_all_four_sides_before_covering_the_host() {
        use Placement::{Bottom, Left, Right, Top};
        let tip = size(px(48.), px(20.));
        let room = Bounds::new(point(px(10.), px(10.)), size(px(200.), px(100.)));
        for (side, x, y, w, h, left, top) in [
            (Top, 90., 40., 40., 20., 86., 14.),
            (Top, 90., 35., 40., 20., 86., 61.),
            (Top, 30., 30., 40., 60., 78., 50.),
            (Top, 150., 30., 40., 60., 94., 50.),
            (Bottom, 10., 90., 20., 20., 10., 64.),
            (Right, 180., 10., 30., 10., 124., 10.),
            (Right, 50., 60., 120., 20., 86., 34.),
            (Left, 50., 10., 120., 20., 86., 36.),
            // No side fits. The top overlaps the host by just one pixel.
            (Bottom, 10., 29., 200., 81., 86., 10.),
        ] {
            let host = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
            assert_eq!(
                tip_origin(host, tip, room, side),
                point(px(left), px(top)),
                "{side:?} near {host:?}"
            );
        }
    }

    #[gpui::test]
    fn a_visible_tip_repositions_when_the_window_shrinks(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Probe { host_width: 20. });
        let mut window: VisualTestContext = window.clone();
        for (width, height, above) in [(300., 200., false), (125., 125., true), (300., 200., false)]
        {
            window.simulate_resize(size(px(width), px(height)));
            window.run_until_parked();
            let host = window.debug_bounds("host").expect("host is drawn");
            let tip = window.debug_bounds("tip").expect("tip is drawn");
            assert!(
                tip.right() <= px(width - 4.) && tip.left() >= px(4.),
                "{tip:?}"
            );
            assert_eq!(tip.bottom() <= host.top(), above, "{tip:?} near {host:?}");
            assert!(!tip.intersects(&host));
        }
    }

    #[gpui::test]
    fn a_long_tip_wraps_inside_the_window(cx: &mut TestAppContext) {
        struct Long;
        const WORDS: &str = "A long description that needs multiple lines in a narrow window";
        impl Render for Long {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .absolute()
                    .left(px(8.))
                    .top(px(8.))
                    .size(px(24.))
                    .child(Tooltip::new(WORDS))
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Long);
        let mut window: VisualTestContext = window.clone();
        window.simulate_resize(size(px(150.), px(200.)));
        window.run_until_parked();
        let tip = window
            .debug_bounds("tip")
            .expect("the wrapped tip is drawn");
        assert!(tip.left() >= px(4.) && tip.right() <= px(146.), "{tip:?}");
        assert!(
            tip.size.height > px(21.) && tip.bottom() <= px(196.),
            "{tip:?}"
        );
        assert!(test::a11y_tree(&mut window).contains(WORDS));
    }

    #[gpui::test]
    fn button_tips_prefer_the_top_and_fall_back_at_the_edges(cx: &mut TestAppContext) {
        struct Buttons;
        impl Render for Buttons {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
                    .size_full()
                    .children([("high", 5.), ("low", 95.)].map(|(name, y)| {
                        div().absolute().top(px(y)).left(px(80.)).child(
                            crate::button::Button::new(name)
                                .label("Go")
                                .tooltip("Start"),
                        )
                    }))
            }
        }
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_, window) = cx.add_window_view(|_, _| Buttons);
        let mut window: VisualTestContext = window.clone();
        window.update(|window, _| window.activate_window());
        window.simulate_resize(size(px(240.), px(200.)));
        window.run_until_parked();
        for name in ["low", "high"] {
            let host = window.debug_bounds(name).expect("button is drawn");
            point_at(&mut window, host.center());
            window.run_until_parked();
            let tip = window.debug_bounds("tip").expect("button shows a tooltip");
            if name == "low" {
                assert!(tip.bottom() <= host.top(), "{tip:?} above {host:?}");
            } else {
                assert!(tip.top() >= host.bottom(), "{tip:?} below {host:?}");
            }
        }
    }

    #[test]
    fn a_tip_waits_then_fades_in() {
        assert_eq!(fade_in(0., TIP_WAIT), 0.);
        assert_eq!(fade_in(0.49, TIP_WAIT), 0.);
        assert_eq!(fade_in(0.75, TIP_WAIT), motion::standard(0.5));
        assert_eq!(fade_in(1., TIP_WAIT), 1.);
        assert_eq!(fade_in(0.5, Duration::ZERO), motion::standard(0.5));
    }

    /// A tip shown under a host, as the pointer leaves it.
    struct Shown;

    impl Render for Shown {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(20.))
                .top(px(20.))
                .w(px(40.))
                .h(px(20.))
                .child(Tooltip::new("Shown"))
        }
    }

    /// How many frames the shown tip asks for once it is drawn.
    fn frames_asked_for(cx: &mut TestAppContext) -> usize {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_tip, window) = cx.add_window_view(|_, _| Shown);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        window.update(Window::simulate_next_frame)
    }

    #[gpui::test]
    fn a_tip_asks_for_frames_while_it_fades_in(cx: &mut TestAppContext) {
        assert!(frames_asked_for(cx) > 0);
    }

    /// With reduced motion the tip is there at once, whole, and asks for no frame.
    #[gpui::test]
    fn with_reduced_motion_a_tip_shows_at_once(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));
        assert_eq!(frames_asked_for(cx), 0);
    }

    /// A 40px host at (100, 100) with a tip, as an app puts one on an element of its own, with room around it.
    struct Hosted;

    impl Render for Hosted {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                div()
                    .absolute()
                    .left(px(100.))
                    .top(px(100.))
                    .child(with_tooltip(
                        div()
                            .id("host")
                            .debug_selector(|| "host".to_owned())
                            .size(px(40.)),
                        "host-tip",
                        "Minimize",
                        Placement::Bottom,
                        false,
                        window,
                        cx,
                    )),
            )
        }
    }

    /// Whether the tip is drawn once the window has settled.
    fn tip_shown(window: &mut VisualTestContext) -> bool {
        window.run_until_parked();
        window.debug_bounds("tip").is_some()
    }

    fn point_at(window: &mut VisualTestContext, at: gpui::Point<Pixels>) {
        window.simulate_mouse_move(at, None, Modifiers::none());
    }

    /// A tip shows while the pointer rests on its host, and goes when the pointer leaves the host or the window, when
    /// the host is pressed (until the pointer comes again), and when the window goes to the back, as a window minimised
    /// by a press on its Minimize key does: it comes back with the pointer, not with the window.
    #[gpui::test]
    fn a_tip_goes_when_the_pointer_leaves_presses_or_the_window_goes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_hosted, window) = cx.add_window_view(|_, _| Hosted);
        let mut window: VisualTestContext = window.clone();
        // The test window opens in the back; a person's is in front.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        let on = window
            .debug_bounds("host")
            .expect("the host is drawn")
            .center();
        let still_on = on + point(px(4.), px(4.));
        let off = point(px(10.), px(10.));

        point_at(&mut window, on);
        assert!(tip_shown(&mut window), "under the pointer");
        point_at(&mut window, off);
        assert!(!tip_shown(&mut window), "the pointer left the host");

        point_at(&mut window, on);
        assert!(tip_shown(&mut window), "the pointer came again");
        window.simulate_event(MouseExitEvent {
            position: on,
            pressed_button: None,
            modifiers: Modifiers::none(),
        });
        assert!(!tip_shown(&mut window), "the pointer left the window");

        point_at(&mut window, on);
        assert!(
            tip_shown(&mut window),
            "the pointer came back into the window"
        );
        window.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert!(!tip_shown(&mut window), "the host is pressed");
        window.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        point_at(&mut window, still_on);
        assert!(
            !tip_shown(&mut window),
            "the pointer stays on, but has not come again since the press"
        );
        point_at(&mut window, off);
        point_at(&mut window, on);
        assert!(
            tip_shown(&mut window),
            "the pointer came again after the press"
        );

        window.deactivate_window();
        assert!(!tip_shown(&mut window), "the window went to the back");
        window.update(|window, _| window.activate_window());
        assert!(
            !tip_shown(&mut window),
            "the window is back, and the pointer has not come"
        );
        point_at(&mut window, on);
        assert!(tip_shown(&mut window), "the pointer came again");
    }

    /// A host at (100, 100), 61 by 19.5 as the draft's Latency fact is, or as wide as the test says.
    struct Probe {
        host_width: f32,
    }

    /// A host at (100, 100), 48 by 48 as the draft's tab is, with its tip at the right.
    struct RightProbe;

    /// A host at (100, 100), 28 by 28 as the draft's shelf button is, with its tip over it.
    struct TopProbe;

    impl Render for TopProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                div()
                    .id("host")
                    .debug_selector(|| "host".to_owned())
                    .relative()
                    .size(px(28.))
                    .child(Tooltip::new("Ignore").placement(Placement::Top)),
            )
        }
    }

    /// A host at (100, 100), 48 by 48, with its tip at its left: the mirror of [`RightProbe`].
    struct LeftProbe;

    impl Render for LeftProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                div()
                    .id("host")
                    .debug_selector(|| "host".to_owned())
                    .relative()
                    .size(px(48.))
                    .child(Tooltip::new("Desk").placement(Placement::Left)),
            )
        }
    }

    impl Render for RightProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                div()
                    .id("host")
                    .debug_selector(|| "host".to_owned())
                    .relative()
                    .size(px(48.))
                    .child(Tooltip::new("Desk").placement(Placement::Right)),
            )
        }
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                div()
                    .id("host")
                    .debug_selector(|| "host".to_owned())
                    .relative()
                    .w(px(self.host_width))
                    .h(px(19.5))
                    .child(Tooltip::new("Latency")),
            )
        }
    }

    /// The tree and the boxes of the host and its tip, as `view` draws them.
    fn structure_of<V: Render + 'static>(cx: &mut TestAppContext, view: V) -> String {
        let (_view, window) = cx.add_window_view(|_, _| view);
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        format!(
            "{}\n{}",
            test::a11y_tree(&mut window),
            test::boxes(&mut window, &["host", "tip"])
        )
    }

    #[gpui::test]
    fn each_place_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "structure_bottom",
            structure_of(cx, Probe { host_width: 120. })
        );
        insta::assert_snapshot!("structure_right", structure_of(cx, RightProbe));
        insta::assert_snapshot!("structure_top", structure_of(cx, TopProbe));
        insta::assert_snapshot!("structure_left", structure_of(cx, LeftProbe));
    }

    /// The box of a tip on its own, fully shown.
    struct LabelProbe;

    impl Render for LabelProbe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            // As big as the window, as the probe was drawn when it was the window's root: the label is as wide.
            div()
                .absolute()
                .left(px(20.))
                .top(px(20.))
                .size_full()
                .child(TooltipLabel::new("Latency"))
        }
    }

    #[test]
    fn the_label_keeps_its_scene() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "scene_label",
            scene.draw(size(px(120.), px(50.)), |_, cx| cx.new(|_| LabelProbe))
        );
    }

    /// The host and its tip at its left, the tip whole: with reduced motion it does not fade in.
    #[test]
    fn a_tip_at_the_left_keeps_its_scene() {
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            cx.set_reduce_motion(true);
        });
        insta::assert_snapshot!(
            "scene_left",
            scene.draw(size(px(200.), px(200.)), |_, cx| cx.new(|_| LeftProbe))
        );
    }

    fn drawn(cx: &mut TestAppContext, host_width: f32) -> (Bounds<Pixels>, Bounds<Pixels>) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe { host_width });
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();
        (
            window.debug_bounds("host").expect("the host is drawn"),
            window.debug_bounds("tip").expect("the tip is drawn"),
        )
    }

    #[gpui::test]
    fn a_tip_floats_six_pixels_under_its_host_centred(cx: &mut TestAppContext) {
        // 10px is narrower than any tip, so the tip overflows both sides; 120px is wider than the "Latency" tip on any text
        // system (69px on a Mac), so the tip has room to spare on both.
        for host_width in [10., 120.] {
            let (host, tip) = drawn(cx, host_width);

            assert!(tip.size.width > px(18.), "the tip has its name: {tip:?}");
            assert!(
                (f32::from(tip.top() - host.bottom()) - 6.).abs() <= 0.5,
                "6px under a {host_width}px host: {tip:?} under {host:?}"
            );
            assert!(
                (f32::from(tip.center().x - host.center().x)).abs() <= 0.5,
                "centred on a {host_width}px host: {tip:?} on {host:?}"
            );
        }
    }

    #[gpui::test]
    fn a_tip_at_the_right_floats_eight_pixels_beside_its_host_centred(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| RightProbe);
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();

        let host = window.debug_bounds("host").expect("the host is drawn");
        let tip = window.debug_bounds("tip").expect("the tip is drawn");

        assert!(
            (f32::from(tip.left() - host.right()) - 8.).abs() <= 0.5,
            "8px right of the host: {tip:?} beside {host:?}"
        );
        assert!(
            f32::from(tip.center().y - host.center().y).abs() <= 0.5,
            "centred on the host's height: {tip:?} beside {host:?}"
        );
    }

    #[gpui::test]
    fn a_tip_at_the_left_floats_eight_pixels_beside_its_host_centred(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| LeftProbe);
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();

        let host = window.debug_bounds("host").expect("the host is drawn");
        let tip = window.debug_bounds("tip").expect("the tip is drawn");

        assert!(
            (f32::from(host.left() - tip.right()) - 8.).abs() <= 0.5,
            "8px left of the host: {tip:?} beside {host:?}"
        );
        assert!(
            f32::from(tip.center().y - host.center().y).abs() <= 0.5,
            "centred on the host's height: {tip:?} beside {host:?}"
        );
    }

    #[gpui::test]
    fn a_tip_at_the_top_floats_six_pixels_over_its_host_centred(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| TopProbe);
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();

        let host = window.debug_bounds("host").expect("the host is drawn");
        let tip = window.debug_bounds("tip").expect("the tip is drawn");

        assert!(
            (f32::from(host.top() - tip.bottom()) - 6.).abs() <= 0.5,
            "6px over the host: {tip:?} over {host:?}"
        );
        assert!(
            f32::from(tip.center().x - host.center().x).abs() <= 0.5,
            "centred on the host: {tip:?} over {host:?}"
        );
    }
}

#[cfg(test)]
mod kit_shape {
    use gpui::{Context, Render, actions};

    use super::*;

    actions!(tip_test, [Info]);

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = Tooltip::new("Info").action(&Info, None).build(window, cx);
            div()
                .p(px(8.))
                .size_full()
                .bg(cx.theme().ground())
                .child(div().debug_selector(|| "built".to_owned()).child(view))
        }
    }

    #[gpui::test]
    fn an_action_shows_its_key_after_the_words(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
            // The key is written as the system writes it: ⌘I here, on every system the test runs on.
            crate::test::system(cx, gpui::OperatingSystem::Mac);
            cx.bind_keys([gpui::KeyBinding::new("cmd-i", Info, None)]);
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Probe);
        window.run_until_parked();
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("Info ⌘I"), "{tree}");
    }
}
