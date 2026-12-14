//! Small pieces of text that more than one View sets the same way.

use std::sync::Arc;

use gpui::{
    App, AvailableSpace, Bounds, Div, Element, ElementId, FontId, FontWeight, GlobalElementId,
    GlyphId, Hsla, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString,
    Size, Style, Styled, TextOverflow, Window, div, point, px, size,
};

use crate::theme::{DISPLAY, MONO, SANS};

/// A compact wordmark in the display face. The surrounding strip supplies its colour.
pub fn title(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(DISPLAY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(18.))
        .line_height(px(24.))
        .child(text.into())
}

/// A named step of text: its font, size, weight and line height, so an app names what a line is and never sets a size.
/// [`Styling::step`](crate::style::Styling::step) sets one on any element; its colour is a
/// [`Tone`](crate::theme::Tone).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// 12px on 16px, regular: notes and details under a line.
    Small,
    /// 12px on 16px, semibold: a field's name, a chip, a short label.
    Label,
    /// 14px on 20px, regular: what a window says.
    Body,
    /// 14px on 20px, semibold: a name in a list, a word that matters.
    Strong,
    /// 16px on 24px, medium: the first line of a box.
    Lead,
    /// 18px on 24px, semibold: the title of a section or a dialog.
    Title,
    /// 26px on 34px in the display face: the name of a screen.
    Heading,
    /// 34px on 40px in the display face: a figure read from afar, such as a code.
    Figure,
    /// 12px on 16px in the mono face: a value, an address, a line of facts.
    Mono,
}

impl Step {
    /// The family, the size and the line height in pixels, and the weight of the step.
    pub const fn font(self) -> (&'static str, f32, f32, FontWeight) {
        match self {
            Self::Small => (SANS, 12., 16., FontWeight::NORMAL),
            Self::Label => (SANS, 12., 16., FontWeight::SEMIBOLD),
            Self::Body => (SANS, 14., 20., FontWeight::NORMAL),
            Self::Strong => (SANS, 14., 20., FontWeight::SEMIBOLD),
            Self::Lead => (SANS, 16., 24., FontWeight::MEDIUM),
            Self::Title => (SANS, 18., 24., FontWeight::SEMIBOLD),
            Self::Heading => (DISPLAY, 26., 34., FontWeight::SEMIBOLD),
            Self::Figure => (DISPLAY, 34., 40., FontWeight::SEMIBOLD),
            Self::Mono => (MONO, 12., 16., FontWeight::NORMAL),
        }
    }

    /// Every step, from the smallest.
    pub const ALL: [Self; 9] = [
        Self::Small,
        Self::Label,
        Self::Body,
        Self::Strong,
        Self::Lead,
        Self::Title,
        Self::Heading,
        Self::Figure,
        Self::Mono,
    ];
}

/// What a line or a box shows for a value that is not known: the draft's dash.
pub const NO_VALUE: &str = "\u{2014}";

/// The size of `.micro` in the draft (`design/src/routes/layout.css` in bunny-holes/burrow).
const MICRO_SIZE: f32 = 11.5;

/// The draft's `.micro` letter spacing, in em.
const MICRO_SPACING: f32 = 0.14;

/// The draft's `.micro` line height, in em.
const MICRO_LINE_HEIGHT: f32 = 1.2;

/// A small line in the mono font, spaced and tall as the draft's `.micro`, drawn as it is given. The draft upper-cases
/// `.micro` with CSS, which maps case by the page's language; GPUI maps case with no language, so the caller and its
/// translations give the case the line is shown in (`PORT`). The colour is left to the caller, since it depends on what
/// the line sits on.
///
/// GPUI text has no letter spacing, so the line is drawn by `SpacedLine`.
pub fn micro(text: &str) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(MICRO_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .line_height(px(MICRO_SIZE * MICRO_LINE_HEIGHT))
        .child(spaced_line(text.to_owned(), MICRO_SPACING))
}

/// One line of text with `spacing_em` after every letter, in the text style around it and as it is given. GPUI text has no letter spacing, so the line is drawn by `SpacedLine`.
pub fn spaced_line(text: impl Into<SharedString>, spacing_em: f32) -> impl IntoElement {
    SpacedLine {
        text: text.into(),
        spacing_em,
    }
}

/// One line of text with the same space after every letter, as CSS `letter-spacing` adds it. GPUI text has no letter
/// spacing; for a monospace font this matches the draft exactly. It takes its font, size, colour and truncation from
/// the text style around it.
struct SpacedLine {
    text: SharedString,
    spacing_em: f32,
}

/// A glyph of the line, placed with the spaces of the letters before it.
struct PlacedGlyph {
    font_id: FontId,
    id: GlyphId,
    /// From the left of the line.
    left: Pixels,
    /// The right edge of the letter and the space after it.
    right: Pixels,
}

/// A line shaped and spaced, ready to be drawn from the baseline.
struct SpacedShape {
    glyphs: Vec<PlacedGlyph>,
    /// The width with the space after the last letter, as CSS counts it.
    width: Pixels,
    font_size: Pixels,
    color: Hsla,
    ascent: Pixels,
    descent: Pixels,
}

/// What `request_layout` hands to `paint`.
struct SpacedLayout {
    line: Arc<SpacedShape>,
    line_height: Pixels,
    /// Set when the text style asks for `.truncate()`.
    ellipsis: Option<Arc<SpacedShape>>,
}

impl Element for SpacedLine {
    type RequestLayoutState = SpacedLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, SpacedLayout) {
        let style = window.text_style();
        let rem_size = window.rem_size();
        let font_size = style.font_size.to_pixels(rem_size);
        // Not `line_height_in_pixels`: that rounds, and the draft's 13.8px line would become 14px.
        let line_height = style.line_height.to_pixels(style.font_size, rem_size);
        let spacing = font_size * self.spacing_em;

        let line = Arc::new(shape(window, &self.text, &style, spacing));
        let ellipsis = match &style.text_overflow {
            Some(TextOverflow::Truncate(ellipsis)) => {
                Some(Arc::new(shape(window, ellipsis, &style, spacing)))
            }
            // Nothing uses these two, so they are not cut: the line is drawn whole and overflows.
            Some(TextOverflow::TruncateStart(_) | TextOverflow::TruncateMiddle(_)) | None => None,
        };

        let natural_width = line.width;
        let layout_id = window.request_measured_layout(
            Style::default(),
            move |known: Size<Option<Pixels>>, available: Size<AvailableSpace>, _, _| {
                // A line that may be cut shrinks to the room it is given, as GPUI text does.
                let width = known.width.unwrap_or(match available.width {
                    AvailableSpace::Definite(room) => natural_width.min(room),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => natural_width,
                });
                size(width, line_height)
            },
        );
        (
            layout_id,
            SpacedLayout {
                line,
                line_height,
                ellipsis,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _layout: &mut SpacedLayout,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut SpacedLayout,
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let line = &layout.line;
        // The same baseline GPUI's own text uses: the line is centred in its height.
        let top = (layout.line_height - line.ascent - line.descent) / 2.;
        let baseline = bounds.origin.y + top + line.ascent;

        let (kept, ellipsis) = match &layout.ellipsis {
            Some(ellipsis) if bounds.size.width < line.width => {
                let room = bounds.size.width - ellipsis.width;
                let kept = line.glyphs.iter().take_while(|glyph| glyph.right <= room);
                (kept.count(), Some(ellipsis))
            }
            _ => (line.glyphs.len(), None),
        };

        window.paint_layer(|window| {
            for glyph in &line.glyphs[..kept] {
                paint_glyph(window, line, glyph, bounds.origin.x, baseline);
            }
            if let Some(ellipsis) = ellipsis {
                let left = bounds.origin.x
                    + kept
                        .checked_sub(1)
                        .map_or(Pixels::ZERO, |last| line.glyphs[last].right);
                for glyph in &ellipsis.glyphs {
                    paint_glyph(window, ellipsis, glyph, left, baseline);
                }
            }
        });
    }
}

fn paint_glyph(
    window: &mut Window,
    shape: &SpacedShape,
    glyph: &PlacedGlyph,
    left: Pixels,
    baseline: Pixels,
) {
    // A glyph that cannot be drawn leaves out its own letter and nothing else, so the line goes on without it, as it
    // does in GPUI's own text.
    window
        .paint_glyph(
            point(left + glyph.left, baseline),
            glyph.font_id,
            glyph.id,
            shape.font_size,
            shape.color,
        )
        .ok();
}

/// Shapes `text` in the text style around the element and puts `spacing` after every letter.
fn shape(
    window: &Window,
    text: &SharedString,
    style: &gpui::TextStyle,
    spacing: Pixels,
) -> SpacedShape {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let shaped =
        window
            .text_system()
            .layout_line(text, font_size, &[style.to_run(text.len())], None);

    let letters_before =
        |index: usize| text.get(..index).map_or(0, |before| before.chars().count());
    let space_before = |index: usize| spacing * letters_before(index) as f32;

    // A letter ends where the next one starts, even when a fallback font puts the next one in another run.
    let shaped_glyphs: Vec<_> = shaped
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
        .collect();
    let glyphs = shaped_glyphs
        .iter()
        .enumerate()
        .map(|(n, &(font_id, glyph))| {
            let advance_end = shaped_glyphs
                .get(n + 1)
                .map_or(shaped.width, |(_, next)| next.position.x);
            PlacedGlyph {
                font_id,
                id: glyph.id,
                left: glyph.position.x + space_before(glyph.index),
                right: advance_end + space_before(glyph.index) + spacing,
            }
        })
        .collect();

    SpacedShape {
        glyphs,
        width: shaped.width + spacing * text.chars().count() as f32,
        font_size,
        color: style.color,
        ascent: shaped.ascent,
        descent: shaped.descent,
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::sync::Arc;

    use gpui::{
        AnyElement, Context, InteractiveElement as _, IntoElement, Pixels, Render, TestAppContext,
        TestDispatcher, Window, div, px,
    };

    use super::*;
    use crate::assets;

    /// Shows whatever `make` builds, so a test can draw one element and read the box of a `debug_selector` in it.
    struct Probe {
        make: fn() -> AnyElement,
    }

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            (self.make)()
        }
    }

    /// The box the `"probe"` element takes. The platform's own text system is used, since the test one measures every
    /// letter as zero wide, and `#[gpui::test]` would give that one.
    fn size_of_probe(make: fn() -> AnyElement) -> (Pixels, Pixels) {
        let mut app = TestAppContext::build_with_text_system(
            TestDispatcher::new(0),
            None,
            Arc::new(gpui_platform_apple::AppleTextSystem::new()),
        );
        app.update(assets::load_fonts);
        let (_probe, window) = app.add_window_view(|_, _| Probe { make });
        window.run_until_parked();
        let bounds = window.debug_bounds("probe").expect("the probe is drawn");
        (bounds.size.width, bounds.size.height)
    }

    /// GPUI rounds a measured size up to whole device pixels, and the test window has two per pixel: a box is never
    /// smaller than what its content asks for, and at most half a pixel bigger.
    fn assert_snapped_up_from(actual: Pixels, asked: f32) {
        let actual = f32::from(actual);
        assert!(
            (asked - 0.001..=asked + 0.5).contains(&actual),
            "{actual} is not {asked} snapped up to a device pixel"
        );
    }

    #[test]
    fn micro_spaces_its_letters_as_the_draft_does() {
        let (width, height) = size_of_probe(|| {
            div()
                .flex()
                .child(
                    micro("BURROW")
                        .debug_selector(|| "probe".to_owned())
                        .self_start(),
                )
                .into_any_element()
        });
        // Six letters, each 0.6em of 11.5px advance plus 0.14em of space after it; the line is 1.2em high.
        assert_snapped_up_from(width, 6. * (6.9 + 1.61));
        assert_snapped_up_from(height, 13.8);
    }

    /// With `tabular`, every digit is as wide as every other, so a number that runs keeps its width; without, a one is
    /// narrower than a zero in the sans face.
    #[test]
    fn tabular_figures_are_one_width() {
        use crate::style::Styling as _;

        let (ones, _) = size_of_probe(|| {
            div()
                .flex()
                .child(
                    div()
                        .debug_selector(|| "probe".to_owned())
                        .step(Step::Body)
                        .tabular()
                        .child("1111"),
                )
                .into_any_element()
        });
        let (zeros, _) = size_of_probe(|| {
            div()
                .flex()
                .child(
                    div()
                        .debug_selector(|| "probe".to_owned())
                        .step(Step::Body)
                        .tabular()
                        .child("0000"),
                )
                .into_any_element()
        });
        let (proportional, _) = size_of_probe(|| {
            div()
                .flex()
                .child(
                    div()
                        .debug_selector(|| "probe".to_owned())
                        .step(Step::Body)
                        .child("1111"),
                )
                .into_any_element()
        });
        assert_eq!(ones, zeros);
        assert!(proportional < ones, "{proportional:?} < {ones:?}");
    }

    /// A name as long as the ones a video site gives.
    const LONG: &str = "Fenerbahçe vs. Trabzonspor - Highlights | Trendyol Süper Lig - Week 14, the whole match \
                        in ten minutes";

    /// `text` in the body step, 180px wide, clamped to `lines` lines or not at all: the lines GPUI lays it out in.
    struct Clamped {
        text: &'static str,
        lines: Option<usize>,
        laid_out: Option<gpui::TextLayout>,
    }

    impl Render for Clamped {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            use crate::style::Styling as _;

            let text = gpui::StyledText::new(self.text);
            self.laid_out = Some(text.layout().clone());
            let line = div().w(px(180.)).step(Step::Body);
            match self.lines {
                Some(lines) => line.clamp(lines),
                None => line,
            }
            .child(text)
        }
    }

    /// The lines `text` is drawn in, clamped to `lines` or not.
    fn lines_of(text: &'static str, lines: Option<usize>) -> Vec<String> {
        let mut app = TestAppContext::build_with_text_system(
            TestDispatcher::new(0),
            None,
            Arc::new(gpui_platform_apple::AppleTextSystem::new()),
        );
        app.update(assets::load_fonts);
        let (clamped, window) = app.add_window_view(|_, _| Clamped {
            text,
            lines,
            laid_out: None,
        });
        window.run_until_parked();
        let wrapped = clamped.read_with(&app, |clamped, _| {
            clamped
                .laid_out
                .as_ref()
                .expect("the text is drawn")
                .wrapped_text()
        });
        wrapped.lines().map(str::to_owned).collect()
    }

    #[test]
    fn a_clamped_text_ends_its_last_line_in_an_ellipsis() {
        let whole = lines_of(LONG, None);
        assert!(
            whole.len() > 2,
            "the name takes more than two lines: {whole:?}"
        );
        assert!(whole.iter().all(|line| !line.contains('…')), "{whole:?}");

        let clamped = lines_of(LONG, Some(2));
        assert_eq!(clamped.len(), 2, "{clamped:?}");
        let last = clamped.last().expect("two lines");
        assert!(
            last.ends_with('…'),
            "the last line ends in an ellipsis: {clamped:?}"
        );
        assert!(
            LONG.starts_with(clamped[0].trim_end()),
            "the first line is the name's start: {clamped:?}"
        );

        let one = lines_of(LONG, Some(1));
        assert_eq!(one.len(), 1, "{one:?}");
        assert!(one[0].ends_with('…'), "{one:?}");
    }

    #[test]
    fn a_clamped_text_that_fits_is_drawn_whole() {
        assert_eq!(lines_of("Short name", Some(2)), ["Short name"]);
    }

    #[test]
    fn a_truncated_micro_stays_inside_its_box() {
        let (width, _) = size_of_probe(|| {
            div()
                .flex()
                .w(px(30.))
                .overflow_hidden()
                .child(
                    micro("FOUND NEARBY")
                        .truncate()
                        .debug_selector(|| "probe".to_owned()),
                )
                .into_any_element()
        });
        assert!(width <= px(30.), "{width:?} fits the 30px box");
    }
}

#[cfg(test)]
mod scene_tests {
    use gpui::{AppContext as _, Context, Render, Window, px, size};

    use super::*;
    use crate::assets::Assets;
    use crate::testing::SceneTest;
    use crate::theme::{Look, Scheme, Theme};

    /// A micro line and a line spaced as a tip's, each in the colour it is drawn in.
    struct Lines;

    impl Render for Lines {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::new(&Scheme::SASEON, Look::Light);
            div()
                .absolute()
                .left(px(10.))
                .top(px(10.))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(8.))
                .child(micro("PORT").text_color(theme.muted))
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(11.))
                        .line_height(px(11.))
                        .text_color(theme.ink)
                        .child(spaced_line("Latency", 0.06)),
                )
        }
    }

    #[test]
    fn spaced_lines_keep_their_scene() {
        let mut scene = SceneTest::new(Assets);
        insta::assert_snapshot!(
            "scene_lines",
            scene.draw(size(px(120.), px(60.)), |_, cx| cx.new(|_| Lines))
        );
    }
}
