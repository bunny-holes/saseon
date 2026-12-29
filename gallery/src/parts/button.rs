//! The examples of [`Button`].

use std::time::Duration;

use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariants as _};
use saseon::draw::{Chamfer, Cut};
use saseon::icon::IconName;
use saseon::{AnyElement, ClickEvent, Context, IntoElement, ParentElement as _, div};
use saseon::{Disableable as _, Selectable as _, Sizable as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 10] = [
    "button", "variants", "danger", "hold", "dial", "sizes", "icon", "cut", "chosen", "disabled",
];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus"),
    ("Space", "press"),
    ("Return", "press"),
    ("Space Return", "hold"),
];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "variants" => variants().into_any_element(),
        "danger" => danger().into_any_element(),
        "hold" => hold(demo, cx).into_any_element(),
        "dial" => dial(demo, cx).into_any_element(),
        "sizes" => sizes().into_any_element(),
        "icon" => icon().into_any_element(),
        "cut" => cut().into_any_element(),
        "chosen" => chosen(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => button(demo, cx).into_any_element(),
    }
}

fn button(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not pressed yet".to_owned(),
        1 => "Pressed once".to_owned(),
        presses => format!("Pressed {presses} times"),
    };
    row()
        .child(Button::new("save").label("Save").on_click(cx.listener(
            |demo, _: &ClickEvent, _, cx| {
                demo.presses += 1;
                cx.notify();
            },
        )))
        .child(static_text("said", said.clone(), div().child(said)))
}

fn variants() -> impl IntoElement {
    row()
        .child(
            Button::new("default")
                .label("Default")
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("primary")
                .label("Primary")
                .primary()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("plate")
                .label("Plate")
                .plate()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("ghost")
                .label("Ghost")
                .ghost()
                .on_click(|_, _, _| {}),
        )
}

fn danger() -> impl IntoElement {
    row()
        .child(
            Button::new("end")
                .label("End")
                .danger()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("remove")
                .label("Remove")
                .icon(IconName::Trash)
                .danger()
                .outline()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::icon_only("stop", IconName::Close, "Stop")
                .danger_ghost()
                .on_click(|_, _, _| {}),
        )
}

fn hold(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not held yet".to_owned(),
        1 => "Held once".to_owned(),
        holds => format!("Held {holds} times"),
    };
    row()
        .child(
            Button::new("delete")
                .label("Delete")
                .icon(IconName::Trash)
                .danger()
                .tooltip("Hold to delete")
                .hold_hint("Keep holding")
                .on_hold(
                    Duration::from_millis(800),
                    cx.listener(|demo, (): &(), _, cx| {
                        demo.presses += 1;
                        cx.notify();
                    }),
                ),
        )
        .child(static_text("said", said.clone(), div().child(said)))
}

fn dial(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let on = demo.presses.is_multiple_of(2);
    let said = if on { "On" } else { "Off" };
    row()
        .child(
            Button::dial("power", IconName::Power, "Power")
                .large()
                .tooltip("Hold to switch it on or off")
                .on_hold(
                    Duration::from_millis(800),
                    cx.listener(|demo, (): &(), _, cx| {
                        demo.presses += 1;
                        cx.notify();
                    }),
                ),
        )
        .child(Button::dial("play", IconName::Play, "Play"))
        .child(Button::dial("mute", IconName::Close, "Mute").small())
        .child(static_text("said", said, div().child(said)))
}

fn sizes() -> impl IntoElement {
    row()
        .child(Button::new("medium").label("Medium").on_click(|_, _, _| {}))
        .child(
            Button::new("small")
                .label("Small")
                .small()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("xsmall")
                .label("Extra small")
                .xsmall()
                .on_click(|_, _, _| {}),
        )
}

fn icon() -> impl IntoElement {
    row()
        .child(
            Button::new("copy")
                .label("Copy")
                .icon(IconName::Copy)
                .on_click(|_, _, _| {}),
        )
        .child(Button::icon_only("settings", IconName::Settings, "Settings").on_click(|_, _, _| {}))
}

fn cut() -> impl IntoElement {
    row()
        .child(
            Button::new("go")
                .label("Go ahead")
                .plate()
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("square")
                .label("Square")
                .plate()
                .cut(Cut::default())
                .on_click(|_, _, _| {}),
        )
        .child(
            Button::new("later")
                .label("Later")
                .cut(Cut::top_right_and_bottom_left(Chamfer::Key.px()))
                .on_click(|_, _, _| {}),
        )
}

fn chosen(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Button::new("library")
        .label("Library")
        .selected(demo.on)
        .on_click(cx.listener(|demo, _: &ClickEvent, _, cx| {
            demo.on = !demo.on;
            cx.notify();
        }))
}

fn disabled() -> impl IntoElement {
    row()
        .child(Button::new("locked").label("Save").disabled(true))
        .child(
            Button::new("locked-primary")
                .label("Save")
                .primary()
                .disabled(true),
        )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use saseon::assets::Assets;
    use saseon::test::{self, SceneTest, TestWindowExt};
    use saseon::theme::{Scheme, Theme, ThemeMode};
    use saseon::{
        AppContext as _, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
        MouseDownEvent, MouseMoveEvent, PlatformInput, TestAppContext, VisualTestContext, px, size,
    };

    use super::super::tests::{FRAME, open};
    use super::super::{Demo, Part};

    #[saseon::test]
    fn tab_reaches_it_and_space_and_return_press_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Button, "button");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("save")).focused(),
            Some(true)
        );
        // Space, then Return
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 2);
    }

    #[saseon::test]
    fn a_disabled_button_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Button, "disabled");
        window.simulate_keystrokes("tab");
        assert_ne!(
            window.update(|window, _| window.find("locked")).focused(),
            Some(true)
        );
        assert_eq!(
            window.update(|window, _| window.find("locked")).disabled(),
            Some(true)
        );
    }

    /// Moves the clock on by `ms` and draws the frame a hold under way asks for.
    fn wait(window: &mut VisualTestContext, ms: u64) {
        window.executor().advance_clock(Duration::from_millis(ms));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
    }

    fn key(window: &mut VisualTestContext, key: &'static str, down: bool) {
        let keystroke = Keystroke::parse(key).expect("a key GPUI knows");
        if down {
            window.simulate_event(KeyDownEvent {
                keystroke,
                is_held: false,
                prefer_character_input: false,
            });
        } else {
            window.simulate_event(KeyUpEvent { keystroke });
        }
        window.run_until_parked();
    }

    fn held(demo: &saseon::Entity<Demo>, window: &VisualTestContext) -> usize {
        demo.read_with(window, |demo, _| demo.presses)
    }

    #[saseon::test]
    fn space_return_and_the_pointer_held_for_its_time_run_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Button, "hold");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("delete")).focused(),
            Some(true)
        );
        // Space held: halfway, nothing; its time up, it runs.
        key(&mut window, "space", true);
        wait(&mut window, 400);
        assert_eq!(held(&demo, &window), 0, "halfway");
        wait(&mut window, 400);
        key(&mut window, "space", false);
        assert_eq!(held(&demo, &window), 1, "Space held");
        // Return let go early, then held.
        key(&mut window, "enter", true);
        wait(&mut window, 300);
        key(&mut window, "enter", false);
        wait(&mut window, 2000);
        assert_eq!(held(&demo, &window), 1, "Return let go early");
        key(&mut window, "enter", true);
        wait(&mut window, 800);
        key(&mut window, "enter", false);
        assert_eq!(held(&demo, &window), 2, "Return held");
        // A click is no hold; the pointer held is.
        let at = window
            .debug_bounds("delete")
            .expect("the button is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        wait(&mut window, 2000);
        assert_eq!(held(&demo, &window), 2, "a click");
        window.simulate_mouse_move(at, None, Modifiers::none());
        window.simulate_event(MouseDownEvent {
            position: at,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        });
        wait(&mut window, 800);
        assert_eq!(held(&demo, &window), 3, "the pointer held");
    }

    /// The example held halfway and done, as a screen reader is told and as it is drawn.
    #[saseon::test]
    fn the_hold_example_held_halfway_and_done(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Button, "hold");
        window.simulate_keystrokes("tab");
        key(&mut window, "space", true);
        wait(&mut window, 400);
        insta::assert_snapshot!(
            "structure_button_hold_halfway",
            test::a11y_tree(&mut window)
        );
        wait(&mut window, 400);
        insta::assert_snapshot!("structure_button_hold_done", test::a11y_tree(&mut window));
        for (state, ms) in [("halfway", 400), ("done", 800)] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
            scene.app().update(|cx| {
                saseon::init(cx);
                cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            });
            let frame = scene.draw_after_waiting(
                size(px(FRAME.0), px(FRAME.1)),
                |_, cx| cx.new(|_| Demo::new(Part::Button, "hold")),
                |window, cx| {
                    // The pointer on the button's left part, held down.
                    let at = saseon::point(px(40.), px(42.));
                    window.dispatch_event(
                        PlatformInput::MouseMove(MouseMoveEvent {
                            position: at,
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.dispatch_event(
                        PlatformInput::MouseDown(MouseDownEvent {
                            position: at,
                            button: MouseButton::Left,
                            click_count: 1,
                            ..Default::default()
                        }),
                        cx,
                    );
                },
                Duration::from_millis(ms),
            );
            insta::assert_snapshot!(format!("scene_button_hold_{state}"), frame);
        }
    }
}
