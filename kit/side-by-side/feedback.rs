//! Interactive comparison pages for feedback, data visualization, and status components.
use std::f32::consts::TAU;
use std::time::Duration;

use super::{Comparison, Grid, samples::cell};
use crate::ui::{
    App, AppContext as _, Context, Div, Entity, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled as _, Subscription, Window,
    assets::IconName as Symbol,
    base, bounce,
    component::{
        ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, Size,
        avatar::{Avatar, AvatarGroup},
        badge::Badge,
        button::{Button, ButtonVariants as _},
        chart::{
            AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, SankeyChart,
        },
        empty::{
            Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
            EmptyTitle,
        },
        plot::shape::{BarAlignment, SankeyLink},
        progress::{Progress, ProgressCircle},
        shimmer::{ShimmerStyle, ShimmerText},
        skeleton::Skeleton,
        speech::{
            AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechButton, SpeechError,
            SpeechEvent, SpeechIndicator, SpeechRecognizer, SpeechSink, SpeechState, SpeechStatus,
            SpeechWaveform,
        },
        spinner::Spinner,
    },
    div, ease_in_out, ease_out_quint, linear,
    prelude::FluentBuilder as _,
    px,
};

const SIZES: [(&str, Size); 4] = [
    ("XSmall", Size::XSmall),
    ("Small", Size::Small),
    ("Medium", Size::Medium),
    ("Large", Size::Large),
];

const MEMBERS: [&str; 8] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Alan Turing",
    "Margaret Hamilton",
    "Ken Thompson",
    "Barbara Liskov",
    "Donald Knuth",
    "Leslie Lamport",
];

const SPEECH_PHRASES: [&str; 2] = [
    "Simulated audio drives the indicator and waveform.",
    "No microphone or external service is used here.",
];

const SAMPLES_PER_WORD: usize = 3_200;

#[derive(Clone, Copy)]
enum SemanticTone {
    Accent,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy)]
struct MonthPoint {
    name: &'static str,
    primary: f64,
    secondary: f64,
    ohlc: [f64; 4],
}

const SERIES_A: [MonthPoint; 6] = [
    MonthPoint {
        name: "Jan",
        primary: 140.,
        secondary: 85.,
        ohlc: [42., 49., 39., 47.],
    },
    MonthPoint {
        name: "Feb",
        primary: 230.,
        secondary: 135.,
        ohlc: [47., 56., 45., 53.],
    },
    MonthPoint {
        name: "Mar",
        primary: 195.,
        secondary: 150.,
        ohlc: [53., 55., 44., 46.],
    },
    MonthPoint {
        name: "Apr",
        primary: 115.,
        secondary: 92.,
        ohlc: [46., 48., 38., 40.],
    },
    MonthPoint {
        name: "May",
        primary: 260.,
        secondary: 175.,
        ohlc: [40., 52., 39., 51.],
    },
    MonthPoint {
        name: "Jun",
        primary: 290.,
        secondary: 210.,
        ohlc: [51., 60., 49., 58.],
    },
];

const SERIES_B: [MonthPoint; 6] = [
    MonthPoint {
        name: "Jan",
        primary: 95.,
        secondary: 120.,
        ohlc: [36., 41., 34., 39.],
    },
    MonthPoint {
        name: "Feb",
        primary: 165.,
        secondary: 110.,
        ohlc: [39., 45., 37., 44.],
    },
    MonthPoint {
        name: "Mar",
        primary: 310.,
        secondary: 225.,
        ohlc: [44., 58., 43., 56.],
    },
    MonthPoint {
        name: "Apr",
        primary: 245.,
        secondary: 190.,
        ohlc: [56., 59., 48., 50.],
    },
    MonthPoint {
        name: "May",
        primary: 180.,
        secondary: 145.,
        ohlc: [50., 53., 42., 45.],
    },
    MonthPoint {
        name: "Jun",
        primary: 220.,
        secondary: 160.,
        ohlc: [45., 51., 44., 49.],
    },
];

const FLOW_NODES: [&str; 6] = ["Direct", "Search", "Referral", "Docs", "Demo", "Saved"];

const FLOW_LINKS_A: [(usize, usize, f64); 7] = [
    (0, 3, 42.),
    (0, 4, 28.),
    (1, 3, 55.),
    (1, 4, 18.),
    (2, 4, 30.),
    (3, 5, 62.),
    (4, 5, 48.),
];

const FLOW_LINKS_B: [(usize, usize, f64); 7] = [
    (0, 3, 25.),
    (0, 4, 46.),
    (1, 3, 38.),
    (1, 4, 34.),
    (2, 3, 22.),
    (3, 5, 58.),
    (4, 5, 64.),
];

pub(super) struct State {
    progress_value: f32,
    progress_loading: bool,
    circle_value: f32,
    circle_loading: bool,
    chart_dataset: usize,
    chart_curve: usize,
    chart_dots: bool,
    chart_horizontal_bars: bool,
    chart_donut: bool,
    chart_axes: bool,
    chart_replay: usize,
    speech_active: Option<Entity<SpeechState>>,
    speech_unavailable: Option<Entity<SpeechState>>,
    speech_transcript: String,
    speech_events: usize,
    speech_size: Size,
    _speech_subs: Vec<Subscription>,
    spinner_icon: usize,
    spinner_ease: usize,
    skeleton_loading: bool,
    shimmer_duration_secs: u64,
    shimmer_spread_ix: usize,
    shimmer_reverse: bool,
    shimmer_tone_ix: usize,
    shimmer_replay: usize,
    empty_items: Vec<&'static str>,
    empty_filter: usize,
    empty_notice: Option<&'static str>,
    badge_count: usize,
    badge_max: usize,
    badge_dot: bool,
    avatar_count: usize,
    avatar_limit: usize,
    avatar_ellipsis: bool,
    avatar_size: Size,
}

impl Default for State {
    fn default() -> Self {
        Self {
            progress_value: 45.,
            progress_loading: false,
            circle_value: 65.,
            circle_loading: false,
            chart_dataset: 0,
            chart_curve: 0,
            chart_dots: true,
            chart_horizontal_bars: false,
            chart_donut: true,
            chart_axes: true,
            chart_replay: 0,
            speech_active: None,
            speech_unavailable: None,
            speech_transcript: String::new(),
            speech_events: 0,
            speech_size: Size::Medium,
            _speech_subs: Vec::new(),
            spinner_icon: 0,
            spinner_ease: 0,
            skeleton_loading: true,
            shimmer_duration_secs: 2,
            shimmer_spread_ix: 1,
            shimmer_reverse: false,
            shimmer_tone_ix: 0,
            shimmer_replay: 0,
            empty_items: Vec::new(),
            empty_filter: 0,
            empty_notice: None,
            badge_count: 3,
            badge_max: 99,
            badge_dot: true,
            avatar_count: 6,
            avatar_limit: 4,
            avatar_ellipsis: false,
            avatar_size: Size::Medium,
        }
    }
}

pub(super) fn render(
    slug: &str,
    view: &mut Comparison,
    _window: &mut Window,
    cx: &mut Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    match slug {
        "progress" => render_progress(view, cx, grid),
        "progress-circle" => render_progress_circle(view, cx, grid),
        "chart" => render_chart(view, cx, grid),
        "speech" => render_speech(view, cx, grid),
        "spinner" => render_spinner(view, cx, grid),
        "skeleton" => render_skeleton(view, cx, grid),
        "shimmer" => render_shimmer(view, cx, grid),
        "empty" => render_empty(view, cx, grid),
        "badge" => render_badge(view, cx, grid),
        "avatar" => render_avatar(view, cx, grid),
        _ => (slug.to_owned(), grid.page()),
    }
}

fn clamp_percent(value: f32) -> f32 {
    value.clamp(0., 100.)
}

fn semantic_hsla(tone: SemanticTone, cx: &App) -> Hsla {
    library!(
        {
            use crate::ui::theme::Tone;
            let mapped = match tone {
                SemanticTone::Accent => Tone::Accent,
                SemanticTone::Success => Tone::Success,
                SemanticTone::Warning => Tone::Warning,
                SemanticTone::Error => Tone::Error,
            };
            cx.theme().tone(mapped)
        },
        {
            let theme = cx.theme();
            match tone {
                SemanticTone::Accent => theme.primary,
                SemanticTone::Success => theme.success,
                SemanticTone::Warning => theme.warning,
                SemanticTone::Error => theme.danger,
            }
        }
    )
}

fn chart_palette(cx: &App) -> [Hsla; 5] {
    library!(
        {
            let colors = crate::ui::plot::colors(cx.theme());
            [
                colors.chart_1,
                colors.chart_2,
                colors.chart_3,
                colors.chart_4,
                colors.chart_5,
            ]
        },
        {
            let theme = cx.theme();
            [
                theme.chart_1,
                theme.chart_2,
                theme.chart_3,
                theme.chart_4,
                theme.chart_5,
            ]
        }
    )
}

fn progress_with_tone(bar: Progress, tone: SemanticTone, _cx: &App) -> Progress {
    library!(
        {
            use crate::ui::theme::Tone;
            let mapped = match tone {
                SemanticTone::Accent => Tone::Accent,
                SemanticTone::Success => Tone::Success,
                SemanticTone::Warning => Tone::Warning,
                SemanticTone::Error => Tone::Error,
            };
            bar.color(mapped)
        },
        bar.color(semantic_hsla(tone, _cx))
    )
}

fn circle_with_tone(ring: ProgressCircle, tone: SemanticTone, _cx: &App) -> ProgressCircle {
    library!(
        {
            use crate::ui::theme::Tone;
            let mapped = match tone {
                SemanticTone::Accent => Tone::Accent,
                SemanticTone::Success => Tone::Success,
                SemanticTone::Warning => Tone::Warning,
                SemanticTone::Error => Tone::Error,
            };
            ring.color(mapped)
        },
        ring.color(semantic_hsla(tone, _cx))
    )
}

fn spinner_with_tone(spinner: Spinner, tone: SemanticTone, _cx: &App) -> Spinner {
    library!(
        {
            use crate::ui::theme::Tone;
            let mapped = match tone {
                SemanticTone::Accent => Tone::Accent,
                SemanticTone::Success => Tone::Success,
                SemanticTone::Warning => Tone::Warning,
                SemanticTone::Error => Tone::Error,
            };
            spinner.color(mapped)
        },
        spinner.color(semantic_hsla(tone, _cx))
    )
}

fn spinner_named(spinner: Spinner, _label: &'static str) -> Spinner {
    library!(spinner.accessibility_label(_label), spinner)
}

fn badge_with_tone(badge: Badge, tone: SemanticTone, _cx: &App) -> Badge {
    library!(
        {
            use crate::ui::theme::Fill;
            let mapped = match tone {
                SemanticTone::Accent => Fill::Accent,
                SemanticTone::Success => Fill::Success,
                SemanticTone::Warning => Fill::Warning,
                SemanticTone::Error => Fill::Error,
            };
            badge.color(mapped)
        },
        badge.color(semantic_hsla(tone, _cx))
    )
}

fn badge_named(badge: Badge, label: impl Into<SharedString>) -> Badge {
    library!(badge.accessibility_label(label), {
        let _ = label;
        badge
    })
}

fn skeleton_named(id: &'static str, label: &'static str) -> Skeleton {
    library!(Skeleton::new().id(id).accessibility_label(label), {
        let _ = (id, label);
        Skeleton::new()
    })
}

fn empty_title(text: &'static str) -> EmptyTitle {
    library!(
        EmptyTitle::new().accessibility_label(text).child(text),
        EmptyTitle::new().child(text)
    )
}

fn empty_description(text: &'static str) -> EmptyDescription {
    library!(
        EmptyDescription::new()
            .accessibility_label(text)
            .child(text),
        EmptyDescription::new().child(text)
    )
}

fn control_bar() -> Div {
    div().flex().flex_wrap().items_center().gap(px(6.))
}

fn muted_note(text: impl Into<SharedString>, cx: &App) -> Div {
    let muted = base::Theme::global(cx).tokens.colors.muted_foreground;
    div()
        .text_size(px(12.))
        .text_color(muted)
        .child(text.into())
}

fn chip_button(id: &'static str, label: &'static str, active: bool) -> Button {
    Button::new(id)
        .small()
        .outline()
        .label(label)
        .selected(active)
        .accessibility_label(label)
}

fn icon_action(id: &'static str, icon: Symbol, label: &'static str) -> Button {
    Button::new(id)
        .small()
        .outline()
        .icon(Icon::new(icon))
        .tooltip(label)
        .accessibility_label(label)
}

fn render_progress(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let value = view.feedback.progress_value;
    let loading = view.feedback.progress_loading;

    let controls = control_bar()
        .child(
            icon_action("progress-dec", Symbol::Minus, "Decrease progress by 10%").on_click(
                cx.listener(|view, _, _, cx| {
                    view.feedback.progress_loading = false;
                    view.feedback.progress_value =
                        clamp_percent(view.feedback.progress_value - 10.);
                    cx.notify();
                }),
            ),
        )
        .child(
            icon_action("progress-inc", Symbol::Plus, "Increase progress by 10%").on_click(
                cx.listener(|view, _, _, cx| {
                    view.feedback.progress_loading = false;
                    view.feedback.progress_value =
                        clamp_percent(view.feedback.progress_value + 10.);
                    cx.notify();
                }),
            ),
        )
        .children([0., 45., 75., 100.].into_iter().map(|preset| {
            let label = match preset as u32 {
                0 => "0%",
                45 => "45%",
                75 => "75%",
                _ => "100%",
            };
            let id = match preset as u32 {
                0 => "progress-preset-0",
                45 => "progress-preset-45",
                75 => "progress-preset-75",
                _ => "progress-preset-100",
            };
            chip_button(id, label, !loading && (value - preset).abs() < 0.5).on_click(cx.listener(
                move |view, _, _, cx| {
                    view.feedback.progress_loading = false;
                    view.feedback.progress_value = preset;
                    cx.notify();
                },
            ))
        }))
        .child(
            chip_button("progress-toggle-loading", "Indeterminate", loading).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.progress_loading = !view.feedback.progress_loading;
                    cx.notify();
                },
            )),
        );

    let live_bar = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_size(px(12.)).child("Task transfer"))
                .child(muted_note(
                    if loading {
                        "Working…".to_owned()
                    } else {
                        format!("{}%", value.round() as u32)
                    },
                    cx,
                )),
        )
        .child(
            Progress::new("progress-live")
                .accessibility_label("Task transfer progress")
                .value(value)
                .loading(loading),
        );

    let size_rows = [
        ("XSmall", "progress-size-xs", Size::XSmall),
        ("Small", "progress-size-sm", Size::Small),
        ("Medium", "progress-size-md", Size::Medium),
        ("Large", "progress-size-lg", Size::Large),
        ("14 px", "progress-size-14", Size::Size(px(14.))),
    ]
    .into_iter()
    .map(|(label, id, size)| {
        grid.row(
            label,
            div().w_full().child(
                Progress::new(id)
                    .accessibility_label(format!("{label} progress"))
                    .value(value)
                    .loading(loading)
                    .with_size(size),
            ),
        )
    });

    let tone_rows = [
        ("Default", "progress-tone-default", None),
        ("Accent", "progress-tone-accent", Some(SemanticTone::Accent)),
        (
            "Success",
            "progress-tone-success",
            Some(SemanticTone::Success),
        ),
        (
            "Warning",
            "progress-tone-warning",
            Some(SemanticTone::Warning),
        ),
        ("Error", "progress-tone-error", Some(SemanticTone::Error)),
    ]
    .into_iter()
    .map(|(label, id, tone)| {
        let mut bar = Progress::new(id)
            .accessibility_label(format!("{label} tone progress"))
            .value(value)
            .loading(loading);
        if let Some(tone) = tone {
            bar = progress_with_tone(bar, tone, cx);
        }
        grid.row(label, div().w_full().child(bar))
    });

    let state_rows = [
        ("Empty", "progress-state-empty", 0., false),
        ("Half", "progress-state-half", 50., false),
        ("Complete", "progress-state-done", 100., false),
        ("Loading", "progress-state-loading", 0., true),
    ]
    .into_iter()
    .map(|(label, id, preset, is_loading)| {
        grid.row(
            label,
            div().w_full().child(
                Progress::new(id)
                    .accessibility_label(format!("{label} reference progress"))
                    .value(preset)
                    .loading(is_loading),
            ),
        )
    });

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [grid.row("Controls", controls), grid.row("Live", live_bar)],
        ))
        .child(grid.section("Size", [], view, cx, size_rows))
        .child(grid.section("Tone", [], view, cx, tone_rows))
        .child(grid.section("Reference", [], view, cx, state_rows));

    let status = if loading {
        "Indeterminate".to_owned()
    } else {
        format!("{}% · 5 sizes", value.round() as u32)
    };
    (status, page)
}

fn render_progress_circle(
    view: &Comparison,
    cx: &Context<Comparison>,
    grid: Grid,
) -> (String, Div) {
    let value = view.feedback.circle_value;
    let loading = view.feedback.circle_loading;

    let controls = control_bar()
        .child(
            icon_action("circle-dec", Symbol::Minus, "Decrease circle by 15%").on_click(
                cx.listener(|view, _, _, cx| {
                    view.feedback.circle_loading = false;
                    view.feedback.circle_value = clamp_percent(view.feedback.circle_value - 15.);
                    cx.notify();
                }),
            ),
        )
        .child(
            icon_action("circle-inc", Symbol::Plus, "Increase circle by 15%").on_click(
                cx.listener(|view, _, _, cx| {
                    view.feedback.circle_loading = false;
                    view.feedback.circle_value = clamp_percent(view.feedback.circle_value + 15.);
                    cx.notify();
                }),
            ),
        )
        .children([0., 35., 65., 100.].into_iter().map(|preset| {
            let (id, label) = match preset as u32 {
                0 => ("circle-preset-0", "0%"),
                35 => ("circle-preset-35", "35%"),
                65 => ("circle-preset-65", "65%"),
                _ => ("circle-preset-100", "100%"),
            };
            chip_button(id, label, !loading && (value - preset).abs() < 0.5).on_click(cx.listener(
                move |view, _, _, cx| {
                    view.feedback.circle_loading = false;
                    view.feedback.circle_value = preset;
                    cx.notify();
                },
            ))
        }))
        .child(
            chip_button("circle-toggle-loading", "Loading", loading).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.circle_loading = !view.feedback.circle_loading;
                    cx.notify();
                },
            )),
        );

    let labeled = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .py(px(6.))
        .child(
            ProgressCircle::new("circle-labeled")
                .accessibility_label("Indexed progress")
                .value(value)
                .loading(loading)
                .size(px(64.))
                .when(!loading, |ring| {
                    ring.child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{}%", value.round() as u32)),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().font_weight(FontWeight::MEDIUM).child("Indexing"))
                .child(muted_note(
                    if loading {
                        "Scanning items…".to_owned()
                    } else {
                        format!("{}% finished", value.round() as u32)
                    },
                    cx,
                )),
        );

    let size_heads = ["XSmall", "Small", "Medium", "Large", "48 px"];
    let size_row = grid.matrix(
        "Ring",
        "circle-sizes",
        size_heads,
        [
            cell(
                ProgressCircle::new("circle-sz-xs")
                    .accessibility_label("Extra small circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::XSmall),
            ),
            cell(
                ProgressCircle::new("circle-sz-sm")
                    .accessibility_label("Small circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Small),
            ),
            cell(
                ProgressCircle::new("circle-sz-md")
                    .accessibility_label("Medium circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Medium),
            ),
            cell(
                ProgressCircle::new("circle-sz-lg")
                    .accessibility_label("Large circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Large),
            ),
            cell(
                ProgressCircle::new("circle-sz-48")
                    .accessibility_label("Custom 48px circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Size(px(48.))),
            ),
        ],
    );

    let tone_heads = ["Default", "Success", "Warning", "Error"];
    let tone_row = grid.matrix(
        "Tone",
        "circle-tones",
        tone_heads,
        [
            cell(
                ProgressCircle::new("circle-tone-default")
                    .accessibility_label("Default tone circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Large),
            ),
            cell(circle_with_tone(
                ProgressCircle::new("circle-tone-success")
                    .accessibility_label("Success tone circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Large),
                SemanticTone::Success,
                cx,
            )),
            cell(circle_with_tone(
                ProgressCircle::new("circle-tone-warning")
                    .accessibility_label("Warning tone circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Large),
                SemanticTone::Warning,
                cx,
            )),
            cell(circle_with_tone(
                ProgressCircle::new("circle-tone-error")
                    .accessibility_label("Error tone circle")
                    .value(value)
                    .loading(loading)
                    .with_size(Size::Large),
                SemanticTone::Error,
                cx,
            )),
        ],
    );

    let ref_heads = ["0%", "35%", "100%", "Loading"];
    let ref_row = grid.matrix(
        "State",
        "circle-states",
        ref_heads,
        [
            cell(
                ProgressCircle::new("circle-ref-0")
                    .accessibility_label("Zero percent circle")
                    .value(0.)
                    .with_size(Size::Large),
            ),
            cell(
                ProgressCircle::new("circle-ref-35")
                    .accessibility_label("Thirty five percent circle")
                    .value(35.)
                    .with_size(Size::Large),
            ),
            cell(
                ProgressCircle::new("circle-ref-100")
                    .accessibility_label("Complete circle")
                    .value(100.)
                    .with_size(Size::Large),
            ),
            cell(
                ProgressCircle::new("circle-ref-load")
                    .accessibility_label("Loading circle")
                    .loading(true)
                    .with_size(Size::Large),
            ),
        ],
    );

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [grid.row("Controls", controls), grid.row("Labeled", labeled)],
        ))
        .child(grid.section("Size", size_heads, view, cx, [size_row]))
        .child(grid.section("Tone", tone_heads, view, cx, [tone_row]))
        .child(grid.section("Reference", ref_heads, view, cx, [ref_row]));

    let status = if loading {
        "Loading".to_owned()
    } else {
        format!("{}%", value.round() as u32)
    };
    (status, page)
}

fn render_chart(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.feedback;
    let dataset = state.chart_dataset;
    let curve = state.chart_curve;
    let dots = state.chart_dots;
    let horizontal = state.chart_horizontal_bars;
    let donut = state.chart_donut;
    let axes = state.chart_axes;
    let replay = state.chart_replay;
    let appear = replay > 0;
    let data = if dataset == 0 { SERIES_A } else { SERIES_B };
    let flow_links = if dataset == 0 {
        FLOW_LINKS_A
    } else {
        FLOW_LINKS_B
    };
    let palette = chart_palette(cx);

    let data_controls = control_bar()
        .child(
            chip_button("chart-series-a", "Series A", dataset == 0).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.chart_dataset = 0;
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("chart-series-b", "Series B", dataset == 1).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.chart_dataset = 1;
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("chart-y-axis", "Value axis", axes).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.chart_axes = !view.feedback.chart_axes;
                    cx.notify();
                },
            )),
        )
        .child(
            Button::new("chart-replay")
                .small()
                .outline()
                .icon(Icon::new(Symbol::RotateCw))
                .label("Replay")
                .tooltip("Replay chart appear animation")
                .accessibility_label("Replay chart appear animation")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.chart_replay += 1;
                    cx.notify();
                })),
        );

    let style_controls = control_bar()
        .children(
            [
                ("chart-curve-natural", "Natural", 0usize),
                ("chart-curve-linear", "Linear", 1),
                ("chart-curve-step", "Step", 2),
            ]
            .into_iter()
            .map(|(id, label, ix)| {
                chip_button(id, label, curve == ix).on_click(cx.listener(move |view, _, _, cx| {
                    view.feedback.chart_curve = ix;
                    cx.notify();
                }))
            }),
        )
        .child(
            chip_button("chart-dots", "Dots", dots).on_click(cx.listener(|view, _, _, cx| {
                view.feedback.chart_dots = !view.feedback.chart_dots;
                cx.notify();
            })),
        )
        .child(
            chip_button("chart-horizontal", "Horizontal bar", horizontal).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.chart_horizontal_bars = !view.feedback.chart_horizontal_bars;
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("chart-donut", "Donut", donut).on_click(cx.listener(|view, _, _, cx| {
                view.feedback.chart_donut = !view.feedback.chart_donut;
                cx.notify();
            })),
        );

    let chart_box = |element: crate::ui::AnyElement| {
        div()
            .w_full()
            .min_w_0()
            .h(px(200.))
            .py(px(10.))
            .child(element)
    };

    let mut line = LineChart::new(data)
        .id("feedback-line-chart")
        .accessibility_label("Monthly line chart")
        .x(|point| point.name)
        .y(|point| point.primary)
        .name("Primary")
        .y_axis(axes)
        .appear(appear)
        .appear_key((dataset, replay));
    line = match curve {
        1 => line.linear(),
        2 => line.step_after(),
        _ => line.natural(),
    };
    if dots {
        line = line.dot();
    }

    let mut area = AreaChart::new(data)
        .id("feedback-area-chart")
        .accessibility_label("Monthly area chart")
        .x(|point| point.name)
        .y(|point| point.primary)
        .stroke(palette[0])
        .name("Primary")
        .y(|point| point.secondary)
        .stroke(palette[1])
        .name("Secondary")
        .y_axis(axes)
        .appear(appear)
        .appear_key((dataset, replay));
    area = match curve {
        1 => area.linear().linear(),
        2 => area.step_after().step_after(),
        _ => area.natural().natural(),
    };

    let bar = BarChart::new(data)
        .id("feedback-bar-chart")
        .accessibility_label("Monthly bar chart")
        .band(|point| point.name)
        .value(|point| point.primary)
        .label(|point| format!("{:.0}", point.primary))
        .name("Primary")
        .value_axis(axes)
        .alignment(if horizontal {
            BarAlignment::Left
        } else {
            BarAlignment::Bottom
        })
        .appear(appear)
        .appear_key((dataset, horizontal, replay));

    let pie_data: Vec<(usize, &'static str, f32)> = data
        .iter()
        .enumerate()
        .map(|(ix, point)| (ix, point.name, point.primary as f32))
        .collect();
    let pie = PieChart::new(pie_data)
        .id("feedback-pie-chart")
        .accessibility_label("Monthly share pie chart")
        .value(|(_, _, value)| *value)
        .color(move |(ix, _, _)| palette[ix % palette.len()])
        .label(|(_, name, _)| SharedString::from(*name))
        .inner_radius_ratio(if donut { 0.55 } else { 0. })
        .pad_angle(0.02)
        .appear(appear)
        .appear_key((dataset, donut, replay));

    let radar = RadarChart::new(data)
        .id("feedback-radar-chart")
        .accessibility_label("Monthly comparison radar chart")
        .value(|point| point.primary)
        .stroke(palette[0])
        .name("Primary")
        .value(|point| point.secondary)
        .stroke(palette[1])
        .name("Secondary")
        .label(|point| point.name)
        .appear(appear)
        .appear_key((dataset, replay));

    let candlestick = CandlestickChart::new(data)
        .id("feedback-candlestick-chart")
        .accessibility_label("Monthly range candlestick chart")
        .x(|point| point.name)
        .open(|point| point.ohlc[0])
        .high(|point| point.ohlc[1])
        .low(|point| point.ohlc[2])
        .close(|point| point.ohlc[3])
        .appear(appear)
        .appear_key((dataset, replay));

    let sankey_nodes: Vec<(usize, &'static str)> = FLOW_NODES.into_iter().enumerate().collect();
    let sankey_links: Vec<SankeyLink> = flow_links
        .into_iter()
        .map(|(source, target, value)| SankeyLink::new(source, target, value))
        .collect();
    let sankey = SankeyChart::new(sankey_nodes, sankey_links)
        .id("feedback-sankey-chart")
        .accessibility_label("Channel flow sankey chart")
        .node_label(|(_, name)| SharedString::from(*name))
        .node_color(move |(ix, _)| palette[ix % palette.len()])
        .appear(appear)
        .appear_key((dataset, replay));

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Data", data_controls),
                grid.row("Options", style_controls),
            ],
        ))
        .child(grid.section("Line", [], view, cx, [chart_box(line.into_any_element())]))
        .child(grid.section("Area", [], view, cx, [chart_box(area.into_any_element())]))
        .child(grid.section("Bar", [], view, cx, [chart_box(bar.into_any_element())]))
        .child(grid.section("Pie", [], view, cx, [chart_box(pie.into_any_element())]))
        .child(grid.section("Radar", [], view, cx, [chart_box(radar.into_any_element())]))
        .child(grid.section(
            "Candlestick",
            [],
            view,
            cx,
            [chart_box(candlestick.into_any_element())],
        ))
        .child(grid.section(
            "Sankey",
            [],
            view,
            cx,
            [chart_box(sankey.into_any_element())],
        ));

    let dataset_name = if dataset == 0 { "Series A" } else { "Series B" };
    let curve_name = match curve {
        1 => "Linear",
        2 => "Step",
        _ => "Natural",
    };
    (format!("7 charts · {dataset_name} · {curve_name}"), page)
}

/// Purely local, deterministic synthetic audio source for visual waveform demos.
/// Never accesses hardware microphones or external services.
struct SyntheticAudio;

impl AudioInput for SyntheticAudio {
    fn start(
        &self,
        format: AudioFormat,
        sink: AudioSink,
        cx: &mut App,
    ) -> Result<Subscription, SpeechError> {
        let step =
            (format.sample_rate() as usize * 80 / 1000).max(1) * usize::from(format.channels());
        let task = cx.spawn(async move |cx| {
            for beat in 0u32.. {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let samples = synthetic_audio_frame(beat, step);
                cx.update(|cx| sink.push(samples, cx));
            }
        });
        Ok(Subscription::new(move || drop(task)))
    }
}

fn synthetic_audio_frame(beat: u32, len: usize) -> Vec<i16> {
    let envelope = 0.1 + 0.55 * ((beat as f32 * 0.42).sin() * 0.5 + 0.5);
    (0..len)
        .map(|ix| ((ix as f32 / 36. * TAU).sin() * envelope * f32::from(i16::MAX)) as i16)
        .collect()
}

/// Purely local scripted recognizer that never leaves the process.
struct ScriptedRecognizer;

impl SpeechRecognizer for ScriptedRecognizer {
    fn start(
        &self,
        sink: SpeechSink,
        cx: &mut App,
    ) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        sink.ready(cx);
        Ok(Box::new(ScriptedSession {
            sink,
            phrase_ix: 0,
            word_ix: 0,
            samples: 0,
        }))
    }
}

struct ScriptedSession {
    sink: SpeechSink,
    phrase_ix: usize,
    word_ix: usize,
    samples: usize,
}

impl ScriptedSession {
    fn current_text(&self) -> Option<String> {
        let phrase = SPEECH_PHRASES.get(self.phrase_ix)?;
        if self.word_ix == 0 {
            return None;
        }
        let joined = phrase
            .split(' ')
            .take(self.word_ix)
            .collect::<Vec<_>>()
            .join(" ");
        if self.phrase_ix > 0 {
            Some(format!(" {joined}"))
        } else {
            Some(joined)
        }
    }

    fn advance_word(&mut self, cx: &mut App) {
        let Some(phrase) = SPEECH_PHRASES.get(self.phrase_ix) else {
            return;
        };
        self.word_ix += 1;
        let total = phrase.split(' ').count();
        if self.word_ix < total {
            if let Some(text) = self.current_text() {
                self.sink.hypothesis(text, cx);
            }
        } else {
            self.commit_phrase(cx);
        }
    }

    fn commit_phrase(&mut self, cx: &mut App) {
        if let Some(text) = self.current_text() {
            self.sink.phrase(text, cx);
        }
        self.phrase_ix += 1;
        self.word_ix = 0;
    }
}

impl RecognitionSession for ScriptedSession {
    fn push_audio(&mut self, samples: &[i16], cx: &mut App) {
        self.samples += samples.len();
        while self.samples >= SAMPLES_PER_WORD {
            self.samples -= SAMPLES_PER_WORD;
            self.advance_word(cx);
        }
    }

    fn finish(&mut self, cx: &mut App) {
        self.commit_phrase(cx);
        self.sink.finish(cx);
    }
}

fn ensure_speech_entities(
    view: &mut Comparison,
    cx: &mut Context<Comparison>,
) -> (Entity<SpeechState>, Entity<SpeechState>) {
    if view.feedback.speech_active.is_none() {
        let active = cx.new(|cx| {
            SpeechState::new(cx)
                .system_fallback(false)
                .recognizer(ScriptedRecognizer)
                .input(SyntheticAudio)
        });
        let observe = cx.observe(&active, |_, _, cx| cx.notify());
        let subscribe = cx.subscribe(&active, |view, _, event: &SpeechEvent, cx| {
            view.feedback.speech_events += 1;
            match event {
                SpeechEvent::Started => view.feedback.speech_transcript.clear(),
                SpeechEvent::Partial(text) | SpeechEvent::Final(text) => {
                    view.feedback.speech_transcript = text.to_string();
                }
                SpeechEvent::Cancelled => view.feedback.speech_transcript.clear(),
                SpeechEvent::Error(err) => view.feedback.speech_transcript = err.to_string(),
            }
            cx.notify();
        });
        view.feedback._speech_subs.push(observe);
        view.feedback._speech_subs.push(subscribe);
        view.feedback.speech_active = Some(active);
    }
    if view.feedback.speech_unavailable.is_none() {
        let unavailable = cx.new(|cx| SpeechState::new(cx).system_fallback(false));
        view.feedback.speech_unavailable = Some(unavailable);
    }
    (
        view.feedback
            .speech_active
            .clone()
            .expect("speech_active initialized above"),
        view.feedback
            .speech_unavailable
            .clone()
            .expect("speech_unavailable initialized above"),
    )
}

fn render_speech(view: &mut Comparison, cx: &mut Context<Comparison>, grid: Grid) -> (String, Div) {
    let (active, unavailable) = ensure_speech_entities(view, cx);
    let speech_size = view.feedback.speech_size;
    let status = active.read(cx).status();
    let capturing = status.is_capturing();
    let transcript = if view.feedback.speech_transcript.is_empty() {
        active.read(cx).transcript().to_string()
    } else {
        view.feedback.speech_transcript.clone()
    };

    let controls = control_bar()
        .child(SpeechButton::new(&active).with_size(speech_size))
        .child(
            Button::new("speech-toggle")
                .small()
                .outline()
                .label(if capturing { "Stop" } else { "Simulate" })
                .accessibility_label(if capturing {
                    "Stop simulated speech"
                } else {
                    "Start simulated speech"
                })
                .on_click({
                    let active = active.clone();
                    cx.listener(move |_, _, _, cx| {
                        active.update(cx, |state, cx| {
                            if state.status() != SpeechStatus::Stopping {
                                state.toggle(cx);
                            }
                        });
                    })
                }),
        )
        .child(
            Button::new("speech-cancel")
                .small()
                .outline()
                .label("Cancel")
                .disabled(!status.is_active())
                .accessibility_label("Cancel simulated speech")
                .on_click({
                    let active = active.clone();
                    cx.listener(move |_, _, _, cx| {
                        active.update(cx, |state, cx| state.cancel(cx));
                    })
                }),
        )
        .child(
            Button::new("speech-clear")
                .small()
                .outline()
                .label("Clear")
                .disabled(transcript.is_empty())
                .accessibility_label("Clear transcript")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.speech_transcript.clear();
                    cx.notify();
                })),
        );

    let size_picker = control_bar().children(SIZES.into_iter().map(|(label, size)| {
        let id = match size {
            Size::XSmall => "speech-size-xs",
            Size::Small => "speech-size-sm",
            Size::Medium => "speech-size-md",
            _ => "speech-size-lg",
        };
        chip_button(id, label, speech_size == size).on_click(cx.listener(move |view, _, _, cx| {
            view.feedback.speech_size = size;
            cx.notify();
        }))
    }));

    let bars_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(
            SpeechWaveform::new(&active)
                .w(px(140.))
                .with_size(speech_size),
        )
        .child(muted_note(format!("Status: {status:?}"), cx));

    let liquid_row = div()
        .w_full()
        .min_w_0()
        .py(px(6.))
        .child(SpeechWaveform::new(&active).liquid().w_full().large());

    let transcript_box = div().w_full().py(px(4.)).child(if transcript.is_empty() {
        muted_note(
            "Press Simulate or the mic button to drive synthetic levels.",
            cx,
        )
    } else {
        div().text_size(px(13.)).child(transcript)
    });

    let size_heads = SIZES.map(|(label, _)| label);
    let indicator_row = grid.matrix(
        "Indicator",
        "speech-indicators",
        size_heads,
        SIZES.map(|(_, size)| {
            let side = match size {
                Size::XSmall => 18.,
                Size::Small => 22.,
                Size::Medium => 26.,
                _ => 32.,
            };
            cell(
                div()
                    .size(px(side))
                    .child(SpeechIndicator::new(&active).with_size(size)),
            )
        }),
    );

    let waveform_sizes = grid.matrix(
        "Bars",
        "speech-waveforms",
        size_heads,
        SIZES.map(|(_, size)| cell(SpeechWaveform::new(&active).w(px(56.)).with_size(size))),
    );

    let state_heads = ["Disabled", "Unavailable"];
    let states_row = grid.matrix(
        "Button",
        "speech-states",
        state_heads,
        [
            cell(SpeechButton::new(&active).disabled(true)),
            cell(SpeechButton::new(&unavailable).show_when_unsupported(true)),
        ],
    );

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [
                grid.row("Controls", controls),
                grid.row("Size", size_picker),
                grid.row("Bars", bars_row),
                grid.row("Liquid", liquid_row),
                grid.row("Transcript", transcript_box),
            ],
        ))
        .child(grid.section("Indicator", size_heads, view, cx, [indicator_row]))
        .child(grid.section("Waveform", size_heads, view, cx, [waveform_sizes]))
        .child(grid.section("States", state_heads, view, cx, [states_row]));

    (
        format!("{status:?} · {} events", view.feedback.speech_events),
        page,
    )
}

fn build_spinner(icon_ix: usize, ease_ix: usize, size: Size, label: &'static str) -> Spinner {
    let icon = if icon_ix == 1 {
        Symbol::LoaderCircle
    } else {
        Symbol::Loader
    };
    let spinner = spinner_named(Spinner::new().with_size(size).icon(icon), label);
    match ease_ix {
        1 => spinner.ease(linear),
        2 => spinner.ease(bounce(ease_in_out)),
        3 => spinner.ease(ease_out_quint()),
        _ => spinner,
    }
}

fn render_spinner(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let icon_ix = view.feedback.spinner_icon;
    let ease_ix = view.feedback.spinner_ease;

    let glyph_controls = control_bar()
        .child(
            chip_button("spinner-icon-loader", "Loader", icon_ix == 0).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.spinner_icon = 0;
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("spinner-icon-circle", "Circle", icon_ix == 1).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.spinner_icon = 1;
                    cx.notify();
                },
            )),
        );

    let ease_controls = control_bar().children(
        [
            ("spinner-ease-default", "Default", 0usize),
            ("spinner-ease-linear", "Linear", 1),
            ("spinner-ease-bounce", "Bounce", 2),
            ("spinner-ease-quint", "Quint", 3),
        ]
        .into_iter()
        .map(|(id, label, ix)| {
            chip_button(id, label, ease_ix == ix).on_click(cx.listener(move |view, _, _, cx| {
                view.feedback.spinner_ease = ix;
                cx.notify();
            }))
        }),
    );

    let size_heads = ["XSmall", "Small", "Medium", "Large", "40 px"];
    let size_row = grid.matrix(
        "Size",
        "spinner-sizes",
        size_heads,
        [
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::XSmall,
                "Extra small spinner",
            )),
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::Small,
                "Small spinner",
            )),
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::Medium,
                "Medium spinner",
            )),
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::Large,
                "Large spinner",
            )),
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::Size(px(40.)),
                "40px spinner",
            )),
        ],
    );

    let tone_heads = ["Default", "Accent", "Success", "Warning", "Error"];
    let tone_row = grid.matrix(
        "Tone",
        "spinner-tones",
        tone_heads,
        [
            cell(build_spinner(
                icon_ix,
                ease_ix,
                Size::Large,
                "Default spinner",
            )),
            cell(spinner_with_tone(
                build_spinner(icon_ix, ease_ix, Size::Large, "Accent spinner"),
                SemanticTone::Accent,
                cx,
            )),
            cell(spinner_with_tone(
                build_spinner(icon_ix, ease_ix, Size::Large, "Success spinner"),
                SemanticTone::Success,
                cx,
            )),
            cell(spinner_with_tone(
                build_spinner(icon_ix, ease_ix, Size::Large, "Warning spinner"),
                SemanticTone::Warning,
                cx,
            )),
            cell(spinner_with_tone(
                build_spinner(icon_ix, ease_ix, Size::Large, "Error spinner"),
                SemanticTone::Error,
                cx,
            )),
        ],
    );

    let curve_heads = ["Default", "Linear", "Bounce", "Quint"];
    let curve_row = grid.matrix(
        "Curve",
        "spinner-curves",
        curve_heads,
        [
            cell(build_spinner(icon_ix, 0, Size::Large, "Default easing")),
            cell(build_spinner(icon_ix, 1, Size::Large, "Linear easing")),
            cell(build_spinner(icon_ix, 2, Size::Large, "Bounce easing")),
            cell(build_spinner(icon_ix, 3, Size::Large, "Quint easing")),
        ],
    );

    let page = grid
        .page()
        .child(grid.section(
            "Controls",
            [],
            view,
            cx,
            [
                grid.row("Glyph", glyph_controls),
                grid.row("Easing", ease_controls),
            ],
        ))
        .child(grid.section("Size", size_heads, view, cx, [size_row]))
        .child(grid.section("Tone", tone_heads, view, cx, [tone_row]))
        .child(grid.section("Curves", curve_heads, view, cx, [curve_row]));

    let glyph = if icon_ix == 1 { "Circle" } else { "Loader" };
    let ease = match ease_ix {
        1 => "Linear",
        2 => "Bounce",
        3 => "Quint",
        _ => "Default",
    };
    (format!("{glyph} · {ease}"), page)
}

fn render_skeleton(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let loading = view.feedback.skeleton_loading;
    let border = base::Theme::global(cx).tokens.colors.border;

    let toggle = control_bar()
        .child(
            chip_button("skeleton-state-loading", "Loading", loading).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.skeleton_loading = true;
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("skeleton-state-loaded", "Loaded", !loading).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.skeleton_loading = false;
                    cx.notify();
                },
            )),
        );

    let profile = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.))
        .py(px(8.))
        .map(|row| {
            if loading {
                row.child(
                    div()
                        .size(px(40.))
                        .flex_none()
                        .child(skeleton_named("skel-avatar", "Loading avatar").size(px(40.))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.))
                        .child(
                            div()
                                .w_full()
                                .max_w(px(200.))
                                .h(px(14.))
                                .child(skeleton_named("skel-name", "Loading name").h(px(14.))),
                        )
                        .child(
                            div()
                                .w_full()
                                .max_w(px(140.))
                                .h(px(12.))
                                .child(skeleton_named("skel-role", "Loading role").h(px(12.))),
                        ),
                )
            } else {
                row.child(Avatar::new().name("Ada Lovelace").with_size(Size::Large))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(div().font_weight(FontWeight::MEDIUM).child("Ada Lovelace"))
                            .child(muted_note("Systems engineer · Active", cx)),
                    )
            }
        });

    let card = div()
        .w_full()
        .max_w(px(360.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(12.))
        .border_1()
        .border_color(border)
        .map(|box_| {
            if loading {
                box_.child(
                    div()
                        .w_full()
                        .h(px(108.))
                        .child(skeleton_named("skel-media", "Loading preview").h(px(108.))),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(14.))
                        .child(skeleton_named("skel-card-title", "Loading title").h(px(14.))),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(px(220.))
                        .h(px(12.))
                        .child(skeleton_named("skel-card-copy", "Loading summary").h(px(12.))),
                )
            } else {
                box_.child(
                    div()
                        .w_full()
                        .h(px(108.))
                        .border_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(muted_note("Loaded media preview", cx)),
                )
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Release summary"),
                )
                .child(muted_note("All checks passed across three targets.", cx))
            }
        });

    let line_shape = div()
        .w_full()
        .h(px(14.))
        .child(skeleton_named("skel-shape-line", "Line placeholder").h(px(14.)));
    let square_shape = div()
        .size(px(44.))
        .child(skeleton_named("skel-shape-square", "Square placeholder").size(px(44.)));
    let dimmed_shape = div().w_full().h(px(14.)).child(library!(
        Skeleton::new()
            .id("skel-shape-dim")
            .accessibility_label("Dimmed placeholder")
            .still()
            .h(px(14.)),
        Skeleton::new().secondary().h(px(14.))
    ));

    let page = grid
        .page()
        .child(grid.section("State", [], view, cx, [grid.row("Display", toggle)]))
        .child(grid.section("Profile", [], view, cx, [grid.row("User", profile)]))
        .child(grid.section(
            "Card",
            [],
            view,
            cx,
            [div().w_full().py(px(10.)).child(card)],
        ))
        .child(grid.section(
            "Shapes",
            [],
            view,
            cx,
            [
                grid.row("Line", line_shape),
                grid.row("Square", square_shape),
                grid.row("Subtle", dimmed_shape),
            ],
        ));

    let status = if loading {
        "Loading placeholders".to_owned()
    } else {
        "Loaded content".to_owned()
    };
    (status, page)
}

fn render_shimmer(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let state = &view.feedback;
    let duration_secs = state.shimmer_duration_secs;
    let spread_ix = state.shimmer_spread_ix;
    let reverse = state.shimmer_reverse;
    let tone_ix = state.shimmer_tone_ix;
    let replay = state.shimmer_replay;
    let muted = base::Theme::global(cx).tokens.colors.muted_foreground;

    let mut style = ShimmerStyle::new()
        .duration(Duration::from_secs(duration_secs))
        .reverse(reverse);
    style = match spread_ix {
        0 => style.spread(0.12),
        2 => style.spread(0.60),
        3 => style.spread(px(48.)),
        _ => style.spread(0.30),
    };
    style = match tone_ix {
        1 => style.highlight_color(semantic_hsla(SemanticTone::Accent, cx)),
        2 => style.highlight_color(semantic_hsla(SemanticTone::Success, cx)),
        3 => style.highlight_color(semantic_hsla(SemanticTone::Warning, cx)),
        _ => style,
    };

    let speed_bar = control_bar().children([1u64, 2, 4].into_iter().map(|secs| {
        let (id, label) = match secs {
            1 => ("shimmer-dur-1", "1 s"),
            2 => ("shimmer-dur-2", "2 s"),
            _ => ("shimmer-dur-4", "4 s"),
        };
        chip_button(id, label, duration_secs == secs).on_click(cx.listener(
            move |view, _, _, cx| {
                view.feedback.shimmer_duration_secs = secs;
                cx.notify();
            },
        ))
    }));

    let spread_bar = control_bar().children(
        [
            ("shimmer-spread-0", "0.12", 0usize),
            ("shimmer-spread-1", "0.30", 1),
            ("shimmer-spread-2", "0.60", 2),
            ("shimmer-spread-3", "48 px", 3),
        ]
        .into_iter()
        .map(|(id, label, ix)| {
            chip_button(id, label, spread_ix == ix).on_click(cx.listener(move |view, _, _, cx| {
                view.feedback.shimmer_spread_ix = ix;
                cx.notify();
            }))
        }),
    );

    let tone_bar = control_bar()
        .children(
            [
                ("shimmer-tone-0", "Auto", 0usize),
                ("shimmer-tone-1", "Accent", 1),
                ("shimmer-tone-2", "Success", 2),
                ("shimmer-tone-3", "Warning", 3),
            ]
            .into_iter()
            .map(|(id, label, ix)| {
                chip_button(id, label, tone_ix == ix).on_click(cx.listener(
                    move |view, _, _, cx| {
                        view.feedback.shimmer_tone_ix = ix;
                        cx.notify();
                    },
                ))
            }),
        )
        .child(
            chip_button("shimmer-reverse", "Reverse", reverse).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.shimmer_reverse = !view.feedback.shimmer_reverse;
                    cx.notify();
                },
            )),
        );

    let live_key =
        (duration_secs as usize) * 64 + spread_ix * 16 + usize::from(reverse) * 8 + tone_ix;
    let live_preview = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .py(px(6.))
        .child(
            ShimmerText::new("Preparing workspace snapshot…")
                .id(("shimmer-live-main", live_key))
                .with_shimmer_style(style),
        )
        .child(
            ShimmerText::new("Shared style across sibling status lines")
                .id(("shimmer-live-sub", live_key))
                .with_shimmer_style(style)
                .text_size(px(12.))
                .text_color(muted),
        );

    let oneshot = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .child(
            ShimmerText::new("Single sweep completes and stops")
                .id(("shimmer-oneshot", replay))
                .once(true),
        )
        .child(
            Button::new("shimmer-replay")
                .small()
                .outline()
                .icon(Icon::new(Symbol::RotateCw))
                .label("Replay")
                .tooltip("Replay single sweep")
                .accessibility_label("Replay single sweep")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.shimmer_replay += 1;
                    cx.notify();
                })),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [
                grid.row("Duration", speed_bar),
                grid.row("Spread", spread_bar),
                grid.row("Tone", tone_bar),
                grid.row("Preview", live_preview),
            ],
        ))
        .child(grid.section("One-shot", [], view, cx, [grid.row("Sweep", oneshot)]))
        .child(
            grid.section(
                "Presets",
                [],
                view,
                cx,
                [
                    grid.row(
                        "Default",
                        ShimmerText::new("Thinking…").id("shimmer-preset-default"),
                    ),
                    grid.row(
                        "Muted",
                        ShimmerText::new("Searching index…")
                            .id("shimmer-preset-muted")
                            .text_size(px(12.))
                            .text_color(muted),
                    ),
                    grid.row(
                        "Large",
                        ShimmerText::new("Generating summary…")
                            .id("shimmer-preset-large")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
                    grid.row(
                        "Wrapping",
                        div().w_full().max_w(px(230.)).child(
                            ShimmerText::new(
                                "Long status text wraps cleanly inside narrow containers.",
                            )
                            .id("shimmer-preset-wrap"),
                        ),
                    ),
                ],
            ),
        );

    let spread_label = match spread_ix {
        0 => "0.12",
        2 => "0.60",
        3 => "48px",
        _ => "0.30",
    };
    let dir = if reverse { "Reverse" } else { "Forward" };
    (format!("{duration_secs}s · {spread_label} · {dir}"), page)
}

fn render_empty(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let items = &view.feedback.empty_items;
    let filter = view.feedback.empty_filter;
    let notice = view.feedback.empty_notice;
    let border = base::Theme::global(cx).tokens.colors.border;

    let interactive_panel = div().w_full().py(px(10.)).child(if items.is_empty() {
        Empty::new()
            .border_1()
            .header(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(Icon::new(Symbol::Folder)),
                    )
                    .title(empty_title("No items yet"))
                    .description(empty_description(
                        "Create your first item or load sample entries.",
                    )),
            )
            .content(
                EmptyContent::new()
                    .child(
                        Button::new("empty-create-item")
                            .primary()
                            .small()
                            .icon(Icon::new(Symbol::Plus))
                            .label("Create item")
                            .accessibility_label("Create item")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.feedback.empty_items.push("Untitled item");
                                view.feedback.empty_notice = Some("Created item");
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("empty-load-samples")
                            .outline()
                            .small()
                            .label("Load samples")
                            .accessibility_label("Load sample items")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.feedback.empty_items =
                                    vec!["Draft spec", "Icon set", "Layout check"];
                                view.feedback.empty_notice = Some("Loaded 3 items");
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .border_1()
            .border_color(border)
            .children(items.iter().map(|item| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Icon::new(Symbol::Folder).small())
                    .child(*item)
            }))
            .child(
                control_bar()
                    .child(
                        Button::new("empty-add-more")
                            .small()
                            .outline()
                            .icon(Icon::new(Symbol::Plus))
                            .label("Add item")
                            .accessibility_label("Add another item")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.feedback.empty_items.push("Additional item");
                                view.feedback.empty_notice = Some("Added item");
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("empty-clear-items")
                            .small()
                            .outline()
                            .label("Clear all")
                            .accessibility_label("Clear all items")
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.feedback.empty_items.clear();
                                view.feedback.empty_notice = Some("Cleared items");
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    });

    let filter_bar = control_bar().children(
        [
            ("empty-filter-archived", "Archived (0)", 0usize),
            ("empty-filter-active", "Active (2)", 1),
            ("empty-filter-all", "All (3)", 2),
        ]
        .into_iter()
        .map(|(id, label, ix)| {
            chip_button(id, label, filter == ix).on_click(cx.listener(move |view, _, _, cx| {
                view.feedback.empty_filter = ix;
                cx.notify();
            }))
        }),
    );

    let filter_body = div().w_full().py(px(10.)).child(if filter == 0 {
        Empty::new()
            .border_1()
            .header(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(Icon::new(Symbol::Search)),
                    )
                    .title(empty_title("No archived items"))
                    .description(empty_description(
                        "Switch filters to view active or all entries.",
                    )),
            )
            .content(
                EmptyContent::new().child(
                    Button::new("empty-reset-filter")
                        .small()
                        .outline()
                        .label("Show all")
                        .accessibility_label("Show all items")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.feedback.empty_filter = 2;
                            view.feedback.empty_notice = Some("Filter reset");
                            cx.notify();
                        })),
                ),
            )
            .into_any_element()
    } else {
        let visible: &[&str] = if filter == 1 {
            &["Core tokens", "Grid layout"]
        } else {
            &["Core tokens", "Grid layout", "Release notes"]
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(12.))
            .border_1()
            .border_color(border)
            .children(visible.iter().map(|entry| div().child(*entry)))
            .into_any_element()
    });

    let avatar_empty = div().w_full().py(px(10.)).child(
        Empty::new()
            .border_1()
            .header(
                EmptyHeader::new()
                    .media(
                        EmptyMedia::new().child(
                            AvatarGroup::new()
                                .child(Avatar::new().name("Ada Lovelace"))
                                .child(Avatar::new().name("Grace Hopper"))
                                .child(Avatar::new().name("Alan Turing")),
                        ),
                    )
                    .title(empty_title("No collaborators"))
                    .description(empty_description("Invite members to share this space.")),
            )
            .content(
                EmptyContent::new().child(
                    Button::new("empty-invite")
                        .small()
                        .outline()
                        .icon(Icon::new(Symbol::Plus))
                        .label("Invite")
                        .accessibility_label("Invite collaborators")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.feedback.empty_notice = Some("Invite action clicked");
                            cx.notify();
                        })),
                ),
            ),
    );

    let minimal_empty = div().w_full().py(px(10.)).child(
        Empty::new().header(
            EmptyHeader::new()
                .title(empty_title("No recent activity"))
                .description(empty_description("Updates will appear here as work runs.")),
        ),
    );

    let compact_empty = div().w_full().max_w(px(300.)).py(px(10.)).child(
        Empty::new()
            .border_1()
            .p(px(16.))
            .items_start()
            .text_left()
            .header(
                EmptyHeader::new()
                    .items_start()
                    .media(
                        EmptyMedia::new()
                            .with_variant(EmptyMediaVariant::Icon)
                            .child(Icon::new(Symbol::Inbox)),
                    )
                    .title(empty_title("Inbox is clear"))
                    .description(empty_description(
                        "Leading-aligned empty states wrap cleanly inside narrow side panels.",
                    )),
            )
            .content(
                EmptyContent::new().items_start().child(
                    Button::new("empty-refresh")
                        .small()
                        .outline()
                        .icon(Icon::new(Symbol::RotateCw))
                        .label("Refresh")
                        .accessibility_label("Refresh inbox")
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.feedback.empty_notice = Some("Checked for updates");
                            cx.notify();
                        })),
                ),
            ),
    );

    let page = grid
        .page()
        .child(grid.section("Interactive", [], view, cx, [interactive_panel]))
        .child(grid.section(
            "Filter",
            [],
            view,
            cx,
            [grid.row("Scope", filter_bar), filter_body],
        ))
        .child(grid.section("Avatar media", [], view, cx, [avatar_empty]))
        .child(grid.section("Minimal", [], view, cx, [minimal_empty]))
        .child(grid.section("Leading", [], view, cx, [compact_empty]));

    let status = match notice {
        Some(msg) => format!("{} items · {msg}", items.len()),
        None => format!("{} items", items.len()),
    };
    (status, page)
}

fn render_badge(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let count = view.feedback.badge_count;
    let max = view.feedback.badge_max;
    let dot = view.feedback.badge_dot;

    let controls = control_bar()
        .child(
            icon_action("badge-dec", Symbol::Minus, "Decrease badge count").on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.badge_count = view.feedback.badge_count.saturating_sub(1);
                    cx.notify();
                },
            )),
        )
        .child(
            icon_action("badge-inc", Symbol::Plus, "Increase badge count").on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.badge_count = view.feedback.badge_count.saturating_add(1);
                    cx.notify();
                },
            )),
        )
        .child(
            Button::new("badge-add-10")
                .small()
                .outline()
                .label("+10")
                .accessibility_label("Add ten to badge count")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.badge_count = view.feedback.badge_count.saturating_add(10);
                    cx.notify();
                })),
        )
        .child(
            Button::new("badge-zero")
                .small()
                .outline()
                .label("0")
                .accessibility_label("Reset badge count to zero")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.badge_count = 0;
                    cx.notify();
                })),
        )
        .child(
            chip_button("badge-max-toggle", "Max 9", max == 9).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.badge_max = if view.feedback.badge_max == 9 { 99 } else { 9 };
                    cx.notify();
                },
            )),
        )
        .child(
            chip_button("badge-dot-toggle", "Dot", dot).on_click(cx.listener(|view, _, _, cx| {
                view.feedback.badge_dot = !view.feedback.badge_dot;
                cx.notify();
            })),
        );

    let live = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(24.))
        .py(px(8.))
        .child(
            badge_named(
                Badge::new().count(count).max(max),
                format!("{count} notifications"),
            )
            .child(Icon::new(Symbol::Bell).with_size(Size::Medium)),
        )
        .child(
            badge_named(
                Badge::new().count(count).max(max),
                format!("{count} unread"),
            )
            .child(Avatar::new().name("Ada Lovelace")),
        )
        .child(if dot {
            badge_named(Badge::new().dot(), "Unread dot")
                .child(Icon::new(Symbol::Inbox).with_size(Size::Medium))
        } else {
            Badge::new()
                .count(0)
                .child(Icon::new(Symbol::Inbox).with_size(Size::Medium))
        });

    let type_heads = ["Count", "Overflow", "Dot", "Icon", "Zero"];
    let types_row = grid.matrix(
        "Kind",
        "badge-types",
        type_heads,
        [
            cell(
                badge_named(Badge::new().count(3), "3 items")
                    .child(Avatar::new().name("Ada Lovelace")),
            ),
            cell(
                badge_named(Badge::new().count(128).max(99), "128 items")
                    .child(Avatar::new().name("Grace Hopper")),
            ),
            cell(
                badge_named(Badge::new().dot(), "Active status")
                    .child(Avatar::new().name("Alan Turing")),
            ),
            cell(
                badge_named(
                    badge_with_tone(Badge::new().icon(Symbol::Check), SemanticTone::Success, cx),
                    "Verified",
                )
                .child(Avatar::new().name("Ken Thompson")),
            ),
            cell(
                Badge::new()
                    .count(0)
                    .child(Avatar::new().name("Donald Knuth")),
            ),
        ],
    );

    let size_heads = SIZES.map(|(label, _)| label);
    let sizes_row = grid.matrix(
        "Size",
        "badge-sizes",
        size_heads,
        std::array::from_fn(|ix| {
            let (label, size) = SIZES[ix];
            cell(
                badge_named(
                    Badge::new().count(count.max(5)).max(max).with_size(size),
                    format!("{label} badge"),
                )
                .child(Avatar::new().name(MEMBERS[ix]).with_size(size)),
            )
        }),
    );

    let tone_heads = ["Error", "Accent", "Success", "Warning"];
    let tones_row = grid.matrix(
        "Tone",
        "badge-tones",
        tone_heads,
        [
            cell(
                badge_named(
                    badge_with_tone(Badge::new().count(4), SemanticTone::Error, cx),
                    "4 errors",
                )
                .child(Avatar::new().name("Ada Lovelace")),
            ),
            cell(
                badge_named(
                    badge_with_tone(Badge::new().count(8), SemanticTone::Accent, cx),
                    "8 updates",
                )
                .child(Avatar::new().name("Grace Hopper")),
            ),
            cell(
                badge_named(
                    badge_with_tone(Badge::new().dot(), SemanticTone::Success, cx),
                    "Online",
                )
                .child(Avatar::new().name("Alan Turing")),
            ),
            cell(
                badge_named(
                    badge_with_tone(Badge::new().icon(Symbol::Star), SemanticTone::Warning, cx),
                    "Featured",
                )
                .child(Avatar::new().name("Barbara Liskov")),
            ),
        ],
    );

    let nested = div()
        .flex()
        .items_center()
        .gap(px(24.))
        .py(px(8.))
        .child(
            badge_named(Badge::new().count(count.max(2)).max(max), "Unread messages").child(
                badge_named(
                    badge_with_tone(Badge::new().icon(Symbol::Check), SemanticTone::Success, cx),
                    "Verified",
                )
                .child(Avatar::new().name("Ada Lovelace").large()),
            ),
        )
        .child(
            badge_named(
                badge_with_tone(Badge::new().dot(), SemanticTone::Accent, cx),
                "New activity",
            )
            .child(
                badge_named(
                    badge_with_tone(Badge::new().icon(Symbol::Star), SemanticTone::Warning, cx),
                    "Starred",
                )
                .child(Avatar::new().name("Grace Hopper").large()),
            ),
        );

    let page = grid
        .page()
        .child(grid.section(
            "Interactive",
            [],
            view,
            cx,
            [grid.row("Controls", controls), grid.row("Live", live)],
        ))
        .child(grid.section("Types", type_heads, view, cx, [types_row]))
        .child(grid.section("Size", size_heads, view, cx, [sizes_row]))
        .child(grid.section("Tone", tone_heads, view, cx, [tones_row]))
        .child(grid.section("Nested", [], view, cx, [grid.row("Combined", nested)]));

    (
        format!(
            "Count {count} (max {max}) · Dot {}",
            if dot { "on" } else { "off" }
        ),
        page,
    )
}

fn render_avatar(view: &Comparison, cx: &Context<Comparison>, grid: Grid) -> (String, Div) {
    let count = view.feedback.avatar_count;
    let limit = view.feedback.avatar_limit;
    let ellipsis = view.feedback.avatar_ellipsis;
    let group_size = view.feedback.avatar_size;
    let border = base::Theme::global(cx).tokens.colors.foreground;

    let size_heads = ["XSmall", "Small", "Medium", "Large", "56 px"];
    let size_row = grid.matrix(
        "Initials",
        "avatar-sizes",
        size_heads,
        [
            cell(Avatar::new().name(MEMBERS[0]).with_size(Size::XSmall)),
            cell(Avatar::new().name(MEMBERS[1]).with_size(Size::Small)),
            cell(Avatar::new().name(MEMBERS[2]).with_size(Size::Medium)),
            cell(Avatar::new().name(MEMBERS[3]).with_size(Size::Large)),
            cell(Avatar::new().name(MEMBERS[4]).with_size(px(56.))),
        ],
    );

    let fallback_heads = ["Two words", "One word", "Default icon", "Custom icon"];
    let fallback_row = grid.matrix(
        "Fallback",
        "avatar-fallbacks",
        fallback_heads,
        [
            cell(Avatar::new().name("Grace Hopper")),
            cell(Avatar::new().name("Turing")),
            cell(div().id("avatar-fallback-default").child(Avatar::new())),
            cell(
                div()
                    .id("avatar-fallback-building")
                    .child(Avatar::new().placeholder(Symbol::Building2)),
            ),
        ],
    );

    let group_controls = control_bar()
        .child(
            icon_action(
                "avatar-dec-members",
                Symbol::Minus,
                "Remove member from group",
            )
            .on_click(cx.listener(|view, _, _, cx| {
                view.feedback.avatar_count = (view.feedback.avatar_count.saturating_sub(1)).max(1);
                cx.notify();
            })),
        )
        .child(
            icon_action("avatar-inc-members", Symbol::Plus, "Add member to group").on_click(
                cx.listener(|view, _, _, cx| {
                    view.feedback.avatar_count =
                        (view.feedback.avatar_count + 1).min(MEMBERS.len());
                    cx.notify();
                }),
            ),
        )
        .child(
            Button::new("avatar-dec-limit")
                .small()
                .outline()
                .label("Limit -")
                .accessibility_label("Decrease visible avatar limit")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.avatar_limit =
                        view.feedback.avatar_limit.saturating_sub(1).max(1);
                    cx.notify();
                })),
        )
        .child(
            Button::new("avatar-inc-limit")
                .small()
                .outline()
                .label("Limit +")
                .accessibility_label("Increase visible avatar limit")
                .on_click(cx.listener(|view, _, _, cx| {
                    view.feedback.avatar_limit =
                        (view.feedback.avatar_limit + 1).min(MEMBERS.len());
                    cx.notify();
                })),
        )
        .child(
            chip_button("avatar-ellipsis", "Ellipsis", ellipsis).on_click(cx.listener(
                |view, _, _, cx| {
                    view.feedback.avatar_ellipsis = !view.feedback.avatar_ellipsis;
                    cx.notify();
                },
            )),
        )
        .children(
            [
                ("avatar-grp-sm", "S", Size::Small),
                ("avatar-grp-md", "M", Size::Medium),
                ("avatar-grp-lg", "L", Size::Large),
            ]
            .into_iter()
            .map(|(id, label, size)| {
                chip_button(id, label, group_size == size).on_click(cx.listener(
                    move |view, _, _, cx| {
                        view.feedback.avatar_size = size;
                        cx.notify();
                    },
                ))
            }),
        );

    let mut group = AvatarGroup::new()
        .with_size(group_size)
        .limit(limit)
        .children(
            MEMBERS[..count]
                .iter()
                .map(|name| Avatar::new().name(*name)),
        );
    if ellipsis {
        group = group.ellipsis();
    }

    let style_heads = ["Rounded", "Bordered"];
    let style_row = grid.matrix(
        "Style",
        "avatar-styles",
        style_heads,
        [
            cell(
                Avatar::new()
                    .name("Margaret Hamilton")
                    .with_size(px(48.))
                    .rounded(px(12.)),
            ),
            cell(
                Avatar::new()
                    .name("Barbara Liskov")
                    .with_size(px(48.))
                    .border_2()
                    .border_color(border),
            ),
        ],
    );

    let page = grid
        .page()
        .child(grid.section("Size", size_heads, view, cx, [size_row]))
        .child(grid.section("Fallback", fallback_heads, view, cx, [fallback_row]))
        .child(grid.section(
            "Group",
            [],
            view,
            cx,
            [
                grid.row("Controls", group_controls),
                grid.row("Members", div().py(px(6.)).child(group)),
            ],
        ))
        .child(grid.section("Style", style_heads, view, cx, [style_row]));

    (
        format!(
            "{count} members · limit {limit}{}",
            if ellipsis { " · ellipsis" } else { "" }
        ),
        page,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_and_clamping() {
        let state = State::default();
        assert_eq!(state.progress_value, 45.);
        assert_eq!(state.circle_value, 65.);
        assert_eq!(state.badge_count, 3);
        assert_eq!(state.badge_max, 99);
        assert_eq!(state.avatar_count, 6);
        assert_eq!(state.avatar_limit, 4);
        assert_eq!(clamp_percent(-10.), 0.);
        assert_eq!(clamp_percent(125.), 100.);
        assert_eq!(clamp_percent(42.5), 42.5);
    }

    #[test]
    fn synthetic_audio_frame_has_requested_length() {
        let frame = synthetic_audio_frame(3, 128);
        assert_eq!(frame.len(), 128);
        assert!(frame.iter().any(|&sample| sample != 0));
    }
}
