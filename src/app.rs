//! What an app sets up once, at start, beside its windows: on macOS, Command-Q and the Quit item of the application
//! menu ([`install_quit`]).
//!
//! The Dock's Quit and the system's, when it logs out or shuts down, stay GPUI's and `AppKit`'s: they end the app as
//! [`App::quit`] does, through `App::on_app_quit`. Windows and Linux close a window with its close button and Alt-F4,
//! iOS and the browser have no quit, and none of them gets a key or a menu here.

use gpui::{App, SharedString};

gpui::actions!(
    saseon,
    [
        /// Quits the app, every window included: what Command-Q and the Quit item of the application menu do once
        /// [`install_quit`] has set them up.
        Quit
    ]
);

/// On macOS, sets up [`Quit`]: Command-Q, and the item "Quit `name`" in the application menu, which shows Command-Q.
/// Both call `quit`, and the app chooses there what happens before it quits: `|cx| cx.quit()` quits at once, every
/// window included, as the Dock's Quit does; an app that asks first or saves something does that, then calls
/// [`App::quit`], or does not call it to stay open.
///
/// An app calls it once, at start. It sets the menu bar, which `App::set_menus` replaces. On other platforms it does
/// nothing.
pub fn install_quit(
    cx: &mut App,
    name: impl Into<SharedString>,
    quit: impl Fn(&mut App) + 'static,
) {
    #[cfg(target_os = "macos")]
    bind_quit(cx, name.into(), quit);
    #[cfg(not(target_os = "macos"))]
    let _ = (cx, name, quit);
}

/// What [`install_quit`] does on macOS; on every system for the tests.
#[cfg(any(target_os = "macos", test))]
fn bind_quit(cx: &mut App, name: SharedString, quit: impl Fn(&mut App) + 'static) {
    use gpui::{KeyBinding, Menu, MenuItem};

    cx.on_action(move |_: &Quit, cx| quit(cx));
    // Before the menu: the item shows the keys the keymap has for its action when the menu is set.
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    let item = MenuItem::action(format!("Quit {name}"), Quit);
    cx.set_menus([Menu::new(name).items([item])]);
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fmt::Write as _;
    use std::rc::Rc;

    use gpui::{Action, OperatingSystem, OwnedMenuItem, TestAppContext};

    use super::*;

    /// Sets up Quit as macOS gets it, for an app named Example, and counts the times it is asked to quit.
    fn set_up(cx: &mut TestAppContext) -> Rc<Cell<usize>> {
        let asked = Rc::new(Cell::new(0));
        let count = asked.clone();
        cx.update(|cx| {
            bind_quit(cx, "Example".into(), move |_| count.set(count.get() + 1));
        });
        asked
    }

    /// The menu bar as macOS shows it: each menu's title, and under it each item with the keys it shows.
    fn menu_bar(cx: &mut TestAppContext) -> String {
        cx.update(|cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let mut text = String::new();
            for menu in cx.get_menus().unwrap_or_default() {
                writeln!(text, "{}", menu.name).expect("a String takes any text");
                for item in &menu.items {
                    let line = match item {
                        OwnedMenuItem::Action { name, action, .. } => {
                            let keys = keymap
                                .bindings_for_action(action.as_ref())
                                .next()
                                .map_or_default(|binding| {
                                    binding
                                        .keystrokes()
                                        .iter()
                                        .map(|keys| keys.display(OperatingSystem::Mac).to_string())
                                        .collect::<Vec<_>>()
                                        .join(" ")
                                });
                            format!("{name:<16}{keys}")
                        }
                        OwnedMenuItem::Separator => "---".to_owned(),
                        OwnedMenuItem::Submenu(menu) => format!("{} >", menu.name),
                        OwnedMenuItem::SystemMenu(menu) => format!("{} (system)", menu.name),
                    };
                    writeln!(text, "  {}", line.trim_end()).expect("a String takes any text");
                }
            }
            text
        })
    }

    /// The action of the menu item named `name`, as GPUI dispatches it when the item is chosen.
    fn item_action(cx: &mut TestAppContext, name: &str) -> Box<dyn Action> {
        cx.update(|cx| {
            cx.get_menus()
                .unwrap_or_default()
                .iter()
                .flat_map(|menu| &menu.items)
                .find_map(|item| match item {
                    OwnedMenuItem::Action {
                        name: named,
                        action,
                        ..
                    } if named == name => Some(action.boxed_clone()),
                    _ => None,
                })
                .expect("the menu bar has the item")
        })
    }

    #[gpui::test]
    fn command_q_reaches_quit(cx: &mut TestAppContext) {
        let asked = set_up(cx);
        let window = cx.add_empty_window();
        window.simulate_keystrokes("cmd-q");
        assert_eq!(asked.get(), 1);
        // Q alone or with another modifier is not Quit.
        window.simulate_keystrokes("q shift-q ctrl-q alt-q cmd-shift-q cmd-alt-q");
        assert_eq!(asked.get(), 1);
        window.simulate_keystrokes("cmd-q");
        assert_eq!(asked.get(), 2);
    }

    #[gpui::test]
    fn the_application_menu_has_quit_with_command_q(cx: &mut TestAppContext) {
        set_up(cx);
        insta::assert_snapshot!("menu_bar", menu_bar(cx));
    }

    #[gpui::test]
    fn the_quit_item_reaches_quit_with_a_window_open_or_none(cx: &mut TestAppContext) {
        let asked = set_up(cx);
        let action = item_action(cx, "Quit Example");
        assert!(action.partial_eq(&Quit));
        // With no window, GPUI gives the action to the app.
        cx.update(|cx| cx.dispatch_action(action.as_ref()));
        assert_eq!(asked.get(), 1);
        // With one, to the window, which hands it on to the app. AppKit greys out an item whose action nothing takes.
        let window = cx.add_empty_window();
        window.update(|window, cx| {
            assert!(window.is_action_available(&Quit, cx));
            window.dispatch_action(action.boxed_clone(), cx);
        });
        assert_eq!(asked.get(), 2);
    }

    /// macOS gets Quit. Windows and Linux keep their close button and Alt-F4, iOS and the browser have no quit: none of
    /// them gets a key or a menu.
    #[gpui::test]
    fn only_macos_gets_the_key_and_the_menu(cx: &mut TestAppContext) {
        cx.update(|cx| install_quit(cx, "Example", |_| {}));
        let mac = cfg!(target_os = "macos");
        let menus = cx.update(|cx| cx.get_menus().unwrap_or_default().len());
        assert_eq!(menus > 0, mac);
        let keys = cx.update(|cx| {
            cx.key_bindings()
                .borrow()
                .bindings_for_action(&Quit)
                .count()
        });
        assert_eq!(keys > 0, mac);
    }
}
