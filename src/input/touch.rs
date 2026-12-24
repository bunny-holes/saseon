//! What a finger leaves on an input after a long press: a handle at each end of what it chose, which it drags, and in a
//! row over it what can be done with that. The behaviour layer's state keeps the choice
//! ([`InputBaseState::touch_selection`]); it is drawn here.

use gpui::{
    Action, AnyElement, App, ClipboardItem, Div, ElementId, Entity, InteractiveElement as _,
    IntoElement as _, ParentElement as _, SharedString, Styled as _, TouchPhase, Window, canvas,
    deferred, div, px,
};
use gpui_base::input::{Copy, Cut, InputBaseState, InputModeKind, Paste};
use gpui_base::{
    POPUP_PRIORITY, Placement, Positioner, TextSelection, TouchHandle, TouchSelectionSnapshot,
};
use saseon_kit::touch_selection::SelectionHandles;

use crate::button::{Button, ButtonVariants as _};
use crate::popover::floating;
use crate::space::Space;
use crate::styled::ThemeStyled as _;
use crate::theme::{ActiveTheme as _, Theme};

/// How far the row stands from the handles.
const GAP: f32 = 8.;
/// The room at each side of a command's word: four of them fit across a phone.
const SIDE: f32 = 12.;

/// The handles and the row of the input `id` that draws `state`; none while a finger has chosen nothing in it.
pub(super) fn chosen<M: InputModeKind>(
    id: &ElementId,
    state: &Entity<InputBaseState<M>>,
    theme: &Theme,
    cx: &App,
) -> Vec<AnyElement> {
    let Some(selection) = state.read(cx).touch_selection() else {
        return Vec::new();
    };
    let (source, dragged) = (state.clone(), state.clone());
    let handles = SelectionHandles::new(
        theme.signal(),
        move |cx| source.read(cx).touch_selection(),
        move |edge, phase, at, cx| {
            dragged.update(cx, |state, cx| match phase {
                TouchPhase::Started => state.begin_edge_drag(edge, at, cx),
                TouchPhase::Moved => state.update_edge_drag(at, cx),
                TouchPhase::Ended | TouchPhase::Cancelled => state.end_edge_drag(cx),
            });
        },
    );
    let row = row(id, commands(state, cx), theme).and_then(|row| over(&selection, row));
    std::iter::once(handles.into_any_element())
        .chain(row)
        .collect()
}

type Press = Box<dyn Fn(&mut Window, &mut App)>;
/// A command: its name in an id, its word, and what a press on it does.
type Command = (&'static str, SharedString, Press);

/// What can be done, in the app's words: Cut, Copy, Paste and Select All, those that do something now.
fn commands<M: InputModeKind>(state: &Entity<InputBaseState<M>>, cx: &App) -> Vec<Command> {
    let words = crate::app::edit_words(cx);
    let read = state.read(cx);
    let can = read.context_menu_capabilities();
    let is_all_chosen = read.selected_range() == (0..read.text().len());
    let focus = read.presentation().focus_handle().clone();
    let send = |action: &dyn Action| -> Press {
        let (focus, action) = (focus.clone(), action.boxed_clone());
        Box::new(move |window, cx| focus.dispatch_action(&*action, window, cx))
    };
    let copy: Press = {
        let (copy, state) = (send(&Copy), state.clone());
        Box::new(move |window, cx| {
            copy(window, cx);
            state.update(cx, InputBaseState::close_edit_menu);
        })
    };
    let choose_all: Press = {
        let state = state.clone();
        Box::new(move |window, cx| {
            state.update(cx, |state, cx| state.select_all_from_edit_menu(window, cx));
        })
    };
    [
        (can.is_editable() && can.is_copyable()).then(|| ("cut", words.cut, send(&Cut))),
        can.is_copyable().then_some(("copy", words.copy, copy)),
        can.is_editable()
            .then(|| ("paste", words.paste, send(&Paste))),
        (!is_all_chosen).then_some(("select-all", words.select_all, choose_all)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The commands in a row named `id`, each a button as large as a finger needs. None without any.
fn row(id: &ElementId, commands: Vec<Command>, theme: &Theme) -> Option<Div> {
    if commands.is_empty() {
        return None;
    }
    let buttons = commands
        .into_iter()
        .enumerate()
        .flat_map(|(at, (name, word, press))| {
            let line = (at > 0).then(|| div().w(px(1.)).bg(theme.hair()).into_any_element());
            let button = Button::new(ElementId::Name(format!("{id}-{name}").into()))
                .ghost()
                .label(word)
                .px(px(SIDE))
                .tab_stop(false)
                .on_click(move |_, window, cx| press(window, cx))
                .into_any_element();
            line.into_iter().chain([button])
        });
    let selector = format!("{id}-commands");
    let row = floating(theme)
        .debug_selector(move || selector)
        // A press here leaves the focus in the text.
        .capture_any_mouse_down(|_, window, _| window.prevent_default())
        // Room round them, as in a menu: held down, a square one keeps off the row's cut corner.
        .child(div().relative().flex().pad(Space::Tight).children(buttons));
    Some(row)
}

/// `row` over what a finger chose, or under it where there is no room, clear of the handles' knobs. None while what is
/// chosen is out of sight, or its handles are dragged.
fn over(selection: &TouchSelectionSnapshot, row: Div) -> Option<AnyElement> {
    let mut around = selection.bounds().filter(|_| selection.is_menu_open())?;
    if !selection.is_empty() {
        around.origin.y -= TouchHandle::EXTENT;
        around.size.height += TouchHandle::EXTENT * 2.;
    }
    Some(
        deferred(
            Positioner::side(around)
                .placement(Placement::Top)
                .offset(px(GAP))
                .occlude()
                .child(row),
        )
        .with_priority(POPUP_PRIORITY)
        .into_any_element(),
    )
}

/// The row for text that is only read, what a finger chose in a [`TextView`](crate::text::TextView) of the window: Copy
/// and Select All. The text draws its handles itself. None while a finger has chosen nothing there.
pub(crate) fn over_text(window: &Window, cx: &App) -> Option<AnyElement> {
    let selection = TextSelection::touch_selection(window, cx)?;
    let words = crate::app::edit_words(cx);
    let copy: Press = Box::new(|window, cx| {
        let chosen = TextSelection::selected_text(window, cx);
        cx.write_to_clipboard(ClipboardItem::new_string(chosen.trim().to_owned()));
        TextSelection::close_edit_menu(window, cx);
    });
    let choose_all: Press = Box::new(TextSelection::select_all);
    let commands = vec![
        ("copy", words.copy, copy),
        ("select-all", words.select_all, choose_all),
    ];
    let row = row(&"text".into(), commands, cx.theme())?;
    // A press on the row is none on the text, which would let the choice go.
    let row = row.child(
        canvas(
            |bounds, window, cx| TextSelection::register_touch_ui(bounds, window, cx),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0(),
    );
    over(&selection, row)
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, IntoElement, LongPressEvent, Modifiers, MouseButton, Pixels,
        PlatformInput, Point, Render, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;
    use crate::app::{Commands, Words};
    use crate::assets::Assets;
    use crate::input::{Input, InputState, Textarea, TextareaState};
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::text::TextView;
    use crate::theme::{Scheme, ThemeMode};

    /// A line, a password and a page to press in.
    struct Pressed {
        line: Entity<InputState>,
        password: Entity<InputState>,
        page: Entity<TextareaState>,
    }

    impl Pressed {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                line: cx.new(|cx| InputState::new(window, cx).default_value("lines draw saseon")),
                password: cx.new(|cx| {
                    InputState::new(window, cx)
                        .default_value("s3cr3t")
                        .masked(true)
                }),
                page: cx.new(|cx| TextareaState::new(window, cx).default_value("lines on a page")),
            }
        }
    }

    impl Render for Pressed {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .bg(cx.theme().panel())
                .flex()
                .flex_col()
                .gap(px(60.))
                .px(px(8.))
                .pt(px(60.))
                .child(
                    Input::new(&self.line)
                        .id("line")
                        .accessibility_label("Line"),
                )
                .child(
                    Input::new(&self.password)
                        .id("password")
                        .accessibility_label("Password"),
                )
                .child(
                    Textarea::new(&self.page)
                        .id("page")
                        .accessibility_label("Page"),
                )
        }
    }

    fn ready(words: Words, look: ThemeMode, cx: &mut App) {
        crate::init(cx);
        cx.set_global(Theme::new(&Scheme::SASEON, look));
        crate::app::install(cx, Commands::new("saseon").words(words));
    }

    fn opened(words: Words, cx: &mut TestAppContext) -> (Entity<Pressed>, VisualTestContext) {
        cx.update(|cx| ready(words, ThemeMode::Light, cx));
        let (pressed, window) = test::open(cx, Pressed::new);
        window.run_until_parked();
        (pressed, window)
    }

    /// A finger that stayed at one place, as the system tells it.
    fn long_press(phase: TouchPhase, at: Point<Pixels>) -> LongPressEvent {
        LongPressEvent {
            phase,
            start_position: at,
            position: at,
        }
    }

    /// Presses long on the first word of the input `id`.
    fn press_long_on(window: &mut VisualTestContext, id: &'static str) {
        press_long_at(window, id, 24.);
    }

    /// Presses long `along` pixels into the input `id`.
    fn press_long_at(window: &mut VisualTestContext, id: &'static str, along: f32) {
        let at = window.debug_bounds(id).expect("it is drawn").origin + point(px(along), px(18.));
        for phase in [TouchPhase::Started, TouchPhase::Ended] {
            window.simulate_event(long_press(phase, at));
            window.run_until_parked();
        }
    }

    const BOXES: [&str; 6] = [
        "line",
        "line-commands",
        "line-cut",
        "line-copy",
        "line-paste",
        "line-select-all",
    ];

    fn structure(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            test::a11y_tree(window),
            test::boxes(window, &BOXES)
        )
    }

    fn click_on(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect("it is drawn").center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    fn is_drawn(window: &mut VisualTestContext, id: &'static str) -> bool {
        window.debug_bounds(id).is_some()
    }

    #[gpui::test]
    fn a_long_press_offers_what_can_be_done_with_the_word(cx: &mut TestAppContext) {
        let (pressed, mut window) = opened(Words::english("saseon"), cx);
        let line = pressed.read_with(&window, |pressed, _| pressed.line.clone());
        let chosen = |window: &VisualTestContext| {
            line.read_with(window, |line, _| line.selected_text().to_string())
        };
        assert!(!is_drawn(&mut window, "line-commands"));

        press_long_on(&mut window, "line");
        assert_eq!(chosen(&window), "lines");
        insta::assert_snapshot!("structure", structure(&mut window));

        click_on(&mut window, "line-copy");
        let copied = window
            .read_from_clipboard()
            .and_then(|copied| copied.text());
        assert_eq!(copied.as_deref(), Some("lines"));
        assert!(!is_drawn(&mut window, "line-commands"), "it is done");
        assert_eq!(chosen(&window), "lines", "the handles stay");
        let focused = window.update(|window, _| window.find("line").focused());
        assert_eq!(focused, Some(true));

        // On another word: the handles of this one keep what is under them from the finger.
        press_long_at(&mut window, "line", 120.);
        assert_eq!(chosen(&window), "saseon");
        click_on(&mut window, "line-select-all");
        assert_eq!(chosen(&window), "lines draw saseon");
        assert!(is_drawn(&mut window, "line-cut"));
        assert!(!is_drawn(&mut window, "line-select-all"), "all is chosen");

        click_on(&mut window, "line-cut");
        assert_eq!(
            line.read_with(&window, |line, _| line.value().to_string()),
            ""
        );
        assert!(!is_drawn(&mut window, "line-commands"));
    }

    #[gpui::test]
    fn a_handle_drags_its_end_and_the_row_steps_aside_meanwhile(cx: &mut TestAppContext) {
        let (pressed, mut window) = opened(Words::english("saseon"), cx);
        let line = pressed.read_with(&window, |pressed, _| pressed.line.clone());
        press_long_on(&mut window, "line");
        let end = line
            .read_with(&window, |line, _| line.touch_selection())
            .expect("a word is chosen")
            .end();
        let knob = end.bottom_left() + point(px(0.), TouchHandle::KNOB_SIZE / 2.);
        let past = knob + point(px(400.), px(0.));

        window.simulate_mouse_down(knob, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(past, MouseButton::Left, Modifiers::none());
        window.run_until_parked();
        assert!(!is_drawn(&mut window, "line-commands"));
        window.simulate_mouse_up(past, MouseButton::Left, Modifiers::none());
        window.run_until_parked();

        assert!(is_drawn(&mut window, "line-commands"));
        assert_eq!(
            line.read_with(&window, |line, _| line.selected_text().to_string()),
            "lines draw saseon"
        );
    }

    #[gpui::test]
    fn what_is_masked_is_neither_cut_nor_copied(cx: &mut TestAppContext) {
        let (_, mut window) = opened(Words::english("saseon"), cx);
        press_long_on(&mut window, "password");
        assert!(is_drawn(&mut window, "password-paste"));
        assert!(!is_drawn(&mut window, "password-cut"));
        assert!(!is_drawn(&mut window, "password-copy"));
    }

    #[gpui::test]
    fn a_text_area_offers_the_same(cx: &mut TestAppContext) {
        let (pressed, mut window) = opened(Words::english("saseon"), cx);
        press_long_on(&mut window, "page");
        let page = pressed.read_with(&window, |pressed, _| pressed.page.clone());
        assert_eq!(
            page.read_with(&window, |page, _| page.selected_text().to_string()),
            "lines"
        );
        assert!(is_drawn(&mut window, "page-copy"));
    }

    /// Text that is only read.
    struct Read;

    impl Render for Read {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .debug_selector(|| "read".to_owned())
                .absolute()
                .top(px(80.))
                .left(px(8.))
                .w(px(200.))
                .child(TextView::markdown("notes", "lines draw saseon").selectable(true))
        }
    }

    #[gpui::test]
    fn what_a_finger_chose_in_text_is_copied(cx: &mut TestAppContext) {
        cx.update(|cx| ready(Words::korean("사선"), ThemeMode::Light, cx));
        let (_, mut window) = test::open(cx, |_, _| Read);
        window.run_until_parked();
        let at = window.debug_bounds("read").expect("it is drawn").origin + point(px(12.), px(10.));
        for phase in [TouchPhase::Started, TouchPhase::Ended] {
            window.simulate_event(long_press(phase, at));
            window.run_until_parked();
        }
        let copied = |window: &VisualTestContext| {
            window
                .read_from_clipboard()
                .and_then(|copied| copied.text())
        };
        let tree = test::a11y_tree(&mut window);
        assert!(tree.contains("Button \"복사하기\""), "{tree}");

        click_on(&mut window, "text-copy");
        assert_eq!(copied(&window).as_deref(), Some("lines"));
        assert!(!is_drawn(&mut window, "text-commands"));

        for phase in [TouchPhase::Started, TouchPhase::Ended] {
            window.simulate_event(long_press(phase, at + point(px(110.), px(0.))));
            window.run_until_parked();
        }
        click_on(&mut window, "text-select-all");
        click_on(&mut window, "text-copy");
        assert_eq!(copied(&window).as_deref(), Some("lines draw saseon"));
    }

    #[gpui::test]
    fn both_menus_speak_the_apps_language(cx: &mut TestAppContext) {
        let (_, mut window) = opened(Words::korean("사선"), cx);
        let has_the_words = |window: &mut VisualTestContext| {
            let tree = test::a11y_tree(window);
            for word in ["오려두기", "복사하기", "붙여넣기", "전체 선택"] {
                assert!(tree.contains(word), "{word}: {tree}");
            }
        };
        press_long_on(&mut window, "line");
        has_the_words(&mut window);

        window.simulate_keystrokes("right");
        window.run_until_parked();
        let at = window.debug_bounds("line").expect("it is drawn").center();
        window.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        window.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        window.run_until_parked();
        assert!(!is_drawn(&mut window, "line-commands"));
        has_the_words(&mut window);
    }

    #[test]
    fn the_handles_and_the_row_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| ready(Words::english("saseon"), look, cx));
            let drawn = scene.draw_after(
                size(px(320.), px(320.)),
                |window, cx| {
                    window.activate_window();
                    cx.new(|cx| Pressed::new(window, cx))
                },
                |window, cx| {
                    for phase in [TouchPhase::Started, TouchPhase::Ended] {
                        let press = long_press(phase, point(px(32.), px(78.)));
                        window.dispatch_event(PlatformInput::LongPress(press), cx);
                    }
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), drawn);
        }
    }
}
