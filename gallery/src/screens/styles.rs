//! A live comparison. Both panels read the same channels, and only the one
//! on the right takes the chosen sheet. The controls outside keep the app's theme.

mod editor;

use std::sync::LazyLock;

use saseon::a11y::static_text;
use saseon::alert::Alert;
use saseon::board::{Board, BoardVariant, Cell, Join, Piece, PieceVariant};
use saseon::button::{Button, ButtonVariants as _};
use saseon::description_list::DescriptionList;
use saseon::draw::Chamfer;
use saseon::icon::IconName;
use saseon::lamp::{Lamp, LampState};
use saseon::list::ListItem;
use saseon::meter::Meter;
use saseon::motion::PageSlide;
use saseon::plate::Plate;
use saseon::readout::Readout;
use saseon::space::Space;
use saseon::status_bar::StatusBar;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::styles::{
    ButtonStyle, Corner, Corners, Instruments, PlateStyle, Preset, ReadoutStyle, StyleSheet,
};
use saseon::switch::Switch;
use saseon::text::Step;
use saseon::theme::{Fill, Scheme, Theme, ThemeMode, Tone, in_mode, in_scheme, palettes, shadcn};
use saseon::{ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _};
use saseon::{
    AnyView, App, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

const CHANNELS: [&str; 3] = ["Input", "Mix", "Out"];
const START: [u8; 3] = [40, 65, 85];
const PRESETS: [(&str, Option<Preset>); 6] = [
    ("Industrial", Some(Preset::Industrial)),
    ("Minimal", Some(Preset::Minimal)),
    ("Fluent", Some(Preset::Fluent)),
    ("Brutalist", Some(Preset::Brutalist)),
    ("Custom", None),
    ("Neural", Some(Preset::Neural)),
];
const PALETTES: [(&str, &Scheme); 3] = [
    ("Saseon", &Scheme::SASEON),
    ("Silseon", &Scheme::SILSEON),
    ("Gwangseon", &Scheme::GWANGSEON),
];

fn imported(css: &str) -> Result<Scheme, String> {
    shadcn::import(
        &Scheme::new("shadcn", palettes::EMERALD, palettes::COOL_GREY),
        css,
    )
}

// Parse once. An invalid file is reported in the selector and the other choices keep working.
pub(crate) static EXTERNAL: LazyLock<Result<Scheme, String>> = LazyLock::new(|| {
    #[cfg(not(any(test, target_os = "ios", target_family = "wasm")))]
    if let Some(path) = std::env::var_os("SASEON_THEME_CSS") {
        return std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|css| imported(&css));
    }
    imported(include_str!("emerald.css"))
});

/// One of the styles the gallery can show or install across a whole screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Choice(usize);

impl Choice {
    pub(crate) fn named(name: &str) -> Option<Self> {
        PRESETS
            .iter()
            .position(|(label, _)| label.eq_ignore_ascii_case(name))
            .map(Self)
    }

    pub(crate) fn sheet(self) -> StyleSheet {
        PRESETS[self.0].1.map_or_else(custom, Preset::sheet)
    }
}

pub(crate) fn view(preset: Option<Choice>, cx: &mut App) -> AnyView {
    cx.new(|_| Styles::new(preset.unwrap_or_default())).into()
}

/// The fifth style is supplied entirely by the gallery, as a client app would supply one.
fn custom() -> StyleSheet {
    StyleSheet::default()
        .corners(Corners::Cut)
        .primary(
            ButtonStyle::default()
                .fill(Fill::Plate)
                .hover(Fill::Accent)
                .pressed(Fill::Panel2)
                .corner(Corner::Cut(Chamfer::Row))
                .label(Step::Value)
                .icon(Space::Margin)
                .gap(Space::Gap),
        )
        .plate(PlateStyle::default().padding(Space::Section))
        .readout(
            ReadoutStyle::default()
                .label(Step::Strong)
                .value(Step::Banner)
                .unit(Step::Value),
        )
        .instruments(
            Instruments::default()
                .board(BoardVariant::Dots)
                .meter(Tone::Signal)
                .lamp(Step::Value),
        )
        .large_rows(true)
}

enum Tools {
    Closed,
    Choices,
    Css(editor::Editor),
}

struct Styles {
    initial: Choice,
    preset: Choice,
    palette: Option<&'static Scheme>,
    tools: Tools,
    scroll: ScrollHandle,
    mode: Option<ThemeMode>,
    compare: bool,
    compact: bool,
    channel: usize,
    levels: [u8; 3],
    live: bool,
}

impl Styles {
    fn new(initial: Choice) -> Self {
        Self {
            initial,
            preset: initial,
            palette: None,
            tools: Tools::Closed,
            scroll: ScrollHandle::new(),
            mode: None,
            compare: true,
            compact: false,
            channel: 1,
            levels: START,
            live: true,
        }
    }

    fn header(&self, narrow: bool, cx: &Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let options = matches!(self.tools, Tools::Choices);
        let reset = if narrow {
            Button::icon_only("styles-reset", IconName::Refresh, "Reset")
        } else {
            Button::new("styles-reset")
                .icon(IconName::Refresh)
                .label("Reset")
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .flex_wrap()
            .pad_x(if narrow { Space::Gap } else { Space::Section })
            .pad_y(Space::Gap)
            .gap_by(Space::Near)
            .rule(Side::Bottom, Tone::Hair, &theme)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .when(narrow, saseon::Styled::w_full)
                    .child(static_text(
                        "styles-title",
                        "Styles",
                        div()
                            .step(if narrow { Step::Heading } else { Step::Sign })
                            .child("Styles"),
                    ))
                    .when(narrow, |row| {
                        row.child(
                            Button::new("styles-options")
                                .label(if options { "Done" } else { "Options" })
                                .aria_expanded(options)
                                .on_click(cx.listener(move |page, _, _, cx| {
                                    page.tools = if options {
                                        Tools::Closed
                                    } else {
                                        Tools::Choices
                                    };
                                    page.scroll.set_offset(saseon::Point::default());
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .when(narrow, |row| row.w_full().justify_between())
                    .gap_by(if narrow { Space::Near } else { Space::Inset })
                    .child(self.editor_button(cx).compact())
                    .child(
                        Switch::new("styles-compare")
                            .label("Compare")
                            .checked(self.compare)
                            .on_click(cx.listener(|page, checked: &bool, _, cx| {
                                page.compare = *checked;
                                cx.notify();
                            })),
                    )
                    .child(reset.on_click(cx.listener(|page, _, _, cx| {
                        *page = Self::new(page.initial);
                        cx.notify();
                    }))),
            )
    }

    fn controls(&self, cx: &Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let selected = self.palette.unwrap_or(theme.scheme());
        let caption = |id: &'static str, text: &'static str| {
            static_text(
                id,
                text,
                div().step(Step::Mono).tone(Tone::Muted, &theme).child(text),
            )
        };
        let modes = PRESETS.iter().enumerate().map(|(index, (label, _))| {
            ListItem::new(format!("preset-{index}"))
                .title(*label)
                .selected(Choice(index) == self.preset)
                .on_click(cx.listener(move |page, _, _, cx| {
                    page.preset = Choice(index);
                    cx.notify();
                }))
        });
        let palettes = PALETTES
            .into_iter()
            .map(|(label, scheme)| (label, Some(scheme)))
            .chain([("shadcn", EXTERNAL.as_ref().ok())])
            .enumerate()
            .map(|(index, (label, scheme))| {
                ListItem::new(format!("palette-{index}"))
                    .title(label)
                    .selected(scheme == Some(selected))
                    .disabled(scheme.is_none())
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.palette = scheme;
                        cx.notify();
                    }))
            });
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Inset)
            .child(caption("preset-label", "Preset"))
            .child(div().flex().flex_col().children(modes))
            .child(caption("palette-label", "Colour scheme"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .children(palettes)
                    .children(Self::saved_palettes(selected, cx)),
            )
            .when_some(EXTERNAL.as_ref().err(), |body, error| {
                body.child(Alert::error("theme-error", format!("Theme file: {error}")))
            })
            .child(
                Switch::new("styles-dark")
                    .label("Dark preview")
                    .checked(self.mode.unwrap_or(theme.mode()).is_dark())
                    .on_click(cx.listener(|page, checked: &bool, _, cx| {
                        page.mode = Some(if *checked {
                            ThemeMode::Dark
                        } else {
                            ThemeMode::Light
                        });
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("styles-compact")
                    .label("Compact numbers")
                    .checked(self.compact)
                    .on_click(cx.listener(|page, checked: &bool, _, cx| {
                        page.compact = *checked;
                        cx.notify();
                    })),
            )
    }

    fn board(&self, id: &'static str, cx: &Context<Self>) -> Board {
        let pieces = CHANNELS.iter().enumerate().map(|(index, name)| {
            let variant = if !self.live {
                PieceVariant::Offline
            } else if index == 0 {
                PieceVariant::Accent
            } else {
                PieceVariant::Default
            };
            let piece = Piece::new(format!("{id}-channel-{index}"), *name)
                .accessibility_label(format!("{name}, {} percent", self.levels[index]))
                .with_variant(variant)
                .stand(true)
                .selected(self.channel == index)
                .on_click(cx.listener(move |page, _, _, cx| {
                    page.channel = index;
                    cx.notify();
                }));
            (Cell::new(index as u16, 0), piece)
        });
        Board::new(format!("{id}-path"), 3, 1)
            .accessibility_label("Signal path")
            .joins([0, 1].map(|i| Join::right(Cell::new(i, 0)).live(self.live)))
            .pieces(pieces)
    }

    fn level(&self, id: &'static str, cx: &Context<Self>) -> impl IntoElement {
        let level = self.levels[self.channel];
        let readout = Readout::new(format!("{id}-readout"))
            .label(format!("{} level", CHANNELS[self.channel]))
            .value(level.to_string())
            .widest("100")
            .unit("%");
        let reading = if self.compact && id == "preview" {
            StyleSheet::default().readout(ReadoutStyle::default().value(Step::Value))
        } else {
            StyleSheet::default()
        };
        Plate::new(
            format!("{id}-plate"),
            if self.live {
                Fill::Accent
            } else {
                Fill::Panel2
            },
        )
        .accessibility_label("Level control")
        .gap_by(Space::Inset)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_by(Space::Near)
                .child(reading.scope(readout))
                .child(
                    Button::panel_key(
                        format!("{id}-power"),
                        IconName::Power,
                        if self.live { "Turn off" } else { "Turn on" },
                    )
                    .large()
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.live = !page.live;
                        cx.notify();
                    })),
                ),
        )
        .child(
            Meter::new(format!("{id}-meter"))
                .accessibility_label("Signal level")
                .value(if self.live { f32::from(level) } else { 0. })
                .value_text(if self.live {
                    format!("{level}%")
                } else {
                    "Off".into()
                })
                .limit(80.),
        )
    }

    fn adjust(&self, id: &'static str, cx: &Context<Self>) -> impl IntoElement {
        let level = self.levels[self.channel];
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap_by(Space::Near)
            .child(
                Button::new(format!("{id}-less"))
                    .label("− 5")
                    .accessibility_label("Decrease level by five")
                    .disabled(!self.live || level == 0)
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.levels[page.channel] = page.levels[page.channel].saturating_sub(5);
                        cx.notify();
                    })),
            )
            .child(
                Button::new(format!("{id}-more"))
                    .label("+ 5")
                    .accessibility_label("Increase level by five")
                    .disabled(!self.live || level == 100)
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.levels[page.channel] = (page.levels[page.channel] + 5).min(100);
                        cx.notify();
                    })),
            )
            .child(
                Button::new(format!("{id}-restore"))
                    .label("Reset level")
                    .primary()
                    .icon(IconName::Refresh)
                    .appearance(ButtonStyle::default().gap(Space::Near))
                    .disabled(!self.live)
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.levels[page.channel] = START[page.channel];
                        cx.notify();
                    })),
            )
    }
}

impl Styles {
    fn sample(
        &self,
        preview: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let outer = *cx.theme();
        let (id, title, sheet, scheme, mode) = if preview {
            (
                "preview",
                PRESETS[self.preset.0].0,
                self.preset.sheet(),
                self.palette.unwrap_or(outer.scheme()),
                self.mode.unwrap_or(outer.mode()),
            )
        } else {
            (
                "reference",
                "Default",
                StyleSheet::default(),
                outer.scheme(),
                outer.mode(),
            )
        };
        let theme = Theme::new(scheme, mode);
        let content = |title: &'static str, cx: &Context<Self>| {
            let level = self.levels[self.channel];
            let (lamp, state) = if !self.live {
                (LampState::Off, "Off")
            } else if level > 80 {
                (LampState::Failed, "Above limit")
            } else {
                (LampState::On, "Live")
            };
            let header = div()
                .flex()
                .items_center()
                .justify_between()
                .gap_by(Space::Near)
                .child(static_text(
                    format!("{id}-title"),
                    title,
                    div().step(Step::Heading).child(title),
                ))
                .child(Lamp::new(format!("{id}-lamp"), lamp, state));
            div()
                .flex()
                .flex_col()
                .gap_by(Space::Inset)
                .pad(Space::Inset)
                .child(header)
                .child(self.level(id, cx))
                .child(self.adjust(id, cx))
                .child(self.board(id, cx))
                .child(
                    DescriptionList::strip()
                        .item("Input", format!("{}%", self.levels[0]), 1)
                        .item("Mix", format!("{}%", self.levels[1]), 1)
                        .item("Out", format!("{}%", self.levels[2]), 1),
                )
        };
        let body = content(title, cx);
        let body = if preview {
            let mut slide =
                PageSlide::new("preset-slide", self.preset.0, saseon::Axis::Vertical, body)
                    .fit_content()
                    .paired(window, cx);
            if let Some(old) = slide.previous_index() {
                slide = slide.outgoing(Choice(old).sheet().scope(content(PRESETS[old].0, cx)));
            }
            slide.into_any_element()
        } else {
            body.into_any_element()
        };
        let status = format!("{} · {}", Self::palette_name(scheme, cx), mode.name());
        let sample = div()
            .id(id)
            .flex_1()
            .flex_basis(px(320.))
            .min_w_0()
            .flex()
            .flex_col()
            .justify_between()
            .fill(Fill::Panel, &theme)
            .rule(Side::Around, Tone::Hair, &theme)
            .child(body)
            .child(StatusBar::new().left(static_text(
                format!("{id}-scheme"),
                status.clone(),
                div().step(Step::Mono).child(status),
            )));
        in_mode(mode, in_scheme(scheme, sheet.scope(sample)))
    }
}

impl Render for Styles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let narrow = window.viewport_size().width < px(700.);
        let area = div()
            .flex()
            .flex_wrap()
            .items_stretch()
            .gap_by(Space::Inset)
            .when(self.compare && !narrow, |row| {
                row.child(self.sample(false, window, cx))
            })
            .child(self.sample(true, window, cx))
            .when(self.compare && narrow, |row| {
                row.child(self.sample(false, window, cx))
            });
        let previews = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_by(Space::Inset)
            .pad(Space::Inset)
            .map(|column| match &self.tools {
                Tools::Css(editor) => column.child(editor.panel(cx)),
                _ => column,
            })
            .child(static_text(
                "styles-help",
                "Select a channel to adjust its level.",
                div()
                    .step(Step::Body)
                    .tone(Tone::Ink, &theme)
                    .child("Select a channel to adjust its level."),
            ))
            .child(area);
        let choices = div()
            .flex_none()
            .fill(Fill::Panel, &theme)
            .when(!narrow, |column| {
                column.w(px(212.)).rule(Side::Right, Tone::Hair, &theme)
            })
            .child(self.controls(cx));
        let screen = div()
            .id("styles-screen")
            .flex()
            .flex_col()
            .size_full()
            .step(Step::Body)
            .fill(Fill::Panel, &theme)
            .child(self.header(narrow, cx))
            .child(
                div()
                    .id("styles-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .fill(Fill::Ground, &theme)
                    .child(div().flex().min_h_full().map(|body| {
                        if narrow && matches!(self.tools, Tools::Choices) {
                            body.flex_col().child(choices)
                        } else if narrow {
                            body.child(previews)
                        } else {
                            body.child(choices).child(previews)
                        }
                    })),
            );
        // The gallery itself may have been opened with a preset.
        StyleSheet::default().isolated(screen)
    }
}

#[cfg(test)]
mod tests {
    use saseon::test::{self, a11y_tree};
    use saseon::{Entity, Modifiers, TestAppContext, VisualTestContext, size};

    use super::*;

    fn open(cx: &mut TestAppContext, width: f32) -> (Entity<Styles>, VisualTestContext) {
        cx.update(|app| app.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (page, window) = test::open(cx, |_, _| Styles::new(Choice::default()));
        window.simulate_resize(size(px(width), px(780.)));
        window.run_until_parked();
        (page, window)
    }

    fn click(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect(id).center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    #[saseon::test]
    fn both_previews_share_channel_and_level_but_keep_their_own_styles(cx: &mut TestAppContext) {
        let (page, mut window) = open(cx, 1200.);
        click(&mut window, "preview-channel-0");
        click(&mut window, "reference-more");
        assert_eq!(page.read_with(&window, |page, _| page.levels), [45, 65, 85]);
        let both = a11y_tree(&mut window);
        assert_eq!(both.matches("Input level, 45 %").count(), 2, "{both}");
        click(&mut window, "preview-restore");
        assert_eq!(page.read_with(&window, |page, _| page.levels), START);
        click(&mut window, "preview-power");
        click(&mut window, "reference-less");
        assert!(!page.read_with(&window, |page, _| page.live));
        assert_eq!(page.read_with(&window, |page, _| page.levels), START);
        click(&mut window, "styles-reset");
        assert!(page.read_with(&window, |page, _| page.live));
    }

    #[saseon::test]
    fn each_preset_and_external_palette_can_be_chosen_from_the_window(cx: &mut TestAppContext) {
        let (page, mut window) = open(cx, 1200.);
        let first = window.debug_bounds("reference-plate");
        for (index, id) in [
            "preset-1", "preset-2", "preset-3", "preset-4", "preset-5", "preset-0",
        ]
        .into_iter()
        .enumerate()
        {
            click(&mut window, id);
            assert_eq!(
                page.read_with(&window, |page, _| page.preset),
                Choice((index + 1) % PRESETS.len()),
                "{id}"
            );
            assert_eq!(first, window.debug_bounds("reference-plate"));
        }
        click(&mut window, "palette-3");
        let both = a11y_tree(&mut window);
        assert!(both.contains("shadcn · light"), "{both}");
        assert!(both.contains("saseon · light"), "{both}");
        assert_eq!(
            window.update(|_, cx| *cx.theme()),
            Theme::new(&Scheme::SASEON, ThemeMode::Light)
        );
        assert_eq!(
            window.update(|_, cx| StyleSheet::current(cx)),
            StyleSheet::default()
        );
    }

    #[saseon::test]
    fn changing_the_preset_moves_only_the_preview(cx: &mut TestAppContext) {
        use saseon::test::TestWindowExt;
        let (_, mut window) = open(cx, 1200.);
        let reference = window.debug_bounds("reference-plate");
        let panel = |window: &mut VisualTestContext| {
            window
                .debug_bounds("preset-slide-page")
                .expect("preview")
                .top()
        };
        let start = panel(&mut window);
        click(&mut window, "preset-1");
        assert!(panel(&mut window) > start);
        assert_eq!(window.debug_bounds("reference-plate"), reference);
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(350));
        window.update(TestWindowExt::render_frame);
        window.run_until_parked();
        assert_eq!(panel(&mut window), start);
        assert_eq!(window.debug_bounds("reference-plate"), reference);
    }

    #[saseon::test]
    fn pasted_colours_are_local_reusable_and_applied_only_as_a_pair(cx: &mut TestAppContext) {
        let (page, mut window) = open(cx, 1200.);
        click(&mut window, "palette-1");
        click(&mut window, "styles-css");
        let editor = a11y_tree(&mut window);
        assert!(
            editor
                .lines()
                .any(|line| line.contains("shadcn CSS") && line.contains("focused")),
            "{editor}"
        );
        let light = ":root { --primary: oklch(.48 .1 221); --primary-foreground: oklch(1 0 0) }";
        let dark = ".dark { --primary: oklch(.78 .1 221); --primary-foreground: oklch(.1 0 0) }";
        window.simulate_input(light);
        click(&mut window, "css-apply");
        let invalid = a11y_tree(&mut window);
        assert!(
            invalid.contains("Alert") && invalid.contains(".dark needs"),
            "{invalid}"
        );
        assert!(invalid.contains("silseon · light"), "{invalid}");
        window.simulate_input(dark);
        click(&mut window, "css-apply");
        let applied = a11y_tree(&mut window);
        assert!(
            applied.contains("CSS 1 · light") && applied.contains("saseon · light"),
            "{applied}"
        );
        assert!(!applied.contains("shadcn CSS"), "{applied}");
        let palette = page
            .read_with(&window, |page, _| page.palette)
            .expect("a saved palette");
        assert_eq!(
            palette.token(saseon::theme::Token::Accent, ThemeMode::Light),
            saseon::theme::oklch(0.48, 0.1, 221.)
        );
        click(&mut window, "styles-css");
        window.simulate_input(&format!("{light}\n{dark}"));
        click(&mut window, "css-apply");
        assert!(!a11y_tree(&mut window).contains("CSS 2"));
        click(&mut window, "styles-reset");
        assert_eq!(page.read_with(&window, |page, _| page.palette), None);
        click(&mut window, "css-palette-0");
        assert_eq!(
            page.read_with(&window, |page, _| page.palette),
            Some(palette)
        );
    }

    #[saseon::test]
    fn an_example_and_cancel_do_not_replace_a_palette_until_apply(cx: &mut TestAppContext) {
        let (page, mut window) = open(cx, 1200.);
        for accept in [false, true] {
            click(&mut window, "styles-css");
            click(&mut window, "css-example");
            click(&mut window, if accept { "css-apply" } else { "styles-css" });
            let chosen = page.read_with(&window, |page, _| page.palette);
            assert_eq!(chosen, if accept { EXTERNAL.as_ref().ok() } else { None });
            assert!(!a11y_tree(&mut window).contains("CSS 1"));
        }
    }

    #[saseon::test]
    fn the_gallery_preset_never_changes_the_reference_or_the_options(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 1200.);
        let parts = [
            "reference-plate",
            "reference-restore",
            "preview-plate",
            "preset-1",
        ];
        let before = test::boxes(&mut window, &parts);
        window.update(|_, cx| custom().install(cx));
        window.run_until_parked();
        assert_eq!(test::boxes(&mut window, &parts), before);
        assert_eq!(window.update(|_, cx| StyleSheet::current(cx)), custom());
    }

    #[saseon::test]
    fn a_phone_can_choose_a_style_and_return_to_the_preview(cx: &mut TestAppContext) {
        let (page, mut window) = open(cx, 390.);
        click(&mut window, "styles-options");
        assert!(!a11y_tree(&mut window).contains("Signal path"));
        click(&mut window, "preset-2");
        click(&mut window, "palette-3");
        click(&mut window, "styles-options");
        let tree = a11y_tree(&mut window);
        assert!(
            tree.contains("Fluent") && tree.contains("shadcn · light"),
            "{tree}"
        );
        assert_eq!(page.read_with(&window, |page, _| page.preset), Choice(2));
        // The preview is open, so Compare is the only switch on the phone.
        click(&mut window, "toggle");
        assert_eq!(a11y_tree(&mut window).matches("Signal path").count(), 1);
        click(&mut window, "styles-css");
        click(&mut window, "css-example");
        click(&mut window, "css-apply");
        assert!(page.read_with(&window, |page, _| matches!(page.tools, Tools::Closed)));
        click(&mut window, "preview-more");
        assert_eq!(page.read_with(&window, |page, _| page.levels), [40, 70, 85]);
    }

    #[saseon::test]
    fn the_two_panels_stand_side_by_side_or_stack_on_a_small_screen(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, 1200.);
        let mut boxes = String::new();
        for width in [1200., 960., 390.] {
            window.simulate_resize(size(px(width), px(780.)));
            window.run_until_parked();
            let left = window.debug_bounds("reference-plate").expect("first plate");
            let right = window.debug_bounds("preview-plate").expect("other plate");
            if width >= 960. {
                assert!(
                    left.right() < right.left(),
                    "{width}: {left:?} and {right:?}"
                );
            } else {
                assert!(
                    right.bottom() < left.top(),
                    "{width}: {left:?} and {right:?}"
                );
            }
            assert!(right.left() >= px(0.) && right.right() <= px(width));
            boxes.push_str(&test::boxes(
                &mut window,
                &[
                    "reference-plate",
                    "preview-plate",
                    "preview-path",
                    "preview-less",
                    "preview-more",
                    "preview-restore",
                    "preview-power",
                ],
            ));
            boxes.push('\n');
        }
        insta::assert_snapshot!("layouts", boxes);
    }

    #[test]
    fn the_external_scheme_keeps_the_contrast_of_every_pair() {
        let scheme = EXTERNAL.as_ref().expect("the example stylesheet is valid");
        for mode in ThemeMode::ALL {
            let theme = Theme::new(scheme, mode);
            let low: Vec<_> = test::pairs(&theme)
                .into_iter()
                .filter(|p| !p.passes())
                .collect();
            assert!(low.is_empty(), "{}", test::contrast_table(&low));
            for fill in [
                Fill::Plate,
                Fill::Accent,
                Fill::Success,
                Fill::Warning,
                Fill::Error,
            ] {
                let on = theme.on(fill);
                for (surface, chosen) in [(on, false), (on.inverted(), true)] {
                    let low: Vec<_> = test::pairs(&surface)
                        .into_iter()
                        .filter(|pair| !chosen || !pair.what().contains("cell"))
                        .filter(|pair| !pair.passes())
                        .collect();
                    assert!(
                        low.is_empty(),
                        "{mode:?} {fill:?} chosen {chosen}\n{}",
                        test::contrast_table(&low)
                    );
                }
            }
        }
    }
}
