//! Each part's examples, drawn one at a time, as the homepage's page for the part holds them: the web gallery at
//! `?part=checkbox&example=disabled`, or the gallery on a desktop with `SASEON_PART` and `SASEON_EXAMPLE`.
//!
//! An example is a function of [`Demo`], the view, as an app's view draws its own parts: its page shows the function
//! as it is written here, read out of this folder when the site is built, beside the frame that draws it. Each part's
//! module also says which keys its page lists, in `KEYS`, and its tests press each of them.

mod button;
mod checkbox;
mod input;
mod link;
mod linked_text;
mod radio;
mod slider;
mod switch;
mod tabs;
mod tag;
mod toggle;
mod toggle_group;

use gpui::{
    AnyElement, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    px,
};
use saseon::ActiveTheme as _;
use saseon::input::InputState;
use saseon::theme::SANS;

/// A part of saseon with a page of its own, by the name its page and the gallery's `part` take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Part {
    Button,
    Toggle,
    ToggleGroup,
    Checkbox,
    Radio,
    Switch,
    Tabs,
    Tag,
    Link,
    LinkedText,
    Input,
    Slider,
}

impl Part {
    /// Every part with a page, in the order of the homepage's list.
    pub(crate) const ALL: [Self; 12] = [
        Self::Button,
        Self::Toggle,
        Self::ToggleGroup,
        Self::Checkbox,
        Self::Radio,
        Self::Switch,
        Self::Tabs,
        Self::Tag,
        Self::Link,
        Self::LinkedText,
        Self::Input,
        Self::Slider,
    ];

    /// Its name in a page's address and in `?part=`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Toggle => "toggle",
            Self::ToggleGroup => "toggle-group",
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
            Self::Switch => "switch",
            Self::Tabs => "tabs",
            Self::Tag => "tag",
            Self::Link => "link",
            Self::LinkedText => "linked-text",
            Self::Input => "input",
            Self::Slider => "slider",
        }
    }

    /// The part `name` names, if any does.
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }

    /// Its examples by name, in the order of its page; the first is the one its page opens with.
    pub(crate) const fn examples(self) -> &'static [&'static str] {
        match self {
            Self::Button => &button::EXAMPLES,
            Self::Toggle => &toggle::EXAMPLES,
            Self::ToggleGroup => &toggle_group::EXAMPLES,
            Self::Checkbox => &checkbox::EXAMPLES,
            Self::Radio => &radio::EXAMPLES,
            Self::Switch => &switch::EXAMPLES,
            Self::Tabs => &tabs::EXAMPLES,
            Self::Tag => &tag::EXAMPLES,
            Self::Link => &link::EXAMPLES,
            Self::LinkedText => &linked_text::EXAMPLES,
            Self::Input => &input::EXAMPLES,
            Self::Slider => &slider::EXAMPLES,
        }
    }

    /// The example `name` names, or the part's first.
    pub(crate) fn example(self, name: Option<&str>) -> &'static str {
        let examples = self.examples();
        name.and_then(|name| examples.iter().find(|example| **example == name))
            .unwrap_or(&examples[0])
    }
}

/// One example of one part, alone in the window, and what it changes.
pub(crate) struct Demo {
    part: Part,
    example: &'static str,
    /// Whether the checkbox or the switch is on.
    on: bool,
    /// The place of the radio chosen.
    chosen: usize,
    /// How many times the button, the tag or the link was pressed.
    presses: usize,
    /// Where the slider stands, from 0 to 1.
    value: f32,
    /// The input's text, made the first time it is drawn.
    field: Option<Entity<InputState>>,
}

impl Demo {
    /// The example `example` of `part`, as it starts.
    pub(crate) fn new(part: Part, example: &'static str) -> Self {
        let mut demo = Self {
            part,
            example,
            on: false,
            chosen: 0,
            presses: 0,
            value: 0.,
            field: None,
        };
        match part {
            Part::Checkbox => checkbox::start(example, &mut demo),
            Part::Radio => radio::start(example, &mut demo),
            Part::Switch => switch::start(example, &mut demo),
            Part::ToggleGroup => toggle_group::start(example, &mut demo),
            Part::Slider => slider::start(example, &mut demo),
            _ => {}
        }
        demo
    }
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.part == Part::Input {
            input::prepare(self.example, self, window, cx);
        }
        let theme = *cx.theme();
        let example: AnyElement = match self.part {
            Part::Button => button::draw(self.example, self, cx),
            Part::Toggle => toggle::draw(self.example, self, cx),
            Part::ToggleGroup => toggle_group::draw(self.example, self, cx),
            Part::Checkbox => checkbox::draw(self.example, self, cx),
            Part::Radio => radio::draw(self.example, self, cx),
            Part::Switch => switch::draw(self.example, self, cx),
            Part::Tabs => tabs::draw(self.example, self, cx),
            Part::Tag => tag::draw(self.example, self, cx),
            Part::Link => link::draw(self.example, self, cx),
            Part::LinkedText => linked_text::draw(self.example, self, cx),
            Part::Input => input::draw(self.example, self, cx),
            Part::Slider => slider::draw(self.example, self, cx),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(PADDING))
            .bg(theme.ground)
            .text_color(theme.ink)
            .font_family(SANS)
            .child(example)
    }
}

/// The room round an example in its frame.
const PADDING: f32 = 24.;

/// Parts side by side, as an example shows a part's kinds.
fn row() -> gpui::Div {
    div().flex().flex_wrap().items_center().gap(px(12.))
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext, size};
    use saseon::assets::Assets;
    use saseon::test::{self, SceneTest};
    use saseon::theme::{Scheme, Theme, ThemeMode};

    use super::*;

    /// The size of an example's frame on its page.
    pub(super) const FRAME: (f32, f32) = (720., 240.);

    /// Opens `example` of `part` alone, in saseon's light look.
    pub(super) fn open(
        cx: &mut TestAppContext,
        part: Part,
        example: &'static str,
    ) -> (Entity<Demo>, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (demo, window) = test::open(cx, move |_, _| Demo::new(part, example));
        window.simulate_resize(size(px(FRAME.0), px(FRAME.1)));
        window.run_until_parked();
        (demo, window)
    }

    /// The line of the accessibility tree that names `name`, for a part the window does not find by its id.
    pub(super) fn line(window: &mut VisualTestContext, name: &str) -> String {
        let tree = test::a11y_tree(window);
        tree.lines()
            .find(|line| line.contains(&format!("\"{name}\"")))
            .unwrap_or_else(|| panic!("nothing named {name} in\n{tree}"))
            .to_owned()
    }

    #[test]
    fn each_part_lists_keys_its_tests_press() {
        for keys in [
            &super::button::KEYS[..],
            &super::toggle::KEYS[..],
            &super::toggle_group::KEYS[..],
            &super::checkbox::KEYS[..],
            &super::radio::KEYS[..],
            &super::switch::KEYS[..],
            &super::tabs::KEYS[..],
            &super::tag::KEYS[..],
            &super::link::KEYS[..],
            &super::linked_text::KEYS[..],
            &super::input::KEYS[..],
            &super::slider::KEYS[..],
        ] {
            assert_eq!(
                keys[0].0, "Tab",
                "a part's keys start with the one that reaches it"
            );
        }
    }

    #[test]
    fn each_part_and_example_has_its_own_name() {
        for part in Part::ALL {
            assert_eq!(Part::named(part.name()), Some(part));
            for example in part.examples() {
                assert_eq!(part.example(Some(example)), *example);
            }
            assert_eq!(part.example(Some("no such example")), part.examples()[0]);
            assert_eq!(part.example(None), part.examples()[0]);
        }
        assert_eq!(Part::named("no such part"), None);
    }

    #[gpui::test]
    fn each_example_keeps_what_a_screen_reader_is_told(cx: &mut TestAppContext) {
        for part in Part::ALL {
            for example in part.examples() {
                let (_, mut window) = open(cx, part, example);
                insta::assert_snapshot!(
                    format!("structure_{}_{example}", part.name()),
                    test::a11y_tree(&mut window)
                );
            }
        }
    }

    #[test]
    fn each_example_keeps_its_scene() {
        for part in Part::ALL {
            for example in part.examples() {
                let mut scene = SceneTest::new(Assets);
                scene.app().update(|cx| {
                    saseon::init(cx);
                    cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
                    cx.set_reduce_motion(true);
                });
                insta::assert_snapshot!(
                    format!("scene_{}_{example}", part.name()),
                    scene.draw(size(px(FRAME.0), px(FRAME.1)), |_, cx| {
                        cx.new(|_| Demo::new(part, example))
                    })
                );
            }
        }
    }
}
