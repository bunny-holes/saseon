//! Text with parts that act, such as the times in a comment that take a video there.

use std::ops::Range;

use gpui::{
    App, ElementId, FocusHandle, FontWeight, HighlightStyle, InteractiveElement as _,
    InteractiveText, IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledText, UnderlineStyle, Window, div, px,
};

use crate::a11y::static_text;
use crate::draw::focus_visible;
use crate::theme::ActiveTheme as _;

/// What [`LinkedText`] calls with the place of the part pressed, among its parts.
type OnPart = std::rc::Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// How thick the line under the part the keyboard is on: as thick as the focus ring.
const FOCUS_LINE: f32 = 1.5;

/// A run of text that wraps as text does, with parts in the signal colour and semibold that act, such as `3:21` in a
/// comment. Each part is a link in the Tab order, named by its words, that Enter and Space press as the pointer does;
/// the part the keyboard is on is set in ink, lined and laid on the selection colour, which moves nothing. A press reports
/// the part's place among the parts. It takes the size of the text round it, and assistive technology reads the whole
/// text as static text with the parts as links. Put it on a panel: on the page's ground the signal colour does not
/// reach 4.5:1 in every scheme.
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
        self.press = Some(std::rc::Rc::new(press));
        self
    }
}

impl RenderOnce for LinkedText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let style = HighlightStyle {
            color: Some(theme.signal()),
            font_weight: Some(FontWeight::SEMIBOLD),
            ..HighlightStyle::default()
        };
        // One stop in the Tab order for each part, kept with the text from frame to frame.
        let count = if self.press.is_some() {
            self.parts.len()
        } else {
            0
        };
        let stops = window.use_keyed_state(
            ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), "parts".into()),
            cx,
            |_, _| Vec::<FocusHandle>::new(),
        );
        if stops.read(cx).len() != count {
            stops.update(cx, |stops, cx| {
                stops.resize_with(count, || cx.focus_handle().tab_stop(true));
            });
        }
        let stops = stops.read(cx).clone();
        let on = stops.iter().position(|stop| focus_visible(stop, window));
        let highlights = self.parts.iter().enumerate().map(|(at, part)| {
            let style = if Some(at) == on {
                // Ink on the selection colour, a pair the theme's contrast table holds.
                HighlightStyle {
                    color: Some(theme.ink()),
                    background_color: Some(theme.selection()),
                    underline: Some(UnderlineStyle {
                        thickness: px(FOCUS_LINE),
                        color: Some(theme.ink()),
                        wavy: false,
                    }),
                    ..style
                }
            } else {
                style
            };
            (part.clone(), style)
        });
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let text = InteractiveText::new(self.id.clone(), styled);
        let Some(press) = self.press else {
            return static_text(self.id, self.text, text).into_any_element();
        };
        let pointer = press.clone();
        let text = text.on_click(self.parts.clone(), move |at, window, cx| {
            pointer(&at, window, cx);
        });
        // The links the keyboard and assistive technology reach: no size, so the text alone is laid out and drawn.
        let links: Vec<_> = self
            .parts
            .iter()
            .zip(stops)
            .enumerate()
            .map(|(at, (part, stop))| {
                let press = press.clone();
                div()
                    .id(ElementId::NamedChild(
                        std::sync::Arc::new(self.id.clone()),
                        format!("part-{at}").into(),
                    ))
                    .role(Role::Link)
                    .aria_label(SharedString::from(self.text[part.clone()].to_owned()))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_0()
                    .track_focus(&stop)
                    .on_click(move |_, window, cx| press(&at, window, cx))
            })
            .collect();
        // The links have no size, so the text as a whole is what is brought into view.
        crate::a11y::brought_into_view(
            div()
                .id(ElementId::NamedChild(
                    std::sync::Arc::new(self.id.clone()),
                    "box".into(),
                ))
                .relative()
                .child(static_text(self.id, self.text, text))
                .children(links),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Modifiers, Render, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::styled::ThemeStyled as _;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::text::Step;
    use crate::theme::{Fill, Scheme, Theme, ThemeMode};

    #[derive(Default)]
    struct Probe {
        pressed: Vec<usize>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = *cx.theme();
            div()
                .p(px(10.))
                .w(px(220.))
                .h_full()
                .fill(Fill::Panel, &theme)
                .step(Step::Body)
                .child(
                    div().debug_selector(|| "comment-box".to_owned()).child(
                        LinkedText::new("comment", "0:42 is where it turns, and 1:05 ends it")
                            // The third part is off the text and is left out.
                            .parts([0..4, 28..32, 40..90])
                            .on_press(cx.listener(|this, at: &usize, _, _| this.pressed.push(*at))),
                    ),
                )
        }
    }

    #[gpui::test]
    fn a_press_on_a_part_says_which(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!(
            "structure",
            format!(
                "{}\n{}",
                test::a11y_tree(&mut window),
                test::boxes(&mut window, &["comment-box"])
            )
        );
        let bounds = window.debug_bounds("comment-box").expect("drawn");
        // The first part opens the text; a press on the words after it reports nothing.
        window.simulate_click(bounds.origin + point(px(6.), px(8.)), Modifiers::none());
        window.simulate_click(bounds.origin + point(px(60.), px(8.)), Modifiers::none());
        assert_eq!(probe.read_with(&window, |p, _| p.pressed.clone()), vec![0]);
    }

    /// Tab goes from part to part and Enter or Space presses the one it is on; the text keeps its box.
    #[gpui::test]
    fn the_keyboard_reaches_each_part(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (probe, window) = cx.add_window_view(|_, _| Probe::default());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let before = window.debug_bounds("comment-box");
        window.update(Window::focus_next);
        window.run_until_parked();
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        window.update(Window::focus_next);
        window.run_until_parked();
        let tree = test::a11y_tree(&mut window);
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(
            probe.read_with(&window, |p, _| p.pressed.clone()),
            vec![0, 1]
        );
        assert_eq!(window.debug_bounds("comment-box"), before);
        insta::assert_snapshot!("structure_keyboard", tree);
    }

    #[test]
    fn the_parts_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw(size(px(240.), px(80.)), |_, cx| {
                cx.new(|_| Probe::default())
            });
            insta::assert_snapshot!(format!("scene_{name}"), frame);
            // The second part with the keyboard on it: lined in ink on the selection colour.
            let frame = scene.draw_after(
                size(px(240.), px(80.)),
                |_, cx| cx.new(|_| Probe::default()),
                |window, cx| {
                    window.focus_next(cx);
                    window.focus_next(cx);
                    // A key, so the focus shows as the keyboard's.
                    window.dispatch_keystroke(
                        gpui::Keystroke::parse("shift").expect("a key GPUI knows"),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}_keyboard"), frame);
        }
    }
}
