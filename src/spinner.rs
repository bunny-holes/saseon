//! A spinner: something is busy, and how long it takes is not known.

use gpui::{
    Animation, AnimationExt as _, App, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, TimedTransformation, Transformation,
    Window, percentage, svg,
};

use crate::a11y::static_text;
use crate::icon::IconName;
use crate::motion::Pace;
use crate::theme::sized;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Sizable, component::Size};

/// GPUI Kit's `Spinner` in saseon's lines: three quarters of a ring that turns while something is busy, in the muted
/// tone unless given another. With reduced motion it stands still. It is read to assistive technology as its
/// [`Self::accessibility_label`], "Loading" unless told, and takes no focus; spinners side by side in one box each
/// say what is busy, as the label tells them apart.
///
/// ```
/// use saseon::IntoElement;
/// use saseon::spinner::Spinner;
///
/// # fn view() -> impl IntoElement {
/// Spinner::new().accessibility_label("Fetching the list")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Spinner {
    icon: SharedString,
    color: crate::theme::Color,
    size: Size,
    name: SharedString,
    ease: Option<Easing>,
}

/// How a turn speeds and slows: the share of it done at each share of its time.
type Easing = std::rc::Rc<dyn Fn(f32) -> f32>;

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// A spinner of the medium size, 16px.
    pub fn new() -> Self {
        Self {
            icon: IconName::Loader.path().into(),
            color: Tone::Muted.into(),
            size: Size::Medium,
            name: "Loading".into(),
            ease: None,
        }
    }

    /// The glyph that turns, [`IconName::Loader`] unless told.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = crate::icon::glyph(icon);
        self
    }

    /// The tone it is drawn in: GPUI Kit's `color`, which saseon takes from the theme.
    #[must_use]
    pub fn color(mut self, color: impl Into<crate::theme::Color>) -> Self {
        self.color = color.into();
        self
    }

    /// How each turn speeds and slows, as GPUI Kit's: even unless told.
    #[must_use]
    pub fn ease(mut self, easing: impl Fn(f32) -> f32 + 'static) -> Self {
        self.ease = Some(std::rc::Rc::new(easing));
        self
    }

    /// What assistive technology reads: what is busy.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
}

impl Sizable for Spinner {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = match self.size {
            Size::XSmall => 12.,
            Size::Small => 14.,
            Size::Large => 24.,
            Size::Medium => 16.,
            Size::Size(side) => f32::from(side),
        };
        let glyph = svg()
            .debug_selector(|| "spinner".to_owned())
            .path(self.icon)
            .size(sized(self.size, side))
            .flex_none()
            .text_color(self.color.resolve(cx.theme()));
        let drawn = turning(glyph, self.ease, cx);
        static_text(
            ElementId::Name(format!("spinner: {}", self.name).into()),
            self.name,
            gpui::div().flex_none().child(drawn),
        )
    }
}

/// A normal spinner is painted once. GPUI rotates that sprite on its shared
/// clock, even when a cached parent has no other reason to draw. A caller's
/// arbitrary easing function still needs the view animation path.
pub(crate) fn turning(glyph: gpui::Svg, ease: Option<Easing>, cx: &App) -> gpui::AnyElement {
    if cx.reduce_motion() {
        return glyph.into_any_element();
    }
    let period = Pace::Turn.duration();
    let Some(ease) = ease else {
        return glyph
            .with_timed_transformation(TimedTransformation::rotation(
                period,
                Transformation::default(),
            ))
            .into_any_element();
    };
    let turn = Animation::new(period)
        .repeat()
        .with_easing(move |delta| ease(delta));
    glyph
        .with_animation("spinner-turn", turn, |glyph, delta| {
            glyph.with_transformation(Transformation::rotate(percentage(delta.clamp(0., 1.))))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, div};

    use super::*;
    use gpui::px;

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap(px(8.))
                .p(px(8.))
                .bg(cx.theme().panel())
                .child(
                    Spinner::new()
                        .with_size(Size::XSmall)
                        .accessibility_label("Fetching"),
                )
                .child(
                    Spinner::new()
                        .with_size(Size::Small)
                        .accessibility_label("Saving"),
                )
                .child(Spinner::new())
                .child(
                    Spinner::new()
                        .with_size(Size::Large)
                        .color(Tone::Signal)
                        .accessibility_label("Sending"),
                )
        }
    }

    crate::test::states!(|_, _| Probe, (120., 40.), ["spinner"]);

    #[test]
    fn with_reduced_motion_it_stands_still() {
        use gpui::AppContext as _;
        let mut scene = crate::test::SceneTest::new(crate::assets::Assets);
        scene.app().update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
            cx.set_reduce_motion(true);
        });
        let frame = scene.draw(gpui::size(px(120.), px(40.)), |_, cx| cx.new(|_| Probe));
        assert!(!frame.contains("transformed"), "{frame}");
    }
}
