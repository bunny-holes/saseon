//! A checkbox, as GPUI Kit's `checkbox::Checkbox` is: a box that is checked or not, and its label beside it.

use gpui::{
    App, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base as base;

use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::styled::StyledExt as _;
use crate::theme::{ActiveTheme as _, SANS, Theme};
use crate::{Disableable, Selectable, Sizable, component::Size};

/// The measures of a checkbox or a radio at one size: the box or the ring, the check, the radio's dot, the line with
/// its label, and the gap between the two.
#[derive(Clone, Copy)]
pub(crate) struct Measures {
    side: f32,
    check: f32,
    dot: f32,
    row: f32,
    label: f32,
    gap: f32,
}

impl Measures {
    /// The measures at `size`. Medium is the draft's: an 18px box in a line as tall as a switch's, with the label set as
    /// a switch's is.
    pub(crate) const fn of(size: Size) -> Self {
        match size {
            Size::XSmall => Self {
                side: 12.,
                check: 10.,
                dot: 4.,
                row: 16.,
                label: 12.,
                gap: 6.,
            },
            Size::Small => Self {
                side: 14.,
                check: 12.,
                dot: 6.,
                row: 18.,
                label: 13.,
                gap: 6.,
            },
            Size::Large => Self {
                side: 22.,
                check: 18.,
                dot: 10.,
                row: 26.,
                label: 17.,
                gap: 10.,
            },
            Size::Medium | Size::Size(_) => Self {
                side: 18.,
                check: 14.,
                dot: 8.,
                row: 22.,
                label: 15.,
                gap: 8.,
            },
        }
    }
}

/// The draft's `leading-snug`, 1.375.
const LEADING: f32 = 1.375;
/// A disabled switch's dimming: the draft's `disabled:opacity-40`.
const DISABLED_OPACITY: f32 = 0.4;

/// A controlled checkbox. Without [`Self::on_click`] it stays a read-only specimen.
///
/// Under it is the behaviour layer's `Checkbox`: Tab reaches it, Space and Enter turn it as a press does, and assistive
/// technology reads it as a checkbox that is checked or not. A disabled one, or a specimen, is out of the Tab order and
/// deaf to the pointer and the keys. The label is part of it, so a press on the label turns it too.
///
/// It is drawn as a switch is, in its tokens: off, the box is the panel in a hair line; on, it is the accent in an ink
/// line with the check in the colour on the accent; the focus ring goes round the box. A disabled one dims, label and
/// all. It is [`Sizable`]: Medium, the default, is a switch's line.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    name: Option<SharedString>,
    label: Option<SharedString>,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    size: Size,
    change: Option<Callback<bool>>,
    tip: Option<SharedString>,
    children: Vec<gpui::AnyElement>,
    style: gpui::StyleRefinement,
}

impl Checkbox {
    /// A checkbox with a stable id, unchecked, with no label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            label: None,
            checked: false,
            indeterminate: false,
            disabled: false,
            size: Size::Medium,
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

    /// Shows `label` after the box and names the checkbox by it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Gives assistive technology `name` for the checkbox, in place of its label or its id.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Whether the box stands between checked and not, as a group's does while only some of it is checked, as GPUI
    /// Kit's: a dash on the accent, read as mixed. Pressed, it asks to be checked.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Whether the box is checked.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Reports the state asked for, the opposite of [`Self::checked`]. The host supplies it on the next render.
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

/// Dimmed, out of the Tab order and deaf.
impl Disableable for Checkbox {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The box, its check and its label at four sizes: 12, 14, 18 (the default, the draft's) and 22px boxes.
impl Sizable for Checkbox {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Selected is checked, as in GPUI Kit.
impl Selectable for Checkbox {
    fn selected(self, selected: bool) -> Self {
        self.checked(selected)
    }

    fn is_selected(&self) -> bool {
        self.checked
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Checkbox {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

/// As GPUI Kit's, what it holds is drawn after its label.
impl gpui::ParentElement for Checkbox {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // The ring goes round the box, where the keyboard has taken the focus.
        let keyboard = focus_visible(&focus, window);
        let checked = self.checked;
        let name = self
            .name
            .clone()
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| self.id.to_string().into());
        #[cfg(feature = "test-support")]
        let trace = name.clone();
        // Without a callback the checkbox is a specimen: the behaviour layer reports it disabled and keeps it out of the
        // Tab order, but it is drawn dimmed only when it is disabled.
        let change = self.change.filter(|_| !self.disabled);
        let group = SharedString::from(format!("checkbox-{}", self.id));
        let selector = self.id.to_string();
        let measures = Measures::of(self.size);
        let indicator = indicator(
            &selector,
            group.clone(),
            measures,
            if self.indeterminate {
                Mark::Dash
            } else {
                Mark::Check
            },
            checked || self.indeterminate,
            change.is_some(),
            keyboard,
            &theme,
        );
        let control = base::Checkbox::new(self.id.clone())
            .track_focus(&focus)
            .checked(checked)
            .indeterminate(self.indeterminate)
            .disabled(change.is_none())
            .accessibility_label(name)
            .group(group);
        let control = row(
            control,
            &selector,
            measures,
            self.label,
            self.disabled,
            &theme,
        )
        .child(indicator)
        .refine_style(&self.style)
        .children(self.children);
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
                .cursor_pointer()
                .active(|style| style.opacity(0.75))
                .on_change(move |state, _, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    change(&(state == base::CheckboxState::Checked), window, cx);
                })
                .into_any_element(),
        }
    }
}

/// What a checked indicator shows: a checkbox's check or dash, or a radio's dot.
#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Check,
    Dash,
    Dot,
}

/// The box of a checkbox or the ring of a radio, `selector` naming it and what it holds for tests: off, the panel in a
/// hair line; on, the accent in an ink line with its mark in the colour on the accent. Under the pointer its line turns
/// ink, when it can be turned, and where the keyboard has taken the focus the ring goes round it.
#[expect(
    clippy::too_many_arguments,
    reason = "what the indicator draws from, each a plain value"
)]
pub(crate) fn indicator(
    selector: &str,
    group: SharedString,
    measures: Measures,
    mark: Mark,
    checked: bool,
    interactive: bool,
    keyboard: bool,
    theme: &Theme,
) -> Div {
    let (line, fill) = if checked {
        (theme.ink(), theme.accent())
    } else {
        (theme.hair(), theme.panel())
    };
    let box_selector = format!("{selector}-box");
    let mark_selector = format!("{selector}-mark");
    let theme = *theme;
    div()
        .debug_selector(move || box_selector)
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(measures.side))
        .border_1()
        .border_color(line)
        .bg(fill)
        .when(matches!(mark, Mark::Dot), Styled::rounded_full)
        .when(interactive, |indicator| {
            indicator.group_hover(group, move |style| {
                style.border_color(theme.ink()).bg(if checked {
                    theme.hover(theme.accent())
                } else {
                    theme.panel2()
                })
            })
        })
        .when(checked, |indicator| {
            indicator.child(match mark {
                Mark::Check | Mark::Dash => svg()
                    .debug_selector(move || mark_selector)
                    .path(if matches!(mark, Mark::Dash) {
                        IconName::Minus.path()
                    } else {
                        IconName::Check.path()
                    })
                    .size(px(measures.check))
                    .text_color(theme.onaccent())
                    .into_any_element(),
                Mark::Dot => div()
                    .debug_selector(move || mark_selector)
                    .size(px(measures.dot))
                    .rounded_full()
                    .bg(theme.onaccent())
                    .into_any_element(),
            })
        })
        .when(keyboard, |indicator| {
            indicator.child(focus_ring(Cut::default(), theme.ring()))
        })
}

/// Lays out the behaviour layer's checkbox or radio as the line it is drawn as: the indicator the caller adds, then the
/// label if it has one. A disabled one dims, label and all.
pub(crate) fn row<E: Styled + ParentElement + InteractiveElement + gpui::prelude::FluentBuilder>(
    control: E,
    selector: &str,
    measures: Measures,
    label: Option<SharedString>,
    disabled: bool,
    theme: &Theme,
) -> RowWith<E> {
    let row_selector = selector.to_owned();
    let label_selector = format!("{selector}-label");
    let ink = theme.ink();
    RowWith {
        control: control
            .debug_selector(move || row_selector)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(measures.gap))
            .h(px(measures.row))
            .when(disabled, |control| control.opacity(DISABLED_OPACITY)),
        label: label.map(|label| {
            div()
                .debug_selector(move || label_selector)
                .font_family(SANS)
                .text_size(px(measures.label))
                .font_weight(FontWeight::MEDIUM)
                .line_height(px(measures.label * LEADING))
                .text_color(ink)
                .child(label)
        }),
    }
}

/// A line waiting for its indicator, which goes before the label.
pub(crate) struct RowWith<E> {
    control: E,
    label: Option<Div>,
}

impl<E: ParentElement> RowWith<E> {
    /// The line with `indicator` first.
    pub(crate) fn child(self, indicator: Div) -> E {
        self.control.child(indicator).children(self.label)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, Role, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::assets::Assets;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, ThemeMode};

    /// A host that holds the state and gives it back, as an app does.
    struct Host {
        checked: bool,
        disabled: bool,
        changes: usize,
    }

    impl Render for Host {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let host = cx.entity();
            div().flex().gap(px(8.)).child(
                Checkbox::new("replace")
                    .label("Replace the old one")
                    .checked(self.checked)
                    .disabled(self.disabled)
                    .on_click(move |checked, _, cx| {
                        host.update(cx, |host, cx| {
                            host.checked = *checked;
                            host.changes += 1;
                            cx.notify();
                        });
                    }),
            )
        }
    }

    fn host(cx: &mut TestAppContext, disabled: bool) -> (gpui::Entity<Host>, VisualTestContext) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            crate::app::install(cx, crate::app::Commands::new("saseon"));
        });
        test::open(cx, |_, _| Host {
            checked: false,
            disabled,
            changes: 0,
        })
    }

    fn found(window: &mut VisualTestContext) -> test::ElementSnapshot {
        window.update(|window, _| window.find("replace"))
    }

    #[gpui::test]
    fn the_keyboard_and_the_pointer_turn_a_checkbox(cx: &mut TestAppContext) {
        let (host, mut window) = host(cx, false);
        let checkbox = found(&mut window);
        assert_eq!(checkbox.role(), Some(Role::CheckBox));
        assert_eq!(checkbox.label(), Some("Replace the old one"));
        assert_eq!(checkbox.checked(), Some(false));
        assert_eq!(checkbox.disabled(), None);

        // Tab reaches it, and Space and Enter each turn it once.
        window.simulate_keystrokes("tab");
        assert_eq!(found(&mut window).focused(), Some(true));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(true));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(false));
        // So does the pointer, on the box or the label.
        window.update(|window, cx| window.click("replace", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(true));
        assert_eq!(host.read_with(&window, |host, _| host.changes), 3);
    }

    #[gpui::test]
    fn a_disabled_checkbox_is_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        let (host, mut window) = host(cx, true);
        assert_eq!(found(&mut window).disabled(), Some(true));
        window.simulate_keystrokes("tab");
        assert_ne!(found(&mut window).focused(), Some(true));
        window.update(|window, cx| window.press("space", cx));
        window.update(|window, cx| window.click("replace", cx));
        assert_eq!(found(&mut window).checked(), Some(false));
        assert_eq!(host.read_with(&window, |host, _| host.changes), 0);
    }

    #[test]
    fn selected_is_checked() {
        assert!(Checkbox::new("a").selected(true).is_selected());
        assert!(!Checkbox::new("a").checked(true).selected(false).checked);
    }

    struct Probe {
        checked: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).flex().child(
                Checkbox::new("probe")
                    .label("Replace the old one")
                    .checked(self.checked)
                    .disabled(self.disabled),
            )
        }
    }

    /// Each state by its name: whether it is checked, and whether it is dimmed.
    const STATES: [(&str, bool, bool); 3] = [
        ("off", false, false),
        ("on", true, false),
        ("dimmed", true, true),
    ];

    #[gpui::test]
    fn each_state_keeps_its_tree_and_boxes(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for (name, checked, disabled) in STATES {
            let (_probe, window) = cx.add_window_view(|_, _| Probe { checked, disabled });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            insta::assert_snapshot!(
                format!("structure_{name}"),
                format!(
                    "{}\n{}",
                    test::a11y_tree(&mut window),
                    test::boxes(
                        &mut window,
                        &["probe", "probe-box", "probe-mark", "probe-label"]
                    )
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (name, checked, disabled) in STATES {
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
                    scene.draw(size(px(400.), px(140.)), |_, cx| {
                        cx.new(|_| Probe { checked, disabled })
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

    use super::Checkbox;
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
                            Checkbox::new(("size", at))
                                .label("Sync")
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

    /// GPUI Kit's shape: a tip, and words held after the label.
    mod kit_shape {
        use gpui::{
            Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _,
            Window, div, px,
        };

        use super::super::Checkbox;
        use crate::radio::Radio;
        use crate::theme::ActiveTheme as _;

        struct Probe;

        impl Probe {
            fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
                Self
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .p(px(8.))
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .bg(cx.theme().panel())
                    .child(
                        Checkbox::new("terms")
                            .label("Agree")
                            .tooltip("Read them first")
                            .on_click(|_, _, _| {})
                            .child(
                                div()
                                    .debug_selector(|| "terms-more".into())
                                    .child("Later too."),
                            ),
                    )
                    .child(
                        Radio::new("plan")
                            .label("Monthly")
                            .tooltip("Billed each month")
                            .child(
                                div()
                                    .debug_selector(|| "plan-more".into())
                                    .child("Cancel any time."),
                            ),
                    )
                    .child(
                        Checkbox::new("all")
                            .label("All files")
                            .indeterminate(true)
                            .on_change(|_, _, _| {}),
                    )
            }
        }

        crate::test::states!(
            Probe::new,
            (320., 130.),
            ["terms", "terms-more", "plan", "plan-more", "all-mark"]
        );

        /// A box between checked and not asks to be checked when pressed.
        #[gpui::test]
        fn an_indeterminate_box_asks_to_be_checked(cx: &mut gpui::TestAppContext) {
            cx.update(|cx| {
                cx.set_global(crate::theme::Theme::new(
                    &crate::theme::Scheme::SASEON,
                    crate::theme::ThemeMode::Light,
                ));
            });
            let asked = std::rc::Rc::new(std::cell::Cell::new(None));
            let heard = asked.clone();
            let (_, window) = cx.add_window_view(move |_, _| Mixed(heard));
            window.run_until_parked();
            let at = window.debug_bounds("mixed-box").expect("drawn").center();
            window.simulate_click(at, gpui::Modifiers::none());
            window.run_until_parked();
            assert_eq!(asked.get(), Some(true));
        }

        struct Mixed(std::rc::Rc<std::cell::Cell<Option<bool>>>);

        impl Render for Mixed {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let asked = self.0.clone();
                div().p(px(8.)).child(
                    Checkbox::new("mixed")
                        .indeterminate(true)
                        .on_change(move |checked, _, _| asked.set(Some(*checked))),
                )
            }
        }
    }
}
