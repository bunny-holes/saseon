//! GPUI Kit's questionnaire: questions one at a time, each answered by choosing among cards, by writing, or both, with
//! the way back, on and out below them.
//!
//! The behaviour layer keeps the answers, checks them, moves from question to question and gives each choice its key;
//! this module draws it in saseon's way. An app builds the questions as a [`QuestionnaireState`] and lays the parts out
//! as it likes: [`Questionnaire`] round them all, then for each question a [`QuestionnaireItem`] holding its
//! [`QuestionnaireTitle`], [`QuestionnaireDescription`], [`QuestionnaireChoices`] of [`QuestionnaireChoice`],
//! [`QuestionnaireInput`] and [`QuestionnaireError`] (a choice the app composes says its second line with
//! [`QuestionnaireChoiceDescription`]); [`QuestionnaireProgress`] and [`QuestionnaireActions`] with
//! [`QuestionnairePrevious`], [`QuestionnaireSkip`], [`QuestionnaireNext`] and [`QuestionnaireSubmit`] go where the
//! app wants them. A part of a question that is not the current one draws nothing.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::questionnaire::QuestionnaireChoiceControl;
pub use gpui_base::questionnaire::{
    QuestionnaireAnswer, QuestionnaireAnswerChange, QuestionnaireAnswers,
    QuestionnaireChoiceDefinition, QuestionnaireChoiceState, QuestionnaireEvent,
    QuestionnaireInputDefinition, QuestionnaireItemDefinition, QuestionnaireItemState,
    QuestionnaireItemStatus, QuestionnaireNavigationState, QuestionnaireProgressState,
    QuestionnaireSchemaError, QuestionnaireShortcutMode, QuestionnaireState,
    QuestionnaireSubmission, QuestionnaireSubmissionItem, QuestionnaireValidationContext,
    QuestionnaireValidationError, QuestionnaireValidator,
};

use crate::button::{Button, ButtonVariants};
use crate::checkbox::{Mark, Measures, indicator};
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::input::Input;
use crate::space::Space;
use crate::styled::{StyledExt as _, ThemeStyled as _};
use crate::text::Step;
use crate::theme::{ActiveTheme as _, Danger, Tone};
use crate::{Disableable as _, component::Size};

/// How faint a choice that cannot be chosen is.
const DISABLED_OPACITY: f32 = 0.45;
/// The side of a choice's key.
const KEY: f32 = 20.;

/// An element id of `state`'s, so two questionnaires in a window keep apart.
fn id(state: &Entity<QuestionnaireState>, part: impl std::fmt::Display) -> ElementId {
    ElementId::Name(format!("questionnaire-{}-{part}", state.entity_id()).into())
}

/// Whether `item` is the question on show.
fn current(state: &QuestionnaireState, item: &str) -> bool {
    state.current_item().is_some_and(|name| name == item)
}

/// The fields every part holds: the state, the style the app adds, and the children it puts in place of what is drawn
/// by default.
macro_rules! part {
    ($(#[$doc:meta])* $name:ident { $($field:ident: $ty:ty),* } new($($arg:ident: $arg_ty:ty => $init:expr),*) $(; $($own:ident: $own_ty:ty = $own_init:expr),*)?) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            state: Entity<QuestionnaireState>,
            $($field: $ty,)*
            $($($own: $own_ty,)*)?
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl $name {
            /// The part of `state`'s.
            pub fn new(state: &Entity<QuestionnaireState>, $($arg: $arg_ty),*) -> Self {
                Self {
                    state: state.clone(),
                    $($field: $init,)*
                    $($($own: $own_init,)*)?
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        /// GPUI Kit's size: saseon draws a questionnaire at one size, so it is taken and not used.
        impl crate::Sizable for $name {
            fn with_size(self, _size: impl Into<Size>) -> Self {
                self
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}

part!(
    /// GPUI Kit's `Questionnaire`: the form round the questions, which takes the keys (a choice's own key, the arrows
    /// along the choices, Return to go on) and lays its children one under another.
    Questionnaire {} new()
);

impl RenderOnce for Questionnaire {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.state.read(cx).focus_handle().clone();
        let state = self.state.clone();
        let selector = format!("questionnaire-{}", self.state.entity_id());
        div()
            .id(id(&self.state, "root"))
            .debug_selector(move || selector)
            .role(Role::Form)
            .key_context("Questionnaire")
            .track_focus(&focus)
            .capture_key_down(move |event, window, cx| {
                gpui_base::questionnaire::handle_key_down(&state, event, window, cx);
            })
            .flex()
            .flex_col()
            .min_w_0()
            .w_full()
            .gap(px(Space::Inset.px()))
            .refine_style(&self.style)
            .children(self.children)
    }
}

part!(
    /// GPUI Kit's `QuestionnaireProgress`: which question this is of how many, "2 of 5", or what the app puts in.
    QuestionnaireProgress {} new()
);

impl RenderOnce for QuestionnaireProgress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = self.state.read(cx).progress();
        let (current, total) = (progress.current(), progress.total());
        let label: SharedString = format!("{current} of {total}").into();
        let empty = self.children.is_empty();
        div()
            .id(id(&self.state, "progress"))
            .role(Role::ProgressIndicator)
            .aria_label(label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(total as f64)
            .aria_numeric_value(current as f64)
            .step(Step::Small)
            .tone(Tone::Muted, cx.theme())
            .refine_style(&self.style)
            .when(empty, |progress| progress.child(label))
            .children(self.children)
    }
}

part!(
    /// GPUI Kit's `QuestionnaireTitle`: the question, as its definition words it, or what the app puts in.
    QuestionnaireTitle { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

impl RenderOnce for QuestionnaireTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let Some(definition) = state.item_definition(&self.item) else {
            return gpui::Empty.into_any_element();
        };
        let label = definition.accessibility_label().clone();
        let empty = self.children.is_empty();
        div()
            .w_full()
            .step(Step::Title)
            .tone(Tone::Ink, cx.theme())
            .refine_style(&self.style)
            .when(empty, |title| title.child(label))
            .children(self.children)
            .into_any_element()
    }
}

part!(
    /// GPUI Kit's `QuestionnaireDescription`: what the question says besides, if its definition says anything.
    QuestionnaireDescription { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

impl RenderOnce for QuestionnaireDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let description = state
            .item_definition(&self.item)
            .and_then(|definition| definition.description().cloned());
        let empty = self.children.is_empty();
        if empty && description.is_none() {
            return gpui::Empty.into_any_element();
        }
        div()
            .w_full()
            .step(Step::Body)
            .tone(Tone::Muted, cx.theme())
            .refine_style(&self.style)
            .when(empty, |text| text.children(description))
            .children(self.children)
            .into_any_element()
    }
}

/// GPUI Kit's `QuestionnaireChoiceDescription`: the second line of a choice the app composes itself, small and in the
/// muted ink as a choice's own description is drawn; a large one is body text.
#[derive(IntoElement, Default)]
pub struct QuestionnaireChoiceDescription {
    style: StyleRefinement,
    size: Option<Size>,
    children: Vec<AnyElement>,
}

impl QuestionnaireChoiceDescription {
    /// An empty description; its words are its children.
    pub fn new() -> Self {
        Self::default()
    }
}

impl crate::Sizable for QuestionnaireChoiceDescription {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = Some(size.into());
        self
    }
}

impl Styled for QuestionnaireChoiceDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for QuestionnaireChoiceDescription {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for QuestionnaireChoiceDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = if self.size == Some(Size::Large) {
            Step::Body
        } else {
            Step::Small
        };
        div()
            .step(step)
            .tone(Tone::Muted, cx.theme())
            .refine_style(&self.style)
            .children(self.children)
    }
}

part!(
    /// GPUI Kit's `QuestionnaireItem`: one question, a group drawn only while it is the current one.
    QuestionnaireItem { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

impl RenderOnce for QuestionnaireItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let Some(item) = state.item_state(&self.item) else {
            return gpui::Empty.into_any_element();
        };
        if !current(state, &self.item) || item.is_disabled() {
            return gpui::Empty.into_any_element();
        }
        let Some(definition) = state.item_definition(&self.item) else {
            return gpui::Empty.into_any_element();
        };
        let label = definition.accessibility_label().clone();
        let description = definition.description().cloned();
        let focus = state.item_focus_handle(&self.item).cloned();
        let selector = format!("questionnaire-item-{}", self.item);
        div()
            .id(id(&self.state, format_args!("item-{}", self.item)))
            .debug_selector(move || selector)
            .role(Role::Group)
            .aria_label(label)
            .when_some(description, |group, description| {
                group.aria_description(description)
            })
            .when_some(focus, |group, focus| {
                group.track_focus(&focus.tab_index(-1).tab_stop(false))
            })
            .flex()
            .flex_col()
            .w_full()
            .gap(px(Space::Gap.px()))
            .refine_style(&self.style)
            .children(self.children)
            .into_any_element()
    }
}

part!(
    /// GPUI Kit's `QuestionnaireChoices`: the question's choices, one under another; a radio group when one answer is
    /// taken, a group of checkboxes when several are.
    QuestionnaireChoices { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

impl RenderOnce for QuestionnaireChoices {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let Some(item) = state.item_state(&self.item) else {
            return gpui::Empty.into_any_element();
        };
        if !current(state, &self.item) || item.is_disabled() {
            return gpui::Empty.into_any_element();
        }
        let id = id(&self.state, format_args!("choices-{}", self.item));
        let gap = px(Space::Near.px());
        if item.is_multiple() {
            div()
                .id(id)
                .role(Role::Group)
                .flex()
                .flex_col()
                .w_full()
                .gap(gap)
                .refine_style(&self.style)
                .children(self.children)
                .into_any_element()
        } else {
            gpui_base::RadioGroup::new(id)
                .flex()
                .flex_col()
                .w_full()
                .gap(gap)
                .refine_style(&self.style)
                .children(self.children)
                .into_any_element()
        }
    }
}

part!(
    /// GPUI Kit's `QuestionnaireChoice`: one answer as a card, its check box or radio ring first, then its words and
    /// description, or what the app puts in, then its key. A chosen card is drawn in the ink, one under an error in the
    /// danger colour.
    QuestionnaireChoice { item: SharedString, value: SharedString }
    new(item: impl Into<SharedString> => item.into(), value: impl Into<SharedString> => value.into());
    looks: ChoiceLooks = ChoiceLooks::default()
);

type ChoiceRenderer = Rc<dyn Fn(&QuestionnaireChoiceState, &mut Window, &mut App) -> AnyElement>;

/// What GPUI Kit's builders lay on a choice's parts.
#[derive(Default)]
struct ChoiceLooks {
    indicator: StyleRefinement,
    content: StyleRefinement,
    shortcut: StyleRefinement,
    render_indicator: Option<ChoiceRenderer>,
    render_shortcut: Option<ChoiceRenderer>,
}

impl QuestionnaireChoice {
    /// Refines the check box or radio ring, after its own look, as GPUI Kit's.
    #[must_use]
    pub fn indicator_style(mut self, style: StyleRefinement) -> Self {
        self.looks.indicator = style;
        self
    }

    /// Refines the words and description, or what the app put in, after their own look, as GPUI Kit's.
    #[must_use]
    pub fn content_style(mut self, style: StyleRefinement) -> Self {
        self.looks.content = style;
        self
    }

    /// Refines the key, after its own look, as GPUI Kit's.
    #[must_use]
    pub fn shortcut_style(mut self, style: StyleRefinement) -> Self {
        self.looks.shortcut = style;
        self
    }

    /// Draws the check box or radio ring with `renderer`, from the choice's state, as GPUI Kit's.
    #[must_use]
    pub fn render_indicator(
        mut self,
        renderer: impl Fn(&QuestionnaireChoiceState, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.looks.render_indicator = Some(Rc::new(renderer));
        self
    }

    /// Draws the key with `renderer`, from the choice's state, as GPUI Kit's.
    #[must_use]
    pub fn render_shortcut(
        mut self,
        renderer: impl Fn(&QuestionnaireChoiceState, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.looks.render_shortcut = Some(Rc::new(renderer));
        self
    }
}

impl RenderOnce for QuestionnaireChoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let state = self.state.read(cx);
        if !current(state, &self.item) {
            return gpui::Empty.into_any_element();
        }
        let (Some(choice), Some(item), Some(definition)) = (
            state.choice_state(&self.item, &self.value),
            state.item_state(&self.item),
            state.choice_definition(&self.item, &self.value),
        ) else {
            return gpui::Empty.into_any_element();
        };
        let label = definition.accessibility_label().clone();
        let description = definition.description().cloned();
        let (selected, disabled, invalid) = (
            choice.is_selected(),
            choice.is_disabled(),
            choice.is_invalid(),
        );
        let key = choice.shortcut().cloned();
        let multiple = item.is_multiple();
        let keyboard = state
            .choice_focus_handle(&self.item, &self.value)
            .is_some_and(|focus| focus_visible(focus, window));
        let selector = format!("questionnaire-choice-{}-{}", self.item, self.value);
        let group: SharedString = selector.clone().into();
        let looks = self.looks;
        let mark = match &looks.render_indicator {
            Some(render) => render(&choice, window, cx),
            None => indicator(
                &selector,
                group.clone(),
                Measures::of(Size::Medium),
                if multiple { Mark::Check } else { Mark::Dot },
                selected,
                !disabled,
                false,
                &theme,
            )
            .into_any_element(),
        };
        let mark = div().flex_none().child(mark).refine_style(&looks.indicator);
        let empty = self.children.is_empty();
        let content = div()
            .flex()
            .flex_1()
            .min_w_0()
            .flex_col()
            .gap(px(Space::Hair.px()))
            .when(empty, |content| {
                content
                    .child(div().step(Step::Body).tone(Tone::Ink, &theme).child(label))
                    .children(description.map(|description| {
                        div()
                            .step(Step::Small)
                            .tone(Tone::Muted, &theme)
                            .child(description)
                    }))
            })
            .children(self.children)
            .refine_style(&looks.content);
        let key = key.map(|key| {
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(px(KEY))
                .border_1()
                .border_color(theme.hair())
                .step(Step::Small)
                .tone(Tone::Muted, &theme)
                .child(key.to_uppercase())
                .into_any_element()
        });
        let key = match &looks.render_shortcut {
            Some(render) => Some(render(&choice, window, cx)),
            None => key,
        }
        .map(|key| div().flex_none().child(key).refine_style(&looks.shortcut));
        let line = if invalid {
            theme.danger(Danger::Tone)
        } else if selected {
            theme.ink()
        } else {
            theme.hair()
        };
        let Some(control) = QuestionnaireChoiceControl::new(
            &self.state,
            self.item.clone(),
            self.value.clone(),
            id(
                &self.state,
                format_args!("choice-{}-{}", self.item, self.value),
            ),
            cx,
        ) else {
            return gpui::Empty.into_any_element();
        };
        macro_rules! draw {
            ($control:expr) => {
                ($control
                    .debug_selector(move || selector)
                    .group(group)
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(Space::Near.px()))
                    .w_full()
                    .min_h(px(44.))
                    .px(px(Space::Gap.px()))
                    .py(px(Space::Near.px()))
                    .border_1()
                    .border_color(line)
                    .bg(if selected {
                        theme.panel2()
                    } else {
                        theme.panel()
                    })
                    .when(!disabled, |card| {
                        card.cursor_pointer()
                            .hover(move |style| style.bg(theme.panel2()))
                    })
                    .when(disabled, |card| card.opacity(DISABLED_OPACITY))
                    .when(keyboard, |card| {
                        card.child(focus_ring(Cut::default(), theme.ring()))
                    })
                    .refine_style(&self.style)
                    .child(mark)
                    .child(content)
                    .children(key)
                    .into_any_element())
            };
        }
        match control {
            QuestionnaireChoiceControl::Checkbox(control) => draw!(control),
            QuestionnaireChoiceControl::Radio(control) => draw!(control),
        }
    }
}

part!(
    /// GPUI Kit's `QuestionnaireInput`: the field of a question that takes words of its own, as an answer or beside
    /// the choices.
    QuestionnaireInput { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

impl RenderOnce for QuestionnaireInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        if !current(state, &self.item) {
            return gpui::Empty.into_any_element();
        }
        let (Some(item), Some(definition)) = (
            state.item_state(&self.item),
            state.item_definition(&self.item),
        ) else {
            return gpui::Empty.into_any_element();
        };
        let Some(input) = definition.input() else {
            return gpui::Empty.into_any_element();
        };
        div()
            .w_full()
            .refine_style(&self.style)
            .child(
                Input::new(input.state())
                    .accessibility_label(input.accessibility_label().clone())
                    .disabled(item.is_disabled() || input.is_disabled()),
            )
            .into_any_element()
    }
}

part!(
    /// GPUI Kit's `QuestionnaireError`: why the question cannot be left yet, in the danger colour, drawn only while it
    /// cannot.
    QuestionnaireError { item: SharedString } new(item: impl Into<SharedString> => item.into())
);

/// The sentence for what the behaviour layer found wrong.
fn error_text(error: &QuestionnaireValidationError) -> SharedString {
    match error {
        QuestionnaireValidationError::Required => "This question needs an answer.".into(),
        QuestionnaireValidationError::Unanswered => "Answer this question, or skip it.".into(),
        QuestionnaireValidationError::Message(message) => message.clone(),
        _ => SharedString::default(),
    }
}

impl RenderOnce for QuestionnaireError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let Some(item) = state.item_state(&self.item) else {
            return gpui::Empty.into_any_element();
        };
        let Some(error) = state.error(&self.item).filter(|_| item.is_invalid()) else {
            return gpui::Empty.into_any_element();
        };
        let text = error_text(error);
        let empty = self.children.is_empty();
        let selector = format!("questionnaire-error-{}", self.item);
        div()
            .id(id(&self.state, format_args!("error-{}", self.item)))
            .debug_selector(move || selector)
            .role(Role::Alert)
            .step(Step::Small)
            .text_color(cx.theme().danger(Danger::Tone))
            .refine_style(&self.style)
            .when(empty, |error| error.child(text))
            .children(self.children)
            .into_any_element()
    }
}

part!(
    /// GPUI Kit's `QuestionnaireActions`: the line of the way back, on and out.
    QuestionnaireActions {} new()
);

impl RenderOnce for QuestionnaireActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let selector = format!("questionnaire-{}-actions", self.state.entity_id());
        div()
            .id(id(&self.state, "actions"))
            .debug_selector(move || selector)
            .h_flex()
            .min_w_0()
            .w_full()
            .gap(px(Space::Near.px()))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Where a button of the actions goes.
#[derive(Clone, Copy)]
enum Way {
    Previous,
    Skip,
    Next,
    Submit,
}

/// A button of the actions, drawn only while the behaviour layer says its way is open.
macro_rules! action {
    ($(#[$doc:meta])* $name:ident, $way:ident, $label:literal, $primary:expr) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            state: Entity<QuestionnaireState>,
            label: SharedString,
            style: StyleRefinement,
        }

        impl $name {
            /// The button of `state`'s.
            pub fn new(state: &Entity<QuestionnaireState>) -> Self {
                Self {
                    state: state.clone(),
                    label: $label.into(),
                    style: StyleRefinement::default(),
                }
            }

            /// Its words, in place of the English ones.
            #[must_use]
            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                self.label = label.into();
                self
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        /// GPUI Kit's size: saseon draws a questionnaire at one size, so it is taken and not used.
        impl crate::Sizable for $name {
            fn with_size(self, _size: impl Into<Size>) -> Self {
                self
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let navigation = self.state.read(cx).navigation_state();
                let way = Way::$way;
                let open = match way {
                    Way::Previous => navigation.is_previous_visible(),
                    Way::Skip => navigation.is_skip_visible(),
                    Way::Next => navigation.is_next_visible(),
                    Way::Submit => navigation.is_submit_visible(),
                };
                if !open {
                    return gpui::Empty.into_any_element();
                }
                // The first button after the way back goes to the end of the line.
                let trailing = match way {
                    Way::Skip => true,
                    Way::Next | Way::Submit => !navigation.is_skip_visible(),
                    Way::Previous => false,
                };
                let state = self.state.clone();
                let selector = format!(
                    "questionnaire-{}-{}",
                    self.state.entity_id(),
                    stringify!($way)
                );
                div()
                    .debug_selector(move || selector)
                    .flex_none()
                    .when(trailing, |button| button.ml_auto())
                    .refine_style(&self.style)
                    .child(
                        Button::new(id(&self.state, stringify!($way))).label(self.label)
                            .when($primary, ButtonVariants::primary)
                            .on_click(move |_, window, cx| {
                                state.update(cx, |state, cx| match way {
                                    Way::Previous => state.go_previous(window, cx),
                                    Way::Skip => state.skip_current(window, cx),
                                    Way::Next => state.go_next(window, cx),
                                    Way::Submit => state.submit(window, cx),
                                });
                            }),
                    )
                    .into_any_element()
            }
        }
    };
}

action!(
    /// GPUI Kit's `QuestionnairePrevious`: back to the question before.
    QuestionnairePrevious,
    Previous,
    "Back",
    false
);
action!(
    /// GPUI Kit's `QuestionnaireSkip`: on past a question that need not be answered.
    QuestionnaireSkip,
    Skip,
    "Skip",
    false
);
action!(
    /// GPUI Kit's `QuestionnaireNext`: on to the next question, once this one is answered.
    QuestionnaireNext,
    Next,
    "Next",
    true
);
action!(
    /// GPUI Kit's `QuestionnaireSubmit`: send the answers, at the last question.
    QuestionnaireSubmit,
    Submit,
    "Submit",
    true
);

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext};

    use super::*;

    struct Probe {
        state: Entity<QuestionnaireState>,
    }

    impl Probe {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let other = cx.new(|cx| crate::input::InputState::new(window, cx));
            let state = cx.new(|cx| {
                QuestionnaireState::new(
                    vec![
                        QuestionnaireItemDefinition::new("size", "How large a team?")
                            .with_description("Count yourself.")
                            .with_required(true)
                            .with_choices([
                                QuestionnaireChoiceDefinition::new("one", "Just me"),
                                QuestionnaireChoiceDefinition::new("few", "Two to ten")
                                    .with_description("A small team."),
                                QuestionnaireChoiceDefinition::new("many", "More than ten"),
                            ]),
                        QuestionnaireItemDefinition::new("tools", "Which tools?")
                            .with_multiple(true)
                            .with_choices([
                                QuestionnaireChoiceDefinition::new("mail", "Mail"),
                                QuestionnaireChoiceDefinition::new("chat", "Chat"),
                            ])
                            .with_input(QuestionnaireInputDefinition::new(other, "Other")),
                    ],
                    cx,
                )
                .expect("the schema names each question and choice once")
                .with_shortcuts(QuestionnaireShortcutMode::Letters)
            });
            Self { state }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let state = &self.state;
            div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                Questionnaire::new(state)
                    .child(QuestionnaireProgress::new(state))
                    .children(["size", "tools"].map(|item| {
                        let values: &[&str] = if item == "size" {
                            &["one", "few", "many"]
                        } else {
                            &["mail", "chat"]
                        };
                        QuestionnaireItem::new(state, item)
                            .child(QuestionnaireTitle::new(state, item))
                            .child(QuestionnaireDescription::new(state, item))
                            .child(
                                QuestionnaireChoices::new(state, item).children(
                                    values
                                        .iter()
                                        .map(|value| QuestionnaireChoice::new(state, item, *value)),
                                ),
                            )
                            .child(QuestionnaireInput::new(state, item))
                            .child(QuestionnaireError::new(state, item))
                    }))
                    .child(
                        QuestionnaireActions::new(state)
                            .child(QuestionnairePrevious::new(state))
                            .child(QuestionnaireSkip::new(state))
                            .child(QuestionnaireNext::new(state))
                            .child(QuestionnaireSubmit::new(state)),
                    ),
            )
        }
    }

    crate::test::states!(
        Probe::new,
        (420., 360.),
        ["questionnaire-item-size", "questionnaire-choice-size-few"]
    );

    fn opened(cx: &mut TestAppContext) -> (Entity<QuestionnaireState>, VisualTestContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
        });
        let (probe, window) = crate::test::open(cx, Probe::new);
        window.simulate_resize(gpui::size(px(420.), px(360.)));
        window.run_until_parked();
        let state = probe.read_with(&window, |probe, _| probe.state.clone());
        (state, window)
    }

    fn press(window: &mut VisualTestContext, selector: String) {
        let selector: &'static str = selector.leak();
        let at = window.debug_bounds(selector).expect("drawn").center();
        window.simulate_click(at, gpui::Modifiers::none());
        window.run_until_parked();
    }

    /// Next on a required question with no answer says why it cannot go on; a choice answers it and goes on to the
    /// next, where Back returns and the answer stays.
    #[gpui::test]
    fn a_required_question_waits_for_its_answer(cx: &mut TestAppContext) {
        let (state, mut window) = opened(cx);
        let id = state.entity_id();
        press(&mut window, format!("questionnaire-{id}-Next"));
        assert!(window.debug_bounds("questionnaire-error-size").is_some());
        press(&mut window, "questionnaire-choice-size-few".to_owned());
        window
            .executor()
            .advance_clock(std::time::Duration::from_secs(1));
        window.run_until_parked();
        assert_eq!(
            state.read_with(&window, |state, _| state.current_item().cloned()),
            Some("tools".into())
        );
        assert!(window.debug_bounds("questionnaire-item-tools").is_some());
        press(&mut window, format!("questionnaire-{id}-Previous"));
        assert_eq!(
            state.read_with(&window, |state, _| state.answer("size")),
            Some(QuestionnaireAnswer::new().with_choices(["few"]))
        );
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("RadioButton \"Two to ten\""), "{tree}");
    }

    /// A choice the app composes: its own label and a [`QuestionnaireChoiceDescription`] under it.
    mod composed {
        use super::*;

        struct Probe {
            state: Entity<QuestionnaireState>,
        }

        impl Probe {
            fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
                let state = cx.new(|cx| {
                    QuestionnaireState::new(
                        vec![
                            QuestionnaireItemDefinition::new("density", "How dense?").with_choices(
                                [
                                    QuestionnaireChoiceDefinition::new("compact", "Compact"),
                                    QuestionnaireChoiceDefinition::new("roomy", "Roomy"),
                                ],
                            ),
                        ],
                        cx,
                    )
                    .expect("the schema names each question and choice once")
                });
                Self { state }
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let state = &self.state;
                div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                    Questionnaire::new(state).child(
                        QuestionnaireItem::new(state, "density").child(
                            QuestionnaireChoices::new(state, "density")
                                .child(
                                    QuestionnaireChoice::new(state, "density", "compact").child(
                                        div()
                                            .debug_selector(|| "composed".into())
                                            .child(div().child("Compact"))
                                            .child(
                                                QuestionnaireChoiceDescription::new()
                                                    .child("Less room between the lines."),
                                            ),
                                    ),
                                )
                                .child(QuestionnaireChoice::new(state, "density", "roomy")),
                        ),
                    ),
                )
            }
        }

        crate::test::states!(Probe::new, (360., 200.), ["composed"]);
    }

    mod kit_shape {
        use super::*;

        struct Probe {
            state: Entity<QuestionnaireState>,
        }

        impl Probe {
            fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
                let state = cx.new(|cx| {
                    QuestionnaireState::new(
                        vec![
                            QuestionnaireItemDefinition::new("density", "How dense?").with_choices(
                                [
                                    QuestionnaireChoiceDefinition::new("compact", "Compact"),
                                    QuestionnaireChoiceDefinition::new("roomy", "Roomy"),
                                ],
                            ),
                        ],
                        cx,
                    )
                    .expect("the schema names each question and choice once")
                });
                Self { state }
            }
        }

        impl Render for Probe {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let state = &self.state;
                div().p(px(8.)).size_full().bg(cx.theme().ground()).child(
                    Questionnaire::new(state).child(
                        QuestionnaireItem::new(state, "density").child(
                            QuestionnaireChoices::new(state, "density")
                                .child(
                                    QuestionnaireChoice::new(state, "density", "compact")
                                        .content_style(StyleRefinement::default().pl(px(8.)))
                                        .render_indicator(|choice, _, _| {
                                            div()
                                                .size(px(12.))
                                                .border_1()
                                                .when(choice.is_selected(), |mark| mark.p(px(2.)))
                                                .into_any_element()
                                        })
                                        .render_shortcut(|_, _, _| {
                                            div().child("C").into_any_element()
                                        }),
                                )
                                .child(
                                    QuestionnaireChoice::new(state, "density", "roomy")
                                        .indicator_style(StyleRefinement::default().opacity(0.65))
                                        .shortcut_style(StyleRefinement::default().opacity(0.65)),
                                ),
                        ),
                    ),
                )
            }
        }

        crate::test::states!(
            Probe::new,
            (360., 200.),
            [
                "questionnaire-choice-density-compact",
                "questionnaire-choice-density-roomy"
            ]
        );
    }
}
