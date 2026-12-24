//! The draft's `Toggle` (`design/src/lib/components/Toggle.svelte`): a switch, 42 by 22. With a label it is the draft's
//! `Option` (`design/src/lib/components/Option.svelte`): an icon, the label and the switch on one line.

use gpui::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, svg,
};
use gpui_base as base;

use crate::callback::Callback;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::styled::StyledExt as _;
use crate::theme::{ActiveTheme as _, SANS, Theme};
use crate::{Sizable, component::Size};

/// The measures of a switch at one size: its box, its knob and where the knob stands, and the line with a label.
#[derive(Clone, Copy)]
struct Measures {
    width: f32,
    height: f32,
    knob: f32,
    /// How far the knob stands from the inside of the line, at the top and, while off, at the left.
    inset: f32,
    row: f32,
    icon: f32,
    title: f32,
}

impl Measures {
    /// The measures at `size`. Medium is the draft's: 42 by 22, a 12px knob 4px in (25px from the left while on).
    const fn of(size: Size) -> Self {
        match size {
            Size::XSmall => Self {
                width: 28.,
                height: 16.,
                knob: 8.,
                inset: 3.,
                row: 16.,
                icon: 14.,
                title: 12.,
            },
            Size::Small => Self {
                width: 34.,
                height: 18.,
                knob: 10.,
                inset: 3.,
                row: 18.,
                icon: 16.,
                title: 13.,
            },
            Size::Large => Self {
                width: 50.,
                height: 26.,
                knob: 14.,
                inset: 5.,
                row: 26.,
                icon: 22.,
                title: 17.,
            },
            Size::Medium | Size::Size(_) => Self {
                width: 42.,
                height: 22.,
                knob: 12.,
                inset: 4.,
                row: 22.,
                icon: 20.,
                title: 15.,
            },
        }
    }

    /// Where the knob stands from the left while on: as far from the right of the line as it stands from the left
    /// while off.
    const fn knob_on(self) -> f32 {
        self.width - self.knob - self.inset - 1.
    }
}

/// The draft's `disabled:opacity-40`.
const DISABLED_OPACITY: f32 = 0.4;

/// The draft's `leading-snug`, 1.375, for the line with a label: the draft's `Option`.
const LEADING: f32 = 1.375;
/// The draft's `opacity-55` on a disabled option. Its switch dims on its own as well, so that one is under 0.4 of
/// this.
const ROW_DISABLED_OPACITY: f32 = 0.55;

/// A controlled switch. Without [`Self::on_change`] it stays a read-only specimen.
///
/// Under it is the behaviour layer's `Switch`: Tab reaches it, Space and Enter turn it as a press does, and a disabled
/// one, or a specimen, is out of the Tab order and deaf to the pointer and the keys, as the WAI-ARIA switch pattern has
/// it.
///
/// Alone it shows no text: a screen reader says its [`accessibility_label`](Self::accessibility_label), or its id when
/// it has none, as `Switch::new("Share the clipboard")` is named. With a [`label`](Self::label) it is a line: an
/// [`icon`](Self::icon) if it has one, then the label, which also names it, and the switch at the right. The icon is ink
/// while the switch is on and muted while it is off, and the whole line dims with the switch.
///
/// It is [`Sizable`], as GPUI Kit's switch is: Medium, the default, is the draft's 42 by 22.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    name: Option<SharedString>,
    label: Option<SharedString>,
    icon: Option<SharedString>,
    checked: bool,
    disabled: bool,
    size: Size,
    change: Option<Callback<bool>>,
    tip: Option<SharedString>,
    style: gpui::StyleRefinement,
}

impl Switch {
    /// A switch with a stable id, off.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: None,
            label: None,
            icon: None,
            checked: false,
            disabled: false,
            size: Size::Medium,
            change: None,
            tip: None,
            style: gpui::StyleRefinement::default(),
        }
    }

    /// A tip under the pointer, as GPUI Kit's.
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

    /// Whether the switch is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Shows `label` before the switch, on one line with it, and names the switch by it.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws `icon` before the label. A switch with no label shows none.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<crate::icon::Icon>) -> Self {
        self.icon = Some(crate::icon::glyph(icon));
        self
    }

    /// Gives assistive technology `name` for the switch, in place of its label or its id.
    #[must_use]
    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Another name for [`Self::on_change`], as GPUI Kit has it. The last callback given by either name is the one.
    #[must_use]
    pub fn on_click(self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(change)
    }

    /// Reports the state asked for, the opposite of [`Self::checked`]. The host supplies it on the next render.
    #[must_use]
    pub fn on_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Box::new(change));
        self
    }

    /// What a screen reader says the switch is.
    fn name(&self) -> SharedString {
        self.name
            .clone()
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| self.id.to_string().into())
    }
}

/// The switch, its knob and its line with a label at four sizes.
impl Sizable for Switch {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// The draft's dimmed switch.
impl crate::Disableable for Switch {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
/// As GPUI Kit's, what the app styles is laid over how it is drawn.
impl gpui::Styled for Switch {
    fn style(&mut self) -> &mut gpui::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Switch {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let style = std::mem::take(&mut self.style);
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let keyboard = focus_visible(&focus, window);
        let checked = self.checked;
        let measures = Measures::of(self.size);
        let name = self.name();
        #[cfg(feature = "test-support")]
        let trace = name.clone();
        let row = self.label.take().map(|label| (label, self.icon.take()));
        // Without a callback the switch is a specimen: the behaviour layer reports it disabled and keeps it out of the Tab
        // order, but it is drawn dimmed only when it is disabled.
        let change = self.change.filter(|_| !self.disabled);
        let id = self.id.clone();
        let control = switch(self.id, name, checked, self.disabled, measures, &theme)
            .track_focus(&focus)
            .disabled(change.is_none())
            .when(row.is_none(), |control| control.refine_style(&style));
        let control = match self.tip {
            Some(tip) => crate::tooltip::with_tooltip(
                control,
                id,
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
        let control = match change {
            None => control.into_any_element(),
            Some(change) => control
                .cursor_pointer()
                .hover(|style| {
                    style.border_color(theme.ink()).bg(if checked {
                        theme.hover(theme.accent())
                    } else {
                        theme.panel2()
                    })
                })
                .when(keyboard, |control| {
                    control.child(focus_ring(Cut::default(), theme.ring()))
                })
                .active(|style| style.opacity(0.75))
                .on_change(move |checked, _, window, cx| {
                    #[cfg(feature = "test-support")]
                    crate::test::ControlTrace::activated(&trace, window, cx);
                    change(&checked, window, cx);
                })
                .into_any_element(),
        };
        let Some((label, icon)) = row else {
            return control;
        };
        div()
            .debug_selector(|| "option-row".to_owned())
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(measures.row))
            .refine_style(&style)
            .when(self.disabled, |row| row.opacity(ROW_DISABLED_OPACITY))
            .when_some(icon, |row, icon| {
                row.child(
                    svg()
                        .debug_selector(|| "option-icon".to_owned())
                        .path(icon)
                        .size(px(measures.icon))
                        .flex_none()
                        .text_color(if checked { theme.ink() } else { theme.muted() }),
                )
            })
            .child(
                div()
                    .debug_selector(|| "option-title".to_owned())
                    .flex_1()
                    .font_family(SANS)
                    .text_size(px(measures.title))
                    .font_weight(FontWeight::MEDIUM)
                    .line_height(px(measures.title * LEADING))
                    .text_color(theme.ink())
                    .child(label),
            )
            .child(control)
            .into_any_element()
    }
}

/// The behaviour layer's switch, drawn as the draft's `Toggle`. It takes the pointer, Enter and Space, the focus and the
/// Tab order, and tells assistive technology its role, its state and whether it is disabled.
fn switch(
    id: ElementId,
    name: SharedString,
    checked: bool,
    dimmed: bool,
    measures: Measures,
    theme: &Theme,
) -> base::Switch {
    let knob = div()
        .debug_selector(|| "toggle-knob".to_owned())
        .absolute()
        .top(px(measures.inset))
        .size(px(measures.knob));
    let (line, fill, knob) = if checked {
        (
            theme.ink(),
            theme.accent(),
            knob.left(px(measures.knob_on())).bg(theme.onaccent()),
        )
    } else {
        (
            theme.hair(),
            theme.panel(),
            knob.left(px(measures.inset))
                .border_1()
                .border_color(theme.hair()),
        )
    };
    base::Switch::new(id)
        .checked(checked)
        .accessibility_label(name)
        .debug_selector(|| "toggle".to_owned())
        .relative()
        .flex_none()
        .w(px(measures.width))
        .h(px(measures.height))
        .border_1()
        .border_color(line)
        .bg(fill)
        .when(dimmed, |switch| switch.opacity(DISABLED_OPACITY))
        .child(knob)
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Bounds, Context, Pixels, Render, Role, TestAppContext, VisualTestContext,
        size,
    };

    use super::*;
    use crate::Disableable as _;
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
                Switch::new("Share the clipboard")
                    .checked(self.checked)
                    .disabled(self.disabled)
                    .on_change(move |checked, _, cx| {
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
        // saseon readied as an app readies it, with its keys, under the root, the window active as the one the keys go to.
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
        window.update(|window, _| window.find("Share the clipboard"))
    }

    #[gpui::test]
    fn the_keyboard_turns_a_switch_as_the_switch_pattern_says(cx: &mut TestAppContext) {
        let (host, mut window) = host(cx, false);
        let switch = found(&mut window);
        assert_eq!(switch.role(), Some(Role::Switch));
        assert_eq!(switch.label(), Some("Share the clipboard"));
        assert_eq!(switch.checked(), Some(false));
        // Assistive technology hears of disabled only when it is.
        assert_eq!(switch.disabled(), None);
        assert_eq!(switch.focused(), Some(false));

        // Tab reaches it, and Space and Enter each turn it once.
        window.simulate_keystrokes("tab");
        assert_eq!(found(&mut window).focused(), Some(true));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(true));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(false));
        // So does the pointer.
        window.update(|window, cx| window.click("Share the clipboard", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(true));
        assert_eq!(host.read_with(&window, |host, _| host.changes), 3);
    }

    #[gpui::test]
    fn the_keyboard_s_focus_shows_as_a_ring_whether_the_switch_is_on_or_off(
        cx: &mut TestAppContext,
    ) {
        let (_host, mut window) = host(cx, false);
        let ring = |window: &mut VisualTestContext| window.debug_bounds("focus-ring").is_some();
        window.run_until_parked();
        assert!(!ring(&mut window), "nothing has the focus yet");

        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(false));
        assert!(ring(&mut window), "off");
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).checked(), Some(true));
        assert!(ring(&mut window), "on");
        // A press leaves the focus where it is, and the pointer needs no ring.
        window.update(|window, cx| window.click("Share the clipboard", cx));
        window.run_until_parked();
        assert_eq!(found(&mut window).focused(), Some(true));
        assert!(!ring(&mut window), "after a press");
    }

    #[gpui::test]
    fn a_disabled_switch_is_out_of_the_tab_order_and_deaf(cx: &mut TestAppContext) {
        let (host, mut window) = host(cx, true);
        assert_eq!(found(&mut window).disabled(), Some(true));
        // It takes no focus at all, so Tab passes it by.
        window.simulate_keystrokes("tab");
        assert_ne!(found(&mut window).focused(), Some(true));
        window.update(|window, cx| window.press("space", cx));
        window.update(|window, cx| window.click("Share the clipboard", cx));
        assert_eq!(found(&mut window).checked(), Some(false));
        assert_eq!(host.read_with(&window, |host, _| host.changes), 0);
    }

    #[gpui::test]
    fn a_switch_with_no_callback_is_a_disabled_specimen(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        for checked in [false, true] {
            let (_probe, window) = cx.add_window_view(|_, _| Probe {
                checked,
                disabled: false,
            });
            let mut window: VisualTestContext = window.clone();
            window.run_until_parked();
            let switch = window.update(|window, _| window.find("Probe"));
            assert_eq!(switch.checked(), Some(checked));
            assert_eq!(switch.disabled(), Some(true), "it does nothing yet");
        }
    }

    struct Probe {
        checked: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().absolute().left(px(100.)).top(px(100.)).child(
                Switch::new("Probe")
                    .checked(self.checked)
                    .disabled(self.disabled),
            )
        }
    }

    /// Each state by its name: whether it is on, and whether it is dimmed.
    const STATES: [(&str, bool, bool); 4] = [
        ("off", false, false),
        ("on", true, false),
        ("off_dimmed", false, true),
        ("on_dimmed", true, true),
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
                    test::boxes(&mut window, &["toggle", "toggle-knob"])
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, checked, disabled) in STATES {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(160.), px(130.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }

    fn drawn(cx: &mut TestAppContext, checked: bool) -> (Bounds<Pixels>, Bounds<Pixels>) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (_probe, window) = cx.add_window_view(|_, _| Probe {
            checked,
            disabled: false,
        });
        window.run_until_parked();
        let mut window: VisualTestContext = window.clone();
        (
            window.debug_bounds("toggle").expect("the toggle is drawn"),
            window
                .debug_bounds("toggle-knob")
                .expect("the knob is drawn"),
        )
    }

    #[gpui::test]
    fn the_knob_stands_four_pixels_inside_the_line_when_off_and_twenty_five_when_on(
        cx: &mut TestAppContext,
    ) {
        // The line is 1px, so from the outside edge the knob is at 5 when off and 26 when on.
        for (checked, left) in [(false, 5.), (true, 26.)] {
            let (toggle, knob) = drawn(cx, checked);

            assert_eq!(toggle.size, gpui::size(px(42.), px(22.)));
            assert_eq!(knob.size, gpui::size(px(12.), px(12.)));
            assert_eq!(
                knob.origin - toggle.origin,
                gpui::point(px(left), px(5.)),
                "checked: {checked}"
            );
        }
    }
}

#[cfg(test)]
mod label_tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::Disableable as _;
    use crate::assets::Assets;
    use crate::icon::IconName;
    use crate::test::{self, SceneTest};
    use crate::theme::{Scheme, ThemeMode};

    struct Probe {
        checked: bool,
        disabled: bool,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(100.))
                .top(px(100.))
                .w(px(280.))
                .child(
                    Switch::new("Share the clipboard")
                        .label("Share the clipboard")
                        .icon(IconName::Clipboard)
                        .checked(self.checked)
                        .disabled(self.disabled),
                )
        }
    }

    /// Each state by its name: whether it is on, and whether it is dimmed.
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
                        &["option-row", "option-icon", "option-title", "toggle"]
                    )
                )
            );
        }
    }

    #[test]
    fn each_state_keeps_its_scene() {
        for (name, checked, disabled) in STATES {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(400.), px(140.)), |_, cx| {
                    cx.new(|_| Probe { checked, disabled })
                })
            );
        }
    }
}

#[cfg(test)]
mod size_tests {
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
        div, px, size,
    };

    use super::Switch;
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
                            Switch::new(("size", at))
                                .label("Share")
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
