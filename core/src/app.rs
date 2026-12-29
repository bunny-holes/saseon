//! What an app sets up once, at start: the keys and menus every app built on saseon has, as a `SwiftUI` app has them from
//! the system. One call, [`install`] with [`Commands`], sets them up; an app adds its own menus, items and keys to them
//! and builds none of these again. When its people choose another language, [`set_words`] writes the menus again in it.
//!
//! On macOS, the menu bar:
//!
//! | Menu | Items |
//! | --- | --- |
//! | *name* | About *name*; Settings… ⌘, (when the app gives it); Services; Hide *name* ⌘H; Hide Others ⌥⌘H; Show All; Quit *name* ⌘Q |
//! | File | New Window ⌘N (when the app gives it); Close ⌘W |
//! | Edit | Undo ⌘Z; Redo ⇧⌘Z; Cut ⌘X; Copy ⌘C; Paste ⌘V; Select All ⌘A; Find… ⌘F (when the app gives it) |
//! | View | Enter Full Screen ⌃⌘F |
//! | *the app's own menus* | |
//! | Window | Minimize ⌘M; Zoom; Cycle Through Windows ⌘\`; Bring All to Front |
//! | Help | *name* Help ⌘? (when the app gives it) |
//!
//! ⇧⌘\` cycles back. Cut, Copy, Paste, Select All, Undo and Redo are GPUI's OS actions, so a system panel's text field
//! takes them too, and Services is the system's. `AppKit` adds its own items to the end of Edit (filling in, dictation
//! and Emoji & Symbols), so saseon adds no Emoji & Symbols item of its own, only its key, ⌃⌘Space. The system lists the
//! windows in Window and puts its search in Help. An item whose action nothing takes is greyed out: the Edit items until
//! a view that edits has the focus.
//!
//! Windows and Linux have no menu bar. There Alt-F4 closes a window, F11 makes it fill the screen, F1 is help, and
//! Control-N and Control-F are New Window and Find when the app gives them; Linux adds Control-W to close and Control-Q
//! to quit. iOS and the browser get only the keys of [`crate::keys`], which every system gets: focus, dialogs, choices,
//! editing and text.
//!
//! The Dock's Quit and the system's, when it logs out or shuts down, stay GPUI's and `AppKit`'s: they end the app as
//! [`App::quit`] does, through `App::on_app_quit`.

use std::rc::Rc;

use gpui::{
    Action, App, Global, KeyBinding, Menu, MenuItem, OperatingSystem, OsAction, PlatformTarget,
    SharedString, SystemMenuType, Window,
};

use gpui_base::input;
use saseon_kit::input::EditWords;

use crate::keys;
use crate::window::is_put_away;

gpui::actions!(
    saseon,
    [
        /// Quits the app, every window included: Quit *name* ⌘Q, and Control-Q on Linux. What it does is the app's
        /// ([`Commands::on_quit`]).
        Quit,
        /// Shows the system's About panel for the app: About *name*, on macOS.
        About,
        /// Hides the app: Hide *name* ⌘H.
        Hide,
        /// Hides every other app: Hide Others ⌥⌘H.
        HideOthers,
        /// Shows every app again: Show All.
        ShowAll,
        /// Closes the window the keys went to: Close ⌘W, Alt-F4 on Windows and Linux, and Control-W on Linux. What it
        /// does is the app's ([`Commands::on_close`]).
        CloseWindow,
        /// Minimizes the window: Minimize ⌘M.
        Minimize,
        /// Zooms the window to fill the room it has, or back: Zoom.
        Zoom,
        /// Makes the window fill the screen, or back: Enter Full Screen ⌃⌘F, F11 on Windows and Linux.
        ToggleFullScreen,
        /// Brings the app's next window forward: Cycle Through Windows ⌘\`.
        NextWindow,
        /// Brings the app's previous window forward: ⇧⌘\`.
        PreviousWindow,
        /// Brings every window of the app in front of the other apps': Bring All to Front.
        BringAllToFront,
        /// Opens the system's emoji and symbols: ⌃⌘Space, the key of the Emoji & Symbols item `AppKit` adds to Edit.
        ShowCharacterPalette,
    ]
);

/// A standard menu an app's own items go into ([`Commands::items`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StandardMenu {
    /// The application menu, named after the app: after Settings.
    App,
    /// File: after New Window, before Close.
    File,
    /// Edit: after Find.
    Edit,
    /// View: before Enter Full Screen.
    View,
    /// Window: after Cycle Through Windows, before Bring All to Front.
    Window,
    /// Help: after *name* Help.
    Help,
}

/// The words of the standard menus and their items, in the app's language. [`Words::english`] and [`Words::korean`]
/// have them all; an app writes others over either with the method named after the word
/// (`Words::english("Example").settings("Preferences…")`).
#[derive(Clone, Debug)]
pub struct Words {
    /// The title of the application menu: the app's name.
    name: SharedString,
    /// About *name*.
    about: SharedString,
    /// Settings…
    settings: SharedString,
    /// Services, the system's submenu.
    services: SharedString,
    /// Hide *name*.
    hide: SharedString,
    /// Hide Others.
    hide_others: SharedString,
    /// Show All.
    show_all: SharedString,
    /// Quit *name*.
    quit: SharedString,
    /// The File menu.
    file: SharedString,
    /// New Window.
    new_window: SharedString,
    /// Close.
    close: SharedString,
    /// The Edit menu.
    edit: SharedString,
    /// Undo.
    undo: SharedString,
    /// Redo.
    redo: SharedString,
    /// Cut.
    cut: SharedString,
    /// Copy.
    copy: SharedString,
    /// Paste.
    paste: SharedString,
    /// Select All.
    select_all: SharedString,
    /// Find…
    find: SharedString,
    /// The View menu.
    view: SharedString,
    /// Enter Full Screen.
    full_screen: SharedString,
    /// The Window menu.
    window: SharedString,
    /// Minimize.
    minimize: SharedString,
    /// Zoom.
    zoom: SharedString,
    /// Cycle Through Windows.
    cycle: SharedString,
    /// Bring All to Front.
    bring_all_to_front: SharedString,
    /// The Help menu.
    help: SharedString,
    /// *name* Help.
    app_help: SharedString,
}

impl Words {
    /// The words of macOS in English, for the app called `name`.
    pub fn english(name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self {
            about: format!("About {name}").into(),
            settings: "Settings…".into(),
            services: "Services".into(),
            hide: format!("Hide {name}").into(),
            hide_others: "Hide Others".into(),
            show_all: "Show All".into(),
            quit: format!("Quit {name}").into(),
            file: "File".into(),
            new_window: "New Window".into(),
            close: "Close".into(),
            edit: "Edit".into(),
            undo: "Undo".into(),
            redo: "Redo".into(),
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            select_all: "Select All".into(),
            find: "Find…".into(),
            view: "View".into(),
            full_screen: "Enter Full Screen".into(),
            window: "Window".into(),
            minimize: "Minimize".into(),
            zoom: "Zoom".into(),
            cycle: "Cycle Through Windows".into(),
            bring_all_to_front: "Bring All to Front".into(),
            help: "Help".into(),
            app_help: format!("{name} Help").into(),
            name,
        }
    }

    /// The words of macOS in Korean, for the app called `name`.
    pub fn korean(name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self {
            about: format!("{name}에 관하여").into(),
            settings: "설정…".into(),
            services: "서비스".into(),
            hide: format!("{name} 가리기").into(),
            hide_others: "기타 가리기".into(),
            show_all: "모두 보기".into(),
            quit: format!("{name} 종료").into(),
            file: "파일".into(),
            new_window: "새로운 윈도우".into(),
            close: "닫기".into(),
            edit: "편집".into(),
            undo: "실행 취소".into(),
            redo: "실행 복귀".into(),
            cut: "오려두기".into(),
            copy: "복사하기".into(),
            paste: "붙여넣기".into(),
            select_all: "전체 선택".into(),
            find: "찾기…".into(),
            view: "보기".into(),
            full_screen: "전체 화면 시작".into(),
            window: "윈도우".into(),
            minimize: "최소화".into(),
            zoom: "확대/축소".into(),
            cycle: "윈도우 순환".into(),
            bring_all_to_front: "모두 앞으로 가져오기".into(),
            help: "도움말".into(),
            app_help: format!("{name} 도움말").into(),
            name,
        }
    }

    fn in_inputs(&self) -> EditWords {
        EditWords {
            cut: self.cut.clone(),
            copy: self.copy.clone(),
            paste: self.paste.clone(),
            select_all: self.select_all.clone(),
        }
    }

    /// Writes `name` over the one given: the title of the application menu, the app's name. The words with the name in
    /// them (About, Hide, Quit, Help) stay as they were.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// Writes `about` over the one given: About *name*.
    #[must_use]
    pub fn about(mut self, about: impl Into<SharedString>) -> Self {
        self.about = about.into();
        self
    }

    /// Writes `settings` over the one given: Settings….
    #[must_use]
    pub fn settings(mut self, settings: impl Into<SharedString>) -> Self {
        self.settings = settings.into();
        self
    }

    /// Writes `services` over the one given: Services, the system's submenu.
    #[must_use]
    pub fn services(mut self, services: impl Into<SharedString>) -> Self {
        self.services = services.into();
        self
    }

    /// Writes `hide` over the one given: Hide *name*.
    #[must_use]
    pub fn hide(mut self, hide: impl Into<SharedString>) -> Self {
        self.hide = hide.into();
        self
    }

    /// Writes `hide_others` over the one given: Hide Others.
    #[must_use]
    pub fn hide_others(mut self, hide_others: impl Into<SharedString>) -> Self {
        self.hide_others = hide_others.into();
        self
    }

    /// Writes `show_all` over the one given: Show All.
    #[must_use]
    pub fn show_all(mut self, show_all: impl Into<SharedString>) -> Self {
        self.show_all = show_all.into();
        self
    }

    /// Writes `quit` over the one given: Quit *name*.
    #[must_use]
    pub fn quit(mut self, quit: impl Into<SharedString>) -> Self {
        self.quit = quit.into();
        self
    }

    /// Writes `file` over the one given: the File menu.
    #[must_use]
    pub fn file(mut self, file: impl Into<SharedString>) -> Self {
        self.file = file.into();
        self
    }

    /// Writes `new_window` over the one given: New Window.
    #[must_use]
    pub fn new_window(mut self, new_window: impl Into<SharedString>) -> Self {
        self.new_window = new_window.into();
        self
    }

    /// Writes `close` over the one given: Close.
    #[must_use]
    pub fn close(mut self, close: impl Into<SharedString>) -> Self {
        self.close = close.into();
        self
    }

    /// Writes `edit` over the one given: the Edit menu.
    #[must_use]
    pub fn edit(mut self, edit: impl Into<SharedString>) -> Self {
        self.edit = edit.into();
        self
    }

    /// Writes `undo` over the one given: Undo.
    #[must_use]
    pub fn undo(mut self, undo: impl Into<SharedString>) -> Self {
        self.undo = undo.into();
        self
    }

    /// Writes `redo` over the one given: Redo.
    #[must_use]
    pub fn redo(mut self, redo: impl Into<SharedString>) -> Self {
        self.redo = redo.into();
        self
    }

    /// Writes `cut` over the one given: Cut.
    #[must_use]
    pub fn cut(mut self, cut: impl Into<SharedString>) -> Self {
        self.cut = cut.into();
        self
    }

    /// Writes `copy` over the one given: Copy.
    #[must_use]
    pub fn copy(mut self, copy: impl Into<SharedString>) -> Self {
        self.copy = copy.into();
        self
    }

    /// Writes `paste` over the one given: Paste.
    #[must_use]
    pub fn paste(mut self, paste: impl Into<SharedString>) -> Self {
        self.paste = paste.into();
        self
    }

    /// Writes `select_all` over the one given: Select All.
    #[must_use]
    pub fn select_all(mut self, select_all: impl Into<SharedString>) -> Self {
        self.select_all = select_all.into();
        self
    }

    /// Writes `find` over the one given: Find….
    #[must_use]
    pub fn find(mut self, find: impl Into<SharedString>) -> Self {
        self.find = find.into();
        self
    }

    /// Writes `view` over the one given: the View menu.
    #[must_use]
    pub fn view(mut self, view: impl Into<SharedString>) -> Self {
        self.view = view.into();
        self
    }

    /// Writes `full_screen` over the one given: Enter Full Screen.
    #[must_use]
    pub fn full_screen(mut self, full_screen: impl Into<SharedString>) -> Self {
        self.full_screen = full_screen.into();
        self
    }

    /// Writes `window` over the one given: the Window menu.
    #[must_use]
    pub fn window(mut self, window: impl Into<SharedString>) -> Self {
        self.window = window.into();
        self
    }

    /// Writes `minimize` over the one given: Minimize.
    #[must_use]
    pub fn minimize(mut self, minimize: impl Into<SharedString>) -> Self {
        self.minimize = minimize.into();
        self
    }

    /// Writes `zoom` over the one given: Zoom.
    #[must_use]
    pub fn zoom(mut self, zoom: impl Into<SharedString>) -> Self {
        self.zoom = zoom.into();
        self
    }

    /// Writes `cycle` over the one given: Cycle Through Windows.
    #[must_use]
    pub fn cycle(mut self, cycle: impl Into<SharedString>) -> Self {
        self.cycle = cycle.into();
        self
    }

    /// Writes `bring_all_to_front` over the one given: Bring All to Front.
    #[must_use]
    pub fn bring_all_to_front(mut self, bring_all_to_front: impl Into<SharedString>) -> Self {
        self.bring_all_to_front = bring_all_to_front.into();
        self
    }

    /// Writes `help` over the one given: the Help menu.
    #[must_use]
    pub fn help(mut self, help: impl Into<SharedString>) -> Self {
        self.help = help.into();
        self
    }

    /// Writes `app_help` over the one given: *name* Help.
    #[must_use]
    pub fn app_help(mut self, app_help: impl Into<SharedString>) -> Self {
        self.app_help = app_help.into();
        self
    }
}

/// What Quit does.
type OnQuit = Rc<dyn Fn(&mut App)>;
/// What Close does to a window.
type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

/// What the app's Close does to a window, for the Close key of the window's strip.
struct Closing(OnClose);

impl Global for Closing {}

/// The words an input's own menus take from the app's.
struct InInputs(EditWords);

impl Global for InInputs {}

/// Cut, Copy, Paste and Select All in the words the app gave [`install`] or [`set_words`], English before that: for the
/// menus an input opens itself.
#[doc(hidden)]
pub fn edit_words(cx: &App) -> EditWords {
    cx.try_global::<InInputs>()
        .map_or_default(|words| words.0.clone())
}

/// Does to `window` what the app's Close does ([`Commands::on_close`]): closes it, until the app says otherwise. The Close
/// key of a window's title strip calls it.
pub fn close(window: &mut Window, cx: &mut App) {
    match cx.try_global::<Closing>().map(|closing| closing.0.clone()) {
        Some(close) => close(window, cx),
        None => window.remove_window(),
    }
}

/// What [`install`] sets up: the words, what Quit and Close do, the items only an app that uses them has, and the app's
/// own menus, items and keys.
pub struct Commands {
    words: Words,
    quit: OnQuit,
    close: OnClose,
    settings: Option<Box<dyn Action>>,
    new_window: Option<Box<dyn Action>>,
    find: Option<Box<dyn Action>>,
    help: Option<Box<dyn Action>>,
    keys: Vec<KeyBinding>,
    menus: Vec<Menu>,
    items: Vec<(StandardMenu, MenuItem)>,
}

impl Commands {
    /// The commands of the app called `name`, in English. Quit quits at once and Close closes the window, until the app
    /// says otherwise.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            words: Words::english(name),
            quit: Rc::new(|cx: &mut App| cx.quit()),
            close: Rc::new(|window, _| window.remove_window()),
            settings: None,
            new_window: None,
            find: None,
            help: None,
            keys: Vec::new(),
            menus: Vec::new(),
            items: Vec::new(),
        }
    }

    /// The words of the menus, in the app's language.
    #[must_use]
    pub fn words(mut self, words: Words) -> Self {
        self.words = words;
        self
    }

    /// What Quit does. An app that asks first, or saves something, does that, then calls [`App::quit`], or does not
    /// call it and stays open. `App::quit` ends the app as the Dock's Quit does, through `App::on_app_quit`.
    #[must_use]
    pub fn on_quit(mut self, quit: impl Fn(&mut App) + 'static) -> Self {
        self.quit = Rc::new(quit);
        self
    }

    /// What Close does to the window the keys went to, and what the Close key of a window's strip does unless the strip
    /// says otherwise (`TitleBar::on_close_window`), since closing a window is the app's to decide (hide it, ask, quit).
    #[must_use]
    pub fn on_close(mut self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.close = Rc::new(close);
        self
    }

    /// Settings… ⌘, in the application menu, which dispatches `action`. Without it there is no such item.
    #[must_use]
    pub fn settings(mut self, action: impl Action) -> Self {
        self.settings = Some(Box::new(action));
        self
    }

    /// New Window ⌘N in File, Control-N elsewhere, which dispatches `action`. Without it there is no such item.
    #[must_use]
    pub fn new_window(mut self, action: impl Action) -> Self {
        self.new_window = Some(Box::new(action));
        self
    }

    /// Find… ⌘F in Edit, Control-F elsewhere, which dispatches `action`. Without it there is no such item.
    #[must_use]
    pub fn find(mut self, action: impl Action) -> Self {
        self.find = Some(Box::new(action));
        self
    }

    /// *name* Help ⌘? in Help, F1 elsewhere, which dispatches `action`. Without it, and without items of the app's in
    /// Help, there is no Help menu.
    #[must_use]
    pub fn help(mut self, action: impl Action) -> Self {
        self.help = Some(Box::new(action));
        self
    }

    /// The app's own keys, bound after saseon's: a key the app binds again is the app's, and a menu item shows the
    /// first key bound to its action, so a standard item keeps its standard key.
    #[must_use]
    pub fn keys(mut self, keys: impl IntoIterator<Item = KeyBinding>) -> Self {
        self.keys.extend(keys);
        self
    }

    /// One of the app's own menus, after View and before Window. Each one comes after the one added before it.
    #[must_use]
    pub fn menu(mut self, menu: Menu) -> Self {
        self.menus.push(menu);
        self
    }

    /// The app's own items in one of the standard menus, where [`StandardMenu`] says.
    #[must_use]
    pub fn items(mut self, menu: StandardMenu, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items
            .extend(items.into_iter().map(|item| (menu, item)));
        self
    }
}

/// Sets up the keys and menus of every app built on saseon, as [`Commands`] says. An app calls it once, at start,
/// before it opens a window.
///
/// Every system gets the keys of [`crate::keys`]; Tab and Shift-Tab are the behaviour layer's, at the root of each window.
/// A desktop gets the window commands and their keys, and macOS the menu bar, which this sets: a later
/// `App::set_menus` replaces it.
pub fn install(cx: &mut App, commands: Commands) {
    install_with(cx, commands, &(Rc::new(system) as Perform));
}

/// What a command does to the app or a window that GPUI's test platform cannot do: [`system`] does it, a test records
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Effect {
    About,
    Hide,
    HideOthers,
    ShowAll,
    Minimize,
    Zoom,
    FullScreen,
    CharacterPalette,
    BringAllToFront,
}

type Perform = Rc<dyn Fn(Effect, &mut App)>;

/// What [`install`] does, with `perform` for the effects.
fn install_with(cx: &mut App, commands: Commands, perform: &Perform) {
    let Commands {
        words,
        quit,
        close,
        settings,
        new_window,
        find,
        help,
        keys: app_keys,
        menus,
        items,
    } = commands;
    cx.set_global(Closing(close.clone()));
    cx.set_global(InInputs(words.in_inputs()));
    let info = cx.platform_info();
    let os = info.os;
    let given = Given {
        settings,
        new_window,
        find,
        help,
    };

    cx.bind_keys(keys::bindings(os));

    let desktop = info.target == PlatformTarget::Native
        && matches!(
            os,
            OperatingSystem::Mac
                | OperatingSystem::Windows
                | OperatingSystem::Linux
                | OperatingSystem::FreeBsd
        );
    if desktop {
        cx.on_action(move |_: &Quit, cx| quit(cx));
        cx.on_action(move |_: &CloseWindow, cx| {
            let close = close.clone();
            later_in_active_window(cx, move |window, cx| close(window, cx));
        });
        cx.on_action(|_: &NextWindow, cx| cycle(cx, true));
        cx.on_action(|_: &PreviousWindow, cx| cycle(cx, false));
        effect::<About>(cx, perform, Effect::About);
        effect::<Hide>(cx, perform, Effect::Hide);
        effect::<HideOthers>(cx, perform, Effect::HideOthers);
        effect::<ShowAll>(cx, perform, Effect::ShowAll);
        effect::<Minimize>(cx, perform, Effect::Minimize);
        effect::<Zoom>(cx, perform, Effect::Zoom);
        effect::<ToggleFullScreen>(cx, perform, Effect::FullScreen);
        effect::<ShowCharacterPalette>(cx, perform, Effect::CharacterPalette);
        effect::<BringAllToFront>(cx, perform, Effect::BringAllToFront);
        let bindings = bindings(os, &given, cx);
        cx.bind_keys(bindings);
    }
    // After saseon's: a key the app binds again is the app's.
    cx.bind_keys(app_keys);
    // After the keys: GPUI shows on each item the keys bound to its action when the menus are set.
    if desktop && os == OperatingSystem::Mac {
        let bar = MenuBar {
            given,
            menus,
            items,
        };
        bar.set(words, cx);
        cx.set_global(bar);
    }
}

/// Writes the menu bar again in `words`, as an app does when its people choose another language while it runs. What
/// `install` was given stays: the items and what each does, their keys, and the app's own menus and items, which keep
/// the words they were given in. Where there is no menu bar, as off macOS, only the menus of an input take them.
pub fn set_words(cx: &mut App, words: Words) {
    cx.set_global(InInputs(words.in_inputs()));
    if let Some(bar) = cx.try_global::<MenuBar>() {
        bar.set(words, cx);
    }
}

/// What the menu bar is built from besides its words, kept so [`set_words`] can build it again.
struct MenuBar {
    given: Given,
    menus: Vec<Menu>,
    items: Vec<(StandardMenu, MenuItem)>,
}

impl Global for MenuBar {}

impl MenuBar {
    /// Sets the menu bar in `words` and hands the system its Window and Help menus.
    fn set(&self, words: Words, cx: &App) {
        let (window_menu, help_menu) = (words.window.clone(), words.help.clone());
        cx.set_menus(menu_bar(
            words,
            self.given.copy(),
            self.menus.iter().map(copy_menu).collect(),
            self.items
                .iter()
                .map(|(menu, item)| (*menu, copy_item(item)))
                .collect(),
        ));
        macos::hand_over(&window_menu, &help_menu);
    }
}

/// `menu` again, with every item's action cloned: GPUI's menus are not `Clone`.
fn copy_menu(menu: &Menu) -> Menu {
    Menu {
        name: menu.name.clone(),
        items: menu.items.iter().map(copy_item).collect(),
        disabled: menu.disabled,
    }
}

/// `item` again, its action cloned.
fn copy_item(item: &MenuItem) -> MenuItem {
    match item {
        MenuItem::Separator => MenuItem::Separator,
        MenuItem::Submenu(menu) => MenuItem::Submenu(copy_menu(menu)),
        MenuItem::SystemMenu(menu) => MenuItem::os_submenu(menu.name.clone(), menu.menu_type),
        MenuItem::Action {
            name,
            action,
            os_action,
            checked,
            disabled,
        } => MenuItem::Action {
            name: name.clone(),
            action: action.boxed_clone(),
            os_action: *os_action,
            checked: *checked,
            disabled: *disabled,
        },
    }
}

/// Runs `effect` with `perform` when `A` is dispatched, once the window the keys went to is free again.
fn effect<A: Action>(cx: &mut App, perform: &Perform, effect: Effect) {
    let perform = perform.clone();
    cx.on_action(move |_: &A, cx| {
        let perform = perform.clone();
        cx.defer(move |cx| perform(effect, cx));
    });
}

/// Runs `then` in the window the keys went to, a moment later: an action runs while its window is in use.
fn later_in_active_window(cx: &mut App, then: impl FnOnce(&mut Window, &mut App) + 'static) {
    let Some(window) = cx.active_window() else {
        return;
    };
    cx.defer(move |cx| {
        // The window may have closed in the meantime.
        let _ = window.update(cx, |_, window, cx| then(window, cx));
    });
}

/// Runs `then` in the active window, now.
fn in_active_window(cx: &mut App, then: impl FnOnce(&mut Window, &mut App)) {
    if let Some(window) = cx.active_window() {
        let _ = window.update(cx, |_, window, cx| then(window, cx));
    }
}

/// Brings forward the window after the active one, or before it, among the app's windows on screen, in the order they
/// were opened, round to the first or the last.
fn cycle(cx: &mut App, forward: bool) {
    let Some(active) = cx.active_window() else {
        return;
    };
    // The system's front-to-back order of the windows, where it has one, leaves out the minimized, and not those put
    // away.
    let shown = cx.window_stack();
    let mut windows = cx.windows();
    windows.retain(|window| {
        shown.as_ref().is_none_or(|shown| shown.contains(window))
            // The active window is in use while its action runs, and it is on the screen.
            && !window
                .update(cx, |_, window, _| is_put_away(window))
                .unwrap_or(false)
    });
    let Some(at) = windows.iter().position(|window| *window == active) else {
        return;
    };
    let count = windows.len();
    let next = windows[if forward {
        (at + 1) % count
    } else {
        (at + count - 1) % count
    }];
    if next != active {
        cx.defer(move |cx| {
            let _ = next.update(cx, |_, window, _| window.activate_window());
        });
    }
}

/// What the system does for each [`Effect`]: GPUI's calls where GPUI has them, `AppKit`'s where it has none.
fn system(effect: Effect, cx: &mut App) {
    match effect {
        Effect::About => macos::about(),
        Effect::BringAllToFront => macos::bring_all_to_front(),
        Effect::Hide => cx.hide(),
        Effect::HideOthers => cx.hide_other_apps(),
        Effect::ShowAll => cx.unhide_other_apps(),
        Effect::Minimize => in_active_window(cx, |window, _| window.minimize_window()),
        Effect::Zoom => in_active_window(cx, |window, _| window.zoom_window()),
        Effect::FullScreen => in_active_window(cx, |window, _| window.toggle_fullscreen()),
        Effect::CharacterPalette => {
            in_active_window(cx, |window, _| window.show_character_palette());
        }
    }
}

/// What GPUI has no call for: two commands, bound only on macOS, and the menus the system fills.
#[cfg(target_os = "macos")]
mod macos {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;

    /// Hands the menus titled `window` and `help` to the system, which lists the app's windows in the one and puts its
    /// search in the other. GPUI hands over a menu only when it is titled "Window" in English, and never a Help menu.
    pub(super) fn hand_over(window: &str, help: &str) {
        let Some(main_thread) = MainThreadMarker::new() else {
            return;
        };
        let app = NSApplication::sharedApplication(main_thread);
        let Some(bar) = app.mainMenu() else {
            return;
        };
        for item in &bar.itemArray() {
            let Some(menu) = item.submenu() else {
                continue;
            };
            let title = menu.title().to_string();
            if title == window {
                app.setWindowsMenu(Some(&menu));
            } else if title == help {
                app.setHelpMenu(Some(&menu));
            }
        }
    }

    /// The system's About panel, with the name, the icon and the version of the app's bundle.
    pub(super) fn about() {
        if let Some(main_thread) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main_thread).orderFrontStandardAboutPanel(None);
        }
    }

    /// Every window of the app in front of the other apps', in the order they stand in.
    pub(super) fn bring_all_to_front() {
        if let Some(main_thread) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main_thread).arrangeInFront(None);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod macos {
    pub(super) fn hand_over(_window: &str, _help: &str) {}
    pub(super) fn about() {}
    pub(super) fn bring_all_to_front() {}
}

/// The actions the app gives for the items only an app that uses them has.
struct Given {
    settings: Option<Box<dyn Action>>,
    new_window: Option<Box<dyn Action>>,
    find: Option<Box<dyn Action>>,
    help: Option<Box<dyn Action>>,
}

impl Given {
    /// The same actions, cloned.
    fn copy(&self) -> Self {
        let copy =
            |action: &Option<Box<dyn Action>>| action.as_ref().map(|action| action.boxed_clone());
        Self {
            settings: copy(&self.settings),
            new_window: copy(&self.new_window),
            find: copy(&self.find),
            help: copy(&self.help),
        }
    }
}

/// The keys of the commands on a desktop running `os`, and of the actions the app gave.
fn bindings(os: OperatingSystem, given: &Given, cx: &App) -> Vec<KeyBinding> {
    let mac = os == OperatingSystem::Mac;
    let mut keys = if mac {
        vec![
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
            KeyBinding::new("cmd-w", CloseWindow, None),
            KeyBinding::new("cmd-m", Minimize, None),
            KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
            KeyBinding::new("cmd-`", NextWindow, None),
            KeyBinding::new("shift-cmd-`", PreviousWindow, None),
            KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
        ]
    } else {
        vec![
            KeyBinding::new("alt-f4", CloseWindow, None),
            KeyBinding::new("f11", ToggleFullScreen, None),
        ]
    };
    if matches!(os, OperatingSystem::Linux | OperatingSystem::FreeBsd) {
        keys.extend([
            KeyBinding::new("ctrl-w", CloseWindow, None),
            KeyBinding::new("ctrl-q", Quit, None),
        ]);
    }
    let given_keys = [
        (given.settings.as_deref(), mac.then_some("cmd-,")),
        (
            given.new_window.as_deref(),
            Some(if mac { "cmd-n" } else { "ctrl-n" }),
        ),
        (
            given.find.as_deref(),
            Some(if mac { "cmd-f" } else { "ctrl-f" }),
        ),
        (
            given.help.as_deref(),
            Some(if mac { "cmd-?" } else { "f1" }),
        ),
    ];
    for (action, key) in given_keys {
        if let (Some(action), Some(key)) = (action, key) {
            keys.push(
                KeyBinding::load(key, action.boxed_clone(), None, false, None, cx)
                    .expect("the keys are written here and parse"),
            );
        }
    }
    keys
}

/// An item that dispatches `action`.
fn item(name: SharedString, action: Box<dyn Action>) -> MenuItem {
    MenuItem::Action {
        name,
        action,
        os_action: None,
        checked: false,
        disabled: false,
    }
}

/// The menu bar of macOS: the standard menus with the app's items in them, and the app's own menus before Window.
fn menu_bar(
    words: Words,
    given: Given,
    menus: Vec<Menu>,
    items: Vec<(StandardMenu, MenuItem)>,
) -> Vec<Menu> {
    let mut extra: [Vec<MenuItem>; 6] = Default::default();
    for (menu, item) in items {
        extra[menu as usize].push(item);
    }
    let [
        app_items,
        file_items,
        edit_items,
        view_items,
        window_items,
        help_items,
    ] = extra;
    let separator = MenuItem::separator;

    let mut app = vec![MenuItem::action(words.about, About)];
    if given.settings.is_some() || !app_items.is_empty() {
        app.push(separator());
        app.extend(given.settings.map(|action| item(words.settings, action)));
        app.extend(app_items);
    }
    app.extend([
        separator(),
        MenuItem::os_submenu(words.services, SystemMenuType::Services),
        separator(),
        MenuItem::action(words.hide, Hide),
        MenuItem::action(words.hide_others, HideOthers),
        MenuItem::action(words.show_all, ShowAll),
        separator(),
        MenuItem::action(words.quit, Quit),
    ]);

    let mut file: Vec<MenuItem> = given
        .new_window
        .map(|action| item(words.new_window, action))
        .into_iter()
        .chain(file_items)
        .collect();
    if !file.is_empty() {
        file.push(separator());
    }
    file.push(MenuItem::action(words.close, CloseWindow));

    let mut edit = vec![
        MenuItem::os_action(words.undo, input::Undo, OsAction::Undo),
        MenuItem::os_action(words.redo, input::Redo, OsAction::Redo),
        separator(),
        MenuItem::os_action(words.cut, input::Cut, OsAction::Cut),
        MenuItem::os_action(words.copy, input::Copy, OsAction::Copy),
        MenuItem::os_action(words.paste, input::Paste, OsAction::Paste),
        MenuItem::os_action(words.select_all, input::SelectAll, OsAction::SelectAll),
    ];
    if let Some(action) = given.find {
        edit.extend([separator(), item(words.find, action)]);
    }
    if !edit_items.is_empty() {
        edit.push(separator());
        edit.extend(edit_items);
    }

    let mut view = view_items;
    if !view.is_empty() {
        view.push(separator());
    }
    view.push(MenuItem::action(words.full_screen, ToggleFullScreen));

    let mut window = vec![
        MenuItem::action(words.minimize, Minimize),
        MenuItem::action(words.zoom, Zoom),
        MenuItem::action(words.cycle, NextWindow),
    ];
    if !window_items.is_empty() {
        window.push(separator());
        window.extend(window_items);
    }
    window.extend([
        separator(),
        MenuItem::action(words.bring_all_to_front, BringAllToFront),
    ]);

    let help: Vec<MenuItem> = given
        .help
        .map(|action| item(words.app_help, action))
        .into_iter()
        .chain(help_items)
        .collect();

    let mut bar = vec![
        Menu::new(words.name.clone()).items(app),
        Menu::new(words.file).items(file),
        Menu::new(words.edit).items(edit),
        Menu::new(words.view).items(view),
    ];
    bar.extend(menus);
    bar.push(Menu::new(words.window).items(window));
    if !help.is_empty() {
        bar.push(Menu::new(words.help).items(help));
    }
    bar
}

#[cfg(test)]
mod tests;
