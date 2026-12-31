//! Radios, as GPUI Kit's `radio::{Radio, RadioGroup}` are: one choice of a few, each a ring and its label.

use std::rc::Rc;

use gpui::{
    App, Axis, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use gpui_base as base;

use crate::callback::Callback;
use crate::checkbox::{Measures, indicator, row};
use crate::draw::focus_visible;
use crate::draw::{Fade, Made};
use crate::styled::StyledExt as _;
use crate::theme::ActiveTheme as _;
use crate::theme::unit;
use crate::{Disableable, Sizable, component::Size};

/// What a group reports: the index of the radio chosen.
type Choose = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The space between the radios of a group, across and down.
const GAP_ACROSS: f32 = 16.;
const GAP_DOWN: f32 = 8.;

/// One choice: a ring, filled with a dot while it is the one chosen, and its label beside it. Without
/// [`Self::on_click`] it stays a read-only specimen.
///
/// Under it is the behaviour layer's `Radio`: assistive technology reads it as a radio button, checked or not, and a
/// press on it or its label chooses it. In a [`RadioGroup`] the group owns the keys, the Tab stop and which one is
/// checked; alone, Tab reaches it and Space chooses it.
///
/// It is drawn as a [`Checkbox`](crate::checkbox::Checkbox) is, round: off, the panel in a hair line; on, the accent in
/// an ink line with a dot in the colour on the accent. A disabled one dims, label and all. It is [`Sizable`], as a checkbox is.
#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    name: Option<SharedString>,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    size: Size,
    position: Option<(usize, usize)>,
    change: Option<Callback<bool>>,
    tip: Option<SharedString>,
    children: Vec<gpui::AnyElement>,
    style: gpui::StyleRefinement,
}

impl Radio {
    /// A radio with a stable id, not chosen, with no label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            label: None,
            checked: false,
            disabled: false,
            size: Size::Medium,
            position: None,
            change: None,
            tip: None,
            children: Vec::new(),
            style: gpui::StyleRefinement::default(),
        }
    }
    /// A tip under the pointer and the keyboard focus, as GPUI Kit's.
    #[must_use]
    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// GPUI Kit's tip delay: saseon's tips keep one delay everywhere, so it is taken and not used.
    #[must_use]
    pub fn tooltip_show_delay(self, _delay: std::time::Duration) -> Self {
        self
    }

    /// Shows `label` after the ring and names the radio by it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Gives assistive technology `name` for the radio, in place of its label or its id.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Whether it is the one chosen.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Reports `true` when a press or a key chooses it while it is not chosen. The host supplies it on the next render.
    #[must_use]
    pub fn on_click(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }

    /// Another name for [`Self::on_click`], as GPUI Kit has it. The last callback given by either name is the one.
    #[must_use]
    pub fn on_change(self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(change)
    }
}

impl Radio {
    /// Dimmed, out of the Tab order and deaf, as GPUI Kit's, without [`Disableable`] in scope.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Dimmed, out of the Tab order and deaf.
impl Disableable for Radio {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The ring, its dot and its label at a checkbox's four sizes.
impl Sizable for Radio {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// A radio named by its label, as in GPUI Kit: `RadioGroup::new(id).child("Light")`.
impl From<&'static str> for Radio {
    fn from(label: &'static str) -> Self {
        Self::new(label).label(label)
    }
}

/// A radio named by its label, as in GPUI Kit.
impl From<SharedString> for Radio {
    fn from(label: SharedString) -> Self {
        Self::new(label.clone()).label(label)
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Radio {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

/// As GPUI Kit's, what it holds is drawn after its label.
impl gpui::ParentElement for Radio {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let keyboard = focus_visible(&focus, window);
        let checked = self.checked;
        let name = self
            .name
            .clone()
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| self.id.to_string().into());
        #[cfg(feature = "test-support")]
        let trace = name.clone();
        let change = self.change.filter(|_| !self.disabled);
        let group = SharedString::from(format!("radio-{}", self.id));
        let measures = Measures::of(self.size).at(window);
        let ring = indicator(
            &self.id,
            group.clone(),
            measures,
            Made::Radio,
            checked,
            change.is_some() && !checked,
            self.disabled,
            keyboard,
            &theme,
        );
        let control = base::Radio::new(self.id.clone())
            .track_focus(&focus)
            .checked(checked)
            .disabled(change.is_none())
            .accessibility_label(name)
            .when_some(self.position, |radio, (at, count)| {
                radio.set_position(at, count)
            })
            .group(group);
        let control = row(
            control,
            &self.id,
            measures,
            self.label,
            self.disabled,
            &theme,
        )
        .child(ring)
        .refine_style(&self.style)
        .children(self.children.into_iter().map(|child| {
            if self.disabled {
                div()
                    .opacity(Fade::Disabled.share())
                    .child(child)
                    .into_any_element()
            } else {
                child
            }
        }));
        let control = match self.tip {
            Some(tip) => crate::tooltip::with_tooltip(
                control,
                self.id.clone(),
                tip,
                crate::tooltip::Placement::Bottom,
                keyboard,
                window,
                cx,
            ),
            None => control,
        };
        #[cfg(feature = "test-support")]
        let control = crate::test::ControlTrace::watch(control, trace.to_string(), None, cx);
        match change {
            None => control.into_any_element(),
            Some(change) => control
                .when(!checked, gpui::Styled::cursor_pointer)
                .on_change(move |checked, _, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    change(&checked, window, cx);
                })
                .into_any_element(),
        }
    }
}

/// A few [`Radio`]s, one of them chosen: down a column unless told [`Self::horizontal`]. Built as GPUI Kit's is: an
/// id, the radios ([`Self::child`], or their labels), [`Self::selected_index`] and [`Self::on_click`], which reports
/// the index a press or a key chooses. The host gives the index back on the next render.
///
/// Under it is the behaviour layer's `RadioGroup`, the WAI-ARIA radio group: one stop in the Tab order, on the chosen
/// radio; the arrows move to the next or the previous one, round from either end, and choose it; Space chooses the one
/// the focus is on. A disabled radio is passed by. Name it by [`Self::accessibility_label`]: assistive technology reads
/// the group by it before its radios.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    name: Option<SharedString>,
    radios: Vec<Radio>,
    axis: Axis,
    selected: Option<usize>,
    disabled: bool,
    change: Option<Choose>,
    style: gpui::StyleRefinement,
}

impl RadioGroup {
    /// A group with a stable id, down a column, with none chosen.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            radios: Vec::new(),
            axis: Axis::Vertical,
            selected: None,
            disabled: false,
            change: None,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// A group down a column, as [`Self::new`] is.
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id)
    }

    /// A group along a line, wrapping where it runs out of room.
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self::new(id).layout(Axis::Horizontal)
    }

    /// Lays the radios down a column ([`Axis::Vertical`]) or along a line ([`Axis::Horizontal`]).
    #[must_use]
    pub fn layout(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Names the group for assistive technology.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Adds a radio, or a label that becomes one.
    #[must_use]
    pub fn child(mut self, radio: impl Into<Radio>) -> Self {
        self.radios.push(radio.into());
        self
    }

    /// Adds radios, or labels that become them.
    #[must_use]
    pub fn children(mut self, radios: impl IntoIterator<Item = impl Into<Radio>>) -> Self {
        self.radios.extend(radios.into_iter().map(Into::into));
        self
    }

    /// Which radio is chosen, by its place, or none.
    #[must_use]
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Reports the index of the radio a press or a key chooses.
    #[must_use]
    pub fn on_click(mut self, change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }

    /// Another name for [`Self::on_click`], as GPUI Kit has it. The last callback given by either name is the one.
    #[must_use]
    pub fn on_change(self, change: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(change)
    }
}

/// Every radio of the group disabled.
impl Disableable for RadioGroup {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for RadioGroup {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let count = self.radios.len();
        let selector = self.id.clone();
        let group = base::RadioGroup::new(self.id)
            .axis(self.axis)
            .debug_selector(|| selector.to_string())
            .when_some(self.name, gpui::StatefulInteractiveElement::aria_label)
            .flex()
            .map(|group| match self.axis {
                Axis::Vertical => group.flex_col().gap(unit(GAP_DOWN)),
                Axis::Horizontal => group.flex_wrap().items_center().gap(unit(GAP_ACROSS)),
            })
            .refine_style(&self.style);
        let disabled = self.disabled;
        let selected = self.selected;
        let change = self.change;
        group.children(self.radios.into_iter().enumerate().map(|(at, mut radio)| {
            radio.position = Some((at + 1, count));
            let off = radio.disabled || disabled;
            radio
                .checked(selected == Some(at))
                .disabled(off)
                .when_some(change.clone(), |radio, change| {
                    radio.on_click(move |_, window, cx| change(&at, window, cx))
                })
        }))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Render, Role, TestAppContext, VisualTestContext, div, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

    /// A host that holds the choice and gives it back, as an app does.
    struct Host {
        chosen: usize,
        changes: usize,
    }

    impl Render for Host {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let host = cx.entity();
            div().flex().child(
                RadioGroup::horizontal("columns")
                    .accessibility_label("Columns")
                    .child("One")
                    .child(Radio::new("two").label("Two"))
                    .child(Radio::new("off").label("Off").disabled(true))
                    .child("Four")
                    .selected_index(Some(self.chosen))
                    .on_click(move |at, _, cx| {
                        let at = *at;
                        host.update(cx, |host, cx| {
                            host.chosen = at;
                            host.changes += 1;
                            cx.notify();
                        });
                    }),
            )
        }
    }

    fn host(cx: &mut TestAppContext) -> (gpui::Entity<Host>, VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, |_, _| Host {
            chosen: 0,
            changes: 0,
        })
    }

    fn checked(window: &mut VisualTestContext, id: &'static str) -> Option<bool> {
        window.update(|window, _| window.find(id)).checked()
    }

    #[gpui::test]
    fn a_group_is_one_tab_stop_and_the_arrows_choose(cx: &mut TestAppContext) {
        let (host, mut window) = host(cx);
        let one = window.update(|window, _| window.find("One"));
        assert_eq!(one.role(), Some(Role::RadioButton));
        assert_eq!(one.label(), Some("One"));
        assert_eq!(one.checked(), Some(true));
        assert_eq!(checked(&mut window, "two"), Some(false));

        // Tab enters on the chosen radio; the arrows move and choose, passing the disabled one by, round from the end.
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("One")).focused(),
            Some(true)
        );
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "two"), Some(true));
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "Four"), Some(true));
        assert_eq!(checked(&mut window, "off"), Some(false));
        window.simulate_keystrokes("right");
        window.run_until_parked();
        assert_eq!(checked(&mut window, "One"), Some(true));
        // The pointer chooses too; the disabled one stays deaf.
        window.update(|window, cx| window.click("two", cx));
        window.run_until_parked();
        window.update(|window, cx| window.click("off", cx));
        window.run_until_parked();
        assert_eq!(host.read_with(&window, |host, _| host.chosen), 1);
        assert_eq!(host.read_with(&window, |host, _| host.changes), 4);
        assert_eq!(
            window.update(|window, _| window.find("off")).disabled(),
            Some(true)
        );
    }

    struct Probe {
        chosen: Option<usize>,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .flex()
                .items_start()
                .child(
                    RadioGroup::new("look")
                        .accessibility_label("Look")
                        .child(Radio::new("light").label("Light"))
                        .child(Radio::new("dark").label("Dark"))
                        .selected_index(self.chosen)
                        .disabled(self.disabled),
                )
        }
    }

    /// Each state by its name: which radio is chosen, and whether the group is dimmed.
    const STATES: [(&str, Option<usize>, bool); 3] = [
        ("none", None, false),
        ("second", Some(1), false),
        ("dimmed", Some(0), true),
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (name, chosen, disabled) in STATES {
            let (_probe, window) = cx.add_window_view(|_, _| Probe { chosen, disabled });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(
                        &mut window,
                        &[
                            "look",
                            "light",
                            "light-box",
                            "light-mark",
                            "light-label",
                            "dark",
                            "dark-box",
                            "dark-mark",
                            "dark-label",
                        ]
                    )
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (name, chosen, disabled) in STATES {
                let mut scene = SceneTest::new(Assets);
                scene
                    .app()
                    .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, mode)));
                insta::assert_snapshot!(
                    format!(
                        "scene_{}_{name}",
                        if mode == ThemeMode::Dark {
                            "dark"
                        } else {
                            "light"
                        }
                    ),
                    scene.draw(size(px(400.), px(160.)), |_, cx| {
                        cx.new(|_| Probe { chosen, disabled })
                    })
                );
            }
        }
    }
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::Radio;
    use crate::assets::Assets;
    use crate::test::SceneTest;
    use crate::theme::{Scheme, Theme, ThemeMode};
    use crate::{Sizable as _, component::Size};

    /// The part at each size, from the smallest.
    struct Sizes;

    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(200.))
                .children(
                    [Size::XSmall, Size::Small, Size::Medium, Size::Large]
                        .into_iter()
                        .enumerate()
                        .map(|(at, size)| {
                            Radio::new(("size", at))
                                .label("Light")
                                .checked(at % 2 == 0)
                                .with_size(size)
                        }),
                )
        }
    }

    #[test]
    fn each_size_in_the_light_look() {
        let mut scene = SceneTest::new(Assets);
        scene
            .app()
            .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        insta::assert_snapshot!(
            "sizes",
            scene.draw(size(px(216.), px(160.)), |_, cx| cx.new(|_| Sizes))
        );
    }
}
