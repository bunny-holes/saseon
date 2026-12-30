//! Interactive field, form, questionnaire, slider and rating samples shared by both libraries.
use super::{Comparison, Grid};
use crate::ui::{
    AppContext as _, Context, Div, Entity, FontWeight, IntoElement, ParentElement as _,
    SharedString, Styled as _, Subscription, Window, base,
    component::{
        Disableable as _, Icon, IconName, Selectable as _, Sizable as _, Size,
        button::{Button, ButtonVariants as _},
        checkbox::Checkbox,
        form::{field, h_form, v_form},
        input::{
            Editor, EditorState, Input, InputEvent, InputGroup, InputGroupAddon,
            InputGroupAddonAlignment, InputGroupButton, InputGroupInput, InputGroupText,
            InputState, MaskPattern, NumberInput, NumberInputEvent, OtpEvent, OtpInput, OtpState,
            StepAction, Textarea, TextareaState,
        },
        questionnaire::{
            Questionnaire, QuestionnaireActions, QuestionnaireChoice,
            QuestionnaireChoiceDefinition, QuestionnaireChoices, QuestionnaireDescription,
            QuestionnaireError, QuestionnaireEvent, QuestionnaireInput,
            QuestionnaireInputDefinition, QuestionnaireItem, QuestionnaireItemDefinition,
            QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
            QuestionnaireShortcutMode, QuestionnaireSkip, QuestionnaireState,
            QuestionnaireSubmission, QuestionnaireSubmit, QuestionnaireTitle,
        },
        rating::Rating,
        slider::{Slider, SliderEvent, SliderState, ValueMapping},
        switch::Switch,
    },
    div,
    prelude::FluentBuilder as _,
    px,
};

const SIZES: [(&str, Size); 4] = [
    ("XSmall", Size::XSmall),
    ("Small", Size::Small),
    ("Medium", Size::Medium),
    ("Large", Size::Large),
];

const RUST_SAMPLE: &str = "\
fn clamp_step(value: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return value;
    }
    (value / step).round() * step
}";

const JSON_SAMPLE: &str = "\
{
  \"name\": \"saseon\",
  \"mode\": \"light\",
  \"options\": {
    \"lineNumbers\": true,
    \"softWrap\": false
  }
}";

#[derive(Default)]
pub(super) struct State {
    input: Option<InputDemo>,
    textarea: Option<TextareaDemo>,
    editor: Option<EditorDemo>,
    number_input: Option<NumberInputDemo>,
    otp_input: Option<OtpDemo>,
    form: Option<FormDemo>,
    questionnaire: Option<QuestionnaireDemo>,
    slider: Option<SliderDemo>,
    rating: Option<RatingDemo>,
}

struct InputDemo {
    basic: Entity<InputState>,
    search: Entity<InputState>,
    password: Entity<InputState>,
    formatted: Entity<InputState>,
    sizes: [Entity<InputState>; 4],
    readonly: Entity<InputState>,
    disabled: Entity<InputState>,
    grouped_domain: Entity<InputState>,
    grouped_required: Entity<InputState>,
    changes: usize,
    submits: usize,
    last_event: String,
    _subscriptions: Vec<Subscription>,
}

struct TextareaDemo {
    basic: Entity<TextareaState>,
    auto_grow: Entity<TextareaState>,
    no_wrap: Entity<TextareaState>,
    small: Entity<TextareaState>,
    large: Entity<TextareaState>,
    readonly: Entity<TextareaState>,
    disabled: Entity<TextareaState>,
    edits: usize,
    _subscriptions: Vec<Subscription>,
}

struct EditorDemo {
    rust_code: Entity<EditorState>,
    json_code: Entity<EditorState>,
    disabled_code: Entity<EditorState>,
    language: usize,
    line_numbers: bool,
    soft_wrap: bool,
    readonly: bool,
    edits: usize,
    _subscriptions: Vec<Subscription>,
}

struct NumberInputDemo {
    integer: Entity<InputState>,
    decimal: Entity<InputState>,
    formatted: Entity<InputState>,
    no_stepper: Entity<InputState>,
    sizes: [Entity<InputState>; 4],
    disabled: Entity<InputState>,
    custom_value: i64,
    custom: Entity<InputState>,
    changes: usize,
    steps: usize,
    _subscriptions: Vec<Subscription>,
}

struct OtpDemo {
    six: Entity<OtpState>,
    four: Entity<OtpState>,
    masked: Entity<OtpState>,
    is_masked: bool,
    sizes: [Entity<OtpState>; 4],
    disabled: Entity<OtpState>,
    completions: usize,
    last_code: String,
    _subscriptions: Vec<Subscription>,
}

struct FormDemo {
    name: Entity<InputState>,
    email: Entity<InputState>,
    role: Entity<InputState>,
    notes: Entity<TextareaState>,
    subscribe: bool,
    alerts: bool,
    horizontal: bool,
    two_columns: bool,
    size_index: usize,
    submitted: usize,
    name_error: Option<SharedString>,
    email_error: Option<SharedString>,
    last_status: String,
}

struct QuestionnaireDemo {
    flow: Entity<QuestionnaireState>,
    note_input: Entity<InputState>,
    events: usize,
    last_event: String,
    submitted_summary: Option<String>,
    _subscriptions: Vec<Subscription>,
}

struct SliderDemo {
    single: Entity<SliderState>,
    stepped: Entity<SliderState>,
    range: Entity<SliderState>,
    reverse: Entity<SliderState>,
    logarithmic: Entity<SliderState>,
    vertical: [Entity<SliderState>; 3],
    disabled: Entity<SliderState>,
    changes: usize,
    releases: usize,
    _subscriptions: Vec<Subscription>,
}

struct RatingDemo {
    default_value: usize,
    ten_value: usize,
    colored_value: usize,
    sizes: [usize; 4],
    clicks: usize,
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "input" => render_input(view, window, cx, grid),
        "textarea" => render_textarea(view, window, cx, grid),
        "editor" => render_editor(view, window, cx, grid),
        "number-input" => render_number_input(view, window, cx, grid),
        "otp-input" => render_otp_input(view, window, cx, grid),
        "form" => render_form(view, window, cx, grid),
        "questionnaire" => render_questionnaire(view, window, cx, grid),
        "slider" => render_slider(view, window, cx, grid),
        "rating" => render_rating(view, cx, grid),
        _ => unreachable!("unknown fields slug: {slug}"),
    }
}

fn muted_note(text: impl Into<SharedString>, cx: &Context<Comparison>) -> Div {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .text_size(px(12.))
        .text_color(colors.muted_foreground)
        .child(text.into())
}

fn wide_block(content: impl IntoElement) -> Div {
    div().w_full().min_w_0().py(px(10.)).child(content)
}

fn action_bar(children: impl IntoIterator<Item = Div>) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(children)
}

fn ensure_input(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.input.is_some() {
        return;
    }
    let basic = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Type here")
            .default_value("Hello")
            .clean_on_escape()
    });
    let search = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Search items")
            .clean_on_escape()
    });
    let password = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Passphrase")
            .default_value("secret-key")
            .masked(true)
    });
    let formatted = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("0.00")
            .mask_pattern(MaskPattern::Number {
                separator: Some(','),
                fraction: Some(2),
            })
            .default_value("1234.50")
    });
    let sizes = SIZES.map(|(name, _)| {
        cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(format!("{name} field"))
                .default_value(name)
        })
    });
    let readonly = cx.new(|cx| InputState::new(window, cx).default_value("Read-only text"));
    let disabled = cx.new(|cx| InputState::new(window, cx).default_value("Disabled text"));
    let grouped_domain = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("example.com")
            .default_value("saseon.dev")
    });
    let grouped_required = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Required key")
            .default_value("")
    });

    let mut subscriptions = Vec::new();
    for (label, entity) in [
        ("Default", &basic),
        ("Search", &search),
        ("Password", &password),
        ("Formatted", &formatted),
        ("Domain", &grouped_domain),
        ("Required", &grouped_required),
    ] {
        subscriptions.push(cx.subscribe_in(
            entity,
            window,
            move |view, _, event: &InputEvent, _, cx| {
                let Some(demo) = view.fields.input.as_mut() else {
                    return;
                };
                match event {
                    InputEvent::Change => {
                        demo.changes += 1;
                        demo.last_event = format!("{label} changed");
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        demo.submits += 1;
                        demo.last_event = format!("{label} submitted");
                        cx.notify();
                    }
                    InputEvent::Focus => {
                        demo.last_event = format!("{label} focused");
                        cx.notify();
                    }
                    InputEvent::Blur => {}
                }
            },
        ));
    }

    view.fields.input = Some(InputDemo {
        basic,
        search,
        password,
        formatted,
        sizes,
        readonly,
        disabled,
        grouped_domain,
        grouped_required,
        changes: 0,
        submits: 0,
        last_event: "Ready".into(),
        _subscriptions: subscriptions,
    });
}

fn render_input(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_input(view, window, cx);
    let demo = view
        .fields
        .input
        .as_ref()
        .expect("input demo initialized above");
    let colors = base::Theme::global(cx).tokens.colors;
    let required_empty = demo.grouped_required.read(cx).value().trim().is_empty();
    let basic_len = demo.basic.read(cx).value().chars().count();
    let changes = demo.changes;
    let submits = demo.submits;
    let last_event = demo.last_event.clone();

    let fill_btn = Button::new("input-fill")
        .small()
        .label("Fill sample")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.input {
                demo.basic
                    .update(cx, |s, cx| s.set_value("Sample text", window, cx));
                demo.search
                    .update(cx, |s, cx| s.set_value("diagonal", window, cx));
                demo.grouped_required
                    .update(cx, |s, cx| s.set_value("KEY-42", window, cx));
            }
            cx.notify();
        }));
    let clear_btn = Button::new("input-clear")
        .small()
        .label("Clear")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.input {
                demo.basic.update(cx, |s, cx| s.set_value("", window, cx));
                demo.search.update(cx, |s, cx| s.set_value("", window, cx));
                demo.grouped_required
                    .update(cx, |s, cx| s.set_value("", window, cx));
            }
            cx.notify();
        }));

    let basic_field = div().w_full().min_w_0().child(
        Input::new(&demo.basic)
            .id("field-input-default")
            .cleanable(true)
            .aria_label("Default input"),
    );
    let search_field = div().w_full().min_w_0().child(
        Input::new(&demo.search)
            .id("field-input-search")
            .prefix(Icon::new(IconName::Search).size(px(14.)))
            .suffix(
                div()
                    .text_size(px(11.))
                    .text_color(colors.muted_foreground)
                    .child("Esc"),
            )
            .cleanable(true)
            .aria_label("Search input"),
    );
    let password_field = div().w_full().min_w_0().child(
        Input::new(&demo.password)
            .id("field-input-password")
            .mask_toggle()
            .aria_label("Passphrase input"),
    );
    let formatted_field = div().w_full().min_w_0().child(
        Input::new(&demo.formatted)
            .id("field-input-formatted")
            .prefix(
                div()
                    .text_size(px(12.))
                    .text_color(colors.muted_foreground)
                    .child("$"),
            )
            .aria_label("Formatted amount"),
    );

    let size_rows = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        grid.row(
            name,
            div().w_full().min_w_0().child(
                Input::new(&demo.sizes[i])
                    .id(format!("field-input-size-{name}"))
                    .with_size(size)
                    .aria_label(format!("{name} input")),
            ),
        )
    });

    let group_url = InputGroup::new("input-group-domain")
        .aria_label("Domain input group")
        .addon(
            InputGroupAddon::new("input-group-domain-prefix")
                .child(InputGroupText::new().child("https://")),
        )
        .input(InputGroupInput::new(&demo.grouped_domain).aria_label("Domain"))
        .addon(
            InputGroupAddon::new("input-group-domain-clear")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(
                    InputGroupButton::new("input-group-domain-clear-btn")
                        .icon(IconName::Close)
                        .tooltip("Clear domain")
                        .accessibility_label("Clear domain")
                        .on_click(cx.listener(|view, _, window, cx| {
                            if let Some(demo) = &view.fields.input {
                                demo.grouped_domain
                                    .update(cx, |s, cx| s.set_value("", window, cx));
                            }
                            cx.notify();
                        })),
                ),
        );

    let group_required = InputGroup::new("input-group-required")
        .aria_label("Required key group")
        .invalid(required_empty)
        .input(InputGroupInput::new(&demo.grouped_required).aria_label("Required key"))
        .addon(
            InputGroupAddon::new("input-group-required-status")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(
                    InputGroupButton::new("input-group-required-fill")
                        .icon(IconName::Check)
                        .tooltip("Insert sample key")
                        .accessibility_label("Insert sample key")
                        .on_click(cx.listener(|view, _, window, cx| {
                            if let Some(demo) = &view.fields.input {
                                demo.grouped_required
                                    .update(cx, |s, cx| s.set_value("KEY-42", window, cx));
                            }
                            cx.notify();
                        })),
                ),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Basics",
            [],
            view,
            cx,
            [
                grid.row("Default", basic_field),
                grid.row("Prefix", search_field),
                grid.row("Password", password_field),
                grid.row("Formatted", formatted_field),
                grid.row(
                    "Actions",
                    action_bar([div().child(fill_btn), div().child(clear_btn)]),
                ),
            ],
        ))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(
            grid.section(
                "States",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Read only",
                        div().w_full().min_w_0().child(
                            Input::new(&demo.readonly)
                                .id("field-input-readonly")
                                .readonly(true)
                                .aria_label("Read-only input"),
                        ),
                    ),
                    grid.row(
                        "Disabled",
                        div().w_full().min_w_0().child(
                            Input::new(&demo.disabled)
                                .id("field-input-disabled")
                                .disabled(true)
                                .aria_label("Disabled input"),
                        ),
                    ),
                ],
            ),
        )
        .child(
            grid.section(
                "Group",
                [],
                view,
                cx,
                [
                    grid.row("Addons", div().w_full().min_w_0().child(group_url)),
                    grid.row(
                        "Validation",
                        div()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(group_required)
                            .child(muted_note(
                                if required_empty {
                                    "Empty marks the group invalid"
                                } else {
                                    "Valid key entered"
                                },
                                cx,
                            )),
                    ),
                ],
            ),
        );

    let status = if submits > 0 {
        format!("{basic_len} chars  ·  {changes} edits  ·  {submits} submits  ·  {last_event}")
    } else {
        format!("{basic_len} chars  ·  {changes} edits  ·  {last_event}")
    };
    (status, page)
}

fn ensure_textarea(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.textarea.is_some() {
        return;
    }
    let basic = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(3)
            .placeholder("Write a note...")
            .default_value("First line\nSecond line")
    });
    let auto_grow = cx.new(|cx| {
        TextareaState::new(window, cx)
            .auto_grow(2, 6)
            .placeholder("Grows from 2 to 6 rows...")
            .default_value("Press Enter to grow this box.")
    });
    let no_wrap = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(3)
            .soft_wrap(false)
            .placeholder("Unwrapped lines scroll horizontally")
            .default_value(
                "A long unwrapped line stays on a single row and scrolls horizontally inside the box.",
            )
    });
    let small = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .placeholder("Small note")
            .default_value("Compact padding")
    });
    let large = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .placeholder("Large note")
            .default_value("Generous padding")
    });
    let readonly = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .default_value("Read-only text can be selected and copied.")
    });
    let disabled = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(2)
            .default_value("Disabled textarea.")
    });

    let mut subscriptions = Vec::new();
    for entity in [&basic, &auto_grow, &no_wrap, &small, &large] {
        subscriptions.push(cx.subscribe_in(
            entity,
            window,
            |view, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(demo) = view.fields.textarea.as_mut()
                {
                    demo.edits += 1;
                    cx.notify();
                }
            },
        ));
    }

    view.fields.textarea = Some(TextareaDemo {
        basic,
        auto_grow,
        no_wrap,
        small,
        large,
        readonly,
        disabled,
        edits: 0,
        _subscriptions: subscriptions,
    });
}

fn render_textarea(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_textarea(view, window, cx);
    let demo = view
        .fields
        .textarea
        .as_ref()
        .expect("textarea demo initialized above");
    let text = demo.basic.read(cx).value();
    let lines = text.lines().count().max(1);
    let chars = text.chars().count();
    let edits = demo.edits;

    let append_btn = Button::new("textarea-append")
        .small()
        .label("Append line")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.textarea {
                let current = demo.basic.read(cx).value().to_string();
                let next_num = current.lines().count() + 1;
                let next = if current.is_empty() {
                    format!("Line {next_num}")
                } else {
                    format!("{current}\nLine {next_num}")
                };
                demo.basic.update(cx, |s, cx| s.set_value(next, window, cx));
            }
            cx.notify();
        }));
    let clear_btn = Button::new("textarea-clear")
        .small()
        .label("Clear")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.textarea {
                demo.basic.update(cx, |s, cx| s.set_value("", window, cx));
            }
            cx.notify();
        }));

    let page =
        grid.page()
            .child(
                grid.section(
                    "Modes",
                    [],
                    view,
                    cx,
                    [
                        grid.row(
                            "Default",
                            div()
                                .w_full()
                                .min_w_0()
                                .py(px(4.))
                                .child(Textarea::new(&demo.basic).aria_label("Default textarea")),
                        ),
                        grid.row(
                            "Auto grow",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.auto_grow).aria_label("Auto-grow textarea"),
                            ),
                        ),
                        grid.row(
                            "No wrap",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.no_wrap).aria_label("Unwrapped textarea"),
                            ),
                        ),
                        grid.row(
                            "Actions",
                            action_bar([div().child(append_btn), div().child(clear_btn)]),
                        ),
                    ],
                ),
            )
            .child(
                grid.section(
                    "Sizes",
                    [],
                    view,
                    cx,
                    [
                        grid.row(
                            "Small",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.small)
                                    .small()
                                    .aria_label("Small textarea"),
                            ),
                        ),
                        grid.row(
                            "Large",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.large)
                                    .large()
                                    .aria_label("Large textarea"),
                            ),
                        ),
                    ],
                ),
            )
            .child(
                grid.section(
                    "States",
                    [],
                    view,
                    cx,
                    [
                        grid.row(
                            "Read only",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.readonly)
                                    .readonly(true)
                                    .aria_label("Read-only textarea"),
                            ),
                        ),
                        grid.row(
                            "Disabled",
                            div().w_full().min_w_0().py(px(4.)).child(
                                Textarea::new(&demo.disabled)
                                    .disabled(true)
                                    .aria_label("Disabled textarea"),
                            ),
                        ),
                    ],
                ),
            );

    (
        format!("{lines} lines  ·  {chars} chars  ·  {edits} edits"),
        page,
    )
}

fn ensure_editor(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.editor.is_some() {
        return;
    }
    let rust_code = cx.new(|cx| {
        EditorState::new(window, cx)
            .language("rust")
            .line_number(true)
            .soft_wrap(false)
            .default_value(RUST_SAMPLE)
    });
    let json_code = cx.new(|cx| {
        EditorState::new(window, cx)
            .language("json")
            .line_number(true)
            .soft_wrap(false)
            .default_value(JSON_SAMPLE)
    });
    let disabled_code = cx.new(|cx| {
        EditorState::new(window, cx)
            .language("rust")
            .line_number(true)
            .default_value("// Disabled editor\nconst LOCKED: bool = true;")
    });

    let mut subscriptions = Vec::new();
    for entity in [&rust_code, &json_code] {
        subscriptions.push(cx.subscribe_in(
            entity,
            window,
            |view, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(demo) = view.fields.editor.as_mut()
                {
                    demo.edits += 1;
                    cx.notify();
                }
            },
        ));
    }

    view.fields.editor = Some(EditorDemo {
        rust_code,
        json_code,
        disabled_code,
        language: 0,
        line_numbers: true,
        soft_wrap: false,
        readonly: false,
        edits: 0,
        _subscriptions: subscriptions,
    });
}

fn render_editor(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_editor(view, window, cx);
    let demo = view
        .fields
        .editor
        .as_ref()
        .expect("editor demo initialized above");
    let language = demo.language;
    let line_numbers = demo.line_numbers;
    let soft_wrap = demo.soft_wrap;
    let readonly = demo.readonly;
    let edits = demo.edits;
    let active = if language == 0 {
        &demo.rust_code
    } else {
        &demo.json_code
    };
    let line_count = active.read(cx).value().lines().count().max(1);
    let lang_label = if language == 0 { "Rust" } else { "JSON" };

    let rust_btn = Button::new("editor-lang-rust")
        .small()
        .selected(language == 0)
        .label("Rust")
        .on_click(cx.listener(|view, _, _, cx| {
            if let Some(demo) = view.fields.editor.as_mut() {
                demo.language = 0;
            }
            cx.notify();
        }));
    let json_btn = Button::new("editor-lang-json")
        .small()
        .selected(language == 1)
        .label("JSON")
        .on_click(cx.listener(|view, _, _, cx| {
            if let Some(demo) = view.fields.editor.as_mut() {
                demo.language = 1;
            }
            cx.notify();
        }));
    let reset_btn = Button::new("editor-reset")
        .small()
        .label("Reset")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.editor {
                if demo.language == 0 {
                    demo.rust_code
                        .update(cx, |s, cx| s.set_value(RUST_SAMPLE, window, cx));
                } else {
                    demo.json_code
                        .update(cx, |s, cx| s.set_value(JSON_SAMPLE, window, cx));
                }
            }
            cx.notify();
        }));

    let numbers_toggle = Switch::new("editor-line-numbers")
        .small()
        .label("Line numbers")
        .checked(line_numbers)
        .on_change(cx.listener(|view, value: &bool, window, cx| {
            if let Some(demo) = view.fields.editor.as_mut() {
                demo.line_numbers = *value;
                demo.rust_code
                    .update(cx, |s, cx| s.set_line_number(*value, window, cx));
                demo.json_code
                    .update(cx, |s, cx| s.set_line_number(*value, window, cx));
            }
            cx.notify();
        }));
    let wrap_toggle = Switch::new("editor-soft-wrap")
        .small()
        .label("Soft wrap")
        .checked(soft_wrap)
        .on_change(cx.listener(|view, value: &bool, window, cx| {
            if let Some(demo) = view.fields.editor.as_mut() {
                demo.soft_wrap = *value;
                demo.rust_code
                    .update(cx, |s, cx| s.set_soft_wrap(*value, window, cx));
                demo.json_code
                    .update(cx, |s, cx| s.set_soft_wrap(*value, window, cx));
            }
            cx.notify();
        }));
    let readonly_toggle = Switch::new("editor-readonly")
        .small()
        .label("Read only")
        .checked(readonly)
        .on_change(cx.listener(|view, value: &bool, _, cx| {
            if let Some(demo) = view.fields.editor.as_mut() {
                demo.readonly = *value;
            }
            cx.notify();
        }));

    let main_editor = Editor::new(active)
        .h(px(180.))
        .readonly(readonly)
        .aria_label(format!("{lang_label} code editor"));

    let disabled_editor = Editor::new(&demo.disabled_code)
        .h(px(96.))
        .disabled(true)
        .aria_label("Disabled code editor");

    let page = grid
        .page()
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row(
                    "Buffer",
                    action_bar([
                        div().child(rust_btn),
                        div().child(json_btn),
                        div().child(reset_btn),
                    ]),
                ),
                grid.row(
                    "Display",
                    action_bar([
                        div().child(numbers_toggle),
                        div().child(wrap_toggle),
                        div().child(readonly_toggle),
                    ]),
                ),
            ],
        ))
        .child(grid.section("Code", [], view, cx, [wide_block(main_editor)]))
        .child(grid.section("Disabled", [], view, cx, [wide_block(disabled_editor)]));

    (
        format!("{lang_label}  ·  {line_count} lines  ·  {edits} edits"),
        page,
    )
}

fn ensure_number_input(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.number_input.is_some() {
        return;
    }
    let integer = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("0..100")
            .default_value("10")
            .min(0.)
            .max(100.)
            .step(1.)
    });
    let decimal = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("0.0..10.0")
            .default_value("1.5")
            .min(0.)
            .max(10.)
            .step(0.5)
    });
    let formatted = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Amount")
            .mask_pattern(MaskPattern::Number {
                separator: Some(','),
                fraction: Some(2),
            })
            .default_value("1200.00")
            .min(0.)
            .step(50.)
    });
    let no_stepper = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Value")
            .default_value("42")
            .min(0.)
            .max(999.)
            .step(1.)
    });
    let custom_value = 5_i64;
    let custom = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Custom step")
            .default_value(custom_value.to_string())
    });
    custom.update(cx, |s, cx| s.set_step(None, window, cx));

    let sizes = SIZES.map(|(name, _)| {
        cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(name)
                .default_value("5")
                .min(0.)
                .max(20.)
                .step(1.)
        })
    });
    let disabled = cx.new(|cx| {
        InputState::new(window, cx)
            .default_value("7")
            .min(0.)
            .max(10.)
            .step(1.)
    });

    let mut subscriptions = Vec::new();
    for entity in [&integer, &decimal, &formatted, &no_stepper, &custom] {
        subscriptions.push(cx.subscribe_in(
            entity,
            window,
            |view, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(demo) = view.fields.number_input.as_mut()
                {
                    demo.changes += 1;
                    cx.notify();
                }
            },
        ));
    }
    subscriptions.push(cx.subscribe_in(
        &custom,
        window,
        |view, entity, event: &NumberInputEvent, window, cx| {
            let Some(demo) = view.fields.number_input.as_mut() else {
                return;
            };
            match event {
                NumberInputEvent::Step(action) => {
                    let parsed = entity
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<i64>()
                        .unwrap_or(demo.custom_value);
                    demo.custom_value = match action {
                        StepAction::Increment => parsed.saturating_add(5),
                        StepAction::Decrement => parsed.saturating_sub(5),
                    };
                    demo.steps += 1;
                    let next = demo.custom_value.to_string();
                    entity.update(cx, |s, cx| s.set_value(next, window, cx));
                    cx.notify();
                }
            }
        },
    ));

    view.fields.number_input = Some(NumberInputDemo {
        integer,
        decimal,
        formatted,
        no_stepper,
        sizes,
        disabled,
        custom_value,
        custom,
        changes: 0,
        steps: 0,
        _subscriptions: subscriptions,
    });
}

fn render_number_input(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_number_input(view, window, cx);
    let demo = view
        .fields
        .number_input
        .as_ref()
        .expect("number input demo initialized above");
    let colors = base::Theme::global(cx).tokens.colors;
    let integer_val = demo.integer.read(cx).value().to_string();
    let custom_val = demo.custom.read(cx).value().to_string();
    let changes = demo.changes;
    let steps = demo.steps;

    let size_rows = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        grid.row(
            name,
            div().w_full().min_w_0().child(
                NumberInput::new(&demo.sizes[i])
                    .with_size(size)
                    .accessibility_label(format!("{name} number")),
            ),
        )
    });

    let reset_btn = Button::new("number-reset")
        .small()
        .label("Reset defaults")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = view.fields.number_input.as_mut() {
                demo.integer
                    .update(cx, |s, cx| s.set_value("10", window, cx));
                demo.decimal
                    .update(cx, |s, cx| s.set_value("1.5", window, cx));
                demo.formatted
                    .update(cx, |s, cx| s.set_value("1200.00", window, cx));
                demo.custom_value = 5;
                demo.custom.update(cx, |s, cx| s.set_value("5", window, cx));
            }
            cx.notify();
        }));

    let page = grid
        .page()
        .child(
            grid.section(
                "Controls",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Integer",
                        div().w_full().min_w_0().child(
                            NumberInput::new(&demo.integer).accessibility_label("Integer count"),
                        ),
                    ),
                    grid.row(
                        "Decimal",
                        div().w_full().min_w_0().child(
                            NumberInput::new(&demo.decimal)
                                .suffix(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(colors.muted_foreground)
                                        .child("px"),
                                )
                                .accessibility_label("Decimal pixels"),
                        ),
                    ),
                    grid.row(
                        "Formatted",
                        div().w_full().min_w_0().child(
                            NumberInput::new(&demo.formatted)
                                .accessibility_label("Formatted amount"),
                        ),
                    ),
                    grid.row(
                        "Step ±5",
                        div().w_full().min_w_0().child(
                            NumberInput::new(&demo.custom)
                                .accessibility_label("Custom step by five"),
                        ),
                    ),
                    grid.row(
                        "No stepper",
                        div().w_full().min_w_0().child(
                            NumberInput::new(&demo.no_stepper)
                                .stepper(false)
                                .accessibility_label("Number without stepper"),
                        ),
                    ),
                    grid.row("Actions", action_bar([div().child(reset_btn)])),
                ],
            ),
        )
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(
            grid.section(
                "States",
                [],
                view,
                cx,
                [grid.row(
                    "Disabled",
                    div().w_full().min_w_0().child(
                        NumberInput::new(&demo.disabled)
                            .disabled(true)
                            .accessibility_label("Disabled number"),
                    ),
                )],
            ),
        );

    (
        format!("Int {integer_val}  ·  Step5 {custom_val}  ·  {changes} edits  ·  {steps} steps"),
        page,
    )
}

fn ensure_otp(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.otp_input.is_some() {
        return;
    }
    let six = cx.new(|cx| OtpState::new(6, window, cx).default_value("123"));
    let four = cx.new(|cx| OtpState::new(4, window, cx).default_value("42"));
    let masked = cx.new(|cx| {
        OtpState::new(6, window, cx)
            .masked(true)
            .default_value("1357")
    });
    let sizes = SIZES.map(|_| cx.new(|cx| OtpState::new(4, window, cx).default_value("12")));
    let disabled = cx.new(|cx| OtpState::new(6, window, cx).default_value("908172"));

    let mut subscriptions = Vec::new();
    for entity in [&six, &four, &masked] {
        subscriptions.push(cx.subscribe(entity, |view, state, event: &OtpEvent, cx| {
            if matches!(event, OtpEvent::Complete)
                && let Some(demo) = view.fields.otp_input.as_mut()
            {
                demo.completions += 1;
                demo.last_code = state.read(cx).value().to_string();
                cx.notify();
            }
        }));
    }

    view.fields.otp_input = Some(OtpDemo {
        six,
        four,
        masked,
        is_masked: true,
        sizes,
        disabled,
        completions: 0,
        last_code: String::new(),
        _subscriptions: subscriptions,
    });
}

fn otp_labeled(otp: OtpInput, label: impl Into<SharedString>) -> OtpInput {
    let _label = label.into();
    library!(otp.accessibility_label(_label), otp)
}

fn render_otp_input(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_otp(view, window, cx);
    let demo = view
        .fields
        .otp_input
        .as_ref()
        .expect("otp demo initialized above");
    let six_val = demo.six.read(cx).value().to_string();
    let is_masked = demo.is_masked;
    let completions = demo.completions;
    let last_code = demo.last_code.clone();

    let mask_toggle = Switch::new("otp-mask-toggle")
        .small()
        .label("Mask digits")
        .checked(is_masked)
        .on_change(cx.listener(|view, value: &bool, window, cx| {
            if let Some(demo) = view.fields.otp_input.as_mut() {
                demo.is_masked = *value;
                demo.masked
                    .update(cx, |s, cx| s.set_masked(*value, window, cx));
            }
            cx.notify();
        }));
    let clear_btn = Button::new("otp-clear")
        .small()
        .label("Clear codes")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.otp_input {
                demo.six.update(cx, |s, cx| s.set_value("", window, cx));
                demo.four.update(cx, |s, cx| s.set_value("", window, cx));
                demo.masked.update(cx, |s, cx| s.set_value("", window, cx));
            }
            cx.notify();
        }));
    let fill_btn = Button::new("otp-fill")
        .small()
        .label("Fill 6 digits")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.otp_input {
                demo.six
                    .update(cx, |s, cx| s.set_value("246810", window, cx));
            }
            cx.notify();
        }));

    let size_rows = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        grid.row(
            name,
            otp_labeled(
                OtpInput::new(&demo.sizes[i]).with_size(size),
                format!("{name} OTP code"),
            ),
        )
    });

    let page = grid
        .page()
        .child(grid.section(
            "Codes",
            [],
            view,
            cx,
            [
                grid.row(
                    "6 digits",
                    otp_labeled(OtpInput::new(&demo.six).groups(2), "Six-digit code"),
                ),
                grid.row(
                    "4 digits",
                    otp_labeled(OtpInput::new(&demo.four), "Four-digit code"),
                ),
                grid.row(
                    "Masked",
                    otp_labeled(OtpInput::new(&demo.masked).groups(2), "Masked code"),
                ),
                grid.row(
                    "Options",
                    action_bar([
                        div().child(mask_toggle),
                        div().child(fill_btn),
                        div().child(clear_btn),
                    ]),
                ),
            ],
        ))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(grid.section(
            "States",
            [],
            view,
            cx,
            [grid.row(
                "Disabled",
                otp_labeled(
                    OtpInput::new(&demo.disabled).groups(2).disabled(true),
                    "Disabled code",
                ),
            )],
        ));

    let shown = if six_val.is_empty() {
        "empty"
    } else {
        six_val.as_str()
    };
    let status = if completions > 0 {
        format!("Code {shown}  ·  {completions} completed ({last_code})")
    } else {
        format!("Code {shown}  ·  0 completed")
    };
    (status, page)
}

fn ensure_form(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.form.is_some() {
        return;
    }
    let name = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Full name")
            .default_value("Alex Kim")
    });
    let email = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("name@example.com")
            .default_value("alex@example.com")
    });
    let role = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("Role")
            .default_value("Designer")
    });
    let notes = cx.new(|cx| {
        TextareaState::new(window, cx)
            .rows(3)
            .placeholder("Short note...")
            .default_value("Ready for review.")
    });

    view.fields.form = Some(FormDemo {
        name,
        email,
        role,
        notes,
        subscribe: true,
        alerts: false,
        horizontal: false,
        two_columns: false,
        size_index: 1,
        submitted: 0,
        name_error: None,
        email_error: None,
        last_status: "Not submitted".into(),
    });
}

fn render_form(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_form(view, window, cx);
    let demo = view
        .fields
        .form
        .as_ref()
        .expect("form demo initialized above");
    let horizontal = demo.horizontal;
    let two_columns = demo.two_columns;
    let size_index = demo.size_index;
    let subscribe = demo.subscribe;
    let alerts = demo.alerts;
    let submitted = demo.submitted;
    let name_error = demo.name_error.clone();
    let email_error = demo.email_error.clone();
    let last_status = demo.last_status.clone();

    let form_sizes = [
        ("Small", Size::Small),
        ("Medium", Size::Medium),
        ("Large", Size::Large),
    ];
    let active_size = form_sizes[size_index].1;
    let wide_enough = window.viewport_size().width >= px(560.);
    let columns = if two_columns && wide_enough { 2 } else { 1 };

    let layout_switch = Switch::new("form-layout-horizontal")
        .small()
        .label("Horizontal")
        .checked(horizontal)
        .on_change(cx.listener(|view, value: &bool, _, cx| {
            if let Some(demo) = view.fields.form.as_mut() {
                demo.horizontal = *value;
            }
            cx.notify();
        }));
    let columns_switch = Switch::new("form-two-columns")
        .small()
        .label("2 columns")
        .checked(two_columns)
        .on_change(cx.listener(|view, value: &bool, _, cx| {
            if let Some(demo) = view.fields.form.as_mut() {
                demo.two_columns = *value;
            }
            cx.notify();
        }));
    let size_buttons = form_sizes.into_iter().enumerate().map(|(i, (label, _))| {
        div().child(
            Button::new(format!("form-size-{label}"))
                .small()
                .selected(size_index == i)
                .label(label)
                .on_click(cx.listener(move |view, _, _, cx| {
                    if let Some(demo) = view.fields.form.as_mut() {
                        demo.size_index = i;
                    }
                    cx.notify();
                })),
        )
    });

    let reset_btn = Button::new("form-reset")
        .label("Reset")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = view.fields.form.as_mut() {
                demo.name
                    .update(cx, |s, cx| s.set_value("Alex Kim", window, cx));
                demo.email
                    .update(cx, |s, cx| s.set_value("alex@example.com", window, cx));
                demo.role
                    .update(cx, |s, cx| s.set_value("Designer", window, cx));
                demo.notes
                    .update(cx, |s, cx| s.set_value("Ready for review.", window, cx));
                demo.subscribe = true;
                demo.alerts = false;
                demo.name_error = None;
                demo.email_error = None;
                demo.last_status = "Reset".into();
            }
            cx.notify();
        }));
    let clear_required_btn = Button::new("form-test-error")
        .ghost()
        .label("Test validation")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = view.fields.form.as_mut() {
                demo.name.update(cx, |s, cx| s.set_value("", window, cx));
                demo.email
                    .update(cx, |s, cx| s.set_value("invalid-email", window, cx));
                demo.name_error = Some("Name is required.".into());
                demo.email_error = Some("Enter a valid email address.".into());
                demo.last_status = "Validation failed".into();
            }
            cx.notify();
        }));
    let submit_btn = Button::new("form-submit")
        .primary()
        .label("Submit")
        .on_click(cx.listener(|view, _, _, cx| {
            let Some(demo) = view.fields.form.as_mut() else {
                return;
            };
            let name_val = demo.name.read(cx).value().trim().to_string();
            let email_val = demo.email.read(cx).value().trim().to_string();
            demo.name_error = name_val.is_empty().then_some("Name is required.".into());
            demo.email_error =
                (!email_val.contains('@')).then_some("Enter a valid email address.".into());
            if demo.name_error.is_none() && demo.email_error.is_none() {
                demo.submitted += 1;
                demo.last_status = format!("Saved {name_val}");
            } else {
                demo.last_status = "Fix errors".into();
            }
            cx.notify();
        }));

    let mut name_field = field()
        .label("Name")
        .required(true)
        .description("Shown on profile headers.")
        .child(
            Input::new(&demo.name)
                .id("form-input-name")
                .aria_label("Name"),
        );
    if let Some(err) = name_error {
        name_field = name_field.error(err);
    }

    let mut email_field = field()
        .label("Email")
        .required(true)
        .description("Used for account notices.")
        .child(
            Input::new(&demo.email)
                .id("form-input-email")
                .aria_label("Email"),
        );
    if let Some(err) = email_error {
        email_field = email_field.error(err);
    }

    let role_field = field().label("Role").child(
        Input::new(&demo.role)
            .id("form-input-role")
            .aria_label("Role"),
    );

    let notes_field = field()
        .label("Notes")
        .description("Optional context for reviewers.")
        .col_span(u16::try_from(columns).unwrap_or(1))
        .child(Textarea::new(&demo.notes).aria_label("Notes"));

    let prefs_field = field()
        .label("Updates")
        .col_span(u16::try_from(columns).unwrap_or(1))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(16.))
                .child(
                    Checkbox::new("form-subscribe")
                        .label("Email digest")
                        .checked(subscribe)
                        .on_change(cx.listener(|view, value: &bool, _, cx| {
                            if let Some(demo) = view.fields.form.as_mut() {
                                demo.subscribe = *value;
                            }
                            cx.notify();
                        })),
                )
                .child(
                    Switch::new("form-alerts")
                        .label("Instant alerts")
                        .checked(alerts)
                        .on_change(cx.listener(|view, value: &bool, _, cx| {
                            if let Some(demo) = view.fields.form.as_mut() {
                                demo.alerts = *value;
                            }
                            cx.notify();
                        })),
                ),
        );

    let base_form = if horizontal {
        h_form().label_width(px(96.))
    } else {
        v_form()
    };
    let form = base_form
        .with_size(active_size)
        .columns(columns)
        .child(name_field)
        .child(email_field)
        .child(role_field)
        .child(notes_field)
        .child(prefs_field)
        .footer(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(8.))
                .child(clear_required_btn)
                .child(reset_btn)
                .child(submit_btn),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Options",
            [],
            view,
            cx,
            [
                grid.row(
                    "Layout",
                    action_bar([div().child(layout_switch), div().child(columns_switch)]),
                ),
                grid.row("Density", action_bar(size_buttons)),
            ],
        ))
        .child(grid.section("Interactive", [], view, cx, [wide_block(form)]));

    let layout_name = if horizontal { "Horizontal" } else { "Vertical" };
    (
        format!("{layout_name}  ·  {columns} col  ·  {submitted} submits  ·  {last_status}"),
        page,
    )
}

fn format_submission(submission: &QuestionnaireSubmission) -> String {
    let mut parts = Vec::new();
    for item in submission.items() {
        let answer = item.answer();
        let mut pieces: Vec<String> = answer.choices().iter().map(ToString::to_string).collect();
        if let Some(text) = answer.freeform() {
            pieces.push(format!("\"{text}\""));
        }
        let summary = if pieces.is_empty() {
            "skipped".to_owned()
        } else {
            pieces.join(", ")
        };
        parts.push(format!("{}: {summary}", item.name()));
    }
    parts.join("  ·  ")
}

fn ensure_questionnaire(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.questionnaire.is_some() {
        return;
    }
    let note_input = cx.new(|cx| InputState::new(window, cx).placeholder("Add a short note..."));
    let items = vec![
        QuestionnaireItemDefinition::new("layout", "Choose a layout")
            .with_required(true)
            .with_description("Pick one spacing rhythm to continue.")
            .with_choices([
                QuestionnaireChoiceDefinition::new("compact", "Compact")
                    .with_description("Tighter spacing for dense tools.")
                    .with_default_selected(true),
                QuestionnaireChoiceDefinition::new("balanced", "Balanced")
                    .with_description("Default rhythm for everyday screens."),
                QuestionnaireChoiceDefinition::new("spacious", "Spacious")
                    .with_description("Extra breathing room for reading."),
            ]),
        QuestionnaireItemDefinition::new("options", "Select optional features")
            .with_multiple(true)
            .with_description("Optional step: pick any combination or skip.")
            .with_choices([
                QuestionnaireChoiceDefinition::new("numbers", "Line numbers")
                    .with_description("Show a numbered gutter."),
                QuestionnaireChoiceDefinition::new("wrap", "Soft wrap")
                    .with_description("Wrap long lines inside the frame."),
                QuestionnaireChoiceDefinition::new("experimental", "Experimental mode")
                    .with_description("Unavailable in this profile.")
                    .with_disabled(true),
            ]),
        QuestionnaireItemDefinition::new("review", "Confirm and add a note")
            .with_required(true)
            .with_description("Choose an outcome or write your own note.")
            .with_choices([
                QuestionnaireChoiceDefinition::new("ready", "Ready to continue"),
                QuestionnaireChoiceDefinition::new("revise", "Needs another pass"),
            ])
            .with_input(QuestionnaireInputDefinition::new(
                note_input.clone(),
                "Review note",
            )),
    ];
    let flow = cx.new(|cx| {
        QuestionnaireState::new(items, cx)
            .expect("static questionnaire definitions are valid")
            .with_shortcuts(QuestionnaireShortcutMode::Numbers)
    });

    let sub = cx.subscribe(&flow, |view, _, event: &QuestionnaireEvent, cx| {
        let Some(demo) = view.fields.questionnaire.as_mut() else {
            return;
        };
        demo.events += 1;
        match event {
            QuestionnaireEvent::CurrentItemChanged { current, .. } => {
                demo.last_event = match current {
                    Some(name) => format!("Step: {name}"),
                    None => "Completed".into(),
                };
            }
            QuestionnaireEvent::AnswerChanged(change) => {
                demo.last_event = format!("Updated {}", change.item());
            }
            QuestionnaireEvent::Completed(sub) | QuestionnaireEvent::Submit(sub) => {
                demo.submitted_summary = Some(format_submission(sub));
                demo.last_event = "Submitted".into();
            }
            _ => {}
        }
        cx.notify();
    });

    view.fields.questionnaire = Some(QuestionnaireDemo {
        flow,
        note_input,
        events: 0,
        last_event: "Step 1".into(),
        submitted_summary: None,
        _subscriptions: vec![sub],
    });
}

fn render_questionnaire(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_questionnaire(view, window, cx);
    let demo = view
        .fields
        .questionnaire
        .as_ref()
        .expect("questionnaire demo initialized above");
    let flow = &demo.flow;
    let progress = flow.read(cx).progress();
    let current = progress.current();
    let total = progress.total();
    let complete = flow.read(cx).is_complete();
    let events = demo.events;
    let last_event = demo.last_event.clone();
    let summary = demo.submitted_summary.clone();

    let item_layout = QuestionnaireItem::new(flow, "layout")
        .child(QuestionnaireTitle::new(flow, "layout"))
        .child(QuestionnaireDescription::new(flow, "layout"))
        .child(
            QuestionnaireChoices::new(flow, "layout")
                .child(QuestionnaireChoice::new(flow, "layout", "compact"))
                .child(QuestionnaireChoice::new(flow, "layout", "balanced"))
                .child(QuestionnaireChoice::new(flow, "layout", "spacious")),
        )
        .child(QuestionnaireError::new(flow, "layout"));

    let item_options = QuestionnaireItem::new(flow, "options")
        .child(QuestionnaireTitle::new(flow, "options"))
        .child(QuestionnaireDescription::new(flow, "options"))
        .child(
            QuestionnaireChoices::new(flow, "options")
                .child(QuestionnaireChoice::new(flow, "options", "numbers"))
                .child(QuestionnaireChoice::new(flow, "options", "wrap"))
                .child(QuestionnaireChoice::new(flow, "options", "experimental")),
        )
        .child(QuestionnaireError::new(flow, "options"));

    let item_review = QuestionnaireItem::new(flow, "review")
        .child(QuestionnaireTitle::new(flow, "review"))
        .child(QuestionnaireDescription::new(flow, "review"))
        .child(
            QuestionnaireChoices::new(flow, "review")
                .child(QuestionnaireChoice::new(flow, "review", "ready"))
                .child(QuestionnaireChoice::new(flow, "review", "revise"))
                .child(QuestionnaireInput::new(flow, "review")),
        )
        .child(QuestionnaireError::new(flow, "review"));

    let questionnaire = Questionnaire::new(flow)
        .child(QuestionnaireProgress::new(flow))
        .child(item_layout)
        .child(item_options)
        .child(item_review)
        .child(
            QuestionnaireActions::new(flow)
                .child(QuestionnairePrevious::new(flow))
                .child(QuestionnaireSkip::new(flow))
                .child(QuestionnaireNext::new(flow))
                .child(QuestionnaireSubmit::new(flow)),
        );

    let reset_btn = Button::new("questionnaire-reset")
        .small()
        .label("Restart")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = view.fields.questionnaire.as_mut() {
                demo.flow.update(cx, |s, cx| s.reset(window, cx));
                demo.note_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                demo.submitted_summary = None;
                demo.last_event = "Restarted".into();
            }
            cx.notify();
        }));

    let body = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(questionnaire)
        .when_some(summary.clone(), |box_div, text| {
            let colors = base::Theme::global(cx).tokens.colors;
            box_div.child(
                div()
                    .w_full()
                    .p(px(10.))
                    .border_1()
                    .border_color(colors.border)
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Submitted answers"),
                    )
                    .child(muted_note(text, cx)),
            )
        })
        .child(action_bar([
            div().child(reset_btn),
            div().child(muted_note(
                if complete {
                    "Finished · click Restart to run again"
                } else {
                    "Keys 1–3 select choices · Enter advances"
                },
                cx,
            )),
        ]));

    let page = grid
        .page()
        .child(grid.section("Multi-step", [], view, cx, [wide_block(body)]));

    (
        format!("Step {current} of {total}  ·  {events} events  ·  {last_event}"),
        page,
    )
}

fn ensure_slider(view: &mut Comparison, window: &mut Window, cx: &mut Context<Comparison>) {
    if view.fields.slider.is_some() {
        return;
    }
    let single = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(40.)
    });
    let stepped = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(10.)
            .default_value(60.)
    });
    let range = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(5.)
            .default_value(20.0..75.0)
    });
    let reverse = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(35.)
    });
    let logarithmic = cx.new(|_| {
        SliderState::new()
            .min(0.25)
            .max(4.0)
            .step(0.05)
            .default_value(1.0)
            .mapping(ValueMapping::Logarithmic)
    });
    let vertical = [
        cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(30.)
        }),
        cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(65.)
        }),
        cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(85.)
        }),
    ];
    let disabled = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });

    let mut subscriptions = Vec::new();
    let _ = window;
    for entity in [
        &single,
        &stepped,
        &range,
        &reverse,
        &logarithmic,
        &vertical[0],
        &vertical[1],
        &vertical[2],
    ] {
        subscriptions.push(cx.subscribe(entity, |view, _, event: &SliderEvent, cx| {
            let Some(demo) = view.fields.slider.as_mut() else {
                return;
            };
            match event {
                SliderEvent::Change(_) => demo.changes += 1,
                SliderEvent::Release(_) => demo.releases += 1,
            }
            cx.notify();
        }));
    }

    view.fields.slider = Some(SliderDemo {
        single,
        stepped,
        range,
        reverse,
        logarithmic,
        vertical,
        disabled,
        changes: 0,
        releases: 0,
        _subscriptions: subscriptions,
    });
}

fn slider_row(slider: Slider, readout: String, cx: &Context<Comparison>) -> Div {
    let colors = base::Theme::global(cx).tokens.colors;
    div()
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().flex_1().min_w_0().child(slider))
        .child(
            div()
                .w(px(64.))
                .flex_none()
                .text_right()
                .text_size(px(12.))
                .text_color(colors.muted_foreground)
                .child(readout),
        )
}

fn render_slider(
    view: &mut Comparison,
    window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    ensure_slider(view, window, cx);
    let demo = view
        .fields
        .slider
        .as_ref()
        .expect("slider demo initialized above");
    let single_val = demo.single.read(cx).value().start();
    let stepped_val = demo.stepped.read(cx).value().start();
    let range_val = demo.range.read(cx).value();
    let reverse_val = demo.reverse.read(cx).value().start();
    let log_val = demo.logarithmic.read(cx).value().start();
    let vertical_vals = [
        demo.vertical[0].read(cx).value().start(),
        demo.vertical[1].read(cx).value().start(),
        demo.vertical[2].read(cx).value().start(),
    ];
    let changes = demo.changes;
    let releases = demo.releases;

    let midpoint_btn = Button::new("slider-midpoint")
        .small()
        .label("Set midpoint")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.slider {
                demo.single.update(cx, |s, cx| s.set_value(50., window, cx));
                demo.stepped
                    .update(cx, |s, cx| s.set_value(50., window, cx));
                demo.range
                    .update(cx, |s, cx| s.set_value(25.0..75.0, window, cx));
                demo.reverse
                    .update(cx, |s, cx| s.set_value(50., window, cx));
                demo.logarithmic
                    .update(cx, |s, cx| s.set_value(1.0, window, cx));
            }
            cx.notify();
        }));
    let reset_btn = Button::new("slider-reset")
        .small()
        .label("Reset")
        .on_click(cx.listener(|view, _, window, cx| {
            if let Some(demo) = &view.fields.slider {
                demo.single.update(cx, |s, cx| s.set_value(40., window, cx));
                demo.stepped
                    .update(cx, |s, cx| s.set_value(60., window, cx));
                demo.range
                    .update(cx, |s, cx| s.set_value(20.0..75.0, window, cx));
                demo.reverse
                    .update(cx, |s, cx| s.set_value(35., window, cx));
                demo.logarithmic
                    .update(cx, |s, cx| s.set_value(1.0, window, cx));
                for (entity, val) in demo.vertical.iter().zip([30., 65., 85.]) {
                    entity.update(cx, |s, cx| s.set_value(val, window, cx));
                }
            }
            cx.notify();
        }));

    let channels = div()
        .w_full()
        .min_w_0()
        .py(px(8.))
        .flex()
        .flex_wrap()
        .gap(px(28.))
        .children(
            ["Low", "Mid", "High"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div().h(px(120.)).child(
                                Slider::new(&demo.vertical[i])
                                    .vertical()
                                    .accessibility_label(format!("{label} channel")),
                            ),
                        )
                        .child(muted_note(format!("{label} {:.0}", vertical_vals[i]), cx))
                }),
        );

    let page = grid
        .page()
        .child(
            grid.section(
                "Horizontal",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Default",
                        slider_row(
                            Slider::new(&demo.single).accessibility_label("Default slider"),
                            format!("{single_val:.0}"),
                            cx,
                        ),
                    ),
                    grid.row(
                        "Stepped",
                        slider_row(
                            Slider::new(&demo.stepped).accessibility_label("Stepped slider"),
                            format!("{stepped_val:.0}"),
                            cx,
                        ),
                    ),
                    grid.row(
                        "Range",
                        slider_row(
                            Slider::new(&demo.range).accessibility_label("Range slider"),
                            format!("{:.0}–{:.0}", range_val.start(), range_val.end()),
                            cx,
                        ),
                    ),
                    grid.row(
                        "Reverse",
                        slider_row(
                            Slider::new(&demo.reverse)
                                .reverse()
                                .accessibility_label("Reversed slider"),
                            format!("{reverse_val:.0}%"),
                            cx,
                        ),
                    ),
                    grid.row(
                        "Logarithmic",
                        slider_row(
                            Slider::new(&demo.logarithmic).accessibility_label("Logarithmic scale"),
                            format!("{log_val:.2}x"),
                            cx,
                        ),
                    ),
                    grid.row(
                        "Actions",
                        action_bar([div().child(midpoint_btn), div().child(reset_btn)]),
                    ),
                ],
            ),
        )
        .child(grid.section("Vertical", [], view, cx, [grid.row("Channels", channels)]))
        .child(
            grid.section(
                "States",
                [],
                view,
                cx,
                [grid.row(
                    "Disabled",
                    slider_row(
                        Slider::new(&demo.disabled)
                            .disabled(true)
                            .accessibility_label("Disabled slider"),
                        "50".to_owned(),
                        cx,
                    ),
                )],
            ),
        );

    (
        format!(
            "Value {single_val:.0}  ·  Range {:.0}–{:.0}  ·  {changes} changes  ·  {releases} releases",
            range_val.start(),
            range_val.end()
        ),
        page,
    )
}

fn ensure_rating(view: &mut Comparison) {
    if view.fields.rating.is_some() {
        return;
    }
    view.fields.rating = Some(RatingDemo {
        default_value: 3,
        ten_value: 6,
        colored_value: 4,
        sizes: [2, 3, 4, 5],
        clicks: 0,
    });
}

fn rating_labeled(rating: Rating, label: impl Into<SharedString>) -> Rating {
    let _label = label.into();
    library!(rating.accessibility_label(_label), rating)
}

fn rating_warning(rating: Rating, cx: &Context<Comparison>) -> Rating {
    let _cx = cx;
    library!(
        rating.color(crate::ui::theme::Tone::Warning),
        rating.color(crate::ui::component::Theme::global(_cx).yellow)
    )
}

fn render_rating(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    ensure_rating(view);
    let demo = view
        .fields
        .rating
        .as_ref()
        .expect("rating demo initialized above");
    let default_value = demo.default_value;
    let ten_value = demo.ten_value;
    let colored_value = demo.colored_value;
    let sizes = demo.sizes;
    let clicks = demo.clicks;

    let default_row = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(rating_labeled(
            Rating::new("field-rating-default")
                .value(default_value)
                .max(5)
                .on_click(cx.listener(|view, value: &usize, _, cx| {
                    if let Some(demo) = view.fields.rating.as_mut() {
                        demo.default_value = *value;
                        demo.clicks += 1;
                    }
                    cx.notify();
                })),
            "Default rating",
        ))
        .child(muted_note(format!("{default_value} / 5"), cx))
        .when(default_value > 0, |row| {
            row.child(
                Button::new("rating-clear")
                    .ghost()
                    .xsmall()
                    .label("Clear")
                    .on_click(cx.listener(|view, _, _, cx| {
                        if let Some(demo) = view.fields.rating.as_mut() {
                            demo.default_value = 0;
                            demo.clicks += 1;
                        }
                        cx.notify();
                    })),
            )
        });

    let ten_row = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(rating_labeled(
            Rating::new("field-rating-ten")
                .value(ten_value)
                .max(10)
                .on_click(cx.listener(|view, value: &usize, _, cx| {
                    if let Some(demo) = view.fields.rating.as_mut() {
                        demo.ten_value = *value;
                        demo.clicks += 1;
                    }
                    cx.notify();
                })),
            "Ten-star rating",
        ))
        .child(muted_note(format!("{ten_value} / 10"), cx));

    let colored_row = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(rating_warning(
            rating_labeled(
                Rating::new("field-rating-warning")
                    .value(colored_value)
                    .max(5)
                    .on_click(cx.listener(|view, value: &usize, _, cx| {
                        if let Some(demo) = view.fields.rating.as_mut() {
                            demo.colored_value = *value;
                            demo.clicks += 1;
                        }
                        cx.notify();
                    })),
                "Warning-colored rating",
            ),
            cx,
        ))
        .child(muted_note(format!("{colored_value} / 5"), cx));

    let size_rows = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
        let current = sizes[i];
        grid.row(
            name,
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .child(rating_labeled(
                    Rating::new(format!("field-rating-size-{name}"))
                        .with_size(size)
                        .value(current)
                        .max(5)
                        .on_click(cx.listener(move |view, value: &usize, _, cx| {
                            if let Some(demo) = view.fields.rating.as_mut() {
                                demo.sizes[i] = *value;
                                demo.clicks += 1;
                            }
                            cx.notify();
                        })),
                    format!("{name} rating"),
                ))
                .child(muted_note(format!("{current} / 5"), cx)),
        )
    });

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [
                grid.row("Default", default_row),
                grid.row("Ten stars", ten_row),
                grid.row("Warning", colored_row),
            ],
        ))
        .child(grid.section("Sizes", [], view, cx, size_rows))
        .child(
            grid.section(
                "States",
                [],
                view,
                cx,
                [grid.row(
                    "Disabled",
                    rating_labeled(
                        Rating::new("field-rating-disabled")
                            .value(3)
                            .max(5)
                            .disabled(true),
                        "Disabled rating",
                    ),
                )],
            ),
        );

    let status = match clicks {
        0 => format!("Default {default_value} / 5  ·  Ten {ten_value} / 10"),
        1 => format!("Default {default_value} / 5  ·  1 click"),
        n => format!("Default {default_value} / 5  ·  {n} clicks"),
    };
    (status, page)
}

#[cfg(test)]
mod tests {
    use super::super::{PAGES, test_window};
    use crate::ui::component::ThemeMode;

    const SLUGS: [&str; 9] = [
        "input",
        "textarea",
        "editor",
        "number-input",
        "otp-input",
        "form",
        "questionnaire",
        "slider",
        "rating",
    ];

    fn select_slug(
        view: &crate::ui::Entity<super::Comparison>,
        window: &mut crate::ui::VisualTestContext,
        slug: &str,
    ) {
        let index = PAGES
            .iter()
            .position(|page| page.slug == slug)
            .expect("slug exists in PAGES");
        view.update_in(window, |view, window, cx| view.select(index, window, cx));
        window.run_until_parked();
    }

    #[test]
    fn renders_all_field_pages_and_preserves_state() {
        let (app, view, mut window) = test_window(Some(ThemeMode::Light));
        for slug in SLUGS {
            select_slug(&view, &mut window, slug);
        }
        // Mutate state across representative pages, switch away, and verify persistence.
        select_slug(&view, &mut window, "input");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view.fields.input.as_ref().expect("input initialized");
            demo.basic
                .update(cx, |s, cx| s.set_value("Persisted", window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "textarea");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view.fields.textarea.as_ref().expect("textarea initialized");
            demo.basic
                .update(cx, |s, cx| s.set_value("Kept note", window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "editor");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view.fields.editor.as_ref().expect("editor initialized");
            demo.rust_code
                .update(cx, |s, cx| s.set_value("let kept = 1;", window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "number-input");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view
                .fields
                .number_input
                .as_ref()
                .expect("number input initialized");
            demo.integer
                .update(cx, |s, cx| s.set_value("88", window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "otp-input");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view.fields.otp_input.as_ref().expect("otp initialized");
            demo.six
                .update(cx, |s, cx| s.set_value("654321", window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "questionnaire");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view
                .fields
                .questionnaire
                .as_ref()
                .expect("questionnaire initialized");
            demo.flow.update(cx, |s, cx| s.go_next(window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "slider");
        view.update_in(&mut window, |view, window, cx| {
            let demo = view.fields.slider.as_ref().expect("slider initialized");
            demo.single.update(cx, |s, cx| s.set_value(72., window, cx));
        });
        window.run_until_parked();

        select_slug(&view, &mut window, "rating");
        view.update_in(&mut window, |view, _, cx| {
            let demo = view.fields.rating.as_mut().expect("rating initialized");
            demo.default_value = 5;
            cx.notify();
        });
        window.run_until_parked();

        // Check narrow viewport rendering and verify state survives switching away and back.
        window.simulate_resize(crate::ui::size(crate::ui::px(390.), crate::ui::px(720.)));
        window.run_until_parked();
        select_slug(&view, &mut window, "form");
        select_slug(&view, &mut window, "button");
        select_slug(&view, &mut window, "input");
        view.read_with(&window, |view, cx| {
            assert_eq!(
                view.fields.input.as_ref().unwrap().basic.read(cx).value(),
                "Persisted"
            );
            assert_eq!(
                view.fields
                    .textarea
                    .as_ref()
                    .unwrap()
                    .basic
                    .read(cx)
                    .value(),
                "Kept note"
            );
            assert_eq!(
                view.fields
                    .editor
                    .as_ref()
                    .unwrap()
                    .rust_code
                    .read(cx)
                    .value(),
                "let kept = 1;"
            );
            assert_eq!(
                view.fields
                    .number_input
                    .as_ref()
                    .unwrap()
                    .integer
                    .read(cx)
                    .value(),
                "88"
            );
            assert_eq!(
                view.fields.otp_input.as_ref().unwrap().six.read(cx).value(),
                "654321"
            );
            assert_eq!(
                view.fields
                    .questionnaire
                    .as_ref()
                    .unwrap()
                    .flow
                    .read(cx)
                    .progress()
                    .current(),
                2
            );
            assert_eq!(
                view.fields
                    .slider
                    .as_ref()
                    .unwrap()
                    .single
                    .read(cx)
                    .value()
                    .start(),
                72.
            );
            assert_eq!(view.fields.rating.as_ref().unwrap().default_value, 5);
        });
        app.quit();
    }
}
