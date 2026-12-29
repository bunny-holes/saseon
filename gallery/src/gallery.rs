//! The gallery's window: a header with its pages, the library, the examples and the screens, over the one on show.

mod examples;
mod library;

use examples::Examples;
use library::Library;
use saseon::a11y::static_text;
use saseon::alert::{Alert, AlertVariant};
use saseon::button::{Button, ButtonVariant, ButtonVariants as _};
use saseon::button::{Toggle, ToggleGroup};
use saseon::card::Card;
use saseon::checkbox::Checkbox;
use saseon::chip::Chip;
use saseon::corner_label::CornerLabel;
use saseon::dialog::AlertDialog;
use saseon::dialog::Dialog;
use saseon::draw::{
    Border, Chamfer, Corner, Cut, Dot, Lift, NewRing, Stroke, cut, edged_plate, empty_ring, field,
    hatch, live_ring, marks_inside_plate, offline_ring, plate, shadow,
};
use saseon::icon::IconName;
use saseon::input::{Input, InputState};
use saseon::label::Label;
use saseon::link::Link;
use saseon::linked_text::LinkedText;
use saseon::list::ListItem;
use saseon::message_scroller::{MessageRow, MessageScroller, MessageScrollerState};
use saseon::motion::{Pace, PageSlide};
use saseon::notification::Notification;
use saseon::prelude::FluentBuilder as _;
use saseon::progress::Progress;
use saseon::skeleton::Skeleton;
use saseon::slider::{Slider, SliderState};
use saseon::space::Space;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::styles::{Controls, Corners, StyleSheet};
use saseon::surface::Surface;
use saseon::switch::Switch;
use saseon::tab::{Tab, TabBar};
use saseon::text::Step;
use saseon::theme::{Fill, SANS, Theme, ThemeMode, Tone, in_mode};
use saseon::title_bar::strip;
use saseon::title_bar::{TitleBar, WindowKey};
use saseon::tooltip::TooltipLabel;
use saseon::window_border::WindowBorder;
use saseon::{ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _, WindowExt};
use saseon::{
    AnyView, AppContext as _, ClickEvent, Context, Div, ElementId, Entity, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};

use crate::groups::Group;
use crate::screens::Screen;

/// The platform the gallery was built for, as its header names it: in capitals, as a micro line shows it.
const PLATFORM: &str = if cfg!(target_family = "wasm") {
    "WEB"
} else if cfg!(target_os = "ios") {
    "IOS"
} else if cfg!(target_os = "macos") {
    "MACOS"
} else if cfg!(target_os = "windows") {
    "WINDOWS"
} else {
    "LINUX"
};

/// The width of a window under which it is laid out as a phone's.
const NARROW: f32 = 760.;
const PADDING: f32 = 28.;
const GAP: f32 = 24.;
/// A card's width before it grows into the room left in its row: two side by side in a desktop window, one on a phone.
const CARD_BASIS: f32 = 400.;
const CARD_PADDING: f32 = 18.;
const SWATCH: (f32, f32) = (68., 40.);
const TILE: (f32, f32) = (120., 80.);
const RING: f32 = 36.;
const ICON: f32 = 20.;

/// The gallery's pages, in the order of their tabs: from what a part is drawn from to what the parts make.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    /// The language, and every part by what it is for.
    Library,
    /// A few parts at work together, a card for each few.
    Examples,
    /// Whole screens, as a product has them.
    Screens,
}

impl Page {
    const ALL: [Self; 3] = [Self::Library, Self::Examples, Self::Screens];
}

/// Every part of saseon, in the theme the window's look takes.
pub(crate) struct Gallery {
    /// The platform the header names, in capitals.
    platform: &'static str,
    page: Page,
    /// The group the library opens at, or the language, and the library itself, made when it is shown.
    library: (Option<Group>, Option<Entity<Library>>),
    examples: Examples,
    /// The screen on the Screens page, with its view, made when it is shown.
    screen: (Screen, Option<AnyView>),
    leaving_screen: Option<(Screen, AnyView)>,
    /// The four switches in CONTROLS, then its checkbox.
    switches: [bool; 5],
    answer: Option<bool>,
    /// The segmented choices' cells, the starred chip and the two sliders.
    look: usize,
    view: usize,
    speed: usize,
    starred: bool,
    /// The two sliders' values, made the first time they are drawn: a seek bar and a volume.
    sliders: Option<[Entity<SliderState>; 2]>,
    /// Where the picture's area was last pressed.
    pressed: Option<(f32, f32)>,
    /// The place in [`SHAPES`] of the shape chosen in the strip under the header.
    shape: usize,
    /// The two inputs' text, made the first time they are drawn.
    fields: Option<[Entity<InputState>; 2]>,
    /// The long list's lines, made the first time it is drawn.
    lines: Option<Entity<MessageScrollerState>>,
}

/// The shapes the strip under the header offers: how the controls are made, and the edges of what stands beside them.
const SHAPES: [(&str, Controls, Corners); 3] = [
    ("Instrument", Controls::Instrument, Corners::Cut),
    ("Block", Controls::Block, Corners::Square),
    ("Round", Controls::Round, Corners::Rounded),
];

impl Gallery {
    /// The gallery as the platform it was built for draws it.
    pub(crate) const fn new() -> Self {
        Self {
            platform: PLATFORM,
            page: Page::Library,
            library: (None, None),
            examples: Examples::new(),
            screen: (Screen::Desk, None),
            leaving_screen: None,
            switches: [false, true, true, false, false],
            answer: None,
            look: 0,
            view: 0,
            speed: 2,
            starred: true,
            sliders: None,
            pressed: None,
            shape: 0,
            fields: None,
            lines: None,
        }
    }

    /// The gallery opened at `group` of its library, or at the language.
    pub(crate) const fn opened_at(group: Option<Group>) -> Self {
        let mut gallery = Self::new();
        gallery.library.0 = group;
        gallery
    }

    fn library(&mut self, cx: &mut Context<Self>) -> Entity<Library> {
        let (group, library) = &mut self.library;
        library
            .get_or_insert_with(|| cx.new(|cx| Library::new(*group, cx)))
            .clone()
    }

    /// The strip under the header, on every page: the colour of the whole window, the shape of what is in it, and whether
    /// it is light or dark.
    fn pickers(&self, cx: &mut Context<Self>) -> Div {
        let theme = *cx.theme();
        let named = |name: &'static str| {
            static_text(name, name, Label::micro(name).text_color(theme.muted()))
        };
        let group = || div().flex().flex_wrap().items_center().gap_by(Space::Gap);
        let choice = |id: &'static str, name: &'static str| {
            ToggleGroup::new(id)
                .segmented()
                .single()
                .with_size(saseon::component::Size::Small)
                .accessibility_label(name)
        };
        let colours = crate::tones::all().map(|(name, scheme)| {
            let chosen = scheme == theme.scheme();
            let accent = Theme::new(scheme, theme.mode()).accent();
            div()
                .id(name)
                .debug_selector(move || format!("scheme-{}", scheme.name()))
                .relative()
                .flex_none()
                .size(px(24.))
                .cursor_pointer()
                .role(saseon::Role::RadioButton)
                .aria_label(name)
                .aria_selected(chosen)
                .child(plate(cut(Chamfer::Key), Some(accent), None))
                .when(chosen, |swatch| {
                    swatch.child(saseon::draw::focus_ring(cut(Chamfer::Key), theme.ink()))
                })
                .on_click(cx.listener(move |_, _, window, cx| {
                    let mode = cx.theme().mode();
                    Theme::sync_system_appearance(scheme, Some(mode), window, cx);
                    cx.notify();
                }))
        });
        let shapes = choice("shape", "Shape")
            .children(SHAPES.iter().enumerate().map(|(at, (name, _, _))| {
                Toggle::new(("shape", at))
                    .label(*name)
                    .checked(at == self.shape)
            }))
            .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                this.shape = chosen(cells);
                let (_, controls, corners) = SHAPES[this.shape];
                StyleSheet::default()
                    .controls(controls)
                    .corners(corners)
                    .install(cx);
                cx.notify();
            }));
        let looks = choice("window-look", "Look")
            .children(ThemeMode::ALL.map(|mode| {
                Toggle::new(ElementId::Name(format!("window-{}", mode.name()).into()))
                    .label(if mode == ThemeMode::Light {
                        "Light"
                    } else {
                        "Dark"
                    })
                    .checked(mode == theme.mode())
            }))
            .on_click(cx.listener(|_, cells: &Vec<bool>, window, cx| {
                Theme::change(ThemeMode::ALL[chosen(cells)], Some(window), cx);
                cx.notify();
            }));
        group()
            .flex_none()
            .gap_by(Space::Wide)
            .pad_y(Space::Gap)
            .fill(Fill::Panel, &theme)
            .rule(Side::Bottom, Tone::Hair, &theme)
            .child(group().child(named("COLOUR")).children(colours))
            .child(group().child(named("SHAPE")).child(shapes))
            .child(group().child(named("LOOK")).child(looks))
    }

    /// The Screens page: which of them is shown, over the screen itself.
    fn screens(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = *cx.theme();
        let (shown, view) = &mut self.screen;
        let shown = *shown;
        let view = view.get_or_insert_with(|| shown.view(cx)).clone();
        let choice = |id: &'static str, name: &'static str| {
            ToggleGroup::new(id)
                .segmented()
                .single()
                .with_size(saseon::component::Size::Small)
                .accessibility_label(name)
        };
        let of = choice("screen", "Screen")
            .children(Screen::ALL.map(|screen| {
                Toggle::new(ElementId::Name(format!("screen-{}", screen.name()).into()))
                    .label(screen.title())
                    .checked(screen == shown)
            }))
            .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                let next = Screen::ALL[chosen(cells)];
                if next == this.screen.0 {
                    return;
                }
                let returning = this
                    .leaving_screen
                    .take()
                    .filter(|(screen, _)| *screen == next);
                this.leaving_screen = this.screen.1.take().map(|view| (this.screen.0, view));
                this.screen = (next, returning.map(|(_, view)| view));
                cx.notify();
            }));
        let mut slide = PageSlide::new(
            "sample-travel",
            shown as usize,
            saseon::Axis::Horizontal,
            view,
        )
        .paired(window, cx);
        if let (Some(_), Some((_, old))) = (slide.previous_index(), &self.leaving_screen) {
            slide = slide.outgoing(old.clone());
        } else {
            self.leaving_screen = None;
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_by(Space::Near)
                    .px(px(PADDING))
                    .pad_y(Space::Near)
                    .fill(Fill::Panel, &theme)
                    .rule(Side::Bottom, Tone::Hair, &theme)
                    .child(of),
            )
            .child(div().flex_1().min_h_0().child(slide))
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.theme().clone();
        #[cfg(any(test, feature = "trace"))]
        crate::trace::observe_frame(window, cx);
        // What the status bar and the home indicator cover on a phone; nothing on a desktop.
        let safe = window.insets().safe_area;
        let narrow = window.viewport_size().width < px(NARROW);
        let fields = self
            .fields
            .get_or_insert_with(|| {
                [
                    cx.new(|cx| {
                        InputState::new(window, cx)
                            .placeholder("Search")
                            .clean_on_escape()
                    }),
                    cx.new(|cx| {
                        InputState::new(window, cx)
                            .placeholder("Token")
                            .masked(true)
                            .clean_on_escape()
                    }),
                ]
            })
            .clone();
        let lines = self
            .lines
            .get_or_insert_with(|| cx.new(|cx| MessageScrollerState::new(LINES, cx)))
            .clone();
        let pulls = self
            .sliders
            .get_or_insert_with(|| {
                [
                    cx.new(|_| SliderState::new().max(1.).step(0.05).default_value(0.25)),
                    cx.new(|_| SliderState::new().max(1.).step(0.1).default_value(0.7)),
                ]
            })
            .clone();
        let body = |this: &mut Self, page, window: &mut Window, cx: &mut Context<Self>| match page {
            Page::Library => this.library(cx).into_any_element(),
            Page::Screens => this.screens(window, cx).into_any_element(),
            Page::Examples => div()
                .id("examples")
                .size_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .pt(px(GAP))
                .pr(px(PADDING) + safe.right)
                .pb(px(PADDING) + safe.bottom)
                .pl(px(PADDING) + safe.left)
                .child(
                    this.examples
                        .cards(theme, cx)
                        .child(card("CHOOSING", choosing(this, cx), theme))
                        .child(card("TYPING", typing(fields.clone()), theme))
                        .child(card("SLIDERS", sliders(&pulls, this, cx), theme))
                        .child(card("NOTICES", notices(), theme))
                        .child(card("CONTROLS", controls(this.switches, cx), theme))
                        .child(card("CARDS & ROWS", things(theme), theme))
                        .child(card("ASK", ask(this.answer, cx), theme))
                        .child(card("DIALOG & DARK", dialog_and_dark(), theme))
                        .child(card("MESSAGE LIST", message_list(&lines, theme, cx), theme)),
                )
                .into_any_element(),
        };
        let index = self.page;
        let mut slide = PageSlide::new(
            "gallery-travel",
            index as usize,
            saseon::Axis::Horizontal,
            body(self, index, window, cx),
        )
        .paired(window, cx);
        if let Some(old) = slide.previous_index() {
            slide = slide.outgoing(body(self, Page::ALL[old], window, cx));
        }
        let root = div();
        #[cfg(any(test, feature = "trace"))]
        let root = crate::trace::listen(root, cx);
        root.relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.ground())
            .text_color(theme.ink())
            .font_family(SANS)
            .child(
                header(theme, self, narrow, cx)
                    .pt(px(14.) + safe.top)
                    .pb(px(14.))
                    .pl(px(PADDING) + safe.left)
                    .pr(px(PADDING) + safe.right),
            )
            .child(
                self.pickers(cx)
                    .pl(px(PADDING) + safe.left)
                    .pr(px(PADDING) + safe.right),
            )
            .child(div().flex_1().min_h_0().child(slide))
    }
}

/// The name, the pages and the platform in a strip. In a narrow window the pages take a row of their own, and the line
/// beside the name goes.
fn header(theme: &Theme, gallery: &Gallery, narrow: bool, cx: &Context<Gallery>) -> Div {
    let bar = strip(theme);
    #[cfg(any(test, feature = "trace"))]
    let bar = saseon::test::ControlTrace::watch(bar, "header", None, cx);
    let name = div()
        .relative()
        .px(px(14.))
        .py(px(4.))
        .child(plate(cut(Chamfer::Key), Some(theme.accent()), None))
        .child(static_text(
            "name",
            "Saseon",
            div()
                .step(Step::Sign)
                .text_color(theme.onaccent())
                .child("Saseon"),
        ));
    let pages = TabBar::new("pages")
        .accessibility_label("Pages")
        .child(Tab::new().label("Library"))
        .child(Tab::new().label("Examples"))
        .child(Tab::new().label("Screens"))
        .selected_index(gallery.page as usize)
        .on_click(cx.listener(|this, at: &usize, _, cx| {
            this.page = Page::ALL[*at];
            cx.notify();
        }));
    let platform = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(static_text(
            "platform",
            gallery.platform,
            Label::micro(gallery.platform).text_color(theme.ink()),
        ))
        .child(live_ring(20., theme.ink()));
    let bar = bar.flex_wrap().justify_between().gap(px(16.));
    if narrow {
        return bar.child(name).child(platform).child(pages);
    }
    bar.child(
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(name)
            .child(static_text(
                "tagline",
                "A line language for GPUI",
                Label::micro("A LINE LANGUAGE FOR GPUI").text_color(theme.ink()),
            )),
    )
    .child(pages)
    .child(platform)
}

/// A box with its name over what it shows, the name read as it is shown.
fn card(title: &str, body: impl IntoElement, theme: &Theme) -> impl IntoElement {
    div()
        .relative()
        .flex_grow(1.)
        .flex_basis(px(CARD_BASIS))
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(CARD_PADDING))
        .child(plate(
            cut(Chamfer::Row),
            Some(theme.panel()),
            Some(theme.hair()),
        ))
        .child(static_text(
            format!("card-{title}"),
            title.to_owned(),
            Label::micro(title).text_color(theme.muted()),
        ))
        .child(body)
}

fn tokens(theme: &Theme) -> impl IntoElement {
    let swatches = [
        ("GROUND", theme.ground()),
        ("PANEL", theme.panel()),
        ("PANEL2", theme.panel2()),
        ("INK", theme.ink()),
        ("MUTED", theme.muted()),
        ("HAIR", theme.hair()),
        ("FAINT", theme.faint()),
        ("ACCENT", theme.accent()),
        ("PLATE", theme.plate()),
        ("ONACCENT", theme.onaccent()),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .children(swatches.map(|(name, color)| swatch(name, color, theme)))
}

fn swatch(name: &str, color: Hsla, theme: &Theme) -> impl IntoElement {
    let (width, height) = SWATCH;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(width))
        .child(
            div()
                .h(px(height))
                .bg(color)
                .border_1()
                .border_color(theme.hair()),
        )
        .child(said_name("swatch", name, theme))
}

/// A line in each font, under the job it has.
fn type_specimen(theme: &Theme) -> impl IntoElement {
    let jobs = [
        ("A PLACE", Step::Sign, "Desk"),
        ("A MEASURE", Step::Figure, "7.2 98% 12:45"),
        ("A NAME", Step::Heading, "Chakra Petch"),
        (
            "A SENTENCE",
            Step::Lead,
            "Inter Tight sets what a window says.",
        ),
        ("A FACT", Step::Value, "JetBrains Mono 10.0.1.24:24800"),
    ];
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Gap)
        .children(jobs.map(|(job, step, line)| {
            div()
                .flex()
                .flex_col()
                .gap_by(Space::Tight)
                .child(said_name("job", job, theme))
                .child(said(job, line, div().step(step)))
        }))
}

/// Every letter of saseon's own lettering but the capitals with an accent, of which there is one of each accent.
const LETTERING: [(&str, &str); 4] = [
    ("capitals", "ABCDEFGHI JKLMNOPQR STUVWXYZ"),
    ("figures", "0123456789 \u{2014} + \u{2212} = \u{d7}"),
    (
        "marks",
        ". , : ; \u{2026} \u{b7} \u{2022} ! ? ( ) / % \u{b0} - \u{2013} \u{2190} \u{2191} \u{2192} \u{2193}",
    ),
    (
        "accents",
        "\u{c0}\u{c1}\u{c2}\u{c3}\u{c4}\u{c5} \u{c6}\u{c7}\u{d0}\u{d1}\u{d8}\u{de}\u{1e9e}",
    ),
];

/// saseon's own lettering, letter by letter.
fn lettering(theme: &Theme) -> impl IntoElement {
    div().flex().flex_col().gap_by(Space::Gap).children(
        LETTERING.map(|(id, letters)| {
            said(id, letters, div().step(Step::Figure).tone(Tone::Ink, theme))
        }),
    )
}

/// `line` drawn in `style` and read as it is drawn.
fn said(id: &'static str, line: &'static str, style: Div) -> impl IntoElement {
    static_text(id, line, style.child(line))
}

/// The steps of form: each cut on what it is cut from, each shadow under what casts it, each line, and each time as a
/// bar of its length.
fn form(theme: &Theme) -> impl IntoElement {
    let named = |kind: &str, name: String, value: String| {
        let words = format!("{} {value}", name.to_uppercase());
        said_name(kind, &words, theme)
    };
    let cuts = div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap_by(Space::Gap)
        .children(Chamfer::ALL.map(|chamfer| {
            let (width, height) = match chamfer {
                Chamfer::Key => (64., 36.),
                Chamfer::Row => (92., 52.),
                _ => (104., 88.),
            };
            let corners = if chamfer == Chamfer::Window {
                Cut::top_right_and_bottom_left(chamfer.px())
            } else {
                cut(chamfer)
            };
            div()
                .flex()
                .flex_col()
                .gap_by(Space::Tight)
                .child(div().relative().w(px(width)).h(px(height)).child(plate(
                    corners,
                    Some(theme.panel2()),
                    None,
                )))
                .child(named(
                    "cut",
                    format!("{chamfer:?}"),
                    chamfer.px().to_string(),
                ))
        }));
    // Each over the shadow it casts, with room for that under it.
    let lifts = div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap_by(Space::Section)
        .children(Lift::ALL.map(|lift| {
            let (corner, width, height) = match lift {
                Lift::Float => (cut(Chamfer::Row), 92., 52.),
                _ => (cut(Chamfer::Plate), 128., 88.),
            };
            div()
                .flex()
                .flex_col()
                .gap(px(Space::Tight.px() + lift.px()))
                .child(
                    div()
                        .relative()
                        .w(px(width))
                        .h(px(height))
                        .child(shadow(corner, lift, theme.shadow()))
                        .child(plate(corner, Some(theme.panel()), Some(theme.ink()))),
                )
                .child(named("lift", format!("{lift:?}"), lift.px().to_string()))
        }));
    let bars = |kind: &'static str, rows: Vec<(String, String, f32, f32)>| {
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Near)
            .children(rows.into_iter().map(|(name, value, width, height)| {
                div()
                    .flex()
                    .items_center()
                    .gap_by(Space::Gap)
                    .child(div().w(px(112.)).child(named(kind, name, value)))
                    .child(div().w(px(width)).h(px(height)).bg(theme.ink()))
            }))
    };
    let lines = Stroke::ALL.map(|stroke| {
        (
            format!("{stroke:?}"),
            stroke.px().to_string(),
            96.,
            stroke.px(),
        )
    });
    let times = Pace::ALL.map(|pace| {
        let length = pace.ms() as f32 / 16.;
        (format!("{pace:?}"), pace.ms().to_string(), length, 2.)
    });
    // Each dot on its own, 20px to half a step.
    let dots = Dot::ALL.map(|dot| {
        let side = px(dot.share() * 20.);
        div()
            .flex()
            .flex_col()
            .justify_end()
            .gap_by(Space::Near)
            .child(div().size(side).rounded_full().bg(theme.ink()))
            .child(named("dot", format!("{dot:?}"), dot.share().to_string()))
    });
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Margin)
        .child(cuts)
        .child(lifts)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap_by(Space::Margin)
                .children(dots),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_by(Space::Section)
                .child(bars("stroke", lines.into()))
                .child(bars("pace", times.into())),
        )
}

fn drawing(theme: &Theme) -> impl IntoElement {
    let (width, _) = TILE;
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .child(tile(
            "PLATE",
            width,
            plate(cut(Chamfer::Row), Some(theme.panel2()), Some(theme.ink())),
            theme,
        ))
        .child(tile(
            "DASHED",
            width,
            edged_plate(
                Cut::top_right_and_bottom_left(12.),
                None,
                Some(Border::Dashed(theme.muted())),
            ),
            theme,
        ))
        .child(tile(
            "HATCH",
            width,
            hatch(cut(Chamfer::Row), theme.hair(), theme.panel()),
            theme,
        ))
        .child(tile("FIELD", width, field(6., theme.field()), theme))
        .child(tile(
            "MARKS",
            width,
            div()
                .size_full()
                .child(plate(cut(Chamfer::Row), None, Some(theme.hair())))
                .child(marks_inside_plate(
                    &[Corner::TopLeft, Corner::BottomRight, Corner::BottomLeft],
                    theme.ink(),
                )),
            theme,
        ))
        .child(tile("RINGS", 2. * width + 12., rings(theme), theme))
        .child(tile(
            "WINDOW",
            2. * width + 12.,
            window_sample(theme),
            theme,
        ))
        .child(tile(
            "CLOSE ONLY",
            2. * width + 12.,
            small_window_sample(theme),
            theme,
        ))
}

/// A small window that only closes, as a picture in picture is: its strip shows Close alone.
fn small_window_sample(theme: &Theme) -> impl IntoElement {
    // Its own id, so its keys are not the other sample's.
    div().id("small-window").size_full().child(
        WindowBorder::new()
            .cut(Cut::top_right(16.))
            .marks(false)
            .child(
                TitleBar::new()
                    .on_close_window(|_, _, _| {})
                    .keys([WindowKey::Close])
                    .child(Label::micro("PICTURE").text_color(theme.ink())),
            ),
    )
}

/// A drawn part in a box of its own, its name under it.
fn tile(name: &str, width: f32, art: impl IntoElement, theme: &Theme) -> impl IntoElement {
    let (_, height) = TILE;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().relative().w(px(width)).h(px(height)).child(art))
        .child(said_name("tile", name, theme))
}

/// A name in capitals under a swatch or a tile, as a micro line shows it, read as it is shown. `kind` keeps it apart
/// from the same name of the other kind: the plate has a swatch and a tile.
fn said_name(kind: &str, name: &str, theme: &Theme) -> impl IntoElement + use<> {
    static_text(
        format!("{kind}-{name}"),
        name.to_owned(),
        Label::micro(name).text_color(theme.muted()),
    )
}

/// A window's own edge and title strip, drawn small: what an app draws in place of the system's frame. Minimize and Zoom
/// act on the gallery's window, as they would on the app's; Close does nothing, since closing is the app's to decide.
fn window_sample(theme: &Theme) -> impl IntoElement {
    WindowBorder::new().child(
        TitleBar::new()
            .on_close_window(|_, _, _| {})
            .child(Label::micro("TITLE").text_color(theme.ink())),
    )
}

/// The steps of space, each as a bar of its length, and numbers in figures of one width beside proportional ones.
fn spacing(theme: &Theme) -> impl IntoElement {
    let figures = |id: &'static str, tabular: bool| {
        div()
            .flex()
            .flex_col()
            .step(Step::Body)
            .tone(Tone::Ink, theme)
            .when(tabular, saseon::styled::ThemeStyled::tabular)
            .children(["1:11", "10:08", "88:00"].map(|time| {
                static_text(format!("{id}-{time}"), time.to_owned(), div().child(time))
            }))
    };
    div()
        .flex()
        .flex_col()
        .gap_by(Space::Gap)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_by(Space::Tight)
                .children(Space::ALL.map(|space| {
                    let name = format!("{space:?}");
                    div()
                        .flex()
                        .items_center()
                        .gap_by(Space::Near)
                        .child(
                            div()
                                .w(px(80.))
                                .step(Step::Mono)
                                .tone(Tone::Muted, theme)
                                .child(static_text(
                                    format!("space-{name}"),
                                    format!("{name} {}", space.px()),
                                    div().child(format!("{name} {}", space.px())),
                                )),
                        )
                        .child(div().w(px(space.px())).h(px(8.)).bg(theme.accent()))
                })),
        )
        .child(
            div()
                .flex()
                .gap_by(Space::Section)
                .child(figures("figures-tabular", true))
                .child(figures("figures-proportional", false)),
        )
}

fn rings(theme: &Theme) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_around()
        .child(NewRing::new(RING, theme.accent()))
        .child(live_ring(RING, theme.ink()))
        .child(offline_ring(RING, theme.muted()))
        .child(empty_ring(RING, theme.muted()))
}

fn controls(switches: [bool; 5], cx: &Context<Gallery>) -> impl IntoElement {
    use saseon::theme::ThemeMode;
    let change = |index: usize| {
        cx.listener(move |this, value: &bool, _, cx| {
            this.switches[index] = *value;
            cx.notify();
        })
    };
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.))
                .child(Button::new("look-light").label("Light").primary().on_click(
                    |_, window, cx| {
                        Theme::change(ThemeMode::Light, Some(window), cx);
                    },
                ))
                .child(
                    Button::new("look-dark")
                        .label("Dark")
                        .on_click(|_, window, cx| Theme::change(ThemeMode::Dark, Some(window), cx)),
                )
                .child(
                    Button::new("look-auto")
                        .label("System")
                        .ghost()
                        .icon(IconName::Undo)
                        .on_click(|_, window, cx| Theme::change(None, Some(window), cx)),
                )
                .child(Button::new("locked").label("Locked").disabled(true)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    Switch::new("First switch")
                        .checked(switches[0])
                        .on_change(change(0)),
                )
                .child(
                    Switch::new("Second switch")
                        .checked(switches[1])
                        .on_change(change(1)),
                )
                .child(Switch::new("Dimmed").disabled(true))
                .child(Switch::new("Dimmed and on").checked(true).disabled(true)),
        )
        .child(
            Switch::new("Keep in sync")
                .label("Keep in sync")
                .icon(IconName::Link)
                .checked(switches[2])
                .on_change(change(2)),
        )
        .child(
            Switch::new("Ask first")
                .label("Ask first")
                .icon(IconName::Lock)
                .checked(switches[3])
                .on_change(change(3)),
        )
        .child(
            Checkbox::new("replace")
                .label("Replace the old one")
                .checked(switches[4])
                .on_click(change(4)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(14.))
                .child(TooltipLabel::new("Settings"))
                .child(
                    Notification::new()
                        .icon(IconName::Copy)
                        .accessibility_label("Copied twelve lines")
                        .part("Copied")
                        .part("12 lines"),
                ),
        )
        // Commands that destroy: red at rest, filled under the pointer, plain while disabled. Filled, it steps.
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .child(
                    Button::new("danger-remove")
                        .label("Remove")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::icon_only("danger-trash", IconName::Trash, "Delete")
                        .danger()
                        .outline()
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::icon_only("danger-ghost", IconName::Close, "Stop")
                        .danger_ghost()
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("danger-end")
                        .label("End")
                        .danger()
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Button::new("danger-locked")
                        .label("Erase")
                        .icon(IconName::Trash)
                        .danger()
                        .outline()
                        .disabled(true),
                ),
        )
}

fn icons(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.))
        // One by one, as an array of them all would fill the stack; see `parts::icon`.
        .children(IconName::DRAWN.iter().map(|icon| {
            svg()
                .path(icon.path())
                .size(px(ICON))
                .flex_none()
                .text_color(theme.ink())
        }))
}

/// A text longer than two lines of its box, cut by `clamp(2)`.
const CLAMPED: &str = "A long text kept to two lines with clamp(2): what does not fit is cut at the end of the \
                       second line, and that line ends in an ellipsis. Its whole is its name.";

/// Each fill with the text it carries, each tone a line takes, a box ruled on one side and a text clamped to two lines:
/// the look an app lays on its own boxes with `ThemeStyled`.
fn fills(theme: &Theme) -> impl IntoElement {
    let fills = [
        ("PANEL2", Fill::Panel2),
        ("PLATE", Fill::Plate),
        ("ACCENT", Fill::Accent),
        ("SUCCESS", Fill::Success),
        ("WARNING", Fill::Warning),
        ("ERROR", Fill::Error),
        ("SELECTION", Fill::Selection),
        ("VEIL", Fill::Veil),
    ];
    let tones = [
        ("Ink", Tone::Ink),
        ("Muted", Tone::Muted),
        ("Signal", Tone::Signal),
        ("Success", Tone::Success),
        ("Warning", Tone::Warning),
        ("Error", Tone::Error),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(fills.map(|(name, fill)| {
                    static_text(
                        format!("fill-{name}"),
                        name.to_owned(),
                        div()
                            .px(px(8.))
                            .py(px(6.))
                            .fill(fill, theme)
                            .child(Label::micro(name)),
                    )
                })),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(14.))
                .children(tones.map(|(name, tone)| {
                    static_text(
                        format!("tone-{name}"),
                        name,
                        div().step(Step::Strong).tone(tone, theme).child(name),
                    )
                })),
        )
        .child(static_text(
            "ruled",
            "A box ruled below in hair",
            div()
                .pb(px(8.))
                .step(Step::Body)
                .tone(Tone::Muted, theme)
                .rule(Side::Bottom, Tone::Hair, theme)
                .child("A box ruled below in hair"),
        ))
        .child(static_text(
            "clamped",
            CLAMPED,
            div()
                .max_w(px(280.))
                .step(Step::Body)
                .tone(Tone::Ink, theme)
                .clamp(2)
                .child(CLAMPED),
        ))
}

/// Each step of text, by its name.
fn steps(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(Step::ALL.map(|step| {
            let name = format!("{step:?}");
            static_text(
                format!("step-{name}"),
                name.clone(),
                div().step(step).tone(Tone::Ink, theme).child(name),
            )
        }))
}

/// The place of the cell a choice reports chosen: the one that is on.
fn chosen(cells: &[bool]) -> usize {
    cells.iter().position(|on| *on).unwrap_or_default()
}

/// One of a few, as a segmented choice, and chips: chosen, counted, toned and with a status dot.
fn choosing(gallery: &Gallery, cx: &Context<Gallery>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.))
                .child(
                    ToggleGroup::new("choice-look")
                        .segmented()
                        .single()
                        .accessibility_label("Look")
                        .children(["System", "Light", "Dark"].into_iter().enumerate().map(
                            |(at, label)| {
                                Toggle::new(("choice-look", at))
                                    .label(label)
                                    .checked(at == gallery.look)
                            },
                        ))
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.look = chosen(cells);
                            cx.notify();
                        })),
                )
                .child(
                    ToggleGroup::new("choice-view")
                        .segmented()
                        .single()
                        .accessibility_label("View")
                        .with_size(saseon::component::Size::Small)
                        .children(
                            [
                                (IconName::Grid, "Grid"),
                                (IconName::Large, "Large"),
                                (IconName::List, "List"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(at, (icon, name))| {
                                Toggle::new(("choice-view", at))
                                    .icon(icon)
                                    .tooltip(name)
                                    .checked(at == gallery.view)
                            }),
                        )
                        .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                            this.view = chosen(cells);
                            cx.notify();
                        })),
                ),
        )
        .child(
            // A long choice set apart, so that it runs onto more lines in a narrow column.
            div().max_w(px(240.)).child(
                ToggleGroup::new("choice-speed")
                    .single()
                    .accessibility_label("Speed")
                    .with_size(saseon::component::Size::Small)
                    .wrap()
                    .children(
                        ["0.5×", "0.75×", "1×", "1.25×", "1.5×", "2×", "3×"]
                            .into_iter()
                            .enumerate()
                            .map(|(at, label)| {
                                Toggle::new(("choice-speed", at))
                                    .label(label)
                                    .checked(at == gallery.speed)
                            }),
                    )
                    .on_click(cx.listener(|this, cells: &Vec<bool>, _, cx| {
                        this.speed = chosen(cells);
                        cx.notify();
                    })),
            ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(
                    Toggle::new("chip-star")
                        .icon(if gallery.starred {
                            IconName::StarFilled
                        } else {
                            IconName::Star
                        })
                        .tooltip("Star")
                        .checked(gallery.starred)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.starred = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Chip::icon_only("chip-folders", IconName::Folder, "Folders")
                        .accessibility_label("In three folders")
                        .count(3)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Chip::new("chip-live", "Live")
                        .dot(Tone::Success)
                        .count(12)
                        .on_click(|_, _, _| {}),
                )
                .child(
                    Chip::new("chip-retry", "Retry")
                        .icon(IconName::Refresh)
                        .tone(Tone::Error)
                        .on_click(|_, _, _| {}),
                )
                .child(Chip::new("chip-off", "Off")),
        )
}

/// Inputs, one searching and one masked, and a link.
fn typing(fields: [Entity<InputState>; 2]) -> impl IntoElement {
    let [search, token] = fields;
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Input::new(&search)
                .id("field-search")
                .prefix(IconName::Search)
                .cleanable(true)
                .clear_label("Clear the search"),
        )
        .child(
            Input::new(&token)
                .id("field-token")
                .cleanable(true)
                .clear_label("Clear the token"),
        )
        .child(
            div()
                .flex()
                .gap(px(4.))
                .step(Step::Body)
                .child(static_text("typing-read", "Read", div().child("Read")))
                .child(
                    Link::new("link-guide")
                        .label("the guide")
                        .href("https://github.com/bunny-holes/saseon"),
                ),
        )
        .child(
            // Times in a line of text that a pointer presses, as a comment under a video has them.
            div().step(Step::Body).child(
                LinkedText::new("typing-times", "The turn at 0:42, the end at 1:05")
                    .parts([12..16, 29..33])
                    .on_press(|_, _, _| {}),
            ),
        )
}

/// How many lines the long list starts with.
const LINES: usize = 10_000;

/// Ten thousand lines in a list that makes only the ones in view, from the bottom, with a mark before the first; a line
/// added at the bottom is followed there, and counted under a key to the bottom when the list is read above it.
fn message_list(
    lines: &Entity<MessageScrollerState>,
    theme: &Theme,
    cx: &Context<Gallery>,
) -> impl IntoElement {
    let muted = theme.muted();
    let add = lines.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().h(px(200.)).flex().flex_col().child(
                MessageScroller::new("message-list", lines.clone(), |ix, _, _| {
                    // Lines only come at the end, so a line's place is a key that stays with it.
                    let line = format!("Line {}", ix + 1);
                    MessageRow::new(
                        ("row", ix),
                        static_text(
                            ("line", ix),
                            line.clone(),
                            div().step(Step::Body).child(line),
                        ),
                    )
                })
                .accessibility_label("Lines")
                .gap(px(4.))
                .head(Some(move |_: &mut Window, _: &mut saseon::App| {
                    static_text(
                        "message-list-start",
                        "The first line",
                        div()
                            .step(Step::Small)
                            .text_color(muted)
                            .child("The first line"),
                    )
                    .into_any_element()
                }))
                .with_jump_button_count_label(|unseen| {
                    if unseen == 0 {
                        "Newest".into()
                    } else {
                        format!("{unseen} new").into()
                    }
                }),
            ),
        )
        .child(
            div().flex().child(
                Button::new("message-list-add")
                    .label("Add a line")
                    .small()
                    .on_click(cx.listener(move |_, _, _, cx| {
                        add.update(cx, |lines, cx| lines.append(1, cx));
                    })),
            ),
        )
}

/// A seek bar that has kept part of what follows, and a volume.
fn sliders(
    [seek, volume]: &[Entity<SliderState>; 2],
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Slider::new(seek)
                .id("slider-seek")
                .accessibility_label("Position")
                .reach(0.6),
        )
        .child(
            div().w(px(120.)).child(
                Slider::new(volume)
                    .id("slider-volume")
                    .accessibility_label("Volume"),
            ),
        )
        .child({
            // A picture's area: it says where it was pressed, as a player would seek or pan there.
            let theme = *cx.theme();
            let said = gallery.pressed.map_or_else(
                || "Press the picture".to_owned(),
                |(x, y)| format!("Pressed at {x:.0}, {y:.0}"),
            );
            Surface::new("surface-picture", "Picture")
                .flex()
                .items_center()
                .justify_center()
                .h(px(72.))
                .fill(Fill::Panel2, &theme)
                .on_press(
                    cx.listener(|this, at: &saseon::Point<saseon::Pixels>, _, cx| {
                        this.pressed = Some((f32::from(at.x), f32::from(at.y)));
                        cx.notify();
                    }),
                )
                .child(static_text(
                    "surface-said",
                    said.clone(),
                    div()
                        .step(Step::Small)
                        .tone(Tone::Muted, &theme)
                        .child(said),
                ))
        })
}

/// A banner of each notice, and progress bars: plain, counted, failed and unknown.
fn notices() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            Alert::new("banner-saved", "Saved to the library").with_variant(AlertVariant::Success),
        )
        .child(
            Alert::new("banner-failed", "The copy failed")
                .with_variant(AlertVariant::Error)
                .action(
                    Button::new("banner-retry")
                        .label("Retry")
                        .small()
                        .on_click(|_, _, _| {}),
                ),
        )
        .child(
            Progress::new("progress-copy")
                .accessibility_label("Copy")
                .value(42.)
                .value_text("42%"),
        )
        .child(
            Progress::new("progress-files")
                .accessibility_label("Files")
                .value(37.5)
                .segments(8)
                .value_text("3 of 8 files"),
        )
        .child(
            Progress::new("progress-waiting")
                .accessibility_label("Waiting")
                .loading(true),
        )
}

/// A card of each state, and rows.
fn things(theme: &Theme) -> impl IntoElement {
    let picture = || div().h(px(54.)).bg(theme.panel2());
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .gap(px(10.))
                .child(
                    div().flex_1().min_w_0().child(
                        Card::new("card-new", "A new one")
                            .media(
                                picture()
                                    .relative()
                                    .child(
                                        CornerLabel::new("badge-state", "Waiting")
                                            .fill(Fill::Warning),
                                    )
                                    .child(
                                        CornerLabel::new("badge-length", "12:04")
                                            .corner(Corner::BottomRight),
                                    ),
                            )
                            .meta("12:04")
                            .on(Fill::Panel)
                            .cut(cut(Chamfer::Row))
                            .new_mark(true)
                            .on_click(|_, _, _| {}),
                    ),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        Card::new(
                            "card-chosen",
                            "A chosen one, with a name too long for its two lines",
                        )
                        .media(picture())
                        .meta("Kept")
                        .on(Fill::Panel)
                        .selected(true),
                    ),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        Card::new("card-offline", "Out of reach")
                            .media(picture())
                            .meta("Not here")
                            .on(Fill::Panel)
                            .offline(true),
                    ),
                ),
        )
        .child(
            // The places of a picture and a card still coming, and of a picture that will not come.
            div()
                .flex()
                .gap(px(10.))
                .h(px(54.))
                .child(
                    div().flex_1().child(
                        Skeleton::new()
                            .id("place-coming")
                            .accessibility_label("Loading")
                            .words("Loading"),
                    ),
                )
                .child(
                    div().flex_1().child(
                        Skeleton::new()
                            .id("place-card")
                            .accessibility_label("Loading")
                            .cut(cut(Chamfer::Row)),
                    ),
                )
                .child(
                    div().flex_1().child(
                        Skeleton::new()
                            .id("place-none")
                            .accessibility_label("No picture")
                            .words("None")
                            .still(),
                    ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    ListItem::new("row-new")
                        .title("A new row")
                        .meta("Today")
                        .new_mark(true),
                )
                .child(
                    ListItem::new("row-chosen")
                        .title("A chosen row")
                        .meta("Yesterday")
                        .selected(true),
                ),
        )
}

/// A button that opens the example dialog, and a strip drawn dark whatever the look.
fn dialog_and_dark() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(12.))
        .child(
            Button::new("dialog-open")
                .label("Open a dialog")
                .on_click(|_, window, cx| {
                    window.open_dialog(cx, |dialog, _, _| settings(dialog));
                }),
        )
        .child(in_mode(ThemeMode::Dark, dark_strip()))
}

/// A player's strip, in whatever look it is drawn.
#[derive(IntoElement)]
struct DarkStrip;

fn dark_strip() -> DarkStrip {
    DarkStrip
}

impl saseon::RenderOnce for DarkStrip {
    fn render(self, window: &mut Window, cx: &mut saseon::App) -> impl IntoElement {
        let theme = *cx.theme();
        let seek = window.use_keyed_state("dark-seek", cx, |_, _| {
            SliderState::new().max(1.).step(0.05).default_value(0.3)
        });
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .p(px(8.))
            .w(px(260.))
            .fill(Fill::Ground, &theme)
            .child(
                Button::icon_only("dark-play", IconName::Play, "Play")
                    .small()
                    .plate()
                    .disabled(true),
            )
            .child(
                div().flex_1().child(
                    Slider::new(&seek)
                        .id("dark-seek")
                        .accessibility_label("Position")
                        .reach(0.5),
                ),
            )
    }
}

/// The example dialog, as the window's layers open it.
fn settings(dialog: Dialog) -> Dialog {
    dialog
        .title("Settings")
        .note("0.4.0")
        .detail("Only the example changes")
        // Return is Save, the plate button.
        .on_ok(|_, _, _| true)
        .child(static_text(
            "dialog-body",
            "A dialog holds any body and any commands.",
            div().child("A dialog holds any body and any commands."),
        ))
        .action(
            Button::new("dialog-cancel")
                .label("Cancel")
                .ghost()
                .on_click(|_, window, cx| window.close_dialog(cx)),
        )
        .action(
            Button::new("dialog-save")
                .label("Save")
                .plate()
                .on_click(|_, window, cx| window.close_dialog(cx)),
        )
}

fn ask(answer: Option<bool>, cx: &mut Context<Gallery>) -> impl IntoElement {
    if let Some(confirmed) = answer {
        let message = if confirmed {
            "Example removed"
        } else {
            "Cancelled"
        };
        return div()
            .id("ask-result")
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.))
            .child(
                Notification::new()
                    .icon(IconName::Info)
                    .accessibility_label(message)
                    .part(message),
            )
            .child(
                Button::new("reset-example")
                    .label("Reset example")
                    .icon(IconName::Undo)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.answer = None;
                        cx.notify();
                    })),
            )
            .into_any_element();
    }
    let (ok, cancel) = (
        cx.listener(|this, _: &ClickEvent, _, cx| {
            this.answer = Some(true);
            cx.notify();
        }),
        cx.listener(|this, _: &ClickEvent, _, cx| {
            this.answer = Some(false);
            cx.notify();
        }),
    );
    AlertDialog::new(cx)
        .icon(IconName::Trash)
        .title("Remove this one?")
        .description("This only changes the example.")
        .confirm()
        .ok_text("Remove")
        .ok_variant(ButtonVariant::Danger)
        .on_ok(move |event, window, cx| {
            ok(event, window, cx);
            true
        })
        .on_cancel(move |event, window, cx| {
            cancel(event, window, cx);
            true
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::assets::Assets;
    use saseon::test::{self, Need, Pair, SceneTest, TestWindowExt as _};
    use saseon::theme::{Scheme, ThemeMode};
    use saseon::{TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::WINDOW;

    const LOOKS: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];

    /// The gallery as it is drawn on macOS, so the scene is the same whichever OS draws it. It opens on its library.
    fn library() -> Gallery {
        Gallery {
            platform: "MACOS",
            ..Gallery::new()
        }
    }

    /// The same on the page of examples.
    fn examples() -> Gallery {
        Gallery {
            page: Page::Examples,
            ..library()
        }
    }

    #[test]
    fn the_gallery_keeps_its_scene_in_each_look() {
        let (width, height) = WINDOW;
        for (look, name) in LOOKS {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
            scene.app().update(|cx| {
                saseon::init(cx);
                cx.set_global(Theme::new(&Scheme::SASEON, look));
                // The new ring then stands whole instead of at some point of its sweep.
                cx.set_reduce_motion(true);
            });
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw_after(
                    size(px(width), px(height)),
                    |_, cx| cx.new(|_| library()),
                    |window, cx| {
                        window.dispatch_event(
                            saseon::PlatformInput::MouseMove(saseon::MouseMoveEvent {
                                position: saseon::point(px(2.), px(100.)),
                                ..Default::default()
                            }),
                            cx,
                        );
                    }
                )
            );
        }
    }

    #[saseon::test]
    fn the_gallery_keeps_what_a_screen_reader_is_told(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (_gallery, window) = cx.add_window_view(|_, _| library());
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!("structure", test::a11y_tree(&mut window));
    }

    #[saseon::test]
    fn the_gallery_changes_look_and_resets_its_example(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (gallery, window) = cx.add_window_view(|_, _| examples());
        // As wide as the window, so the switches stand where its scene has them, and tall enough that every card is in
        // view without scrolling.
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1 * 3.)));
        window.run_until_parked();
        let click = |window: &mut VisualTestContext, id| {
            let at = window
                .debug_bounds(id)
                .expect("the example is visible")
                .center();
            window.simulate_click(at, saseon::Modifiers::none());
            window.run_until_parked();
        };
        click(window, "look-dark");
        assert_eq!(window.update(|_, cx| cx.theme().mode()), ThemeMode::Dark);
        click(window, "look-light");
        assert_eq!(window.update(|_, cx| cx.theme().mode()), ThemeMode::Light);
        // Centres of the six switches in their card, from its first button on, including both dimmed switches.
        let first = window
            .debug_bounds("look-light")
            .expect("the card is visible")
            .origin;
        for (x, y) in [
            (21., 63.),
            (77., 63.),
            (133., 63.),
            (189., 63.),
            (383., 101.),
            (383., 139.),
        ] {
            window.simulate_click(
                first + saseon::point(px(x), px(y)),
                saseon::Modifiers::none(),
            );
            window.run_until_parked();
        }
        assert_eq!(
            gallery.read_with(window, |view, _| view.switches),
            [true, false, false, true, false]
        );
        insta::assert_snapshot!("switched", test::a11y_tree(window));
        for (id, result) in [("ask-cancel", false), ("ask-yes", true)] {
            click(window, id);
            assert_eq!(
                gallery.read_with(window, |view, _| view.answer),
                Some(result)
            );
            click(window, "reset-example");
            assert_eq!(gallery.read_with(window, |view, _| view.answer), None);
        }
    }

    #[saseon::test]
    fn the_example_dialog_opens_over_the_gallery_and_escape_closes_it(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
            saseon::app::install(cx, saseon::app::Commands::new("saseon"));
        });
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (_, mut window) = test::open(cx, |_, _| examples());
        let window = &mut window;
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1 * 5.)));
        window.run_until_parked();
        let at = window
            .debug_bounds("dialog-open")
            .expect("the button is visible")
            .center();
        window.simulate_click(at, saseon::Modifiers::none());
        test::marks();
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        // The marks are written as assistive technology reads the tree.
        let tree = test::a11y_tree(window);
        assert!(
            tree.contains("Button \"Close\"  on_action=Click,Focus  focused"),
            "{tree}"
        );
        insta::assert_snapshot!(
            "dialog",
            format!(
                "{}\n{}",
                test::marks(),
                test::boxes(window, &["dialog", "dialog-close", "dialog-save"])
            )
        );
        // A switch's disabled is the behaviour layer's own now, which the marks don't record (#59).
        for id in ["Dimmed", "Dimmed and on"] {
            assert_eq!(
                window.update(|window, _| window.find(id).disabled()),
                Some(true),
                "{id}"
            );
        }
        let open = |window: &mut VisualTestContext| window.update(WindowExt::has_active_dialog);
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!open(window));
        // Return is Save from anywhere in it.
        window.simulate_click(at, saseon::Modifiers::none());
        assert!(open(window));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(!open(window));
        // A button's or a tag's disabled is the behaviour layer's own now, which the marks don't record (#59).
        for id in ["chip-off", "danger-locked", "dark-play", "locked"] {
            assert_eq!(
                window.update(|window, _| window.find(id).disabled()),
                Some(true),
                "{id}"
            );
        }
    }

    #[saseon::test]
    fn the_screens_page_shows_each_screen_in_each_scheme_and_look(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let (gallery, mut window) = test::open(cx, |_, _| Gallery {
            page: Page::Screens,
            ..Gallery::new()
        });
        let window = &mut window;
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        let click = |window: &mut VisualTestContext, id: &'static str| {
            let at = window.debug_bounds(id).expect(id).center();
            window.simulate_click(at, saseon::Modifiers::none());
            window.run_until_parked();
        };
        for (id, screen) in [
            ("screen-rig", Screen::Rig),
            ("screen-settings", Screen::Settings),
            ("screen-states", Screen::States),
            ("screen-styles", Screen::Styles),
            ("screen-desk", Screen::Desk),
        ] {
            click(window, id);
            assert_eq!(
                gallery.read_with(window, |gallery, _| gallery.screen.0),
                screen
            );
        }
        click(window, "scheme-silseon");
        click(window, "window-dark");
        let theme = window.update(|_, cx| *cx.theme());
        assert_eq!(
            (theme.scheme().name(), theme.mode()),
            ("silseon", ThemeMode::Dark)
        );
        assert!(
            test::a11y_tree(window).contains("Tab \"Desk\""),
            "the screen stays"
        );
    }

    #[saseon::test]
    fn the_strip_repaints_without_a_button_or_forced_draw(cx: &mut TestAppContext) {
        use std::fmt::Write as _;
        let theme = Theme::new(&Scheme::SASEON, ThemeMode::Light);
        cx.update(|cx| cx.set_global(theme));
        cx.update(|cx| saseon::test::system(cx, saseon::OperatingSystem::Mac));
        let (_, window) = cx.add_window_view(|_, _| Gallery {
            platform: "MACOS",
            ..Gallery::new()
        });
        window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
        window.run_until_parked();
        let mut trace = String::new();
        for (step, x, y, expected) in [
            ("outside", 480., 100., theme.panel()),
            ("blank", 480., 46., theme.panel2()),
            ("label", 280., 46., theme.panel2()),
            ("leave", 480., 100., theme.panel()),
            ("padding", 500., 85., theme.panel2()),
            ("tab", 600., 46., theme.panel2()),
            ("blank again", 480., 46., theme.panel2()),
            ("outside again", 480., 100., theme.panel()),
            ("top edge", 480., 1., theme.panel2()),
            ("exit above", 480., -1., theme.panel()),
            ("return", 480., 1., theme.panel2()),
            ("exit at boundary", 480., 0., theme.panel()),
        ] {
            let position = saseon::point(px(x), px(y));
            if y <= 0. {
                window.simulate_event(saseon::MouseExitEvent {
                    position,
                    ..Default::default()
                });
            } else {
                window.simulate_mouse_move(position, None, saseon::Modifiers::none());
            }
            window.run_until_parked();
            let fill = window.update(|window, _| {
                window
                    .painted_quads()
                    .iter()
                    .find(|quad| {
                        quad.bounds.size == size(px(WINDOW.0), px(92.)).scale(window.scale_factor())
                    })
                    .and_then(|quad| quad.background.as_solid())
                    .expect("full-width title fill")
            });
            assert_eq!(test::hex(fill), test::hex(expected), "{step}");
            writeln!(trace, "{step} ({x},{y}) {}", test::hex(fill)).expect("writing to a string");
        }
        insta::assert_snapshot!("hover_trace", trace);
    }

    const LINE: &str = "ink on panel: the header's micro line";
    const RING: &str = "ink on panel: the header's live ring";
    const HOVER: &str = "ink on hovered panel: the header's micro line and ring";
    const NAME: &str = "onaccent on accent: the name in the header, 50px bold";

    /// The pairs the gallery draws itself, beside those of saseon's parts.
    fn pairs_drawn(theme: &Theme) -> [Pair; 8] {
        [
            Pair::new(LINE, theme.ink(), theme.panel(), Need::Text),
            Pair::new(RING, theme.ink(), theme.panel(), Need::Graphic),
            Pair::new(HOVER, theme.ink(), theme.panel2(), Need::Text),
            Pair::new(
                "onplate on hovered plate: primary button",
                theme.onplate(),
                theme.hover(theme.plate()),
                Need::Text,
            ),
            Pair::new(
                "onaccent on hovered accent: switch knob",
                theme.onaccent(),
                theme.hover(theme.accent()),
                Need::Graphic,
            ),
            Pair::new(
                "muted on hovered panel: status mark and text",
                theme.muted(),
                theme.panel2(),
                Need::Text,
            ),
            Pair::new(
                "onplate on error: close and confirmation",
                theme.onplate(),
                theme.pair(
                    saseon::theme::Role::Error,
                    saseon::theme::Shade::S800,
                    saseon::theme::Shade::S200,
                ),
                Need::Text,
            ),
            Pair::new(NAME, theme.onaccent(), theme.accent(), Need::LargeText),
        ]
    }

    /// The pairs under what they need, by scheme and look, each with the issue that is to bring it up: none since
    /// bunny-holes/saseon#10. A new one fails the test, and so does one of these once it passes.
    const UNDER: [(&str, ThemeMode, &str); 0] = [];

    #[test]
    fn what_the_gallery_draws_itself_has_the_contrast_it_needs_or_is_known_not_to() {
        let mut table = String::new();
        for scheme in Scheme::ALL {
            for (look, look_name) in LOOKS {
                let pairs = pairs_drawn(&Theme::new(scheme, look));
                table.push_str(scheme.name());
                table.push(' ');
                table.push_str(look_name);
                table.push('\n');
                table.push_str(&test::contrast_table(&pairs));
                let under: Vec<&str> = pairs
                    .iter()
                    .filter(|pair| !pair.passes())
                    .map(saseon::test::Pair::what)
                    .collect();
                let known: Vec<&str> = UNDER
                    .into_iter()
                    .filter(|(name, known_look, _)| *name == scheme.name() && *known_look == look)
                    .map(|(_, _, what)| what)
                    .collect();
                assert_eq!(
                    under,
                    known,
                    "{} {look_name}: the pairs under what they need",
                    scheme.name()
                );
            }
        }
        insta::assert_snapshot!("contrast", table);
    }
}
