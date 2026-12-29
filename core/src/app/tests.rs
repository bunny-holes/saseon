//! The commands' keys, the menu bar and its items, on the test platform as each system has them.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;

use gpui::{
    AnyWindowHandle, AppContext as _, OwnedMenuItem, PlatformInfo, TestAppContext,
    VisualTestContext,
};

use super::*;

gpui::actions!(
    example,
    [
        /// The example's settings.
        OpenSettings,
        /// The example's new window.
        OpenWindow,
        /// The example's find.
        Search,
        /// The example's help.
        ShowHelp,
        /// An item of the example's own menu.
        OpenLibrary,
        /// An item of the example's in View.
        ShowSidebar,
    ]
);

/// What the commands did, in order: the effects, Quit and Close, and the example's own actions.
type Log = Rc<RefCell<Vec<String>>>;

fn note(log: &Log, what: impl Into<String>) {
    log.borrow_mut().push(what.into());
}

/// Writes `what` to the log when `A` is dispatched.
fn record<A: Action>(cx: &mut App, log: &Log, what: &'static str) {
    let log = log.clone();
    cx.on_action(move |_: &A, _| note(&log, what));
}

/// The commands of an app called Example on `os`: with `every`, every item an app may give and an item and a menu of
/// its own; without, none. Quit and Close write to the log and the effects too, as the system would have done them.
fn set_up(cx: &mut TestAppContext, os: OperatingSystem, every: bool) -> Log {
    cx.set_platform_info(PlatformInfo {
        os,
        target: PlatformTarget::Native,
    });
    let log = Log::default();
    cx.update(|cx| {
        record::<OpenSettings>(cx, &log, "OpenSettings");
        record::<OpenWindow>(cx, &log, "OpenWindow");
        record::<Search>(cx, &log, "Search");
        record::<ShowHelp>(cx, &log, "ShowHelp");
        record::<OpenLibrary>(cx, &log, "OpenLibrary");
        record::<ShowSidebar>(cx, &log, "ShowSidebar");
        let quit = log.clone();
        let close = log.clone();
        let mut commands = Commands::new("Example")
            .on_quit(move |_| note(&quit, "Quit"))
            .on_close(move |_, _| note(&close, "Close"));
        if every {
            commands = commands
                .settings(OpenSettings)
                .new_window(OpenWindow)
                .find(Search)
                .help(ShowHelp)
                .menu(Menu::new("Library").items([MenuItem::action("Open Library", OpenLibrary)]))
                .items(
                    StandardMenu::View,
                    [MenuItem::action("Show Sidebar", ShowSidebar)],
                )
                .keys([KeyBinding::new("alt-l", OpenLibrary, None)]);
        }
        let effects = log.clone();
        let perform: Perform = Rc::new(move |effect, _| note(&effects, format!("{effect:?}")));
        install_with(cx, commands, &perform);
    });
    log
}

/// An empty window, active as the window the keys go to is.
fn window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let window = cx.add_empty_window();
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window
}

/// The name of the action `keys` reach in `window`, if anything takes one.
fn reached(window: &mut VisualTestContext, keys: &str) -> Option<&'static str> {
    let seen = Rc::new(RefCell::new(None));
    let record = seen.clone();
    let _observing = window.update(|_, cx| {
        cx.observe_keystrokes(move |event, _, _| {
            *record.borrow_mut() = Some(event.action.as_ref().map(|action| action.name()));
        })
    });
    window.simulate_keystrokes(keys);
    let seen = seen.take();
    seen.expect("the window saw the keys")
}

/// Presses each key of `table` in an empty window and checks what it reaches, then that the log has `done`.
fn check(
    cx: &mut TestAppContext,
    os: OperatingSystem,
    table: &[(&str, Option<&str>)],
    done: &[&str],
) {
    let log = set_up(cx, os, true);
    let window = window(cx);
    let wrong: Vec<String> = table
        .iter()
        .filter_map(|&(keys, expected)| {
            let actual = reached(window, keys);
            (actual != expected).then(|| format!("{keys}: {actual:?}, not {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{os:?}:\n{}", wrong.join("\n"));
    assert_eq!(*log.borrow(), done, "{os:?}");
}

#[gpui::test]
fn every_command_key_reaches_its_action_on_macos(cx: &mut TestAppContext) {
    check(
        cx,
        OperatingSystem::Mac,
        &[
            ("cmd-q", Some("saseon::Quit")),
            ("cmd-h", Some("saseon::Hide")),
            ("alt-cmd-h", Some("saseon::HideOthers")),
            ("cmd-w", Some("saseon::CloseWindow")),
            ("cmd-m", Some("saseon::Minimize")),
            ("ctrl-cmd-f", Some("saseon::ToggleFullScreen")),
            ("cmd-`", Some("saseon::NextWindow")),
            ("shift-cmd-`", Some("saseon::PreviousWindow")),
            ("ctrl-cmd-space", Some("saseon::ShowCharacterPalette")),
            ("cmd-,", Some("example::OpenSettings")),
            ("cmd-n", Some("example::OpenWindow")),
            ("cmd-f", Some("example::Search")),
            ("cmd-?", Some("example::ShowHelp")),
            ("alt-l", Some("example::OpenLibrary")),
            // Q alone or with another modifier is not Quit, and the other systems' keys are nothing here.
            ("q", None),
            ("shift-q", None),
            ("ctrl-q", None),
            ("alt-q", None),
            ("cmd-shift-q", None),
            ("cmd-alt-q", None),
            ("alt-f4", None),
            ("f11", None),
            ("ctrl-w", None),
            ("f1", None),
        ],
        &[
            "Quit",
            "Hide",
            "HideOthers",
            "Close",
            "Minimize",
            "FullScreen",
            "CharacterPalette",
            "OpenSettings",
            "OpenWindow",
            "Search",
            "ShowHelp",
            "OpenLibrary",
        ],
    );
}

/// The keys Windows and Linux share, and those of macOS they do not have.
const DESKTOP: &[(&str, Option<&str>)] = &[
    ("alt-f4", Some("saseon::CloseWindow")),
    ("f11", Some("saseon::ToggleFullScreen")),
    ("ctrl-n", Some("example::OpenWindow")),
    ("ctrl-f", Some("example::Search")),
    ("f1", Some("example::ShowHelp")),
    ("cmd-q", None),
    ("cmd-w", None),
    ("cmd-h", None),
    ("cmd-m", None),
    ("cmd-`", None),
    ("ctrl-cmd-space", None),
    ("cmd-,", None),
    ("ctrl-,", None),
];

#[gpui::test]
fn every_command_key_reaches_its_action_on_windows(cx: &mut TestAppContext) {
    let table = [DESKTOP, &[("ctrl-q", None), ("ctrl-w", None)]].concat();
    check(
        cx,
        OperatingSystem::Windows,
        &table,
        &["Close", "FullScreen", "OpenWindow", "Search", "ShowHelp"],
    );
}

#[gpui::test]
fn every_command_key_reaches_its_action_on_linux(cx: &mut TestAppContext) {
    let table = [
        DESKTOP,
        &[
            ("ctrl-w", Some("saseon::CloseWindow")),
            ("ctrl-q", Some("saseon::Quit")),
        ],
    ]
    .concat();
    check(
        cx,
        OperatingSystem::Linux,
        &table,
        &[
            "Close",
            "FullScreen",
            "OpenWindow",
            "Search",
            "ShowHelp",
            "Close",
            "Quit",
        ],
    );
}

/// An app's key comes after saseon's, so the app has the key; the menu still shows saseon's key for the item.
#[gpui::test]
fn a_key_the_app_binds_again_is_the_apps(cx: &mut TestAppContext) {
    cx.set_platform_info(PlatformInfo {
        os: OperatingSystem::Mac,
        target: PlatformTarget::Native,
    });
    let log = Log::default();
    cx.update(|cx| {
        let library = log.clone();
        cx.on_action(move |_: &OpenLibrary, _| note(&library, "OpenLibrary"));
        let quit = log.clone();
        install(
            cx,
            Commands::new("Example")
                .on_quit(move |_| note(&quit, "Quit"))
                .keys([KeyBinding::new("cmd-m", OpenLibrary, None)]),
        );
    });
    let window = window(cx);
    assert_eq!(reached(window, "cmd-m"), Some("example::OpenLibrary"));
    let bar = menu_bar_text(cx);
    let minimize = bar
        .lines()
        .find(|line| line.trim_start().starts_with("Minimize"))
        .expect("the Window menu has Minimize");
    assert!(minimize.contains("⌘M"), "{minimize}");
}

/// The menu bar as macOS shows it: each menu's title, and under it each item with the keys it shows, which GPUI takes
/// from the first binding of the item's action, and the system's selector for an OS action.
fn menu_bar_text(cx: &mut TestAppContext) -> String {
    fn walk(text: &mut String, list: &[OwnedMenuItem], keymap: &gpui::Keymap, depth: usize) {
        for item in list {
            let indent = "  ".repeat(depth);
            let line = match item {
                OwnedMenuItem::Action {
                    name,
                    action,
                    os_action,
                    ..
                } => {
                    let keys = keymap
                        .bindings_for_action(action.as_ref())
                        .find(|binding| binding.predicate().is_none())
                        .map_or_default(|binding| {
                            binding
                                .keystrokes()
                                .iter()
                                .map(|keys| keys.display(OperatingSystem::Mac).to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        });
                    let selector = match os_action {
                        Some(OsAction::Cut) => "  cut:",
                        Some(OsAction::Copy) => "  copy:",
                        Some(OsAction::Paste) => "  paste:",
                        Some(OsAction::SelectAll) => "  selectAll:",
                        Some(OsAction::Undo) => "  undo:",
                        Some(OsAction::Redo) => "  redo:",
                        None => "",
                    };
                    format!("{name:<24}{keys:<12}{}{selector}", action.name())
                }
                OwnedMenuItem::Separator => "---".to_owned(),
                OwnedMenuItem::Submenu(menu) => format!("{} >", menu.name),
                OwnedMenuItem::SystemMenu(menu) => format!("{} > (the system's)", menu.name),
            };
            writeln!(text, "{indent}{}", line.trim_end()).expect("a String takes any text");
            if let OwnedMenuItem::Submenu(menu) = item {
                walk(text, &menu.items, keymap, depth + 1);
            }
        }
    }
    cx.update(|cx| {
        let keymap = cx.key_bindings();
        let keymap = keymap.borrow();
        let mut text = String::new();
        for menu in cx.get_menus().unwrap_or_default() {
            writeln!(text, "{}", menu.name).expect("a String takes any text");
            walk(&mut text, &menu.items, &keymap, 1);
        }
        text
    })
}

#[gpui::test]
fn the_menu_bar_has_every_item_with_its_key(cx: &mut TestAppContext) {
    set_up(cx, OperatingSystem::Mac, true);
    insta::assert_snapshot!("menu_bar_every_item", menu_bar_text(cx));
}

/// An app that changes its language writes the menus again in it: every standard menu and item takes the new words,
/// keeps its key and does what it did; the app's own keep the words they were given.
#[gpui::test]
fn the_menus_change_their_words_with_the_app(cx: &mut TestAppContext) {
    let log = set_up(cx, OperatingSystem::Mac, true);
    cx.update(|cx| set_words(cx, Words::korean("예시")));
    insta::assert_snapshot!("menu_bar_korean", menu_bar_text(cx));
    // Words alone change: the app's items still reach its actions.
    let _window = window(cx);
    let actions: Vec<Box<dyn Action>> = cx.update(|cx| {
        cx.get_menus()
            .unwrap_or_default()
            .into_iter()
            .flat_map(|menu| menu.items)
            .filter_map(|item| match item {
                OwnedMenuItem::Action { action, .. } if action.name().starts_with("example::") => {
                    Some(action)
                }
                _ => None,
            })
            .collect()
    });
    for action in actions {
        cx.update(|cx| cx.dispatch_action(action.as_ref()));
    }
    cx.run_until_parked();
    assert_eq!(
        *log.borrow(),
        [
            "OpenSettings",
            "OpenWindow",
            "Search",
            "ShowSidebar",
            "OpenLibrary",
            "ShowHelp"
        ]
    );
}

/// Off macOS there is no menu bar to write again, and nothing happens.
#[gpui::test]
fn the_words_change_nothing_where_there_is_no_menu_bar(cx: &mut TestAppContext) {
    set_up(cx, OperatingSystem::Windows, true);
    cx.update(|cx| set_words(cx, Words::korean("예시")));
    assert!(
        cx.update(|cx| cx.get_menus())
            .unwrap_or_default()
            .is_empty()
    );
}

/// Settings, New Window, Find and Help are there only when the app gives them.
#[gpui::test]
fn an_app_that_gives_nothing_has_the_standard_items_only(cx: &mut TestAppContext) {
    set_up(cx, OperatingSystem::Mac, false);
    insta::assert_snapshot!("menu_bar_standard", menu_bar_text(cx));
}

/// Every item's action, dispatched as GPUI dispatches it when the item is chosen, with a window open and nothing focused:
/// what it did, or that it is greyed out because nothing takes it.
#[gpui::test]
fn every_menu_item_reaches_its_action(cx: &mut TestAppContext) {
    let log = set_up(cx, OperatingSystem::Mac, true);
    let _window = window(cx);
    let items: Vec<(String, Box<dyn Action>)> = cx.update(|cx| {
        fn walk(items: &[OwnedMenuItem], into: &mut Vec<(String, Box<dyn Action>)>) {
            for item in items {
                match item {
                    OwnedMenuItem::Action { name, action, .. } => {
                        into.push((name.clone(), action.boxed_clone()));
                    }
                    OwnedMenuItem::Submenu(menu) => walk(&menu.items, into),
                    OwnedMenuItem::Separator | OwnedMenuItem::SystemMenu(_) => {}
                }
            }
        }
        let mut into = Vec::new();
        for menu in cx.get_menus().unwrap_or_default() {
            walk(&menu.items, &mut into);
        }
        into
    });
    let mut text = String::new();
    for (name, action) in items {
        let before = log.borrow().len();
        let available = cx.update(|cx| cx.is_action_available(action.as_ref()));
        cx.update(|cx| cx.dispatch_action(action.as_ref()));
        cx.run_until_parked();
        let done = log.borrow()[before..].join(", ");
        let outcome = match (available, done.is_empty()) {
            (false, _) => "greyed out".to_owned(),
            (true, true) => "nothing to do".to_owned(),
            (true, false) => done,
        };
        writeln!(text, "{name:<24}{outcome}").expect("a String takes any text");
    }
    insta::assert_snapshot!("menu_items_reach", text);
}

/// A new empty window, not yet active.
fn opened(cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.add_empty_window()
        .update(|window, _| window.window_handle())
}

/// ⌘` brings forward the next window of the app, in the order they were opened, and ⇧⌘` the previous one.
#[gpui::test]
fn command_backtick_cycles_through_the_windows(cx: &mut TestAppContext) {
    set_up(cx, OperatingSystem::Mac, false);
    let windows: Vec<AnyWindowHandle> = (0..3).map(|_| opened(cx)).collect();
    let activate = |cx: &mut TestAppContext, window: AnyWindowHandle| {
        cx.update_window(window, |_, window, _| window.activate_window())
            .expect("the window is open");
        cx.run_until_parked();
    };
    let active = |cx: &mut TestAppContext| {
        let active = cx.update(|cx| cx.active_window());
        windows.iter().position(|window| Some(*window) == active)
    };
    activate(cx, windows[0]);
    for (keys, expected) in [
        ("cmd-`", 1),
        ("cmd-`", 2),
        ("cmd-`", 0),
        ("shift-cmd-`", 2),
        ("shift-cmd-`", 1),
    ] {
        let at = active(cx).expect("a window is active");
        let mut window = VisualTestContext::from_window(windows[at], cx);
        window.simulate_keystrokes(keys);
        assert_eq!(active(cx), Some(expected), "{keys} from window {at}");
    }
}

/// Close closes the window the keys went to, until the app says otherwise, and only that one.
#[gpui::test]
fn command_w_closes_the_window_the_keys_went_to(cx: &mut TestAppContext) {
    cx.set_platform_info(PlatformInfo {
        os: OperatingSystem::Mac,
        target: PlatformTarget::Native,
    });
    cx.update(|cx| install(cx, Commands::new("Example")));
    let first = opened(cx);
    let second = opened(cx);
    cx.update_window(second, |_, window, _| window.activate_window())
        .expect("the window is open");
    let mut window = VisualTestContext::from_window(second, cx);
    window.simulate_keystrokes("cmd-w");
    assert_eq!(cx.update(|cx| cx.windows()), vec![first]);
}

/// Only a desktop has the window commands, and only macOS a menu bar. iOS and the browser have the keys of the controls
/// alone, and a browser on a Mac takes Command for them as the Mac does.
#[gpui::test]
fn only_a_desktop_has_the_commands_and_only_macos_a_menu_bar(
    mac: &mut TestAppContext,
    windows: &mut TestAppContext,
    linux: &mut TestAppContext,
    ios: &mut TestAppContext,
    mac_browser: &mut TestAppContext,
    windows_browser: &mut TestAppContext,
) {
    let cases = [
        (
            mac,
            OperatingSystem::Mac,
            PlatformTarget::Native,
            true,
            true,
            "cmd-c",
        ),
        (
            windows,
            OperatingSystem::Windows,
            PlatformTarget::Native,
            false,
            true,
            "ctrl-c",
        ),
        (
            linux,
            OperatingSystem::Linux,
            PlatformTarget::Native,
            false,
            true,
            "ctrl-c",
        ),
        (
            ios,
            OperatingSystem::Ios,
            PlatformTarget::Native,
            false,
            false,
            "cmd-c",
        ),
        (
            mac_browser,
            OperatingSystem::Mac,
            PlatformTarget::Web,
            false,
            false,
            "cmd-c",
        ),
        (
            windows_browser,
            OperatingSystem::Windows,
            PlatformTarget::Web,
            false,
            false,
            "ctrl-c",
        ),
    ];
    for (cx, os, target, menu_bar, commands, copy) in cases {
        cx.set_platform_info(PlatformInfo { os, target });
        cx.update(|cx| install(cx, Commands::new("Example")));
        let what = format!("{os:?} {target:?}");
        // The test platform has an empty menu bar until one is set.
        let menus = cx.update(|cx| cx.get_menus().unwrap_or_default().len());
        assert_eq!(menus > 0, menu_bar, "{what}: menu bar");
        let bound = |cx: &mut TestAppContext, action: &dyn Action| {
            cx.update(|cx| {
                cx.key_bindings()
                    .borrow()
                    .bindings_for_action(action)
                    .map(|binding| {
                        binding
                            .keystrokes()
                            .iter()
                            .map(|keys| keys.inner().unparse(os))
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(
            !bound(cx, &CloseWindow).is_empty(),
            commands,
            "{what}: Close"
        );
        assert_eq!(bound(cx, &keys::Cancel), ["escape"], "{what}: Escape");
        assert_eq!(bound(cx, &gpui_base::input::Copy), [copy], "{what}: Copy");
    }
}
