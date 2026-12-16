//! One line a person types into: a search, a name, an address, a code, a password.
//!
//! GPUI Kit's `input`: the behaviour layer's [`InputState`] keeps the text and does all the typing (the caret, the
//! selection, the keys, input methods, undo, the clipboard, masking, what assistive technology reads), and [`Input`]
//! draws it in saseon's design. The app holds the state, as Kit's apps do:
//!
//! ```ignore
//! let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search").clean_on_escape());
//! cx.subscribe_in(&search, window, |this, search, event: &InputEvent, window, cx| match event {
//!     InputEvent::Change => this.find(search.read(cx).value(), cx),
//!     InputEvent::PressEnter { .. } => this.open_first(window, cx),
//!     _ => {}
//! })
//! .detach();
//! // In `render`:
//! Input::new(&self.search).prefix(IconName::Search).cleanable(true).clear_label("Clear the search")
//! ```
//!
//! A state made `masked(true)` hides its text; [`Input::mask_toggle`] puts a key at the end that shows it and hides it
//! again, named in the app's words:
//!
//! ```ignore
//! let token = cx.new(|cx| InputState::new(window, cx).placeholder("Token").masked(true));
//! // In `render`:
//! Input::new(&self.token).mask_toggle().show_label("Show the token").hide_label("Hide the token")
//! ```

use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    Role, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, svg,
};
use gpui::{ElementId, FocusHandle, FontWeight, Global, Subscription, WeakFocusHandle};
use gpui_base::InputBase;
use gpui_base::input::{InputAccessibility, InputEditorStyle};
pub use gpui_base::input::{InputEvent, InputState, MaskPattern};

/// Copies the selection: ⌘C, Control-C elsewhere.
pub use gpui_base::input::Copy;
/// Cuts the selection: ⌘X, Control-X elsewhere.
pub use gpui_base::input::Cut;
/// Pastes: ⌘V, Control-V elsewhere.
pub use gpui_base::input::Paste;
/// Does again what Undo undid: ⇧⌘Z, Control-Y or Control-Shift-Z elsewhere.
pub use gpui_base::input::Redo;
/// Selects everything: ⌘A, Control-A elsewhere.
pub use gpui_base::input::SelectAll;
/// Undoes the last change: ⌘Z, Control-Z elsewhere.
pub use gpui_base::input::Undo;

use crate::button::{Button, ButtonVariants as _, height};
use crate::draw::{self, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, SANS};
use crate::{Disableable, Sizable, Size};

/// One line to type into, 36px (or 28px) high, with a hair line round it that turns ink while it has the focus, drawn
/// from an [`InputState`] the app holds. Make the state once, `cx.new(|cx| InputState::new(window, cx))`, and draw
/// `Input::new(&state)` in each frame.
///
/// The state takes the keys of the behaviour layer's `Input` context, bound by [`crate::init`]: by character, word,
/// line and the whole text, with Shift to select, the deletions, and the Edit menu's [`Undo`], [`Redo`], [`Cut`],
/// [`Copy`](struct@Copy), [`Paste`] and [`SelectAll`]. Return sends [`InputEvent::PressEnter`] and goes on, so inside a
/// [`crate::keys::DIALOG`] it is the dialog's [`crate::keys::Confirm`] too, which runs first: the event comes once the
/// key has been dispatched. Escape empties a state made with
/// `clean_on_escape()`, and goes on to [`crate::keys::Cancel`] otherwise. On iOS GPUI gives the return key, the
/// software keyboard's and a hardware keyboard's, as an Enter key press, so it sends [`InputEvent::PressEnter`] there
/// too and leaves the text and the selection as they are. It does not lower the keyboard.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    id: Option<ElementId>,
    size: Size,
    prefix: Option<IconName>,
    suffix: Option<IconName>,
    cleanable: bool,
    clear_label: SharedString,
    mask_toggle: bool,
    show_label: SharedString,
    hide_label: SharedString,
    aria_label: Option<SharedString>,
    disabled: bool,
}

impl Input {
    /// The input that draws `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            size: Size::Medium,
            prefix: None,
            suffix: None,
            cleanable: false,
            clear_label: SharedString::new_static("Clear"),
            mask_toggle: false,
            show_label: SharedString::new_static("Show"),
            hide_label: SharedString::new_static("Hide"),
            aria_label: None,
            disabled: false,
        }
    }

    /// A stable id for the frame, which tests find it by. Without one it is the state's.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Name the input for assistive technology: the label beside it, or what to type when the placeholder is an example
    /// value such as `8080`. Without one the placeholder names it.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Draw `icon` before the text, in the quieter ink, such as [`IconName::Search`].
    #[must_use]
    pub fn prefix(mut self, icon: IconName) -> Self {
        self.prefix = Some(icon);
        self
    }

    /// Draw `icon` after the text, in the quieter ink, as [`Self::prefix`] draws one before it. It comes last, after the
    /// show key and the clear button.
    #[must_use]
    pub fn suffix(mut self, icon: IconName) -> Self {
        self.suffix = Some(icon);
        self
    }

    /// Show a clear button at the end while the input has text and can be edited, neither read-only nor disabled. It is
    /// out of the tab order, as a Mac search field's is: a state made with `clean_on_escape()` empties from the
    /// keyboard.
    #[must_use]
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    /// The clear button's name for assistive technology, in the app's language: "Clear" until given.
    #[must_use]
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// Show a key at the end that shows what the state masks and hides it again, as GPUI Kit's `Input::mask_toggle`:
    /// an eye while the text is hidden, an eye struck through while it shows. It is a button in the tab order, named for
    /// what a press does ([`Self::show_label`], [`Self::hide_label`]), that tells assistive technology it is pressed
    /// while the text shows. A press of the pointer leaves the focus in the text, as a press on the frame does; Space or
    /// Return on the key keeps it on the key. Disabled with the input; a read-only input still shows its text.
    #[must_use]
    pub fn mask_toggle(mut self) -> Self {
        self.mask_toggle = true;
        self
    }

    /// The show key's name while the text is hidden, in the app's language: "Show" until given.
    #[must_use]
    pub fn show_label(mut self, label: impl Into<SharedString>) -> Self {
        self.show_label = label.into();
        self
    }

    /// The show key's name while the text shows, in the app's language: "Hide" until given.
    #[must_use]
    pub fn hide_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hide_label = label.into();
        self
    }
}

impl Sizable for Input {
    /// Draw the input at `size`, as a button of that size: `Small` and `XSmall` are 28px high.
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

/// Dim the input, keep its text from being edited and take it out of the tab order, as GPUI Kit's `Input::disabled`: it
/// writes it to the state it draws, each time it is drawn, so the input says whether the state is disabled. Tab and
/// Shift-Tab go past it, the way they came.
impl Disableable for Input {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.state;
        state.update(cx, |state, cx| state.set_disabled(self.disabled, cx));
        pass_over(&focus_of(&state, cx), self.disabled, cx);
        let (focus, masked, placeholder, empty, mask_placeholder, editable, disabled) = {
            let read = state.read(cx);
            let presentation = read.presentation();
            (
                presentation.focus_handle().clone(),
                presentation.is_masked(),
                presentation.placeholder().clone(),
                read.text().len() == 0,
                presentation.mask_placeholder().map(SharedString::from),
                presentation.is_editable(),
                presentation.is_disabled(),
            )
        };
        // A placeholder the mask pattern wrote, "(___) ___-____", is not a name.
        let label = self.aria_label.or_else(|| {
            Some(placeholder.clone()).filter(|placeholder| {
                !placeholder.is_empty() && Some(placeholder) != mask_placeholder.as_ref()
            })
        });
        state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: theme.ink,
                muted_foreground: theme.muted,
                background: theme.panel,
                border: theme.hair,
                selection: theme.selection,
                caret: theme.ink,
                ..InputEditorStyle::default()
            });
            // A masked input is a password to assistive technology, and the state tells it none of the text.
            state.set_accessibility(
                InputAccessibility::new(Some(if masked {
                    Role::PasswordInput
                } else {
                    Role::TextInput
                }))
                .with_label(label)
                .with_placeholder(Some(placeholder).filter(|placeholder| !placeholder.is_empty())),
            );
        });
        let height = height(self.size);
        let small = height < 36.;
        let focused = focus.is_focused(window);
        let keyboard = focus_visible(&focus, window);
        let id = self
            .id
            .unwrap_or_else(|| ("input", state.entity_id()).into());
        let selector = id.clone();
        // Cleaning writes over a read-only state too, so an input that can't be edited shows no clear button.
        let clear = (self.cleanable && editable && !empty).then(|| {
            let clear_id = ElementId::Name(format!("{id}-clear").into());
            let state = state.clone();
            Button::icon_only(clear_id, IconName::Close, self.clear_label)
                .ghost()
                .tab_stop(false)
                .with_size(if small { Size::XSmall } else { Size::Small })
                // The press on it has put the focus in the input already, as a press on the frame does.
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.clean(window, cx));
                })
        });
        // The key that shows and hides what the state masks. A pointer press on it ends with the focus in the text: the
        // frame's own press, below, gives the focus back to the state, as it does for the clear button.
        let reveal = self.mask_toggle.then(|| {
            let reveal_id = ElementId::Name(format!("{id}-mask").into());
            let state = state.clone();
            let (icon, name) = if masked {
                (IconName::Eye, self.show_label)
            } else {
                (IconName::EyeOff, self.hide_label)
            };
            Button::icon_only(reveal_id, icon, name)
                .ghost()
                .pressed(!masked)
                .with_size(if small { Size::XSmall } else { Size::Small })
                .disabled(disabled)
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.toggle_masked(window, cx));
                })
        });
        // A key at the end stands close to the frame's edge; an icon keeps the padding the text has.
        let keyed_end = self.suffix.is_none() && (clear.is_some() || reveal.is_some());
        let padding = |wide: f32, narrow: f32| px(if small { narrow } else { wide });
        InputBase::new(id)
            // The state's own element is the text input assistive technology reads; the frame round it is only drawn.
            .semantic_owner(state.entity_id())
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .h(px(height))
            .pl(padding(12., 8.))
            .pr(if keyed_end { px(3.) } else { padding(12., 8.) })
            .bg(theme.panel)
            .border_1()
            .border_color(if focused { theme.ink } else { theme.hair })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(padding(14., 12.))
            .line_height(padding(20., 16.))
            .text_color(theme.ink)
            .cursor_text()
            .when(keyboard, |input| {
                input.child(focus_ring(draw::Cut::default(), theme.ring))
            })
            // A press on the padding or the icon is a press in the text, unless the input is disabled: the state's
            // `focus` doesn't ask.
            .when(!disabled, |input| {
                let state = state.clone();
                input.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !focus_of(&state, cx).is_focused(window) {
                        state.update(cx, |state, cx| state.focus(window, cx));
                    }
                })
            })
            .when_some(self.prefix, |input, icon| {
                input.child(
                    svg()
                        .flex_none()
                        .path(icon.path())
                        .size(px(16.))
                        .text_color(theme.muted),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(state),
            )
            .children(reveal)
            .children(clear)
            .when_some(self.suffix, |input, icon| {
                input.child(
                    svg()
                        .flex_none()
                        .path(icon.path())
                        .size(px(16.))
                        .text_color(theme.muted),
                )
            })
    }
}

/// The inputs drawn disabled, and the watch that takes Tab and Shift-Tab past them.
///
/// The behaviour layer's state makes its focus a tab stop once, for good, and the order is read from the state's own
/// handle when it is drawn, so a disabled input can't leave it. Each time Tab or Shift-Tab lands on one, the watch
/// sends the same key on from there: through the root, so a focus trap (a dialog) keeps the focus in.
struct Passed {
    disabled: Vec<WeakFocusHandle>,
    _watch: Subscription,
}

impl Global for Passed {}

/// Note whether the input with `focus` is disabled, the watch started with the first input drawn.
fn pass_over(focus: &FocusHandle, disabled: bool, cx: &mut App) {
    if !cx.has_global::<Passed>() {
        let watch = cx.observe_keystrokes(|event, window, cx| {
            // The key's action, or, with nothing focused, the one the root moved the focus by itself.
            let way = |name: &str, cx: &App| {
                cx.build_action(name, None).ok().filter(|action| {
                    event.action.as_ref().map_or_else(
                        || {
                            cx.key_bindings()
                                .borrow()
                                .bindings_for_action(action.as_ref())
                                .any(|binding| {
                                    binding.match_keystrokes(std::slice::from_ref(&event.keystroke))
                                        == Some(false)
                                })
                        },
                        |taken| taken.partial_eq(action.as_ref()),
                    )
                })
            };
            let Some(action) = way("root::Tab", cx).or_else(|| way("root::TabPrev", cx)) else {
                return;
            };
            let mut met: Vec<FocusHandle> = Vec::new();
            while let Some(focused) = window.focused(cx) {
                if !cx
                    .global::<Passed>()
                    .disabled
                    .iter()
                    .any(|weak| *weak == focused)
                {
                    break;
                }
                // Round to one met already: there is nothing else to take the focus.
                if met.contains(&focused) {
                    match gpui_base::active_focus_trap(window, cx) {
                        Some(trap) => trap.focus(window, cx),
                        None => window.blur(cx),
                    }
                    break;
                }
                met.push(focused.clone());
                focused.dispatch_action(action.as_ref(), window, cx);
            }
        });
        cx.set_global(Passed {
            disabled: Vec::new(),
            _watch: watch,
        });
    }
    let passed = cx.global_mut::<Passed>();
    passed
        .disabled
        .retain(|weak| weak.upgrade().is_some() && *weak != *focus);
    if disabled {
        passed.disabled.push(focus.downgrade());
    }
}

/// The focus of the input `state` draws.
fn focus_of(state: &Entity<InputState>, cx: &App) -> gpui::FocusHandle {
    state.read(cx).presentation().focus_handle().clone()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, ClipboardItem, Context, EntityInputHandler as _, KeyDownEvent, KeyUpEvent,
        Keystroke, LongPressEvent, Modifiers, OperatingSystem, PlatformInfo, PlatformTarget,
        Render, TestAppContext, TextInputAction, TouchPhase, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::keys;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// What the search sent, with its value then: an `InputEvent` is neither `Debug` nor `PartialEq`.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Sent {
        Change(String),
        Enter(String),
        Focus,
        Blur,
    }

    struct Probe {
        search: Entity<InputState>,
        token: Entity<InputState>,
        port: Entity<InputState>,
        sent: Rc<RefCell<Vec<Sent>>>,
        /// Whether the search is drawn disabled.
        off: bool,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let search = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Search")
                    .clean_on_escape()
                    .input_action(TextInputAction::Search)
            });
            let token = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Token")
                    .masked(true)
            });
            let port = cx.new(|cx| InputState::new(window, cx).placeholder("8080"));
            let sent = Rc::new(RefCell::new(Vec::new()));
            let seen = sent.clone();
            cx.subscribe(&search, move |_, search, event: &InputEvent, cx| {
                let value = search.read(cx).value().to_string();
                seen.borrow_mut().push(match event {
                    InputEvent::Change => Sent::Change(value),
                    InputEvent::PressEnter { .. } => Sent::Enter(value),
                    InputEvent::Focus => Sent::Focus,
                    InputEvent::Blur => Sent::Blur,
                });
            })
            .detach();
            Self {
                search,
                token,
                port,
                sent,
                off: false,
            }
        }

        /// What the search sent but its focus coming and going.
        fn sent(&self) -> Vec<Sent> {
            self.sent
                .borrow()
                .iter()
                .filter(|sent| !matches!(sent, Sent::Focus | Sent::Blur))
                .cloned()
                .collect()
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(240.))
                .child(
                    Input::new(&self.search)
                        .id("search")
                        .prefix(IconName::Search)
                        .cleanable(true)
                        .clear_label("Clear the search")
                        .disabled(self.off),
                )
                .child(Input::new(&self.token).id("token").small())
                .child(Input::new(&self.port).id("port").aria_label("Port"))
        }
    }

    const BOXES: [&str; 5] = ["search", "search-clear", "token", "port", "focus-ring"];

    /// saseon readied as an app readies it, with its keys for a Mac, in the light look.
    fn ready(cx: &mut App) {
        crate::init(cx);
        cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
        crate::app::install(cx, crate::app::Commands::new("saseon"));
    }

    /// A window with the probe in it, on a Mac with saseon's keys, the window active as the one the keys go to.
    fn opened(cx: &mut TestAppContext) -> (Entity<Probe>, VisualTestContext) {
        opened_on(cx, OperatingSystem::Mac)
    }

    /// A window with the probe in it, on `os` with saseon's keys, the window active as the one the keys go to.
    fn opened_on(
        cx: &mut TestAppContext,
        os: OperatingSystem,
    ) -> (Entity<Probe>, VisualTestContext) {
        cx.set_platform_info(PlatformInfo {
            os,
            target: PlatformTarget::Native,
        });
        cx.update(ready);
        let (probe, window) = test::open(cx, Probe::new);
        window.run_until_parked();
        (probe, window)
    }

    fn structure(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            test::a11y_tree(window),
            test::boxes(window, &BOXES)
        )
    }

    fn value(window: &mut VisualTestContext, state: &Entity<InputState>) -> String {
        state.read_with(window, |state, _| state.value().to_string())
    }

    #[gpui::test]
    fn typing_moving_and_clearing_with_the_keyboard(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        insta::assert_snapshot!("structure_empty", structure(&mut window));
        let search = probe.read_with(&window, |p, _| p.search.clone());
        let sent = |window: &mut VisualTestContext| probe.read_with(window, |p, _| p.sent());
        // Tab takes the focus to the first input; typing fills it.
        window.simulate_keystrokes("tab");
        window.simulate_input("line lnaguage");
        assert_eq!(value(&mut window, &search), "line lnaguage");
        // Back over the typo with the arrows and Shift, and type over it.
        window.simulate_keystrokes("left left left left left left left left");
        window.simulate_keystrokes("shift-right shift-right shift-right shift-right");
        window.simulate_input("lang");
        assert_eq!(value(&mut window, &search), "line language");
        window.simulate_keystrokes(&format!("backspace {LINE_START} delete"));
        assert_eq!(value(&mut window, &search), "ine lanuage");
        // Return says so, and goes on: no binding round the input takes it, so the platform offers its line break as
        // text too, which a one-line input drops.
        window.simulate_keystrokes("enter");
        assert!(sent(&mut window).contains(&Sent::Enter("ine lanuage".into())));
        assert_eq!(value(&mut window, &search), "ine lanuage");
        window.simulate_keystrokes(CHOOSE_TO_LINE_END);
        window.run_until_parked();
        insta::assert_snapshot!("structure_typed", structure(&mut window));
        // Escape empties a state made to, and says so.
        window.simulate_keystrokes("escape");
        assert_eq!(value(&mut window, &search), "");
        assert_eq!(sent(&mut window).last(), Some(&Sent::Change(String::new())));
        // The clear button too, and the focus stays in the input.
        window.simulate_input("again");
        let at = window
            .debug_bounds("search-clear")
            .expect("the clear button shows")
            .center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(value(&mut window, &search), "");
        assert_eq!(sent(&mut window).last(), Some(&Sent::Change(String::new())));
        assert_eq!(
            window.update(|window, _| window.find("search").focused()),
            Some(true)
        );
        // The masked input shows a mark for each character, and assistive technology reads a password.
        window.simulate_keystrokes("tab");
        window.simulate_input("s3cr3t");
        window.run_until_parked();
        insta::assert_snapshot!("structure_masked", structure(&mut window));
    }

    /// The Edit menu's actions the focused input takes now: the menu greys out the rest.
    fn offers(window: &mut VisualTestContext) -> Vec<&'static str> {
        window.update(|window, cx| {
            [
                ("undo", window.is_action_available(&Undo, cx)),
                ("redo", window.is_action_available(&Redo, cx)),
                ("cut", window.is_action_available(&Cut, cx)),
                ("copy", window.is_action_available(&Copy, cx)),
                ("paste", window.is_action_available(&Paste, cx)),
                ("select all", window.is_action_available(&SelectAll, cx)),
            ]
            .iter()
            .filter(|(_, on)| *on)
            .map(|(name, _)| *name)
            .collect()
        })
    }

    fn clipboard(window: &mut VisualTestContext) -> Option<String> {
        window.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
    }

    /// The keys that move by words and lines. The behaviour layer binds them for the system it is built for
    /// (`cfg(target_os)` in gpui-base), not for the one a test's window says it runs on, so saseon cannot give them;
    /// these tests press the keys of the system they are built for. Off macOS no key deletes to the end of the line, so
    /// the tests choose to it and delete.
    #[cfg(target_os = "macos")]
    mod by_system {
        pub(super) const LINE_START: &str = "cmd-left";
        pub(super) const LINE_END: &str = "cmd-right";
        pub(super) const CHOOSE_TO_LINE_END: &str = "cmd-shift-right";
        pub(super) const WORD_BACK: &str = "alt-left";
        pub(super) const WORD_ON: &str = "alt-right";
        pub(super) const CHOOSE_TO_WORD_END: &str = "alt-shift-right";
        pub(super) const DELETE_WORD_BACK: &str = "alt-backspace";
        pub(super) const DELETE_TO_LINE_END: &str = "ctrl-k";
    }

    #[cfg(not(target_os = "macos"))]
    mod by_system {
        pub(super) const LINE_START: &str = "home";
        pub(super) const LINE_END: &str = "end";
        pub(super) const CHOOSE_TO_LINE_END: &str = "shift-end";
        pub(super) const WORD_BACK: &str = "ctrl-left";
        pub(super) const WORD_ON: &str = "ctrl-right";
        pub(super) const CHOOSE_TO_WORD_END: &str = "ctrl-shift-right";
        pub(super) const DELETE_WORD_BACK: &str = "ctrl-backspace";
        pub(super) const DELETE_TO_LINE_END: &str = "shift-end delete";
    }

    use by_system::{
        CHOOSE_TO_LINE_END, CHOOSE_TO_WORD_END, DELETE_TO_LINE_END, DELETE_WORD_BACK, LINE_END,
        LINE_START, WORD_BACK, WORD_ON,
    };

    const EVERY_EDIT: [&str; 6] = ["undo", "redo", "cut", "copy", "paste", "select all"];

    #[gpui::test]
    fn words_lines_undo_and_the_clipboard(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let (search, token, port) = probe.read_with(&window, |p, _| {
            (p.search.clone(), p.token.clone(), p.port.clone())
        });
        // The behaviour layer takes every Edit menu action in an input that can be edited, and does nothing with one
        // that has nothing to do: the menu stays whole.
        window.simulate_keystrokes("tab");
        assert_eq!(offers(&mut window), EVERY_EDIT);
        // ⌥← (Control-← elsewhere) stops at the start of each word; ⌥⇧→ chooses to the end of one.
        window.simulate_input("one two three");
        window.simulate_keystrokes(&format!(
            "{WORD_BACK} {WORD_BACK} {CHOOSE_TO_WORD_END} cmd-x"
        ));
        assert_eq!(value(&mut window, &search), "one  three");
        assert_eq!(clipboard(&mut window).as_deref(), Some("two"));
        // ⌘→ (End elsewhere) goes to the end of the line, where the cut word goes back in.
        window.simulate_keystrokes(&format!("{LINE_END} space cmd-v"));
        assert_eq!(value(&mut window, &search), "one  three two");
        // ⌥⌫ deletes the word before the caret, ⌃K the rest of the line from it.
        window.simulate_keystrokes(DELETE_WORD_BACK);
        assert_eq!(value(&mut window, &search), "one  three ");
        window.simulate_keystrokes(&format!("{LINE_START} {WORD_ON} {DELETE_TO_LINE_END}"));
        assert_eq!(value(&mut window, &search), "one");
        // Undo goes back one edit at a time, Redo forward again.
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &search), "one  three ");
        window.simulate_keystrokes("cmd-z cmd-z cmd-z");
        assert_eq!(value(&mut window, &search), "one  three");
        window.simulate_keystrokes("cmd-shift-z");
        assert_eq!(value(&mut window, &search), "one  three ");
        // Undo puts back the selection too: the cut word is chosen again. A run of typing is one edit.
        window.simulate_keystrokes("cmd-z cmd-z");
        assert_eq!(value(&mut window, &search), "one two three");
        assert_eq!(selected(&mut window, &search), 4..7);
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &search), "");
        // Redo puts the typing back, to be copied.
        window.simulate_keystrokes("cmd-shift-z");
        // A masked input gives nothing to the clipboard, and keeps its text from Cut; the platform's text input reads a
        // mark for each character, the app the text.
        window.simulate_keystrokes("cmd-a cmd-c tab");
        window.simulate_input("secret");
        window.simulate_keystrokes("cmd-a cmd-c cmd-x");
        assert_eq!(clipboard(&mut window).as_deref(), Some("one two three"));
        assert_eq!(value(&mut window, &token), "secret");
        let shown = token.update_in(&mut window, |state, window, cx| {
            state.text_for_range(0..6, &mut None, window, cx)
        });
        assert_eq!(shown.as_deref(), Some("••••••"));
        // Lines pasted into one line run on, a space for each break.
        window.update(|_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string("one\ntwo\r\nthree".into()));
        });
        window.simulate_keystrokes("tab cmd-v");
        assert_eq!(value(&mut window, &port), "one two three");
        // Escape in an input not made to empty leaves the text and goes on.
        window.simulate_keystrokes("escape");
        assert_eq!(value(&mut window, &port), "one two three");
        // A read-only input offers only to copy and choose, and forgets what it could undo.
        port.update(&mut window, |state, cx| state.set_readonly(true, cx));
        assert_eq!(offers(&mut window), ["copy", "select all"]);
        port.update(&mut window, |state, cx| state.set_readonly(false, cx));
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &port), "one two three");
    }

    fn selected(
        window: &mut VisualTestContext,
        state: &Entity<InputState>,
    ) -> std::ops::Range<usize> {
        state
            .update_in(window, |state, window, cx| {
                state.selected_text_range(false, window, cx)
            })
            .expect("the input has the focus")
            .range
    }

    /// What the search is composing and where its caret is, in UTF-16 as the platform counts.
    fn composing(
        window: &mut VisualTestContext,
        search: &Entity<InputState>,
    ) -> (
        String,
        Option<std::ops::Range<usize>>,
        std::ops::Range<usize>,
    ) {
        let marked = search.update_in(window, |state, window, cx| {
            state.marked_text_range(window, cx)
        });
        (value(window, search), marked, selected(window, search))
    }

    #[gpui::test]
    fn an_input_method_composes_then_commits(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let search = probe.read_with(&window, |p, _| p.search.clone());
        let sent = |window: &mut VisualTestContext| probe.read_with(window, |p, _| p.sent());
        let mark = |window: &mut VisualTestContext, text: &str| {
            search.update_in(window, |state, window, cx| {
                state.replace_and_mark_text_in_range(None, text, None, window, cx);
            });
        };
        let commit = |window: &mut VisualTestContext, text: &str| {
            search.update_in(window, |state, window, cx| {
                state.replace_text_in_range(None, text, window, cx);
            });
        };
        window.simulate_keystrokes("tab");
        // A syllable being composed is in the text, marked, the caret after it; the app hears of it once it is
        // committed.
        mark(&mut window, "ㅅ");
        mark(&mut window, "사");
        assert_eq!(
            composing(&mut window, &search),
            ("사".into(), Some(0..1), 1..1)
        );
        assert_eq!(sent(&mut window), []);
        // The next consonant can end this syllable or start the next: the input method decides, and commits.
        mark(&mut window, "삿");
        commit(&mut window, "사");
        mark(&mut window, "서");
        assert_eq!(
            composing(&mut window, &search),
            ("사서".into(), Some(1..2), 2..2)
        );
        assert_eq!(sent(&mut window), [Sent::Change("사".into())]);
        commit(&mut window, "선");
        assert_eq!(composing(&mut window, &search), ("사선".into(), None, 2..2));
        assert_eq!(sent(&mut window).last(), Some(&Sent::Change("사선".into())));
        // Return while composing: a Mac gives the key to the input method first, which commits the syllable and hands
        // the key back. The input then says Return once, with the whole text.
        mark(&mut window, "다");
        commit(&mut window, "다");
        let before = sent(&mut window).len();
        window.simulate_keystrokes("enter");
        assert_eq!(value(&mut window, &search), "사선다");
        let enters = sent(&mut window)[before..]
            .iter()
            .filter(|sent| matches!(sent, Sent::Enter(_)))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(enters, [Sent::Enter("사선다".into())]);
        // Assistive technology reads the input by its role, name and text, and where the focus is.
        let found = window.update(|window, _| window.find("search"));
        assert_eq!(found.role(), Some(Role::TextInput));
        assert_eq!(found.label(), Some("Search"));
        assert_eq!(found.value(), Some("사선다"));
        assert_eq!(found.focused(), Some(true));
        let token = window.update(|window, _| window.find("token"));
        assert_eq!(token.role(), Some(Role::PasswordInput));
        assert_eq!(token.value(), None);
        assert_eq!(token.focused(), Some(false));
    }

    /// A press on the frame round the text, its padding or its icon, is a press in the text.
    #[gpui::test]
    fn a_press_beside_the_text_puts_the_focus_in_it(cx: &mut TestAppContext) {
        let (_, mut window) = opened(cx);
        let frame = window.debug_bounds("search").expect("the search is drawn");
        window.simulate_click(
            frame.origin + gpui::point(px(4.), px(18.)),
            Modifiers::none(),
        );
        assert_eq!(
            window.update(|window, _| window.find("search").focused()),
            Some(true)
        );
    }

    /// An input that can't be edited keeps its text: no clear button while it is read-only or disabled, and no focus
    /// from a press beside the text while it is disabled.
    #[gpui::test]
    fn an_input_that_cannot_be_edited_keeps_its_text(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let search = probe.read_with(&window, |p, _| p.search.clone());
        let clear = |window: &mut VisualTestContext| window.debug_bounds("search-clear");
        search.update_in(&mut window, |state, window, cx| {
            state.set_value("keep me", window, cx);
        });
        window.run_until_parked();
        assert!(clear(&mut window).is_some());
        search.update(&mut window, |state, cx| state.set_readonly(true, cx));
        window.run_until_parked();
        assert_eq!(clear(&mut window), None);
        search.update(&mut window, |state, cx| state.set_readonly(false, cx));
        // Disabled by the input, as GPUI Kit's is: it writes it to the state it draws.
        probe.update(&mut window, |probe, cx| {
            probe.off = true;
            cx.notify();
        });
        window.run_until_parked();
        assert!(search.read_with(&window, |state, _| state.presentation().is_disabled()));
        assert_eq!(clear(&mut window), None);
        let frame = window.debug_bounds("search").expect("the search is drawn");
        window.simulate_click(
            frame.origin + gpui::point(px(4.), px(18.)),
            Modifiers::none(),
        );
        assert_eq!(
            window.update(|window, _| window.find("search").focused()),
            Some(false)
        );
        assert_eq!(value(&mut window, &search), "keep me");
    }

    /// Tab and Shift-Tab go past a disabled input, each the way it came, and reach it again once it is enabled.
    #[gpui::test]
    fn tab_passes_a_disabled_input(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let focused = |window: &mut VisualTestContext| {
            ["search", "token", "port"]
                .into_iter()
                .find(|id| window.update(|window, _| window.find(*id).focused()) == Some(true))
        };
        let press = |window: &mut VisualTestContext, keys: &str| {
            window.simulate_keystrokes(keys);
            window.run_until_parked();
        };
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), Some("search"));
        probe.update(&mut window, |probe, cx| {
            probe.off = true;
            cx.notify();
        });
        window.run_until_parked();
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), Some("token"));
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), Some("port"));
        // On from the last, round past the search to the first it can take.
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), Some("token"));
        press(&mut window, "shift-tab");
        assert_eq!(focused(&mut window), Some("port"));
        probe.update(&mut window, |probe, cx| {
            probe.off = false;
            cx.notify();
        });
        window.run_until_parked();
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), Some("search"));
    }

    #[gpui::test]
    fn a_mask_pattern_formats_and_does_not_name(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let (search, port) = probe.read_with(&window, |p, _| (p.search.clone(), p.port.clone()));
        search.update_in(&mut window, |state, window, cx| {
            state.set_mask_pattern("999-9999", window, cx);
        });
        port.update_in(&mut window, |state, window, cx| {
            state.set_mask_pattern("999-9999", window, cx);
        });
        window.simulate_keystrokes("tab");
        window.simulate_input("5551234");
        assert_eq!(value(&mut window, &search), "555-1234");
        let unmasked = search.read_with(&window, |state, _| state.unmask_value().to_string());
        assert_eq!(unmasked, "5551234");
        // The pattern's blanks are what to type, not what the input is: a label names it, or nothing does.
        let search = window.update(|window, _| window.find("search"));
        assert_eq!(search.label(), None);
        let port = window.update(|window, _| window.find("port"));
        assert_eq!(port.label(), Some("Port"));
    }

    /// An input in a dialog, which takes Return as its default button and Escape as its cancel button.
    struct Asking {
        answer: Entity<InputState>,
        /// What came, in order: the input's `PressEnter`, and the dialog's `Confirm` and `Cancel`.
        heard: Vec<&'static str>,
    }

    impl Asking {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let answer = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Answer")
                    .clean_on_escape()
            });
            cx.subscribe(&answer, |this, _, event: &InputEvent, _| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.heard.push("PressEnter");
                }
            })
            .detach();
            Self {
                answer,
                heard: Vec::new(),
            }
        }
    }

    impl Render for Asking {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .key_context(keys::DIALOG)
                .on_action(cx.listener(|this, _: &keys::Confirm, _, _| this.heard.push("Confirm")))
                .on_action(cx.listener(|this, _: &keys::Cancel, _, _| this.heard.push("Cancel")))
                .w(px(240.))
                .child(Input::new(&self.answer).id("answer"))
        }
    }

    #[gpui::test]
    fn return_and_escape_in_a_dialog(cx: &mut TestAppContext) {
        cx.update(ready);
        let (asking, window) = cx.add_window_view(Asking::new);
        let mut window: VisualTestContext = window.clone();
        let answer = asking.read_with(&window, |a, _| a.answer.clone());
        let heard =
            |window: &mut VisualTestContext| asking.read_with(window, |a, _| a.heard.clone());
        answer.update_in(&mut window, |state, window, cx| state.focus(window, cx));
        // Return goes on to the dialog's default button, and the input says so to the app after it: the input's event
        // comes once the key has been dispatched, the dialog's action while it is.
        window.simulate_input("yes");
        window.simulate_keystrokes("enter");
        assert_eq!(value(&mut window, &answer), "yes");
        assert_eq!(heard(&mut window), ["Confirm", "PressEnter"]);
        // Escape empties the input first, and cancels the dialog once there is nothing to empty.
        window.simulate_keystrokes("escape");
        assert_eq!(value(&mut window, &answer), "");
        assert_eq!(heard(&mut window), ["Confirm", "PressEnter"]);
        window.simulate_keystrokes("escape");
        assert_eq!(heard(&mut window), ["Confirm", "PressEnter", "Cancel"]);
    }

    /// The return key as GPUI's iOS platform gives it (XIYO/gpui#3). The system reports it, the software keyboard's and
    /// a hardware keyboard's, as a line break to insert, and GPUI inserts none: it commits what an input method is
    /// composing, through the input handler, then presses Enter from the window, with no character and no modifier.
    /// This copies the platform's order and does not run the platform, so it passes with any GPUI rev: the tests of
    /// `gpui_platform_ios`'s `return_key` module (XIYO/gpui#2, #3) pin the platform's side.
    fn return_as_ios_gives_it(window: &mut VisualTestContext, state: &Entity<InputState>) {
        state.update_in(window, |state, window, cx| {
            if state.marked_text_range(window, cx).is_some() {
                state.unmark_text(window, cx);
            }
        });
        let keystroke = Keystroke {
            modifiers: Modifiers::default(),
            key: "enter".into(),
            key_char: None,
        };
        window.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        window.simulate_event(KeyUpEvent { keystroke });
    }

    #[gpui::test]
    fn the_return_key_on_ios_says_press_enter(cx: &mut TestAppContext) {
        let (probe, mut window) = opened_on(cx, OperatingSystem::Ios);
        let search = probe.read_with(&window, |p, _| p.search.clone());
        let enters = |window: &mut VisualTestContext| {
            probe.read_with(window, |p, _| {
                p.sent()
                    .into_iter()
                    .filter(|sent| matches!(sent, Sent::Enter(_)))
                    .collect::<Vec<_>>()
            })
        };
        window.simulate_keystrokes("tab");
        window.simulate_input("abc");
        // With "b" chosen, Return says so once, and the text and the choice stay. GPUI used to insert its line break
        // over "b", which one line drops: the input was left with "ac" and said nothing.
        window.simulate_keystrokes("left shift-left");
        assert_eq!(selected(&mut window, &search), 1..2);
        return_as_ios_gives_it(&mut window, &search);
        assert_eq!(enters(&mut window), [Sent::Enter("abc".into())]);
        assert_eq!(value(&mut window, &search), "abc");
        assert_eq!(selected(&mut window, &search), 1..2);
        // While a syllable is composed, Return commits it first, so the app hears the whole text, once.
        window.simulate_keystrokes("end");
        search.update_in(&mut window, |state, window, cx| {
            state.replace_and_mark_text_in_range(None, "사", None, window, cx);
        });
        return_as_ios_gives_it(&mut window, &search);
        assert_eq!(
            composing(&mut window, &search),
            ("abc사".into(), None, 4..4)
        );
        assert_eq!(
            enters(&mut window),
            [Sent::Enter("abc".into()), Sent::Enter("abc사".into())]
        );
        // In a dialog it is the dialog's Confirm too, then the input's PressEnter, as Return is on the other systems.
        let (asking, asking_window) = cx.add_window_view(Asking::new);
        let mut window: VisualTestContext = asking_window.clone();
        let answer = asking.read_with(&window, |a, _| a.answer.clone());
        answer.update_in(&mut window, |state, window, cx| state.focus(window, cx));
        window.simulate_input("yes");
        return_as_ios_gives_it(&mut window, &answer);
        assert_eq!(value(&mut window, &answer), "yes");
        assert_eq!(
            asking.read_with(&window, |a, _| a.heard.clone()),
            ["Confirm", "PressEnter"]
        );
    }

    /// What the search is in the middle of as a scene draws it.
    #[derive(Clone, Copy)]
    enum Moment {
        /// It holds "saseon", its last three letters chosen.
        Choosing,
        /// It holds "사" and an input method is composing "선" after it.
        Composing,
    }

    /// The probe as the scenes draw it: the search has the focus, at `moment`, and the token holds "secret".
    fn drawn(look: ThemeMode, moment: Moment) -> String {
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| {
            ready(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, look));
        });
        let held = Rc::new(RefCell::new(None));
        let search = held.clone();
        scene.draw_after(
            size(px(240.), px(140.)),
            move |window, cx| {
                // The window the keys go to, as on a desktop: the behaviour layer draws a selection and a caret only
                // there. It becomes so once the window settles, before the frame is drawn.
                window.activate_window();
                cx.new(|cx| {
                    let probe = Probe::new(window, cx);
                    let text = match moment {
                        Moment::Choosing => "saseon",
                        Moment::Composing => "사",
                    };
                    probe
                        .search
                        .update(cx, |state, cx| state.set_value(text, window, cx));
                    probe
                        .token
                        .update(cx, |state, cx| state.set_value("secret", window, cx));
                    *held.borrow_mut() = Some(probe.search.clone());
                    probe
                })
            },
            move |window, cx| {
                window.focus_next(cx);
                match moment {
                    Moment::Choosing => {
                        for _ in 0..3 {
                            window.dispatch_keystroke(
                                gpui::Keystroke::parse("shift-left").expect("a key"),
                                cx,
                            );
                        }
                    }
                    Moment::Composing => {
                        let search = search.borrow().clone().expect("the probe was made");
                        search.update(cx, |state, cx| {
                            state.replace_and_mark_text_in_range(None, "선", None, window, cx);
                        });
                    }
                }
            },
        )
    }

    /// Inputs with the key that shows what they mask, the text hidden and shown, and one with an icon after its text.
    struct Secret {
        hidden: Entity<InputState>,
        shown: Entity<InputState>,
        host: Entity<InputState>,
        /// Whether the hidden token is drawn disabled.
        off: bool,
    }

    impl Secret {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                hidden: cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder("Token")
                        .masked(true)
                }),
                shown: cx.new(|cx| InputState::new(window, cx).placeholder("Key")),
                host: cx.new(|cx| InputState::new(window, cx).placeholder("host.local")),
                off: false,
            }
        }
    }

    impl Render for Secret {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(240.))
                .child(
                    Input::new(&self.hidden)
                        .id("hidden")
                        .mask_toggle()
                        .show_label("Show the token")
                        .hide_label("Hide the token")
                        .cleanable(true)
                        .clear_label("Clear the token")
                        .disabled(self.off),
                )
                .child(Input::new(&self.shown).id("shown").small().mask_toggle())
                .child(
                    Input::new(&self.host)
                        .id("host")
                        .aria_label("Host")
                        .prefix(IconName::Link)
                        .suffix(IconName::Lock),
                )
        }
    }

    const SECRET_BOXES: [&str; 7] = [
        "hidden",
        "hidden-mask",
        "hidden-clear",
        "shown",
        "shown-mask",
        "host",
        "focus-ring",
    ];

    fn secret(cx: &mut TestAppContext) -> (Entity<Secret>, VisualTestContext) {
        cx.set_platform_info(PlatformInfo {
            os: OperatingSystem::Mac,
            target: PlatformTarget::Native,
        });
        cx.update(ready);
        let (secret, window) = test::open(cx, Secret::new);
        window.run_until_parked();
        (secret, window)
    }

    fn secret_structure(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            test::a11y_tree(window),
            test::boxes(window, &SECRET_BOXES)
        )
    }

    fn focused(window: &mut VisualTestContext, id: &'static str) -> Option<bool> {
        window.update(|window, _| window.find(id).focused())
    }

    /// The show key is a button in the tab order, after the text: named for what a press does, pressed while the text
    /// shows, and pressed by Space, Return and the pointer. The pointer leaves the focus in the text.
    #[gpui::test]
    fn the_show_key_shows_and_hides_what_is_masked(cx: &mut TestAppContext) {
        let (secret, mut window) = secret(cx);
        let hidden = secret.read_with(&window, |s, _| s.hidden.clone());
        let masked = |window: &mut VisualTestContext| {
            hidden.read_with(window, |state, _| state.presentation().is_masked())
        };
        let key =
            |window: &mut VisualTestContext| window.update(|window, _| window.find("hidden-mask"));
        let press = |window: &mut VisualTestContext, keys: &str| {
            window.simulate_keystrokes(keys);
            window.run_until_parked();
        };
        insta::assert_snapshot!("structure_secret", secret_structure(&mut window));
        let found = key(&mut window);
        assert_eq!(found.role(), Some(Role::Button));
        assert_eq!(found.label(), Some("Show the token"));
        assert_eq!(found.checked(), Some(false));
        // Tab reaches the text, then the key after it; the clear button stays out of the way.
        press(&mut window, "tab");
        window.simulate_input("s3cr3t");
        press(&mut window, "tab");
        assert_eq!(key(&mut window).focused(), Some(true));
        // Space shows the text: the key says it is pressed, and is named to hide it. Assistive technology reads the text.
        let push = |window: &mut VisualTestContext, key: &str| {
            window.update(|window, cx| window.press(key, cx));
            window.run_until_parked();
        };
        push(&mut window, "space");
        assert!(!masked(&mut window));
        let found = key(&mut window);
        assert_eq!(found.label(), Some("Hide the token"));
        assert_eq!(found.checked(), Some(true));
        assert_eq!(found.focused(), Some(true));
        let text = window.update(|window, _| window.find("hidden"));
        assert_eq!(text.role(), Some(Role::TextInput));
        assert_eq!(text.value(), Some("s3cr3t"));
        insta::assert_snapshot!("structure_secret_shown", secret_structure(&mut window));
        // Return hides it again, and the text is a password again.
        push(&mut window, "enter");
        assert!(masked(&mut window));
        assert_eq!(key(&mut window).label(), Some("Show the token"));
        assert_eq!(
            window.update(|window, _| window.find("hidden")).role(),
            Some(Role::PasswordInput)
        );
        // Shift-Tab goes back to the text, and Tab on from the key to the next input.
        press(&mut window, "shift-tab");
        assert_eq!(focused(&mut window, "hidden"), Some(true));
        press(&mut window, "tab tab");
        assert_eq!(focused(&mut window, "shown"), Some(true));
        // The pointer shows it too, and leaves the focus in the text, as a press on the frame does.
        let at = window
            .debug_bounds("hidden-mask")
            .expect("the show key is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(!masked(&mut window));
        assert_eq!(focused(&mut window, "hidden"), Some(true));
        assert_eq!(value(&mut window, &hidden), "s3cr3t");
    }

    /// A disabled input's show key is disabled with it: Tab passes both, and a press shows nothing.
    #[gpui::test]
    fn a_disabled_input_keeps_what_it_masks_hidden(cx: &mut TestAppContext) {
        let (secret, mut window) = secret(cx);
        let hidden = secret.read_with(&window, |s, _| s.hidden.clone());
        secret.update(&mut window, |secret, cx| {
            secret.off = true;
            cx.notify();
        });
        window.run_until_parked();
        assert_eq!(
            window
                .update(|window, _| window.find("hidden-mask"))
                .disabled(),
            Some(true)
        );
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert_eq!(focused(&mut window, "shown"), Some(true));
        let at = window
            .debug_bounds("hidden-mask")
            .expect("the show key is drawn")
            .center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
        assert!(hidden.read_with(&window, |state, _| state.presentation().is_masked()));
    }

    /// Each time the behaviour layer's state asked for its menu: which input, whether it was masked, and whether it
    /// could be edited.
    type Asked = Rc<RefCell<Vec<(&'static str, bool, bool)>>>;

    /// Has `state` say when it asks for its menu, under `name`.
    fn hear_the_menu(
        window: &mut VisualTestContext,
        state: &Entity<InputState>,
        name: &'static str,
        asked: &Asked,
    ) {
        let asked = asked.clone();
        state.update(window, |state, _| {
            state.on_context_menu(Rc::new(move |_, can, _, _, _| {
                asked
                    .borrow_mut()
                    .push((name, can.is_masked(), can.is_editable()));
            }));
        });
    }

    fn right_press(window: &mut VisualTestContext, id: &'static str) {
        let position = window.debug_bounds(id).expect("the input is drawn").origin
            + gpui::point(px(80.), px(14.));
        window.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Right,
            position,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        });
        window.simulate_event(gpui::MouseUpEvent {
            button: MouseButton::Right,
            position,
            modifiers: Modifiers::none(),
            click_count: 1,
        });
        window.run_until_parked();
    }

    /// A right press reaches the behaviour layer's state under a saseon input: the caret goes where it was pressed, and
    /// the state asks for its menu with what can be done there (a masked input copies nothing; a disabled one asks for
    /// none). The menu itself is drawn by the layer above (Kit's `default_context_menu`), which saseon does not have
    /// yet (#120).
    #[gpui::test]
    fn a_right_press_asks_for_the_menu(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let (search, token) = probe.read_with(&window, |p, _| (p.search.clone(), p.token.clone()));
        let asked = Asked::default();
        hear_the_menu(&mut window, &search, "search", &asked);
        hear_the_menu(&mut window, &token, "token", &asked);
        // The test's text system lays every letter at no width, so the press lands after the text.
        window.simulate_keystrokes("tab");
        window.simulate_input("saseon");
        window.simulate_keystrokes(LINE_START);
        assert_eq!(selected(&mut window, &search), 0..0);
        right_press(&mut window, "search");
        assert_eq!(selected(&mut window, &search), 6..6);
        right_press(&mut window, "token");
        assert_eq!(
            asked.borrow().as_slice(),
            [("search", false, true), ("token", true, true)]
        );
        // A disabled input asks for none.
        probe.update(&mut window, |probe, cx| {
            probe.off = true;
            cx.notify();
        });
        window.run_until_parked();
        right_press(&mut window, "search");
        assert_eq!(asked.borrow().len(), 2);
    }

    fn long_press(
        window: &mut VisualTestContext,
        phase: TouchPhase,
        at: gpui::Point<gpui::Pixels>,
    ) {
        window.simulate_event(LongPressEvent {
            phase,
            start_position: at,
            position: at,
        });
        window.run_until_parked();
    }

    /// A long press reaches the behaviour layer's state under a saseon input: the finger chooses the word under it, the
    /// input takes the focus, and once the finger lifts the touch selection has its edit menu open. That is what the
    /// handles and the edit menu are drawn from, by the layer above, which saseon does not have yet (#120).
    #[gpui::test]
    fn a_long_press_chooses_the_word_under_the_finger(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let search = probe.read_with(&window, |p, _| p.search.clone());
        search.update_in(&mut window, |state, window, cx| {
            state.set_value("saseon", window, cx);
        });
        window.run_until_parked();
        let at = window
            .debug_bounds("search")
            .expect("the search is drawn")
            .origin
            + gpui::point(px(60.), px(18.));
        let touch = |window: &mut VisualTestContext| {
            search.read_with(window, |state, _| {
                (
                    state.selected_text().to_string(),
                    state.touch_selection().map(|touch| touch.is_menu_open()),
                )
            })
        };
        long_press(&mut window, TouchPhase::Started, at);
        assert_eq!(touch(&mut window), ("saseon".into(), Some(false)));
        assert_eq!(focused(&mut window, "search"), Some(true));
        long_press(&mut window, TouchPhase::Ended, at);
        assert_eq!(touch(&mut window), ("saseon".into(), Some(true)));
        // A disabled input takes no long press.
        window.simulate_keystrokes("right");
        probe.update(&mut window, |probe, cx| {
            probe.off = true;
            cx.notify();
        });
        window.run_until_parked();
        long_press(&mut window, TouchPhase::Started, at);
        assert_eq!(touch(&mut window), (String::new(), None));
    }

    /// The show key and the suffix as a scene draws them: the token hidden with its key under the keyboard's focus, the
    /// key shown, and the host with an icon on each side.
    fn drawn_secret(look: ThemeMode) -> String {
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| {
            ready(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, look));
        });
        scene.draw_after(
            size(px(240.), px(140.)),
            move |window, cx| {
                window.activate_window();
                cx.new(|cx| {
                    let secret = Secret::new(window, cx);
                    for (state, text) in [
                        (&secret.hidden, "secret"),
                        (&secret.shown, "s3cr3t"),
                        (&secret.host, "host.local"),
                    ] {
                        state.update(cx, |state, cx| state.set_value(text, window, cx));
                    }
                    secret
                })
            },
            |window, cx| {
                // Tab to the token, then to its key: the keyboard's focus, which draws the ring.
                for _ in 0..2 {
                    window.dispatch_keystroke(Keystroke::parse("tab").expect("a key"), cx);
                }
            },
        )
    }

    #[test]
    fn the_show_key_and_a_suffix_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            insta::assert_snapshot!(format!("scene_secret_{name}"), drawn_secret(look));
        }
    }

    #[test]
    fn the_inputs_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            insta::assert_snapshot!(format!("scene_{name}"), drawn(look, Moment::Choosing));
        }
    }

    /// What an input method is composing is drawn underlined, the caret after it.
    #[test]
    fn composing_in_both_looks() {
        for (look, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            insta::assert_snapshot!(
                format!("scene_composing_{name}"),
                drawn(look, Moment::Composing)
            );
        }
    }
}
