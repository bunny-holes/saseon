//! The fields of a setting: what [`SettingField`] holds and how each kind is drawn.

use std::any::{Any, TypeId};
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Entity, IntoElement, ParentElement as _, SharedString,
    StyleRefinement, Styled, Subscription, Window, div, prelude::FluentBuilder as _, svg,
};
use gpui_base::{AxisExt as _, StyledExt as _};

use super::RenderOptions;
use crate::button::Button;
use crate::checkbox::Checkbox;
use crate::icon::IconName;
use crate::input::{Input, InputEvent, InputState, NumberInput};
use crate::menu::{DropdownMenu as _, PopupMenuItem};
use crate::switch::Switch;
use crate::theme::ActiveTheme as _;
use crate::theme::unit;
use crate::{Disableable as _, Sizable as _, h_flex};

/// What reports that a setting differs from its default, and what puts it back.
/// What writes a value of `T` to the app.
type Setter<T> = Rc<dyn Fn(T, &mut App)>;

/// What draws an element of the app's in a frame.
pub(super) type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub(crate) type ResetHandler = (Rc<dyn Fn(&App) -> bool>, Rc<dyn Fn(&mut Window, &mut App)>);

/// The bounds and the step of a number field, GPUI Kit's `NumberFieldOptions`.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberFieldOptions {
    /// The least number, `f64::MIN` unless set.
    pub min: f64,
    /// The greatest number, `f64::MAX` unless set.
    pub max: f64,
    /// How far a step moves it, `1.0` unless set.
    pub step: f64,
}

impl Default for NumberFieldOptions {
    fn default() -> Self {
        Self {
            min: f64::MIN,
            max: f64::MAX,
            step: 1.0,
        }
    }
}

/// A field an app draws itself, for [`SettingField::element`]: a closure of the [`RenderOptions`] is one.
pub trait SettingFieldElement {
    /// What it draws.
    type Element: IntoElement + 'static;

    /// Draws the field in `options`: its size, its layout and whether it is disabled.
    fn render_field(
        &self,
        options: &RenderOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Element;
}

impl<F, E> SettingFieldElement for F
where
    E: IntoElement + 'static,
    F: Fn(&RenderOptions, &mut Window, &mut App) -> E,
{
    type Element = E;

    fn render_field(
        &self,
        options: &RenderOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Element {
        self(options, window, cx)
    }
}

/// A field of any element, drawn as an `AnyElement`.
struct Erased<T>(T);

impl<T: SettingFieldElement> SettingFieldElement for Erased<T> {
    type Element = AnyElement;

    fn render_field(
        &self,
        options: &RenderOptions,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Element {
        self.0.render_field(options, window, cx).into_any_element()
    }
}

/// The kind of a [`SettingField`]: the control it is drawn as.
#[derive(Clone)]
pub enum SettingFieldType {
    /// A [`Switch`].
    Switch,
    /// A [`Checkbox`].
    Checkbox,
    /// A [`NumberInput`] in its bounds.
    NumberInput {
        /// Its bounds and step.
        options: NumberFieldOptions,
    },
    /// An [`Input`].
    Input,
    /// A button that opens a menu of choices.
    Dropdown {
        /// Each choice's value and label.
        options: Vec<(SharedString, SharedString)>,
        /// Whether the menu scrolls when it is taller than the window.
        scrollable: bool,
    },
    /// An element the app draws.
    Element {
        /// What draws it.
        element: Rc<dyn SettingFieldElement<Element = AnyElement>>,
    },
}

/// A setting's control, GPUI Kit's `SettingField`: how to read its value from the app and write it back, the kind of
/// control it is drawn as, and the value a reset puts back.
pub struct SettingField<T> {
    field_type: SettingFieldType,
    style: StyleRefinement,
    value: Rc<dyn Fn(&App) -> T>,
    set_value: Setter<T>,
    default_value: Option<T>,
    reset_handler: Option<ResetHandler>,
}

impl SettingField<bool> {
    /// A [`Switch`], on while `value` says so; `set_value` hears it turned.
    pub fn switch<V, S>(value: V, set_value: S) -> Self
    where
        V: Fn(&App) -> bool + 'static,
        S: Fn(bool, &mut App) + 'static,
    {
        Self::new(SettingFieldType::Switch, value, set_value)
    }

    /// A [`Checkbox`], ticked while `value` says so; `set_value` hears it ticked.
    pub fn checkbox<V, S>(value: V, set_value: S) -> Self
    where
        V: Fn(&App) -> bool + 'static,
        S: Fn(bool, &mut App) + 'static,
    {
        Self::new(SettingFieldType::Checkbox, value, set_value)
    }
}

impl SettingField<SharedString> {
    /// An [`Input`] of `value`; `set_value` hears each change.
    pub fn input<V, S>(value: V, set_value: S) -> Self
    where
        V: Fn(&App) -> SharedString + 'static,
        S: Fn(SharedString, &mut App) + 'static,
    {
        Self::new(SettingFieldType::Input, value, set_value)
    }

    /// A button that shows the choice `value` names and opens a menu of `options`, each a value and its label. The
    /// menu does not scroll: [`Self::scrollable_dropdown`] is for a long list.
    pub fn dropdown<V, S>(
        options: Vec<(SharedString, SharedString)>,
        value: V,
        set_value: S,
    ) -> Self
    where
        V: Fn(&App) -> SharedString + 'static,
        S: Fn(SharedString, &mut App) + 'static,
    {
        Self::new(
            SettingFieldType::Dropdown {
                options,
                scrollable: false,
            },
            value,
            set_value,
        )
    }

    /// [`Self::dropdown`] with a menu that scrolls when it is taller than the window.
    pub fn scrollable_dropdown<V, S>(
        options: Vec<(SharedString, SharedString)>,
        value: V,
        set_value: S,
    ) -> Self
    where
        V: Fn(&App) -> SharedString + 'static,
        S: Fn(SharedString, &mut App) + 'static,
    {
        Self::new(
            SettingFieldType::Dropdown {
                options,
                scrollable: true,
            },
            value,
            set_value,
        )
    }

    /// A field the app draws with `element`. It holds no value, so a reset needs [`Self::on_reset`].
    pub fn element<E>(element: E) -> Self
    where
        E: SettingFieldElement + 'static,
    {
        Self::new(
            SettingFieldType::Element {
                element: Rc::new(Erased(element)),
            },
            |_| SharedString::default(),
            |_, _| {},
        )
    }

    /// A field the app draws with the closure `element_render`, as [`Self::element`].
    pub fn render<E, R>(element_render: R) -> Self
    where
        E: IntoElement + 'static,
        R: Fn(&RenderOptions, &mut Window, &mut App) -> E + 'static,
    {
        Self::element(
            move |options: &RenderOptions, window: &mut Window, cx: &mut App| {
                element_render(options, window, cx).into_any_element()
            },
        )
    }
}

impl SettingField<f64> {
    /// A [`NumberInput`] of `value`, kept within `options`; `set_value` hears each number typed or stepped to.
    pub fn number_input<V, S>(options: NumberFieldOptions, value: V, set_value: S) -> Self
    where
        V: Fn(&App) -> f64 + 'static,
        S: Fn(f64, &mut App) + 'static,
    {
        Self::new(SettingFieldType::NumberInput { options }, value, set_value)
    }
}

impl<T> SettingField<T> {
    fn new<V, S>(field_type: SettingFieldType, value: V, set_value: S) -> Self
    where
        V: Fn(&App) -> T + 'static,
        S: Fn(T, &mut App) + 'static,
    {
        Self {
            field_type,
            style: StyleRefinement::default(),
            value: Rc::new(value),
            set_value: Rc::new(set_value),
            default_value: None,
            reset_handler: None,
        }
    }

    /// The value a reset puts back. Without one the setting cannot be reset.
    #[must_use]
    pub fn default_value(mut self, default_value: impl Into<T>) -> Self {
        self.default_value = Some(default_value.into());
        self
    }

    /// How to reset a field that keeps its own state, as one from [`SettingField::element`] does: `is_dirty` says
    /// whether it differs from its default, which shows the page's reset button, and `reset` puts it back. It comes
    /// before [`Self::default_value`].
    #[must_use]
    pub fn on_reset<D, R>(mut self, is_dirty: D, reset: R) -> Self
    where
        D: Fn(&App) -> bool + 'static,
        R: Fn(&mut Window, &mut App) + 'static,
    {
        self.reset_handler = Some((Rc::new(is_dirty), Rc::new(reset)));
        self
    }
}

impl<T> Styled for SettingField<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A [`SettingField`] of any value, as a [`super::SettingItem`] holds it.
pub trait AnySettingField {
    /// The field, to be cast back to its type.
    fn as_any(&self) -> &dyn Any;
    /// The name of its value's type.
    fn type_name(&self) -> &'static str;
    /// Its value's type.
    fn type_id(&self) -> TypeId;
    /// The control it is drawn as.
    fn field_type(&self) -> &SettingFieldType;
    /// The style set on it.
    fn style(&self) -> &StyleRefinement;
    /// Whether it differs from its default, so a reset would change it.
    fn is_resettable(&self, cx: &App) -> bool;
    /// Puts its default back.
    fn reset(&self, window: &mut Window, cx: &mut App);
}

impl<T: Clone + PartialEq + 'static> AnySettingField for SettingField<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn type_name(&self) -> &'static str {
        std::any::type_name::<T>()
    }

    fn type_id(&self) -> TypeId {
        TypeId::of::<T>()
    }

    fn field_type(&self) -> &SettingFieldType {
        &self.field_type
    }

    fn style(&self) -> &StyleRefinement {
        &self.style
    }

    fn is_resettable(&self, cx: &App) -> bool {
        if let Some((is_dirty, _)) = &self.reset_handler {
            return is_dirty(cx);
        }
        // A field the app draws holds no value to compare.
        if matches!(self.field_type, SettingFieldType::Element { .. }) {
            return false;
        }
        self.default_value
            .as_ref()
            .is_some_and(|default| (self.value)(cx) != *default)
    }

    fn reset(&self, window: &mut Window, cx: &mut App) {
        if let Some((_, reset)) = &self.reset_handler {
            reset(window, cx);
        } else if let Some(default) = &self.default_value {
            (self.set_value)(default.clone(), cx);
        }
    }
}

/// The field as a `SettingField<T>`, when its value is a `T`.
fn typed<T: 'static>(field: &Rc<dyn AnySettingField>) -> Option<&SettingField<T>> {
    field.as_any().downcast_ref::<SettingField<T>>()
}

/// Draws `field`, named `title` for assistive technology, in `options`.
pub(super) fn render_field(
    title: &SharedString,
    field: &Rc<dyn AnySettingField>,
    options: &RenderOptions,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let style = field.style().clone();
    let control = match field.field_type().clone() {
        SettingFieldType::Element { element } => element.render_field(options, window, cx),
        SettingFieldType::Switch | SettingFieldType::Checkbox => {
            { typed::<bool>(field).map(|field| bool_field(title, field, options, cx)) }
                .unwrap_or_else(|| unsupported(field))
        }
        SettingFieldType::NumberInput { options: bounds } => typed::<f64>(field).map_or_else(
            || unsupported(field),
            |field| number_field(title, field, &bounds, options, window, cx),
        ),
        SettingFieldType::Input => typed::<SharedString>(field)
            .map(|field| text_field(title, field, options, window, cx))
            .or_else(|| {
                typed::<String>(field).map(|field| text_field(title, field, options, window, cx))
            })
            .unwrap_or_else(|| unsupported(field)),
        SettingFieldType::Dropdown {
            options: choices, ..
        } => typed::<SharedString>(field)
            .map(|field| dropdown_field(title, field, &choices, options, cx))
            .or_else(|| {
                typed::<String>(field)
                    .map(|field| dropdown_field(title, field, &choices, options, cx))
            })
            .unwrap_or_else(|| unsupported(field)),
    };
    div().refine_style(&style).child(control).into_any_element()
}

/// Nothing, for a field whose value its kind cannot show: a debug build stops on it.
fn unsupported(field: &Rc<dyn AnySettingField>) -> AnyElement {
    debug_assert!(
        false,
        "a setting field of {} cannot be drawn as its kind",
        field.type_name()
    );
    div().into_any_element()
}

fn bool_field(
    title: &SharedString,
    field: &SettingField<bool>,
    options: &RenderOptions,
    cx: &App,
) -> AnyElement {
    let checked = (field.value)(cx);
    let set_value = field.set_value.clone();
    let on_click = move |checked: &bool, _: &mut Window, cx: &mut App| set_value(*checked, cx);
    if matches!(field.field_type, SettingFieldType::Switch) {
        Switch::new("field")
            .accessibility_label(title.clone())
            .checked(checked)
            .disabled(options.is_disabled())
            .with_size(options.size())
            .on_click(on_click)
            .into_any_element()
    } else {
        Checkbox::new("field")
            .accessibility_label(title.clone())
            .checked(checked)
            .disabled(options.is_disabled())
            .with_size(options.size())
            .on_click(on_click)
            .into_any_element()
    }
}

/// The key of a field's own state: its place in the settings.
fn state_key(kind: &str, options: &RenderOptions) -> SharedString {
    SharedString::from(format!(
        "setting-{kind}-{}-{}-{}",
        options.page_ix(),
        options.group_ix(),
        options.item_ix()
    ))
}

/// A text field's input, and the value it last gave the app.
struct FieldState {
    input: Entity<InputState>,
    value: SharedString,
    _subscription: Subscription,
}

fn number_field(
    title: &SharedString,
    field: &SettingField<f64>,
    bounds: &NumberFieldOptions,
    options: &RenderOptions,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let value = SharedString::from((field.value)(cx).to_string());
    let set_value = field.set_value.clone();
    let (min, max) = (bounds.min, bounds.max);
    let state = window.use_keyed_state(state_key("number", options), cx, {
        let (value, step) = (value.clone(), bounds.step);
        move |window, cx| {
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value.clone())
                    .step(step)
                    .min(min)
                    .max(max)
            });
            let subscription =
                cx.subscribe(&input, move |state: &mut FieldState, input, event, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    let text = input.read(cx).value();
                    // "-" or "1." on the way to a number is left to the next key; a number past the bounds stays as
                    // typed, which the input clamps when it loses the focus, and the app hears it clamped.
                    if text != state.value
                        && let Ok(number) = text.parse::<f64>()
                    {
                        let number = number.clamp(min, max);
                        state.value = SharedString::from(number.to_string());
                        set_value(number, cx);
                    }
                });
            FieldState {
                input,
                value,
                _subscription: subscription,
            }
        }
    });
    let input = sync(&state, value, window, cx);
    div()
        .map(|this| {
            if options.layout().is_horizontal() {
                this.w(unit(128.))
            } else {
                this.w_full()
            }
        })
        .child(
            NumberInput::new(&input)
                .accessibility_label(title.clone())
                .disabled(options.is_disabled())
                .with_size(options.size()),
        )
        .into_any_element()
}

/// Shows `value` in the field when the app changed it, and gives its input.
fn sync(
    state: &Entity<FieldState>,
    value: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    state.update(cx, |state, cx| {
        if state.value != value {
            state.value = value.clone();
            state
                .input
                .update(cx, |input, cx| input.set_value(value, window, cx));
        }
        state.input.clone()
    })
}

fn text_field<T>(
    title: &SharedString,
    field: &SettingField<T>,
    options: &RenderOptions,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement
where
    T: Clone + Into<SharedString> + From<SharedString> + 'static,
{
    let value: SharedString = (field.value)(cx).into();
    let set_value = field.set_value.clone();
    let state = window.use_keyed_state(state_key("text", options), cx, {
        let value = value.clone();
        move |window, cx| {
            let input = cx.new(|cx| InputState::new(window, cx).default_value(value.clone()));
            let subscription =
                cx.subscribe(&input, move |state: &mut FieldState, input, event, cx| {
                    if matches!(event, InputEvent::Change) {
                        let text = input.read(cx).value();
                        if text != state.value {
                            state.value = text.clone();
                            set_value(T::from(text), cx);
                        }
                    }
                });
            FieldState {
                input,
                value,
                _subscription: subscription,
            }
        }
    });
    let input = sync(&state, value, window, cx);
    Input::new(&input)
        .aria_label(title.clone())
        .disabled(options.is_disabled())
        .with_size(options.size())
        .map(|this| {
            if options.layout().is_horizontal() {
                this.w(unit(256.))
            } else {
                this.w_full()
            }
        })
        .into_any_element()
}

fn dropdown_field<T>(
    title: &SharedString,
    field: &SettingField<T>,
    choices: &[(SharedString, SharedString)],
    options: &RenderOptions,
    cx: &App,
) -> AnyElement
where
    T: Clone + Into<SharedString> + From<SharedString> + 'static,
{
    let current: SharedString = (field.value)(cx).into();
    let set_value = field.set_value.clone();
    let label = choices
        .iter()
        .find(|(value, _)| *value == current)
        .map_or_else(|| current.clone(), |(_, label)| label.clone());
    let choices = choices.to_vec();
    let theme = *cx.theme();
    Button::new("field")
        .label(label.clone())
        .outline()
        .accessibility_label(format!("{title}: {label}"))
        .disabled(options.is_disabled())
        .with_size(options.size())
        .child(
            h_flex().gap_2().child(label).child(
                svg()
                    .path(IconName::ChevronDown.path())
                    .size(unit(14.))
                    .text_color(theme.muted()),
            ),
        )
        .dropdown_menu_with_anchor(gpui::Anchor::TopRight, move |menu, _, _| {
            choices.iter().fold(menu, |menu, (value, label)| {
                let set_value = set_value.clone();
                let value = value.clone();
                menu.item(
                    checked(PopupMenuItem::new(label.clone()), value == current)
                        .on_click(move |_, _, cx| set_value(T::from(value.clone()), cx)),
                )
            })
        })
        .into_any_element()
}

/// `item`, checked if `checked`: one told `checked(false)` is still drawn as one that can be checked.
fn checked(item: PopupMenuItem, checked: bool) -> PopupMenuItem {
    if checked { item.checked(true) } else { item }
}
