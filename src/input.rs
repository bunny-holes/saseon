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
//! A state made `masked(true)` hides its text. [`Input::mask_toggle`] puts a key after it that shows the text and hides
//! it again, named once in the app's words:
//!
//! ```ignore
//! let token = cx.new(|cx| InputState::new(window, cx).placeholder("Token").masked(true));
//! // In `render`:
//! Input::new(&self.token).mask_toggle().mask_toggle_label("Show the token")
//! ```

pub use editor::{Editor, EditorState};
use gpui::{
    App, Entity, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    Role, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _,
};
use std::rc::Rc;

use gpui::{
    AnyElement, DefiniteLength, ElementId, FocusHandle, FontWeight, Global, StyleRefinement,
    Subscription, WeakFocusHandle,
};
pub use gpui_base::StepAction;
use gpui_base::input::{
    InlineTokenClickListener, InlineTokenHoverListener, InlineTokenRenderer, InputAccessibility,
    InputBaseState, InputEditorStyle,
};
pub use gpui_base::input::{InputEvent, InputState, MaskPattern};
use gpui_base::{InputBase, RoleOverride, Selectable, StyledExt as _};
pub use saseon_kit::any_input::AnyInputState;

use crate::native_menu::NativeMenu;
use crate::theme::sized;
use crate::theme::unit;
pub use group::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, InputGroupControl,
    InputGroupInput, InputGroupText, InputGroupTextarea,
};
pub use number_input::{NumberInput, NumberInputEvent, NumberStep};
pub use otp_input::{OtpEvent, OtpInput, OtpState};
pub use saseon_kit::gutter_style::GutterStyle;
pub use saseon_kit::input::{
    ContextMenuItems, InputContentType, default_context_menu, spelling_context_menu,
};
use saseon_kit::input::{
    accessibility_role, context_menu_in, exposes_accessibility_value, sync_native_content_type,
};
pub use textarea::{Textarea, TextareaState};
pub use token::InputToken;

mod editor;
mod group;
mod list_popup;
mod number_input;
mod otp_input;
mod textarea;
mod token;
pub(crate) mod touch;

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
use crate::{Disableable, Sizable, component::Size};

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
#[expect(
    clippy::struct_excessive_bools,
    reason = "GPUI Kit's builder keeps each switch as a field of its own"
)]
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    id: Option<ElementId>,
    size: Size,
    style: StyleRefinement,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    height: Option<DefiniteLength>,
    appearance: bool,
    bordered: bool,
    focus_bordered: bool,
    cleanable: bool,
    clear_label: SharedString,
    mask_toggle: bool,
    mask_toggle_label: SharedString,
    content_type: Option<InputContentType>,
    role: RoleOverride,
    accessibility_id: Option<SharedString>,
    aria_label: Option<SharedString>,
    disabled: bool,
    readonly: bool,
    tab_index: isize,
    selected: bool,
    context_menu: Option<MenuBuilder>,
    on_paste: Option<PasteHandler>,
    token: Option<InlineTokenRenderer>,
    on_token_click: Option<InlineTokenClickListener>,
    on_token_hover: Option<InlineTokenHoverListener>,
    list: Option<Rc<dyn list_popup::InputList>>,
}

/// What builds an input's context menu.
pub(crate) type MenuBuilder = Rc<dyn Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu>;
/// What sees a paste first, and says whether it took it.
pub(crate) type PasteHandler = Rc<dyn Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool>;

impl Input {
    /// The input that draws `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            id: None,
            size: Size::Medium,
            style: StyleRefinement::default(),
            prefix: None,
            suffix: None,
            height: None,
            appearance: true,
            bordered: true,
            focus_bordered: true,
            cleanable: false,
            clear_label: SharedString::new_static("Clear"),
            mask_toggle: false,
            mask_toggle_label: SharedString::new_static("Show password"),
            content_type: None,
            role: RoleOverride::default(),
            accessibility_id: None,
            aria_label: None,
            disabled: false,
            readonly: false,
            tab_index: 0,
            selected: false,
            context_menu: None,
            on_paste: None,
            token: None,
            on_token_click: None,
            on_token_hover: None,
            list: None,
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
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// [`Self::accessibility_label`], by GPUI Kit's name.
    #[must_use]
    pub fn aria_label(self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label(label)
    }

    /// The id assistive technology and UI tests find the input by.
    #[must_use]
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Draw `prefix` before the text, in the quieter ink: an icon such as [`IconName::Search`], or any element.
    #[must_use]
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Draw `suffix` after the text, before the clear and reveal buttons: a unit, a shortcut, a button.
    #[must_use]
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// As tall as its parent.
    #[must_use]
    pub fn h_full(mut self) -> Self {
        self.height = Some(gpui::relative(1.));
        self
    }

    /// `height` tall, in place of its size's.
    #[must_use]
    pub fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// With no frame at all, neither ground nor line, for an input inside another part's frame. On by default.
    #[must_use]
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Whether the frame draws its hair line. On by default.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Whether the line turns ink while the input has the focus. On by default.
    #[must_use]
    pub fn focus_bordered(mut self, bordered: bool) -> Self {
        self.focus_bordered = bordered;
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

    /// Show a key at the end that shows a masked input's text and hides it again: an eye while the text is hidden, an
    /// eye struck through while it shows. It is a toggle button in the tab order, after the text, with one name
    /// ([`Self::mask_toggle_label`]) and pressed while the text shows. A press of the pointer leaves the focus in the
    /// text; Space or Return on the key keeps it on the key. It is disabled with the input, and a read-only input still
    /// shows its text.
    #[must_use]
    pub fn mask_toggle(mut self) -> Self {
        self.mask_toggle = true;
        self
    }

    /// What the key of [`Self::mask_toggle`] is called, for assistive technology and in its tip, in the app's language:
    /// "Show password" until given. It names what the key turns on, and stays the same while the key is pressed.
    #[must_use]
    pub fn mask_toggle_label(mut self, label: impl Into<SharedString>) -> Self {
        self.mask_toggle_label = label.into();
        self
    }

    /// What the input holds, so the system offers what fits (saved names, one-time codes, passwords) and assistive
    /// technology reads it as that kind of field.
    #[must_use]
    pub fn content_type(mut self, content_type: InputContentType) -> Self {
        self.content_type = Some(content_type);
        self
    }

    /// The role assistive technology reads the input by, in place of the one its content type gives.
    #[must_use]
    pub fn role(mut self, role: impl Into<RoleOverride>) -> Self {
        self.role = role.into();
        self
    }

    /// Keep the text from being edited. It can still be selected and copied.
    /// Undo and redo resume when editing returns, unless the text changed in the meantime.
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Where the input stands in the tab order.
    #[must_use]
    pub fn tab_index(mut self, index: isize) -> Self {
        self.tab_index = index;
        self
    }

    /// The menu a right press opens, a [`NativeMenu`] the system draws: `f` builds it from an empty one, in place of
    /// the input's own (its spelling guesses, Cut, Copy, Paste and Select All); [`default_context_menu`] adds those.
    #[must_use]
    pub fn context_menu(
        mut self,
        f: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static,
    ) -> Self {
        self.context_menu = Some(Rc::new(f));
        self
    }

    /// See a paste first: `handler` gets the clipboard and returns whether it took the paste, which the input then
    /// leaves alone.
    #[must_use]
    pub fn on_paste(
        mut self,
        handler: impl Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_paste = Some(Rc::new(handler));
        self
    }

    /// Draw each inline token with `render`, in place of an [`InputToken`].
    #[must_use]
    pub fn token<R: IntoElement>(
        mut self,
        render: impl Fn(&InlineTokenContext, &mut Window, &mut App) -> R + 'static,
    ) -> Self {
        self.token = Some(Rc::new(move |token, window, cx| {
            render(token, window, cx).into_any_element()
        }));
        self
    }

    /// Offers the rows of `list` under the input as the text is typed, as GPUI Kit's and an HTML `<input list>`. The
    /// input still takes any text: the list helps write it. The list searches with the text through
    /// [`crate::list::ListDelegate::perform_search`]; no row is selected until Down, so Return on the typed text sends
    /// [`InputEvent::PressEnter`]. Up and Down go along the rows, Return chooses one and Escape puts the list away;
    /// write the chosen text in [`crate::list::ListDelegate::confirm`]. It shows while it has rows or is loading, and
    /// only while the input has the focus; an input that can't be written in offers none.
    #[must_use]
    pub fn list<D: crate::list::ListDelegate>(
        mut self,
        list: &Entity<crate::list::ListState<D>>,
    ) -> Self {
        self.list = Some(Rc::new(list.clone()));
        self
    }

    /// Call `listener` when an inline token is pressed.
    #[must_use]
    pub fn on_token_click(
        mut self,
        listener: impl Fn(&InlineTokenClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_token_click = Some(Rc::new(listener));
        self
    }

    /// Call `listener` when the pointer comes onto an inline token or leaves it.
    #[must_use]
    pub fn on_token_hover(
        mut self,
        listener: impl Fn(&InlineTokenHoverEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_token_hover = Some(Rc::new(listener));
        self
    }
}

impl gpui::Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Selectable for Input {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl gpui_base::FocusableExt for Input {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_bordered = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_bordered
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
        let secret = matches!(
            self.content_type,
            Some(InputContentType::Password | InputContentType::NewPassword)
        );
        let token = self
            .token
            .unwrap_or_else(|| Rc::new(|token, _, _| InputToken::new(token).into_any_element()));
        let (on_token_click, on_token_hover) = (self.on_token_click, self.on_token_hover);
        state.update(cx, |state, cx| {
            state.set_disabled(self.disabled, cx);
            state.set_readonly(self.readonly, cx);
            state.install_token_presentation(Some(token), on_token_click, secret);
            state.install_token_hover_presentation(on_token_hover);
        });
        saseon_kit::any_input::sync(state.clone(), window, cx);
        open_context_menu(&state, self.context_menu, cx);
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
        // A masked input with no content type is a password to assistive technology.
        let content_type = self
            .content_type
            .or(masked.then_some(InputContentType::Password));
        let role = accessibility_role(false, content_type, self.role);
        let accessibility_id = self.accessibility_id;
        state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                foreground: theme.ink(),
                muted_foreground: theme.muted(),
                background: theme.panel(),
                border: theme.hair(),
                selection: theme.selection(),
                caret: theme.ink(),
                ..InputEditorStyle::default()
            });
            state.set_accessibility(
                InputAccessibility::new(role)
                    .with_label(label)
                    .with_placeholder(
                        Some(placeholder).filter(|placeholder| !placeholder.is_empty()),
                    )
                    .with_accessibility_id(accessibility_id)
                    .with_value_exposed(exposes_accessibility_value(content_type)),
            );
        });
        let height = height(self.size);
        let small = height < 36.;
        let focused = focus.is_focused(window);
        if focused && !disabled {
            sync_native_content_type(window, self.content_type, editable);
        }
        let keyboard = focus_visible(&focus, window);
        let id = self
            .id
            .unwrap_or_else(|| ("input", state.entity_id()).into());
        let selector = id.clone();
        let touched = touch::chosen(&id, &state, &theme, cx);
        let button_size = if small { Size::XSmall } else { Size::Small };
        // Cleaning writes over a read-only state too, so an input that can't be edited shows no clear button.
        let clear = (self.cleanable && editable && !empty).then(|| {
            let clear_id = ElementId::Name(format!("{id}-clear").into());
            let state = state.clone();
            Button::icon_only(clear_id, IconName::Close, self.clear_label)
                .ghost()
                .tab_stop(false)
                .with_size(button_size)
                // The press on it has put the focus in the input already, as a press on the frame does.
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.clean(window, cx));
                })
        });
        // Its name stays as the text shows and hides: whether it is pressed says which, as its eye does.
        let reveal = self.mask_toggle.then(|| {
            let reveal_id = ElementId::Name(format!("{id}-reveal").into());
            let state = state.clone();
            let icon = if masked {
                IconName::Eye
            } else {
                IconName::EyeOff
            };
            Button::icon_only(reveal_id, icon, self.mask_toggle_label)
                .ghost()
                .toggled(!masked)
                .with_size(button_size)
                .disabled(disabled)
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.toggle_masked(window, cx));
                })
        });
        let ends_in_button = clear.is_some() || reveal.is_some();
        let paste = self.on_paste.filter(|_| editable);
        let ring = self.appearance && self.bordered && self.focus_bordered;
        let padding = |wide: f32, narrow: f32| unit(if small { narrow } else { wide });
        let popup = self.list.and_then(|list| {
            list_popup::ListPopup::new(&state, list, editable && !disabled, window, cx)
        });
        let frame = InputBase::new(id)
            // The state's own element is the text input assistive technology reads; the frame round it is only drawn.
            .semantic_owner(state.entity_id())
            .debug_selector(move || selector.to_string())
            .relative()
            .flex()
            .items_center()
            .gap(unit(8.))
            .w_full()
            .h(self
                .height
                .unwrap_or_else(|| sized(self.size, height).into()))
            .pl(padding(12., 8.))
            .pr(if ends_in_button {
                unit(3.)
            } else {
                padding(12., 8.)
            })
            .when(self.appearance, |input| {
                input
                    .bg(theme.panel())
                    .rounded(draw::field_radius(cx))
                    .when(self.bordered, |input| {
                        input
                            .border_1()
                            .border_color(theme.field_edge(focused && ring))
                    })
            })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(padding(14., 12.))
            .line_height(padding(20., 16.))
            .text_color(theme.ink())
            .cursor_text()
            .refine_style(&self.style)
            .when(keyboard && ring && !theme.is_quiet(), |input| {
                input.child(focus_ring(draw::Cut::default(), theme.ring()))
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
            .when_some(self.prefix, |input, prefix| {
                input.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .text_color(theme.muted())
                        .child(prefix),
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
            .when_some(self.suffix, |input, suffix| {
                input.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .text_color(theme.muted())
                        .child(suffix),
                )
            })
            .children(reveal)
            .children(clear)
            .children(touched)
            .when_some(paste, |input, handler| {
                input.capture_action(move |_: &Paste, window, cx| {
                    if let Some(clipboard) = cx.read_from_clipboard()
                        && handler(&clipboard, window, cx)
                    {
                        cx.stop_propagation();
                    }
                })
            });
        match popup {
            Some(popup) => popup.attach(frame, cx).into_any_element(),
            None => frame.into_any_element(),
        }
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

/// The colours a field's text is drawn in: the ink on the panel, chosen text on the selection, the caret in the ink.
pub(crate) fn editor_style(theme: &crate::theme::Theme) -> InputEditorStyle {
    InputEditorStyle {
        foreground: theme.ink(),
        muted_foreground: theme.muted(),
        background: theme.panel(),
        border: theme.hair(),
        selection: theme.selection(),
        caret: theme.ink(),
        ..InputEditorStyle::default()
    }
}

/// Give `state` saseon's colours and its name for assistive technology, as `role`: its label, or its placeholder. The
/// handle that takes its focus.
pub(crate) fn dress<M: gpui_base::input::InputModeKind>(
    state: &Entity<gpui_base::input::InputBaseState<M>>,
    role: Role,
    label: Option<SharedString>,
    theme: &crate::theme::Theme,
    cx: &mut App,
) -> gpui::FocusHandle {
    let (focus, placeholder) = {
        let presentation = state.read(cx).presentation();
        (
            presentation.focus_handle().clone(),
            presentation.placeholder().clone(),
        )
    };
    let label = label.or_else(|| Some(placeholder.clone()).filter(|text| !text.is_empty()));
    let theme = *theme;
    state.update(cx, |state, _| {
        state.set_editor_style(editor_style(&theme));
        state.set_accessibility(
            InputAccessibility::new(Some(role))
                .with_label(label)
                .with_placeholder(Some(placeholder).filter(|text| !text.is_empty())),
        );
    });
    focus
}

/// The behaviour layer's own, at the names GPUI Kit's `input` gives them.
pub use gpui_base::input::{
    ActivateToken, AutoClosingPair, Backspace, BracketPair, BufferPoint, CodeActionItem,
    CodeActionProvider, CompletionHighlighter, CompletionMenuOptions, CompletionProvider,
    CopyLineDown, CopyLineUp, CorrectSpelling, CursorBlink, DefinitionProvider, Delete, DeleteLine,
    DeleteToBeginningOfLine, DeleteToEndOfLine, DeleteToNextWordEnd, DeleteToPreviousWordStart,
    DisplayMap, DisplayPoint, DocumentColorProvider, DocumentHighlightProvider,
    DocumentRangeSemanticTokensProvider, EditorMode, Enter, Escape, FoldRange, GoToDefinition,
    GutterColumn, GutterDecoration, GutterDecorationCollection, HighlightStyleResolver,
    HoverPopoverState, HoverProvider, Indent, IndentInline, IndentationRules, InlayHintProvider,
    InlineToken, InlineTokenClickEvent, InlineTokenContext, InlineTokenError,
    InlineTokenHoverEvent, InlineTokenSpan, InputContent, InputEdit, InputEditsEvent,
    InputHighlighter, InputHighlighterFactory, InputHit, InputHitArea, InputMode, InputModeKind,
    LanguageProvider, LearnSpelling, LineDecoration, LineDecorationCollection,
    LineDecorationProvider, Lsp, Misspelling, MoveDown, MoveEnd, MoveHome, MoveLeft, MoveLineDown,
    MoveLineUp, MovePageDown, MovePageUp, MoveRight, MoveToEnd, MoveToEndOfLine, MoveToNextWord,
    MoveToPreviousWord, MoveToStart, MoveToStartOfLine, MoveUp, Outdent, OutdentInline,
    OverviewRulerDecoration, OverviewRulerDecorationCollection, OverviewRulerLane, Point,
    PrepaintCaretGeometry, RangeDecoration, RangeDecorationCollection, RangeDecorationStyle,
    Rename, RenameProvider, Replace, Rope, RopeExt, RopeLines, Search, SelectAllOccurrences,
    SelectNextOccurrence, SelectToEnd, SelectToEndOfLine, SelectToNextWordEnd,
    SelectToPreviousWordStart, SelectToStart, SelectToStartOfLine, Selection, ShowCharacterPalette,
    ShowCompletions, ShowDocumentHandler, ShowHover, ShowSignatureHelp, SignatureHelpNext,
    SignatureHelpPrevious, SignatureHelpProvider, Spacer, SpacerProvider, SpellChecker,
    SyntaxContext, SyntaxContextProvider, TabSize, TextDecoration, TextDecorationCollection,
    TextareaMode, ToggleCodeActions, ToggleComments, WrappingIndent, highlight_characters,
    highlight_contains, highlight_prefix, set_language_config, set_language_provider,
};

/// Opens a [`NativeMenu`] at a right press on the input: `custom`'s, or the input's own, as GPUI Kit's input does.
pub(crate) fn open_context_menu<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    custom: Option<MenuBuilder>,
    cx: &mut App,
) {
    let input = state.downgrade();
    state.update(cx, |state, _| {
        state.on_context_menu(Rc::new(move |_, capabilities, position, window, cx| {
            let menu = if let Some(custom) = custom.as_ref() {
                custom(NativeMenu::new(), window, cx)
            } else {
                let misspelling = input
                    .upgrade()
                    .and_then(|input| input.read(cx).context_menu_misspelling(cx));
                context_menu_in(
                    &crate::app::edit_words(cx),
                    spelling_context_menu(NativeMenu::new(), misspelling.as_ref()),
                    capabilities,
                )
            };
            menu.show(position, window, cx);
        }));
    });
}
#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, ClipboardItem, Context, EntityInputHandler as _, KeyDownEvent, KeyUpEvent,
        Keystroke, Modifiers, OperatingSystem, PlatformInfo, PlatformTarget, Render,
        TestAppContext, TextInputAction, VisualTestContext, size,
    };

    use super::*;
    use crate::assets::Assets;
    use crate::keys;
    use crate::test::{self, SceneTest, TestWindowExt as _};
    use crate::theme::{Scheme, Theme, ThemeMode};
    use gpui::px;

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
        /// Whether the search and the port are read-only.
        locked: bool,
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
                locked: false,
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
                        .disabled(self.off)
                        .readonly(self.locked),
                )
                .child(Input::new(&self.token).id("token").small())
                .child(
                    Input::new(&self.port)
                        .id("port")
                        .accessibility_label("Port")
                        .readonly(self.locked),
                )
        }
    }

    /// Makes the search and the port read-only, or editable again, through their inputs.
    fn lock(probe: &Entity<Probe>, window: &mut VisualTestContext, locked: bool) {
        probe.update(window, |probe, cx| {
            probe.locked = locked;
            cx.notify();
        });
        window.run_until_parked();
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
        // GPUI Kit 1.2 suspends both history stacks while the text is read-only.
        lock(&probe, &mut window, true);
        assert_eq!(offers(&mut window), ["copy", "select all"]);
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &port), "one two three");
        lock(&probe, &mut window, false);
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &port), "");
        lock(&probe, &mut window, true);
        window.simulate_keystrokes("cmd-shift-z");
        assert_eq!(value(&mut window, &port), "");
        lock(&probe, &mut window, false);
        window.simulate_keystrokes("cmd-shift-z");
        assert_eq!(value(&mut window, &port), "one two three");

        // A programmatic replacement while locked invalidates the suspended history.
        lock(&probe, &mut window, true);
        port.update_in(&mut window, |state, window, cx| {
            state.set_value("new value", window, cx);
        });
        lock(&probe, &mut window, false);
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &port), "new value");
        window.simulate_keystrokes("cmd-shift-z");
        assert_eq!(value(&mut window, &port), "new value");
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
        // Read-only by the input, as GPUI Kit's is.
        lock(&probe, &mut window, true);
        assert_eq!(clear(&mut window), None);
        lock(&probe, &mut window, false);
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

    #[gpui::test]
    fn disabling_then_enabling_an_input_keeps_its_history(cx: &mut TestAppContext) {
        let (probe, mut window) = opened(cx);
        let search = probe.read_with(&window, |probe, _| probe.search.clone());
        window.simulate_keystrokes("tab");
        window.simulate_input("first edit");
        for off in [true, false] {
            probe.update(&mut window, |probe, cx| {
                probe.off = off;
                cx.notify();
            });
            window.run_until_parked();
            assert_eq!(value(&mut window, &search), "first edit");
        }
        window.update(|window, cx| focus_of(&search, cx).focus(window, cx));
        window.simulate_keystrokes("cmd-z");
        assert_eq!(value(&mut window, &search), "");
        window.simulate_keystrokes("cmd-shift-z");
        assert_eq!(value(&mut window, &search), "first edit");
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

    /// Inputs with the key that shows what they mask, the text hidden and shown.
    struct Secret {
        hidden: Entity<InputState>,
        shown: Entity<InputState>,
        /// Whether the hidden one is drawn disabled.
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
                        .mask_toggle_label("Show the token")
                        .cleanable(true)
                        .clear_label("Clear the token")
                        .disabled(self.off),
                )
                .child(Input::new(&self.shown).id("shown").small().mask_toggle())
        }
    }

    const SECRET_BOXES: [&str; 6] = [
        "hidden",
        "hidden-reveal",
        "hidden-clear",
        "shown",
        "shown-reveal",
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

    fn focused(window: &mut VisualTestContext, id: &'static str) -> bool {
        window.update(|window, _| window.find(id).focused()) == Some(true)
    }

    fn click_on(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect("it is drawn").center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    /// The key is a toggle button in the tab order, after the text: one name whatever its state, pressed while the text
    /// shows, by Space, Return and the pointer. The pointer leaves the focus in the text.
    #[gpui::test]
    fn the_key_shows_and_hides_what_is_masked(cx: &mut TestAppContext) {
        let (secret, mut window) = secret(cx);
        let hidden = secret.read_with(&window, |s, _| s.hidden.clone());
        let press = |window: &mut VisualTestContext, keys: &str| {
            window.simulate_keystrokes(keys);
            window.run_until_parked();
        };
        // Pressed, by its one name, while the text shows.
        let shows = |window: &mut VisualTestContext| {
            let key = window.update(|window, _| window.find("hidden-reveal"));
            assert_eq!(key.role(), Some(Role::Button));
            assert_eq!(key.label(), Some("Show the token"));
            let masked = hidden.read_with(window, |state, _| state.presentation().is_masked());
            assert_eq!(key.checked(), Some(!masked));
            !masked
        };
        insta::assert_snapshot!("structure_secret", secret_structure(&mut window));
        assert!(!shows(&mut window));
        // Tab reaches the text, then the key: the clear button stays out of the way.
        press(&mut window, "tab");
        window.simulate_input("s3cr3t");
        press(&mut window, "tab");
        assert!(focused(&mut window, "hidden-reveal"));
        // Space shows the text, and assistive technology reads it.
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(shows(&mut window));
        assert!(focused(&mut window, "hidden-reveal"));
        let text = window.update(|window, _| window.find("hidden"));
        assert_eq!(text.role(), Some(Role::TextInput));
        assert_eq!(text.value(), Some("s3cr3t"));
        let exposed = secret_structure(&mut window);
        assert!(
            exposed
                .lines()
                .any(|line| line.contains("TextInput \"Token\"")
                    && line.contains("SetTextSelection"))
        );
        insta::assert_snapshot!("structure_secret_shown", exposed);
        // Return hides it again: it is a password again.
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(!shows(&mut window));
        assert_eq!(
            window.update(|window, _| window.find("hidden")).role(),
            Some(Role::PasswordInput)
        );
        let masked = test::a11y_tree(&mut window);
        assert!(!masked.contains("s3cr3t"));
        let password = masked
            .lines()
            .find(|line| line.contains("PasswordInput"))
            .expect("masked field");
        assert!(!password.contains("SetTextSelection"), "{password}");
        press(&mut window, "shift-tab");
        assert!(focused(&mut window, "hidden"));
        press(&mut window, "tab tab");
        assert!(focused(&mut window, "shown"));

        click_on(&mut window, "hidden-reveal");
        assert!(shows(&mut window));
        assert!(focused(&mut window, "hidden"));
        assert_eq!(value(&mut window, &hidden), "s3cr3t");
    }

    #[gpui::test]
    fn a_disabled_input_keeps_what_it_masks_hidden(cx: &mut TestAppContext) {
        let (secret, mut window) = secret(cx);
        let hidden = secret.read_with(&window, |s, _| s.hidden.clone());
        secret.update(&mut window, |secret, cx| {
            secret.off = true;
            cx.notify();
        });
        window.run_until_parked();
        let key = window.update(|window, _| window.find("hidden-reveal"));
        assert_eq!(key.disabled(), Some(true));

        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert!(focused(&mut window, "shown"), "Tab passes both");

        click_on(&mut window, "hidden-reveal");
        assert!(hidden.read_with(&window, |state, _| state.presentation().is_masked()));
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

    /// What is masked as a scene draws it: hidden, with the keyboard's focus on its key, and shown.
    fn drawn_secret(look: ThemeMode) -> String {
        let mut scene = SceneTest::new(Assets);
        scene.app().update(|cx| {
            ready(cx);
            cx.set_global(Theme::new(&Scheme::SASEON, look));
        });
        scene.draw_after(
            size(px(240.), px(100.)),
            |window, cx| {
                window.activate_window();
                cx.new(|cx| {
                    let secret = Secret::new(window, cx);
                    for state in [&secret.hidden, &secret.shown] {
                        state.update(cx, |state, cx| state.set_value("s3cr3t", window, cx));
                    }
                    secret
                })
            },
            |window, cx| {
                // To the token, then to its key.
                for _ in 0..2 {
                    window.dispatch_keystroke(Keystroke::parse("tab").expect("a key"), cx);
                }
            },
        )
    }

    #[test]
    fn what_is_masked_in_both_looks() {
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
