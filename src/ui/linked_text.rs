//! Text with parts that act, such as the times in a comment that take a video there.

use std::ops::Range;

use gpui::{
    App, ElementId, FontWeight, HighlightStyle, InteractiveText, IntoElement, RenderOnce,
    SharedString, StyledText, Window,
};

use crate::a11y::static_text;
use crate::theme::Theme;

/// What [`LinkedText`] calls with the place of the part pressed, among its parts.
type OnPart = Box<dyn Fn(&usize, &mut Window, &mut App)>;

/// A run of text that wraps as text does, with parts in the signal colour and semibold that the pointer presses, such as
/// `3:21` in a comment. A press on a part reports its place among the parts. It takes the size of the text round it.
/// Assistive technology reads the whole text as static text; the parts are for the pointer, so what they do should
/// also be in reach of the keyboard elsewhere (a player's seek keys, a field to type a time). Put it on a panel: on the
/// page's ground the signal colour does not reach 4.5:1 in every scheme.
#[derive(IntoElement)]
pub struct LinkedText {
    id: ElementId,
    text: SharedString,
    parts: Vec<Range<usize>>,
    press: Option<OnPart>,
}

impl LinkedText {
    /// Text with a stable id and no parts yet.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            parts: Vec::new(),
            press: None,
        }
    }

    /// The parts that act, as byte ranges of the text, in order. A range off the text or off a character's edge is left
    /// out.
    #[must_use]
    pub fn parts(mut self, parts: impl IntoIterator<Item = Range<usize>>) -> Self {
        let text = self.text.clone();
        self.parts.extend(parts.into_iter().filter(|part| {
            part.start < part.end
                && part.end <= text.len()
                && text.is_char_boundary(part.start)
                && text.is_char_boundary(part.end)
        }));
        self
    }

    /// Report the place of the part pressed, among the parts.
    #[must_use]
    pub fn on_press(mut self, press: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.press = Some(Box::new(press));
        self
    }
}

impl RenderOnce for LinkedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Theme>();
        let style = HighlightStyle {
            color: Some(theme.signal),
            font_weight: Some(FontWeight::SEMIBOLD),
            ..HighlightStyle::default()
        };
        let styled = StyledText::new(self.text.clone())
            .with_highlights(self.parts.iter().map(|part| (part.clone(), style)));
        let text = InteractiveText::new(self.id.clone(), styled);
        let text = match self.press {
            Some(press) => text.on_click(self.parts, move |at, window, cx| press(&at, window, cx)),
            None => text,
        };
        static_text(self.id, self.text, text)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, InteractiveElement as _, Modifiers, ParentElement as _, Render,
        Styled as _, TestAppContext, VisualTestContext, div, point, px, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::style::Styling as _;
    use crate::testing::{self, SceneTest};
    use crate::text::Step;
    use crate::theme::{Fill, Look, Scheme};

    #[derive(Default)]
    struct Probe {
        pressed: Vec<usize>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.global::<Theme>();
            div()
                .p(px(10.))
                .w(px(220.))
                .fill(Fill::Panel, &theme)
                .step(Step::Body)
                .child(
                    div().debug_selector(|| "comment-box".to_owned()).child(
                        LinkedText::new("comment", "0:42 is where it turns, and 1:05 ends it")
                            // The second part is off the text and is left out.
                            .parts([0..4, 26..30, 40..90])
                            .on_press(cx.listener(|this, at: &usize, _, _| this.pressed.push(*at))),
                    ),
                )
        }
    }

    #[gpui::test]
    fn a_press_on_a_part_says_which(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                testing::a11y_tree(&mut window),
                testing::boxes(&mut window, &["comment-box"])
            )
        );
        let bounds = window.debug_bounds("comment-box").expect("drawn");
        // The first part opens the text; a press on the words after it reports nothing.
        window.simulate_click(bounds.origin + point(px(6.), px(8.)), Modifiers::none());
        window.simulate_click(bounds.origin + point(px(60.), px(8.)), Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.pressed.clone()), vec![0]);
    }

    #[test]
    fn the_parts_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(240.), px(80.)), |_, cx| {
                cx.new(|_| Probe::default())
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
