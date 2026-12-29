//! The examples of the questionnaire.

use saseon::input::InputState;
use saseon::questionnaire::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireInputDefinition, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcutMode,
    QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit, QuestionnaireTitle,
};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["survey"];

/// The keys the page lists: those of the choices and the way on.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus"),
    ("A B C", "choose_by_key"),
    ("Up Down", "next_answer"),
    ("Return", "go_on"),
];

/// The questions, by name, with the values of their choices.
const QUESTIONS: [(&str, &[&str]); 3] = [
    ("team", &["one", "few", "many"]),
    ("tools", &["mail", "chat", "calls"]),
    ("note", &[]),
];

/// The questionnaire's state, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let other = cx.new(|cx| InputState::new(window, cx).placeholder("Something else"));
    let note = cx.new(|cx| InputState::new(window, cx).placeholder("Anything to add?"));
    let state = cx.new(|cx| {
        QuestionnaireState::new(
            vec![
                QuestionnaireItemDefinition::new("team", "How large is your team?")
                    .with_description("Count yourself.")
                    .with_required(true)
                    .with_choices([
                        QuestionnaireChoiceDefinition::new("one", "Just me"),
                        QuestionnaireChoiceDefinition::new("few", "Two to ten")
                            .with_description("A small team."),
                        QuestionnaireChoiceDefinition::new("many", "More than ten"),
                    ]),
                QuestionnaireItemDefinition::new("tools", "Which tools do you use?")
                    .with_description("Choose all that apply.")
                    .with_multiple(true)
                    .with_choices([
                        QuestionnaireChoiceDefinition::new("mail", "Mail"),
                        QuestionnaireChoiceDefinition::new("chat", "Chat"),
                        QuestionnaireChoiceDefinition::new("calls", "Calls"),
                    ])
                    .with_input(QuestionnaireInputDefinition::new(other, "Other")),
                QuestionnaireItemDefinition::new("note", "Anything else?")
                    .with_input(QuestionnaireInputDefinition::new(note, "Note")),
            ],
            cx,
        )
        .expect("each question and choice is named once")
        .with_shortcuts(QuestionnaireShortcutMode::Letters)
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<QuestionnaireState>().ok())
    else {
        return div().into_any_element();
    };
    let state = &state;
    div()
        .w_full()
        .max_w(px(420.))
        .child(
            Questionnaire::new(state)
                .child(QuestionnaireProgress::new(state))
                .children(QUESTIONS.map(|(item, values)| {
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
        .into_any_element()
}
