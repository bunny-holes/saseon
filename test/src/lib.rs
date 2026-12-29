//! Text a test can keep instead of a picture, from the cheapest: the colours of a theme and the contrast of the pairs
//! drawn with them; what a screen reader is told and where the boxes stand; and everything a frame draws, with no GPU
//! and no window, on any OS. A test snapshots the text (saseon keeps it with insta, in `snapshots/` beside the test), so
//! a change of look shows as a diff of it.
//!
//! It is the crate `saseon-test`, which saseon re-exports as `saseon::test` behind its `test-support` feature, for an
//! app's dev-dependencies: the same saseon as in `[dependencies]`, with `features = ["test-support"]`. It knows nothing
//! of saseon's parts: what starts the UI under test and the root a window's view stands under come from a [`Harness`],
//! and saseon's own (`saseon::test::Saseon`) starts saseon and draws its frame, as an app's window has it.
//!
//! GPUI Kit's UI test helpers come with it, from `saseon-kit`: [`TestWindowExt`] clicks, hovers, drags and presses keys
//! on a window (`window.press("enter", cx)` sends the key down and up), [`TestQueryExt`] finds what an element drew, and
//! [`TestAppContextExt`] waits for a state.
//!
//! An app's snapshots depend on these formats, so each is written down where it is made, and a change to one is a
//! breaking change. Every length is in logical pixels, rounded to two places with the trailing zeros dropped (`100`,
//! `12.5`, `81.41`). Every colour is [`hex`]. Columns are padded with spaces to the widest entry and kept apart by at
//! least two.

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::marker::PhantomData;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gpui::{
    AnyView, AnyWindowHandle, App, AppContext as _, AssetSource, AtlasKey, AtlasTextureId,
    AtlasTile, Background, Bounds, Context, Corners, DevicePixels, Edges, Entity, Font, FontId,
    FontMetrics, FontRun, GlyphId, HeadlessAppContext, HeadlessAtlas, Hsla, LineLayout,
    NoopTextSystem, Pixels, PlatformAtlas, PlatformHeadlessRenderer, PlatformTextSystem, Point,
    Render, RenderGlyphParams, Result, Rgba, ScaledPixels, Scene, Size, TestAppContext,
    TextRenderingMode, TransformationMatrix, VisualTestContext, Window, point, size,
};
use image::RgbaImage;
use serde_json::Value;

use saseon_theme::{Role, Scheme, Shade, Theme};

pub use saseon_kit::test::{
    ClickOptions, ElementSnapshot, ScopedWindow, TestAppContextExt, TestEventExt, TestInput,
    TestQueryExt, TestSupportExt, TestWindowExt,
};

/// What a test starts before it draws, as an app does: the UI crate under test and the root a window's view stands under.
/// saseon's is `saseon::test::Saseon`, which starts saseon (`saseon::init`) and roots a view as `saseon::open_window`
/// does; [`Bare`] starts only the behaviour layer under the parts and roots a view in its root alone.
pub trait Harness: 'static {
    /// Starts the UI in `cx`, once, before the first window, as an app's start does.
    fn init(cx: &mut App);

    /// The root of a window whose view is `view`.
    fn root(
        view: AnyView,
        window: &mut Window,
        cx: &mut Context<gpui_base::Root>,
    ) -> gpui_base::Root;
}

/// The behaviour layer under the parts alone: `gpui_base::init`, and its root round the view with nothing more.
pub struct Bare;

impl Harness for Bare {
    fn init(cx: &mut App) {
        gpui_base::init(cx);
    }

    fn root(
        view: AnyView,
        window: &mut Window,
        cx: &mut Context<gpui_base::Root>,
    ) -> gpui_base::Root {
        gpui_base::Root::new(view, window, cx)
    }
}

/// Opens a window with the view `build` makes, under the root `H` puts it in and with the UI started by `H`, and makes
/// it the active window, the one the keys go to (the test platform opens a window inactive). Tab and Shift-Tab move the
/// focus only under that root, and a dialog's Enter and Escape are its keys, so a test that presses them opens its
/// window here. `saseon::test::open` is this with saseon's harness.
///
/// # Panics
///
/// When the test platform cannot open the window, which it always can.
pub fn open_with<H: Harness, V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, VisualTestContext) {
    cx.update(H::init);
    let mut made = None;
    let root = cx.add_window(|window, cx| {
        let view = cx.new(|cx| build(window, cx));
        made = Some(view.clone());
        H::root(view.into(), window, cx)
    });
    let view = made.expect("the window builds its view");
    let mut window = VisualTestContext::from_window(root.into(), cx);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    (view, window)
}

/// A colour as the screen shows it: `#rrggbb`, or `#rrggbbaa` when it is not opaque, each channel rounded to the nearest
/// of its 256 steps.
pub fn hex(color: Hsla) -> String {
    let Rgba { r, g, b, a } = color.to_rgb();
    let [r, g, b, a] = [r, g, b, a].map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
    if a == u8::MAX {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// Lines of columns, each padded to its widest entry and kept apart by two spaces, the last left as it is.
fn columns(rows: &[Vec<String>]) -> String {
    let count = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..count)
        .map(|column| {
            rows.iter()
                .filter_map(|row| row.get(column))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    let mut text = String::new();
    for row in rows {
        let mut line = String::new();
        for (column, cell) in row.iter().enumerate() {
            if column + 1 == row.len() {
                line.push_str(cell);
            } else {
                let pad = widths[column] - cell.chars().count();
                line.push_str(cell);
                line.push_str(&" ".repeat(pad + 2));
            }
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

/// Every colour of `scheme`: its name, then a line for each role and shade in Skeleton's order (primary, secondary,
/// tertiary, success, warning, error, surface, each from 50 to 950) with the colour and the colour text takes on it.
///
/// ```text
/// saseon
/// primary-50     #fdf1ec  on #1a0b06
/// primary-100    #fde1d3  on #1a0b06
/// ```
pub fn palette_table(scheme: &Scheme) -> String {
    let rows: Vec<Vec<String>> = Role::ALL
        .into_iter()
        .flat_map(|role| {
            Shade::ALL.into_iter().map(move |shade| {
                vec![
                    format!("{}-{}", role.name(), shade.number()),
                    hex(scheme.color(role, shade)),
                    format!("on {}", hex(scheme.contrast(role, shade))),
                ]
            })
        })
        .collect();
    format!("{}\n{}", scheme.name(), columns(&rows))
}

/// Every token of `theme`: the scheme and the look, then a line for each token, by the name of its field in the order of
/// the fields, then `veil` and `on_veil` ([`Theme::VEIL`], [`Theme::ON_VEIL`]).
///
/// ```text
/// saseon light
/// ground       #d4d4d2
/// panel        #f5f5f3
/// ```
pub fn token_table(theme: &Theme) -> String {
    let look = theme.mode().name();
    let rows: Vec<Vec<String>> = theme
        .tokens()
        .into_iter()
        .map(|(name, color)| vec![name.to_owned(), hex(color)])
        .collect();
    format!("{} {look}\n{}", theme.scheme().name(), columns(&rows))
}

/// WCAG's contrast ratio of `fore` drawn on `back`, from 1 to 21. `fore` is laid over `back` by its alpha first, in sRGB as a
/// screen blends it; `back` is taken as opaque.
pub fn contrast(fore: Hsla, back: Hsla) -> f32 {
    let (fore, back) = (fore.to_rgb(), back.to_rgb());
    let over = |top: f32, under: f32| top * fore.a + under * (1. - fore.a);
    let luminance = |r: f32, g: f32, b: f32| {
        let linear = |channel: f32| {
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    };
    let one = luminance(
        over(fore.r, back.r),
        over(fore.g, back.g),
        over(fore.b, back.b),
    );
    let other = luminance(back.r, back.g, back.b);
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// How much contrast a pair needs, by WCAG 2.2.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need {
    /// Text, 4.5:1 (1.4.3).
    Text,
    /// Text from 24px, or from 18.66px in bold, 3:1 (1.4.3).
    LargeText,
    /// What it takes to see a control, its state or a graphic that says something: its line, a focus ring, a switch's
    /// knob, a status mark. 3:1 (1.4.11).
    Graphic,
}

impl Need {
    /// The least ratio the pair needs.
    pub const fn minimum(self) -> f32 {
        match self {
            Self::Text => 4.5,
            Self::LargeText | Self::Graphic => 3.,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Text => "text >= 4.5",
            Self::LargeText => "large text >= 3",
            Self::Graphic => "graphic >= 3",
        }
    }
}

/// Two colours drawn one on the other, and what for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pair {
    what: &'static str,
    fore: Hsla,
    back: Hsla,
    need: Need,
}

impl Pair {
    /// `fore` drawn on `back`, which needs the contrast `need`. `what` says what is drawn with them, as the table shows
    /// it: "muted on panel: the detail of a question".
    pub const fn new(what: &'static str, fore: Hsla, back: Hsla, need: Need) -> Self {
        Self {
            what,
            fore,
            back,
            need,
        }
    }

    /// What is drawn with them, as the table shows it.
    pub const fn what(&self) -> &'static str {
        self.what
    }

    /// The colour on top: text, a line, a mark.
    pub const fn fore(&self) -> Hsla {
        self.fore
    }

    /// The colour under it.
    pub const fn back(&self) -> Hsla {
        self.back
    }

    /// How much contrast it needs.
    pub const fn need(&self) -> Need {
        self.need
    }

    /// The pair's [`contrast`].
    pub fn ratio(&self) -> f32 {
        contrast(self.fore, self.back)
    }

    /// Whether the ratio is at least what the pair needs, unrounded, as WCAG counts it.
    pub fn passes(&self) -> bool {
        self.ratio() >= self.need.minimum()
    }
}

/// A line for each pair in the order given: what it is, the two colours, the ratio to two places, what it needs, and
/// `ok` or `LOW`.
///
/// ```text
/// ink on panel: text                 #0d0d0f  on #f5f5f3  17.81  text >= 4.5   ok
/// hair on panel: a switch while off  #a1a1a1  on #f5f5f3   2.36  graphic >= 3  LOW
/// ```
pub fn contrast_table(pairs: &[Pair]) -> String {
    let rows: Vec<Vec<String>> = pairs
        .iter()
        .map(|pair| {
            vec![
                pair.what().to_owned(),
                hex(pair.fore),
                format!("on {}", hex(pair.back)),
                format!("{:>5.2}", pair.ratio()),
                pair.need.name().to_owned(),
                if pair.passes() { "ok" } else { "LOW" }.to_owned(),
            ]
        })
        .collect();
    columns(&rows)
}

/// A length in logical pixels as these tables write it: rounded to two places, the trailing zeros dropped.
fn number(value: f32) -> String {
    let rounded = (f64::from(value) * 100.).round() / 100.;
    // Rounding can leave a negative zero, which would read "-0".
    let rounded = if rounded == 0. { 0. } else { rounded };
    format!("{rounded}")
}

/// A box as these tables write it: `x,y wxh` from the window's top left.
fn place(bounds: Bounds<f32>) -> String {
    format!(
        "{},{} {}x{}",
        number(bounds.origin.x),
        number(bounds.origin.y),
        number(bounds.size.width),
        number(bounds.size.height)
    )
}

thread_local! {
    /// What `a11y`'s wrappers marked since `marks` last took it: each element's id with its mark.
    static MARKS: std::cell::RefCell<BTreeSet<(String, &'static str)>> =
        const { std::cell::RefCell::new(BTreeSet::new()) };
}

/// Keeps the marks `node` carries for [`marks`], under the id of the element that wrote it: what a UI crate's wrapper
/// that writes a disabled, modal, multiselectable or hidden flag calls, so a test sees the flag GPUI's dump leaves out.
pub fn note_marks(id: Option<gpui::ElementId>, node: &accesskit::Node) {
    let Some(id) = id else {
        return;
    };
    MARKS.with_borrow_mut(|marks| {
        for (on, mark) in [
            (node.is_modal(), "modal"),
            (node.is_hidden(), "hidden"),
            (node.is_disabled(), "disabled"),
            (node.is_multiselectable(), "multiselectable"),
        ] {
            if on {
                marks.insert((id.to_string(), mark));
            }
        }
    });
}

/// What GPUI's dump of the accessibility tree leaves out: the elements saseon marked modal, hidden, multiselectable
/// or disabled through `a11y` since the last call, one a
/// line as `id  mark`, sorted. It empties the record, so call it once before what the test looks at and once after.
/// It holds what this thread wrote; each test runs in a thread of its own.
pub fn marks() -> String {
    let marks = MARKS.with_borrow_mut(std::mem::take);
    let width = marks.iter().map(|(id, _)| id.len()).max().unwrap_or(0);
    marks
        .into_iter()
        .fold(String::new(), |mut text, (id, mark)| {
            use std::fmt::Write as _;
            let _ = writeln!(text, "{id:width$}  {mark}");
            text
        })
}

/// What a screen reader is told about the window: GPUI's dump of its accessibility tree, a line for each node from the
/// root in the order a screen reader reads them, each child two spaces in from its parent.
///
/// ```text
/// Window
///   Switch "Share the clipboard"  toggled=False
/// ```
///
/// A line is the node's role, its label in quotes when it has one, then its other properties as `name=value`, sorted by
/// name: a word as it is, other text in quotes, a list joined by commas. `focused` ends the line of the node GPUI's focus
/// is on. What changes from run to run or from build to build is left out: AccessKit's ids, the dump's own short ids,
/// when and in which frame it was drawn, and where each node was made, which only a debug build records. GPUI's dump
/// has no disabled, modal or hidden flag; test those on the node an element writes.
///
/// # Panics
///
/// When GPUI has no tree to dump once a screen reader has connected and the window has settled.
pub fn a11y_tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let dump = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("GPUI dumps the tree once a screen reader has connected");
    let tree: Value = serde_json::from_str(&dump).expect("GPUI dumps the tree as JSON");
    let nodes = tree["nodes"].as_object().cloned().unwrap_or_default();
    let focus = tree["gpui_focus"].as_str();
    let mut lines = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(root) = tree["root"].as_str() {
        node_lines(root, 0, &nodes, focus, &mut seen, &mut lines);
    }
    lines.join("\n") + "\n"
}

/// The line of the node `key` names, then the lines of its children, `depth` steps in.
fn node_lines(
    key: &str,
    depth: usize,
    nodes: &serde_json::Map<String, Value>,
    focus: Option<&str>,
    seen: &mut BTreeSet<String>,
    lines: &mut Vec<String>,
) {
    if !seen.insert(key.to_owned()) {
        return;
    }
    let Some(node) = nodes.get(key) else {
        return;
    };
    let aria = node["aria"].as_object().cloned().unwrap_or_default();
    let role = aria.get("role").and_then(Value::as_str).unwrap_or("?");
    let mut line = "  ".repeat(depth) + role;
    if let Some(label) = aria.get("label") {
        line.push(' ');
        line.push_str(&label.to_string());
    }
    let properties: BTreeMap<&String, &Value> = aria
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "role" | "label"))
        .collect();
    let properties: Vec<String> = properties
        .into_iter()
        .map(|(name, value)| format!("{name}={}", property(value)))
        .collect();
    if !properties.is_empty() {
        line.push_str("  ");
        line.push_str(&properties.join(" "));
    }
    if focus == Some(key) {
        line.push_str("  focused");
    }
    lines.push(line);
    for child in node["children"].as_array().into_iter().flatten() {
        if let Some(child) = child.as_str() {
            node_lines(child, depth + 1, nodes, focus, seen, lines);
        }
    }
}

/// A property's value as a tree line writes it: a word as it is, other text in quotes, a list joined by commas.
fn property(value: &Value) -> String {
    match value {
        Value::String(text)
            if !text.is_empty()
                && text.chars().all(|letter| {
                    letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-')
                }) =>
        {
            text.clone()
        }
        Value::Array(items) => items.iter().map(property).collect::<Vec<_>>().join(","),
        other => other.to_string(),
    }
}

/// Where the boxes of `selectors` (each a `debug_selector`) stand, a line each in the order given: the selector, then
/// `x,y wxh` from the window's top left, or `-` when nothing was drawn with it.
///
/// ```text
/// toggle       100,100 42x22
/// toggle-knob  105,105 12x12
/// ```
pub fn boxes(cx: &mut VisualTestContext, selectors: &[&'static str]) -> String {
    let rows: Vec<Vec<String>> = selectors
        .iter()
        .map(|&selector| {
            let at = cx
                .debug_bounds(selector)
                .map_or_else(|| "-".to_owned(), |bounds| place(bounds.map(f32::from)));
            vec![selector.to_owned(), at]
        })
        .collect();
    columns(&rows)
}

/// Boxes that must hold still while a view goes through its states: a test of layout shift. A test lists the boxes
/// (each a `debug_selector`), [`Still::look`]s at them in the first state and after each change (a list arriving, a
/// banner shown, a pointer over a card, a scrollbar, more rows), and [`Still::assert`] fails when one moved.
///
/// [`Still::table`] is the text to snapshot: a line per box with where it stands in the first state, then a column per
/// later state, `=` where the box stands as it stood and its new place where it moved. `-` is a box not drawn. With
/// [`Still::rows`] only the top and the height are held, for states that change the window's width; with
/// [`Still::corners`] only the top left corner, for a box whose content grows downward as it arrives.
///
/// ```text
/// box       loaded          banner  more
/// toolbar   0,0 1100x54     =       =
/// list      0,54 1100x674   =       0,54 1100x642
/// ```
pub struct Still {
    selectors: Vec<&'static str>,
    hold: Hold,
    states: Vec<(String, Vec<Option<Bounds<f32>>>)>,
}

/// What of a box a [`Still`] holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hold {
    Box,
    Row,
    Corner,
}

impl Still {
    /// Holds where each of `selectors` stands and how big it is.
    #[must_use]
    pub fn boxes(selectors: &[&'static str]) -> Self {
        Self {
            selectors: selectors.to_vec(),
            hold: Hold::Box,
            states: Vec::new(),
        }
    }

    /// Holds only the top and the height of each of `selectors`, for states that change the window's width.
    #[must_use]
    pub fn rows(selectors: &[&'static str]) -> Self {
        Self {
            hold: Hold::Row,
            ..Self::boxes(selectors)
        }
    }

    /// Holds only where the top left corner of each of `selectors` stands: a list that fills as it arrives grows down
    /// from it.
    #[must_use]
    pub fn corners(selectors: &[&'static str]) -> Self {
        Self {
            hold: Hold::Corner,
            ..Self::boxes(selectors)
        }
    }

    /// Looks at the boxes as the window last drew them, in the state named `state`. The first look is what the rest
    /// are held to.
    pub fn look(&mut self, cx: &mut VisualTestContext, state: impl Into<String>) {
        cx.run_until_parked();
        let places = self
            .selectors
            .iter()
            .map(|&selector| {
                cx.debug_bounds(selector)
                    .map(|bounds| bounds.map(f32::from))
            })
            .collect();
        self.states.push((state.into(), places));
    }

    /// A line for each box that moved: the state, the box, where it stood first and where it stands.
    #[must_use]
    pub fn moved(&self) -> Vec<String> {
        let Some((_, first)) = self.states.first() else {
            return Vec::new();
        };
        let mut moved = Vec::new();
        for (state, places) in &self.states[1..] {
            for ((selector, was), is) in self.selectors.iter().zip(first).zip(places) {
                if !self.same(*was, *is) {
                    moved.push(format!("{state}: {selector} {} -> {}", at(*was), at(*is)));
                }
            }
        }
        moved
    }

    /// The boxes in every state, as the type's docs show.
    #[must_use]
    pub fn table(&self) -> String {
        let mut header = vec!["box".to_owned()];
        header.extend(self.states.iter().map(|(state, _)| state.clone()));
        let mut rows = vec![header];
        for (column, selector) in self.selectors.iter().enumerate() {
            let mut row = vec![(*selector).to_owned()];
            let first = self.states.first().map(|(_, places)| places[column]);
            for (at_state, (_, places)) in self.states.iter().enumerate() {
                let is = places[column];
                row.push(match first {
                    Some(was) if at_state > 0 && self.same(was, is) => "=".to_owned(),
                    _ => at(is),
                });
            }
            rows.push(row);
        }
        columns(&rows)
    }

    /// Fails with the table and the moves when a box moved.
    ///
    /// # Panics
    ///
    /// When a box stands elsewhere, or is another size, in a later state than in the first, or is drawn in one and not
    /// the other.
    #[track_caller]
    pub fn assert(&self) {
        let moved = self.moved();
        assert!(
            moved.is_empty(),
            "boxes moved:\n{}\n\n{}",
            moved.join("\n"),
            self.table()
        );
    }

    fn same(&self, was: Option<Bounds<f32>>, is: Option<Bounds<f32>>) -> bool {
        match (was, is) {
            (Some(was), Some(is)) => {
                let corner = close(was.origin.x, is.origin.x) && close(was.origin.y, is.origin.y);
                let row =
                    close(was.origin.y, is.origin.y) && close(was.size.height, is.size.height);
                let size =
                    close(was.size.width, is.size.width) && close(was.size.height, is.size.height);
                match self.hold {
                    Hold::Box => corner && size,
                    Hold::Row => row,
                    Hold::Corner => corner,
                }
            }
            (None, None) => true,
            _ => false,
        }
    }
}

/// Two lengths that round to the same hundredth, as the table writes them.
fn close(a: f32, b: f32) -> bool {
    number(a) == number(b)
}

fn at(bounds: Option<Bounds<f32>>) -> String {
    bounds.map_or_else(|| "-".to_owned(), place)
}

/// A headless app that draws frames with no GPU and no window, on any OS, and gives each frame as text: everything it
/// drew, in the order it drew it.
///
/// Text is set by GPUI's test text system, every letter 0.6em wide as in `#[gpui::test]`, so boxes stand where they
/// stand in those tests; each letter is drawn as a block 0.7em high on the baseline, so the scene has the text's
/// colour and place. Icons and images come from the assets given.
pub struct SceneTest<H = Bare> {
    cx: HeadlessAppContext,
    frame: Arc<Mutex<Option<Frame>>>,
    harness: PhantomData<H>,
}

impl<H: Harness> SceneTest<H> {
    /// A headless app that loads icons and images from `assets`.
    pub fn new(assets: impl AssetSource) -> Self {
        let frame: Arc<Mutex<Option<Frame>>> = Arc::default();
        let shared = Arc::clone(&frame);
        let cx = HeadlessAppContext::with_platform(
            Arc::new(BlockText(NoopTextSystem)),
            Arc::new(assets),
            move || {
                let recorder: Box<dyn PlatformHeadlessRenderer> = Box::new(Recorder {
                    atlas: Arc::default(),
                    frame: Arc::clone(&shared),
                });
                Ok(Some(recorder))
            },
        );
        let mut test = Self {
            cx,
            frame,
            harness: PhantomData,
        };
        // As an app starts its UI before it opens a window: the behaviour layer's root and what draws under it (a
        // dialog's focus trap) read what that sets.
        test.cx.update(H::init);
        test
    }

    /// The app, to set what the views read before they draw: a theme, the fonts, reduced motion.
    pub fn app(&mut self) -> &mut HeadlessAppContext {
        &mut self.cx
    }

    /// Opens a window `size` big with the view `build` makes, under the behaviour layer's root as
    /// the UI's `open_window` puts it, lets it settle, draws one frame, closes the window, and gives the
    /// frame as text: `window wxh`, then a line for each thing drawn, in the order GPUI draws them. A line is the
    /// kind, the colour, `x,y wxh` from the window's top left as far as it is seen, then what else it has:
    ///
    /// ```text
    /// window 200x120
    /// shadow     #00000059  100,124 400x151  blur 48
    /// quad       #f16222    10,60 42x22
    /// quad       #0d0d0f    10,60 42x1
    /// path       #f5f5f3    10,10 100x40  corners 10,10 110,10 110,41 101,50 10,50
    /// path       #0d0d0f    10,10 100x40  edges 24
    /// text       #0d0d0f    12,14 48x9  glyphs 8
    /// icon       #1a0b06    129,121 24x24
    /// ```
    ///
    /// - `shadow`: the box that casts it, `blur`, `corners` when they are round, `inset`.
    /// - `quad`: its fill (`#…` or GPUI's own words for a gradient or a pattern), `border` and its colour, `corners`,
    ///   `dashed`. GPUI draws a div's border as quads cut to each side, so each side is a line of its own.
    /// - `path`: its fill and, when its outline is one straight-edged ring of at most eight corners, `corners` from the
    ///   top left going clockwise; otherwise `edges`, how many straight or curved pieces it is cut into, and `curved`.
    /// - `underline`: `thickness`, `wavy`.
    /// - `text`: a run of letters of one colour on one line, `glyphs` how many.
    /// - `icon` (an SVG), `image` (no colour, its `opacity` when under 1), `surface`, `native` (a native view, its background).
    /// - `transformed` ends the line of a sprite drawn turned or scaled.
    ///
    /// Two lengths, four sides or corners, are written once when they are all the same and as `top,right,bottom,left`
    /// (`top_left,top_right,bottom_right,bottom_left`) when they are not.
    ///
    /// # Panics
    ///
    /// When the headless platform cannot open, draw or capture the window, which it always can.
    pub fn draw<V: Render + 'static>(
        &mut self,
        size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> String {
        self.draw_after(size, build, |_, _| {})
    }

    /// Like [`Self::draw`], with input dispatched after layout, before the recorded frame.
    ///
    /// # Panics
    ///
    /// Panics if opening, drawing or recording the headless window fails.
    pub fn draw_after<V: Render + 'static>(
        &mut self,
        size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
        input: impl FnOnce(&mut Window, &mut App),
    ) -> String {
        let window = self
            .cx
            .open_window(size, |window, cx| {
                let view = build(window, cx);
                cx.new(|cx| H::root(view.into(), window, cx))
            })
            .expect("the headless platform opens a window");
        self.cx.run_until_parked();
        let scale = self
            .cx
            .update_window(window.into(), |_, window, cx| {
                input(window, cx);
                window.refresh();
                window.draw(cx).clear(cx);
                window.scale_factor()
            })
            .expect("the window is open");
        self.capture(window.into(), scale)
    }

    /// Like [`Self::draw_after`], with the app's clock moved on by `wait` after the input, and what comes due in that
    /// time run, before the frame is drawn: what is halfway through its time, or done.
    ///
    /// # Panics
    ///
    /// Panics if opening, drawing or recording the headless window fails.
    pub fn draw_after_waiting<V: Render + 'static>(
        &mut self,
        size: Size<Pixels>,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
        input: impl FnOnce(&mut Window, &mut App),
        wait: Duration,
    ) -> String {
        let window = self
            .cx
            .open_window(size, |window, cx| {
                let view = build(window, cx);
                cx.new(|cx| H::root(view.into(), window, cx))
            })
            .expect("the headless platform opens a window");
        self.cx.run_until_parked();
        self.cx
            .update_window(window.into(), |_, window, cx| input(window, cx))
            .expect("the window is open");
        // Outside the window, which a task that comes due may need.
        self.cx.advance_clock(wait);
        let scale = self
            .cx
            .update_window(window.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                window.scale_factor()
            })
            .expect("the window is open");
        self.capture(window.into(), scale)
    }

    /// Records the frame `window` last drew, closes the window and gives the frame as text.
    fn capture(&mut self, window: AnyWindowHandle, scale: f32) -> String {
        self.cx
            .capture_screenshot(window)
            .expect("the recorder takes any frame");
        self.cx
            .update_window(window, |_, window, _| window.remove_window())
            .expect("the window is open");
        self.cx.run_until_parked();
        let frame = self
            .frame
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .expect("capturing the window records its frame");
        frame.describe(scale)
    }
}

/// GPUI's test text system, which sets every letter 0.6em wide, with each letter drawn as a block 0.7em high on the
/// baseline instead of not at all.
struct BlockText(NoopTextSystem);

/// How high a letter's block stands on the baseline, in em.
const BLOCK_HEIGHT: f32 = 0.7;

impl PlatformTextSystem for BlockText {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        self.0.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        self.0.font_id(descriptor)
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.0.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        self.0.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        self.0.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        let em = f32::from(params.font_size) * params.scale_factor;
        let (font_id, glyph_id) = (params.font_id, params.glyph_id);
        let advance = self.0.advance(font_id, glyph_id)?.width
            / self.0.font_metrics(font_id).units_per_em as f32;
        let width = (advance * em).round() as i32;
        let height = (BLOCK_HEIGHT * em).round() as i32;
        Ok(Bounds {
            origin: point(DevicePixels(0), DevicePixels(-height)),
            size: size(DevicePixels(width), DevicePixels(height)),
        })
    }

    fn rasterize_glyph(
        &self,
        _params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        let Size { width, height } = raster_bounds.size;
        let area = usize::try_from(width.0.max(0) * height.0.max(0)).unwrap_or(0);
        Ok((raster_bounds.size, vec![u8::MAX; area]))
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.0.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font_id, font_size)
    }
}

/// What an atlas tile holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Glyph,
    Icon,
    Image,
}

/// GPUI's atlas for windows without a GPU, which also remembers what each tile holds. That atlas gives every tile a
/// texture of its own, so the texture tells the tile.
#[derive(Default)]
struct KeptAtlas {
    atlas: HeadlessAtlas,
    held: Mutex<HashMap<u32, Held>>,
}

impl KeptAtlas {
    fn holds(&self, tile: &AtlasTile) -> Option<Held> {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&tile.texture_id.index)
            .copied()
    }
}

impl PlatformAtlas for KeptAtlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        let held = match key {
            AtlasKey::Glyph(_) => Held::Glyph,
            AtlasKey::Svg(_) => Held::Icon,
            AtlasKey::Image(_) => Held::Image,
        };
        let tile = self.atlas.get_or_insert_with(key, build)?;
        if let Some(tile) = &tile {
            self.held
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(tile.texture_id.index, held);
        }
        Ok(tile)
    }

    fn remove(&self, key: &AtlasKey) {
        self.atlas.remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.atlas.remove_where(predicate);
    }

    fn texture_bytes(&self, texture_id: AtlasTextureId) -> usize {
        self.atlas.texture_bytes(texture_id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.atlas.take_glyphs_invalidated()
    }

    fn contains(&self, key: &AtlasKey) -> bool {
        self.atlas.contains(key)
    }
}

/// The renderer a [`SceneTest`] puts in its windows: it draws nothing and keeps the scene it is asked for as a [`Frame`].
struct Recorder {
    atlas: Arc<KeptAtlas>,
    frame: Arc<Mutex<Option<Frame>>>,
}

impl PlatformHeadlessRenderer for Recorder {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> Result<RgbaImage> {
        let frame = Frame::of(scene, size, &self.atlas);
        *self.frame.lock().unwrap_or_else(PoisonError::into_inner) = Some(frame);
        Ok(RgbaImage::new(1, 1))
    }

    fn render_scene(&mut self, _scene: &Scene, _size: Size<DevicePixels>) -> Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }
}

/// What a frame drew, in device pixels.
struct Frame {
    size: Size<DevicePixels>,
    drawn: Vec<Drawn>,
}

/// One thing a frame drew.
struct Drawn {
    /// When it is drawn: the scene's order, then GPUI's order of kinds within one order, then from the top left.
    at: (u32, u8, i64, i64),
    kind: &'static str,
    color: String,
    bounds: Bounds<f32>,
    details: Vec<Detail>,
}

/// What else a drawn thing has, after its kind, colour and box.
enum Detail {
    /// A length: `blur 24`.
    Length(&'static str, f32),
    /// A number that is not a length: `opacity 0.5`.
    Number(&'static str, f32),
    /// Four lengths, once when they are the same: `border 1`, `corners 0,4,0,4`.
    Four(&'static str, [f32; 4]),
    /// A colour, such as a border's after its widths.
    Color(String),
    /// Points: a path's corners.
    Points(&'static str, Vec<Point<f32>>),
    /// A count: `edges 24`, `glyphs 8`.
    Count(&'static str, usize),
    /// A word: `inset`, `dashed`, `wavy`.
    Word(&'static str),
}

impl Detail {
    fn describe(&self, scale: f32) -> String {
        let length = |value: f32| number(value / scale);
        match self {
            Self::Length(name, value) => format!("{name} {}", length(*value)),
            Self::Number(name, value) => format!("{name} {}", number(*value)),
            Self::Four(name, values) => {
                if values.iter().all(|value| (value - values[0]).abs() < 1e-3) {
                    format!("{name} {}", length(values[0]))
                } else {
                    let values: Vec<String> = values.iter().map(|value| length(*value)).collect();
                    format!("{name} {}", values.join(","))
                }
            }
            Self::Color(color) => color.clone(),
            Self::Points(name, points) => {
                let points: Vec<String> = points
                    .iter()
                    .map(|point| format!("{},{}", length(point.x), length(point.y)))
                    .collect();
                format!("{name} {}", points.join(" "))
            }
            Self::Count(name, count) => format!("{name} {count}"),
            Self::Word(word) => (*word).to_owned(),
        }
    }
}

/// GPUI's order of kinds within one draw order: the order of its `Primitive` variants.
const SHADOW: u8 = 0;
const QUAD: u8 = 1;
const PATH: u8 = 2;
const UNDERLINE: u8 = 3;
const MONOCHROME: u8 = 4;
const SUBPIXEL: u8 = 5;
const POLYCHROME: u8 = 6;
const SURFACE: u8 = 7;
const NATIVE: u8 = 8;

fn device(bounds: Bounds<ScaledPixels>) -> Bounds<f32> {
    bounds.map(|value| value.0)
}

/// The part of `bounds` the content mask lets be seen.
fn seen(bounds: Bounds<ScaledPixels>, mask: Bounds<ScaledPixels>) -> Bounds<f32> {
    device(bounds).intersect(&device(mask))
}

fn is_empty(bounds: &Bounds<f32>) -> bool {
    bounds.size.width <= 0. || bounds.size.height <= 0.
}

/// Where a drawn thing stands, as a key that sorts from the top left.
fn key_of(bounds: &Bounds<f32>) -> (i64, i64) {
    (
        (f64::from(bounds.origin.y) * 64.).round() as i64,
        (f64::from(bounds.origin.x) * 64.).round() as i64,
    )
}

fn fill(background: &Background) -> String {
    background
        .as_solid()
        .map_or_else(|| format!("{background:?}"), hex)
}

fn four_edges(edges: &Edges<ScaledPixels>) -> [f32; 4] {
    [edges.top.0, edges.right.0, edges.bottom.0, edges.left.0]
}

fn four_corners(corners: &Corners<ScaledPixels>) -> [f32; 4] {
    [
        corners.top_left.0,
        corners.top_right.0,
        corners.bottom_right.0,
        corners.bottom_left.0,
    ]
}

fn is_turned(transformation: &TransformationMatrix) -> bool {
    *transformation != TransformationMatrix::unit()
}

impl Frame {
    fn of(scene: &Scene, size: Size<DevicePixels>, atlas: &KeptAtlas) -> Self {
        let mut drawn = Vec::new();
        let mut push = |order: u32, rank: u8, kind, color, bounds: Bounds<f32>, details| {
            if is_empty(&bounds) {
                return;
            }
            let (y, x) = key_of(&bounds);
            drawn.push(Drawn {
                at: (order, rank, y, x),
                kind,
                color,
                bounds,
                details,
            });
        };
        for shadow in &scene.shadows {
            let mut details = vec![Detail::Length("blur", shadow.blur_radius.0)];
            let corners = four_corners(&shadow.corner_radii);
            if corners.iter().any(|corner| *corner > 0.) {
                details.push(Detail::Four("corners", corners));
            }
            if shadow.inset.as_bool() {
                details.push(Detail::Word("inset"));
            }
            push(
                shadow.order,
                SHADOW,
                "shadow",
                hex(shadow.color),
                device(shadow.shape_bounds),
                details,
            );
        }
        for quad in &scene.quads {
            let mut details = Vec::new();
            let borders = four_edges(&quad.border_widths);
            if borders.iter().any(|border| *border > 0.) {
                details.push(Detail::Four("border", borders));
                details.push(Detail::Color(hex(quad.border_color)));
                if quad.border_style == gpui::BorderStyle::Dashed {
                    details.push(Detail::Word("dashed"));
                }
            }
            let corners = four_corners(&quad.corner_radii);
            if corners.iter().any(|corner| *corner > 0.) {
                details.push(Detail::Four("corners", corners));
            }
            push(
                quad.order,
                QUAD,
                "quad",
                fill(&quad.background),
                seen(quad.bounds, quad.content_mask.bounds),
                details,
            );
        }
        for path in &scene.paths {
            let (mut paints, mut curves, mut tiles) = (Vec::new(), Vec::new(), Vec::new());
            path.append_to(&mut paints, &mut curves, &mut tiles);
            let Some(paint) = paints.first() else {
                continue;
            };
            let order = scene_order_of_path(path);
            push(
                order,
                PATH,
                "path",
                fill(&paint.color),
                seen(paint.bounds, paint.content_mask.bounds),
                shape(&curves),
            );
        }
        for underline in &scene.underlines {
            let mut details = vec![Detail::Length("thickness", underline.thickness.0)];
            if underline.wavy.as_bool() {
                details.push(Detail::Word("wavy"));
            }
            push(
                underline.order,
                UNDERLINE,
                "underline",
                hex(underline.color),
                seen(underline.bounds, underline.content_mask.bounds),
                details,
            );
        }
        let mut glyphs = Vec::new();
        let mut pictures = Vec::new();
        let sprites = scene
            .monochrome_sprites
            .iter()
            .map(|sprite| {
                (
                    MONOCHROME,
                    sprite.order,
                    &sprite.tile,
                    sprite.color,
                    sprite.bounds,
                    sprite.content_mask.bounds,
                    is_turned(&sprite.transformation),
                )
            })
            .chain(scene.subpixel_sprites.iter().map(|sprite| {
                (
                    SUBPIXEL,
                    sprite.order,
                    &sprite.tile,
                    sprite.color,
                    sprite.bounds,
                    sprite.content_mask.bounds,
                    is_turned(&sprite.transformation),
                )
            }));
        for (rank, order, tile, color, bounds, mask, turned) in sprites {
            let bounds = seen(bounds, mask);
            match atlas.holds(tile) {
                Some(Held::Glyph) => glyphs.push(Glyph {
                    order,
                    rank,
                    color: hex(color),
                    bounds,
                    mask: device(mask),
                }),
                held => pictures.push(Picture {
                    order,
                    rank,
                    kind: if held == Some(Held::Image) {
                        "image"
                    } else {
                        "icon"
                    },
                    texture: tile.texture_id.index,
                    color: hex(color),
                    bounds,
                    turned,
                    count: 1,
                }),
            }
        }
        for picture in patterns(pictures) {
            let mut details = Vec::new();
            if picture.turned {
                details.push(Detail::Word("transformed"));
            }
            if picture.count > 1 {
                details.push(Detail::Count("tiles", picture.count));
            }
            push(
                picture.order,
                picture.rank,
                picture.kind,
                picture.color,
                picture.bounds,
                details,
            );
        }
        for run in runs(glyphs) {
            push(
                run.order,
                run.rank,
                "text",
                run.color,
                run.bounds,
                vec![Detail::Count("glyphs", run.count)],
            );
        }
        for sprite in &scene.polychrome_sprites {
            let mut details = Vec::new();
            if sprite.opacity < 1. {
                details.push(Detail::Number("opacity", sprite.opacity));
            }
            if sprite.grayscale.as_bool() {
                details.push(Detail::Word("grayscale"));
            }
            push(
                sprite.order,
                POLYCHROME,
                "image",
                "-".to_owned(),
                seen(sprite.bounds, sprite.content_mask.bounds),
                details,
            );
        }
        for surface in &scene.surfaces {
            push(
                surface.order,
                SURFACE,
                "surface",
                "-".to_owned(),
                seen(surface.bounds, surface.content_mask.bounds),
                Vec::new(),
            );
        }
        for view in &scene.native_views {
            push(
                view.order,
                NATIVE,
                "native",
                hex(view.background),
                seen(view.bounds, view.content_mask.bounds),
                Vec::new(),
            );
        }
        drawn.sort_by_key(|drawn| drawn.at);
        Self { size, drawn }
    }

    fn describe(&self, scale: f32) -> String {
        let length = |value: f32| number(value / scale);
        let header = format!(
            "window {}x{}\n",
            length(self.size.width.0 as f32),
            length(self.size.height.0 as f32)
        );
        let rows: Vec<Vec<String>> = self
            .drawn
            .iter()
            .map(|drawn| {
                let bounds = drawn.bounds.map(|value| value / scale);
                let mut row = vec![drawn.kind.to_owned(), drawn.color.clone(), place(bounds)];
                let details: Vec<String> = drawn
                    .details
                    .iter()
                    .map(|detail| detail.describe(scale))
                    .collect();
                if !details.is_empty() {
                    row.push(details.join(" "));
                }
                row
            })
            .collect();
        header + &columns(&rows)
    }
}

/// A path's place in the draw order. GPUI 0.3.0 keeps the field to itself and shows it only first in the path's
/// `Debug`, so it is read from there.
fn scene_order_of_path(path: &gpui::PaintedPath) -> u32 {
    let debug = format!("{path:?}");
    debug
        .split_once("order: ")
        .and_then(|(_, rest)| rest.split(|letter: char| !letter.is_ascii_digit()).next())
        .and_then(|order| order.parse().ok())
        .unwrap_or(0)
}

/// An icon or an image as a sprite drew it, or a few of them that make one pattern.
struct Picture {
    order: u32,
    rank: u8,
    kind: &'static str,
    /// Tells one picture from another: see [`KeptAtlas`].
    texture: u32,
    color: String,
    bounds: Bounds<f32>,
    turned: bool,
    count: usize,
}

/// The pictures, with one that is repeated edge to edge, such as a field of dots, as one pattern: the same picture in
/// the same colour, drawn at once, whose boxes fill the box round them all.
fn patterns(pictures: Vec<Picture>) -> Vec<Picture> {
    let area = |bounds: &Bounds<f32>| f64::from(bounds.size.width) * f64::from(bounds.size.height);
    // Each group is one picture in one colour, every box touching another of it.
    let mut groups: Vec<Vec<Picture>> = Vec::new();
    for picture in pictures.into_iter().filter(|one| !is_empty(&one.bounds)) {
        let reach = picture.bounds.dilate(0.01);
        let touches = |group: &Vec<Picture>| {
            group.iter().any(|one| {
                one.order == picture.order
                    && one.texture == picture.texture
                    && one.turned == picture.turned
                    && one.color == picture.color
                    && one.bounds.intersects(&reach)
            })
        };
        let (joined, apart): (Vec<_>, Vec<_>) = groups.into_iter().partition(touches);
        groups = apart;
        groups.push(joined.into_iter().flatten().chain([picture]).collect());
    }
    groups
        .into_iter()
        .flat_map(|group| {
            let round = group
                .iter()
                .map(|one| one.bounds)
                .reduce(|one, other| one.union(&other))
                .unwrap_or_default();
            let filled: f64 = group.iter().map(|one| area(&one.bounds)).sum();
            if group.len() < 2 || (filled - area(&round)).abs() > area(&round) * 1e-3 {
                return group;
            }
            let count = group.len();
            group
                .into_iter()
                .next()
                .map(|first| Picture {
                    bounds: round,
                    count,
                    ..first
                })
                .into_iter()
                .collect()
        })
        .collect()
}

/// A letter's block as a sprite drew it.
struct Glyph {
    order: u32,
    rank: u8,
    color: String,
    bounds: Bounds<f32>,
    mask: Bounds<f32>,
}

/// Letters of one colour on one line, side by side.
struct Run {
    order: u32,
    rank: u8,
    color: String,
    bounds: Bounds<f32>,
    count: usize,
}

/// The letters gathered into runs: the same colour, line and mask, each no further from the one before than half its
/// height, so a letter-spaced line stays one run and two texts apart stay two.
fn runs(glyphs: Vec<Glyph>) -> Vec<Run> {
    type Line = (String, i64, i64, (i64, i64, i64, i64));
    let quantize = |value: f32| (f64::from(value) * 64.).round() as i64;
    let mut lines: BTreeMap<Line, Vec<Glyph>> = BTreeMap::new();
    for glyph in glyphs {
        let mask = glyph.mask;
        let line = (
            glyph.color.clone(),
            quantize(glyph.bounds.origin.y),
            quantize(glyph.bounds.size.height),
            (
                quantize(mask.origin.x),
                quantize(mask.origin.y),
                quantize(mask.size.width),
                quantize(mask.size.height),
            ),
        );
        lines.entry(line).or_default().push(glyph);
    }
    let mut runs = Vec::new();
    for (_, mut glyphs) in lines {
        glyphs.sort_by(|one, other| one.bounds.origin.x.total_cmp(&other.bounds.origin.x));
        let mut current: Option<Run> = None;
        for glyph in glyphs {
            let reach = glyph.bounds.size.height / 2. + 0.5;
            match &mut current {
                Some(run)
                    if glyph.bounds.origin.x - (run.bounds.origin.x + run.bounds.size.width)
                        <= reach =>
                {
                    run.bounds = run.bounds.union(&glyph.bounds);
                    run.order = run.order.min(glyph.order);
                    run.count += 1;
                }
                _ => {
                    runs.extend(current.take());
                    current = Some(Run {
                        order: glyph.order,
                        rank: glyph.rank,
                        color: glyph.color,
                        bounds: glyph.bounds,
                        count: 1,
                    });
                }
            }
        }
        runs.extend(current);
    }
    runs
}

/// A point of a path in 64ths of a device pixel, so the same point is the same key wherever a curve lists it.
type At = (i64, i64);

/// How long a piece of an outline is at least, in 64ths of a device pixel. Where a stroke closes on itself there are
/// some with no length at all, how many by where it stands and by how the system rounds: they are nothing one sees.
const SHORTEST: i64 = 4;

/// How a path's outline is written: its corners when it is one straight-edged ring of at most eight, otherwise how many
/// pieces it is cut into and whether some are curved.
fn shape(curves: &[gpui::PathCurve]) -> Vec<Detail> {
    let quantize = |point: Point<f32>| -> At {
        (
            (f64::from(point.x) * 64.).round() as i64,
            (f64::from(point.y) * 64.).round() as i64,
        )
    };
    // A tile lists every curve near it, so one curve is listed by every tile it crosses.
    let mut edges: BTreeMap<(At, At), bool> = BTreeMap::new();
    for curve in curves {
        let (from, to) = (quantize(curve.p0), quantize(curve.p1));
        if (to.0 - from.0).abs().max((to.1 - from.1).abs()) < SHORTEST {
            continue;
        }
        let key = if from <= to { (from, to) } else { (to, from) };
        let bent = curve.a.x.abs() > 1e-3 || curve.a.y.abs() > 1e-3;
        *edges.entry(key).or_default() |= bent;
    }
    let any_bent = edges.values().any(|bent| *bent);
    let straight: Vec<(At, At)> = edges.keys().copied().collect();
    if !any_bent
        && straight.len() <= 8
        && let Some(corners) = ring(&straight)
    {
        let corners = corners
            .into_iter()
            .map(|(x, y)| point(x as f32 / 64., y as f32 / 64.))
            .collect();
        return vec![Detail::Points("corners", corners)];
    }
    let mut details = vec![Detail::Count("edges", edges.len())];
    if any_bent {
        details.push(Detail::Word("curved"));
    }
    details
}

/// The corners of a ring of straight edges, from its top left going clockwise on the screen, with the corners on a
/// straight line left out. `None` when the edges are not one ring.
fn ring(edges: &[(At, At)]) -> Option<Vec<At>> {
    let mut neighbours: BTreeMap<At, Vec<At>> = BTreeMap::new();
    for (one, other) in edges {
        neighbours.entry(*one).or_default().push(*other);
        neighbours.entry(*other).or_default().push(*one);
    }
    if neighbours.values().any(|next| next.len() != 2) {
        return None;
    }
    // The top left: the least y, then the least x. Keys sort by x first, so find it by hand.
    let start = *neighbours.keys().min_by_key(|(x, y)| (*y, *x))?;
    let angle = |from: At, to: At| ((to.1 - from.1) as f64).atan2((to.0 - from.0) as f64);
    let first = neighbours[&start]
        .iter()
        .copied()
        .min_by(|one, other| angle(start, *one).total_cmp(&angle(start, *other)))?;
    let mut corners = vec![start];
    let (mut previous, mut current) = (start, first);
    while current != start {
        if corners.len() > neighbours.len() {
            return None;
        }
        corners.push(current);
        let next = neighbours[&current]
            .iter()
            .copied()
            .find(|next| *next != previous)?;
        (previous, current) = (current, next);
    }
    if corners.len() != neighbours.len() {
        return None;
    }
    let count = corners.len();
    let straight = |index: usize| {
        let (a, b, c) = (
            corners[(index + count - 1) % count],
            corners[index],
            corners[(index + 1) % count],
        );
        (b.0 - a.0) * (c.1 - b.1) == (b.1 - a.1) * (c.0 - b.0)
    };
    Some(
        (0..count)
            .filter(|index| !straight(*index))
            .map(|index| corners[index])
            .collect(),
    )
}

type ControlListener = std::rc::Rc<dyn Fn(ControlEvent, &mut App)>;

/// Optional observer of painted control bounds and accepted activations for a single window.
/// Install as a GPUI global. The observer should never refresh the inspected window.
pub struct ControlTrace {
    window: gpui::WindowId,
    event: ControlListener,
}

impl gpui::Global for ControlTrace {}

/// Observations emitted by the test build of interactive controls.
#[non_exhaustive]
pub enum ControlEvent {
    /// A control was painted. Bounds and clip are in logical pixels.
    Paint {
        /// Stable element id.
        name: String,
        /// Layout rectangle.
        bounds: Bounds<Pixels>,
        /// Current clipping rectangle.
        clip: Bounds<Pixels>,
        /// Whether the control owns focus.
        focused: bool,
    },
    /// A control accepted an action, after disabled and confirmation checks.
    Activate(String),
}

impl ControlTrace {
    /// Trace one window without listening to the inspector itself.
    pub fn new(window: &Window, event: impl Fn(ControlEvent, &mut App) + 'static) -> Self {
        Self {
            window: window.window_handle().window_id(),
            event: std::rc::Rc::new(event),
        }
    }

    /// Add a passive, out-of-flow bounds marker to a named region.
    pub fn watch<E: gpui::ParentElement>(
        host: E,
        name: impl Into<String>,
        focus: Option<gpui::FocusHandle>,
        cx: &App,
    ) -> E {
        use gpui::Styled as _;
        if !cx.has_global::<Self>() {
            return host;
        }
        let name = name.into();
        host.child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    if let Some(trace) = cx.try_global::<Self>()
                        && trace.window == window.window_handle().window_id()
                    {
                        let event = trace.event.clone();
                        event(
                            ControlEvent::Paint {
                                name,
                                bounds,
                                clip: window.content_mask().bounds,
                                focused: focus.is_some_and(|handle| handle.is_focused(window)),
                            },
                            cx,
                        );
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }

    /// Tells the trace of `window`, if any, that the control `name` took an action: what a UI crate's control calls
    /// once it has passed its disabled and confirmation checks.
    pub fn activated(name: &impl std::fmt::Display, window: &Window, cx: &mut App) {
        if let Some(trace) = cx.try_global::<Self>()
            && trace.window == window.window_handle().window_id()
        {
            let event = trace.event.clone();
            event(ControlEvent::Activate(name.to_string()), cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
        TestAppContext, div, hsla, px,
    };

    use super::*;
    use gpui::prelude::FluentBuilder as _;

    #[test]
    fn a_colour_is_its_screen_hex_with_the_alpha_only_when_it_shows() {
        assert_eq!(hex(gpui::black()), "#000000");
        assert_eq!(hex(gpui::white()), "#ffffff");
        assert_eq!(hex(gpui::black().opacity(0.25)), "#00000040");
        assert_eq!(hex(hsla(0., 0., 0., 0.)), "#00000000");
    }

    #[test]
    fn contrast_is_wcags_ratio_of_what_the_screen_shows() {
        assert!((contrast(gpui::black(), gpui::white()) - 21.).abs() < 1e-3);
        assert!((contrast(gpui::white(), gpui::white()) - 1.).abs() < 1e-6);
        // Laid over white at half, black is a mid grey.
        let half = contrast(gpui::black().opacity(0.5), gpui::white());
        let grey = contrast(
            Rgba {
                r: 0.5,
                g: 0.5,
                b: 0.5,
                a: 1.,
            }
            .into(),
            gpui::white(),
        );
        assert!((half - grey).abs() < 1e-3, "{half} and {grey}");
    }

    #[test]
    fn a_pair_passes_at_its_need_unrounded() {
        let pair = |fore, need| Pair::new("probe", fore, gpui::white(), need);
        // #767676 on white is 4.54:1, #777777 4.48:1.
        let at = |grey: u8| -> Hsla {
            let channel = f32::from(grey) / 255.;
            Rgba {
                r: channel,
                g: channel,
                b: channel,
                a: 1.,
            }
            .into()
        };
        assert!(pair(at(0x76), Need::Text).passes());
        assert!(!pair(at(0x77), Need::Text).passes());
        assert!(pair(at(0x77), Need::LargeText).passes());
        assert!(pair(at(0x77), Need::Graphic).passes());
        assert_eq!(Need::Text.minimum(), 4.5);
        assert_eq!(Need::LargeText.minimum(), 3.);
    }

    #[test]
    fn a_length_is_rounded_to_two_places_with_no_trailing_zeros() {
        assert_eq!(number(100.), "100");
        assert_eq!(number(12.5), "12.5");
        assert_eq!(number(81.414_215), "81.41");
        assert_eq!(number(-0.001), "0");
    }

    #[test]
    fn columns_are_padded_to_the_widest_and_the_last_is_left_as_it_is() {
        let rows = vec![
            vec!["a".to_owned(), "bb".to_owned(), "c".to_owned()],
            vec!["ddd".to_owned(), "e".to_owned()],
        ];
        assert_eq!(columns(&rows), "a    bb  c\nddd  e\n");
    }

    #[test]
    fn a_property_is_a_word_as_it_is_and_other_text_in_quotes() {
        assert_eq!(property(&Value::from("False")), "False");
        assert_eq!(property(&Value::from("two words")), "\"two words\"");
        assert_eq!(
            property(&Value::from(vec!["Click", "Focus"])),
            "Click,Focus"
        );
        assert_eq!(property(&Value::from(2)), "2");
    }

    fn at(x: f32, y: f32) -> At {
        ((x * 64.) as i64, (y * 64.) as i64)
    }

    #[test]
    fn a_piece_of_an_outline_with_no_length_is_not_counted() {
        let piece = |(x, y): (f32, f32), (to_x, to_y): (f32, f32), bend: f32| gpui::PathCurve {
            p0: point(x, y),
            p1: point(to_x, to_y),
            a: point(bend, 0.),
            b: Point::default(),
            sign: 1.,
            pad: 0,
        };
        let outline = [
            piece((0., 0.), (6., 4.), 1.),
            piece((6., 4.), (0., 8.), 1.),
            piece((0., 8.), (0., 0.02), 0.),
            // Where it closes on itself.
            piece((0., 0.02), (0., 0.), 0.),
        ];
        let written = shape(&outline);
        assert!(matches!(
            written[..],
            [Detail::Count("edges", 3), Detail::Word("curved")]
        ));
    }

    #[test]
    fn a_ring_of_edges_is_its_corners_from_the_top_left_going_clockwise() {
        // A box with its bottom right corner cut, its edges in no order and either way round, and a corner on a
        // straight edge.
        let edges = [
            (at(0., 10.), at(0., 0.)),
            (at(10., 0.), at(20., 0.)),
            (at(0., 0.), at(10., 0.)),
            (at(20., 0.), at(20., 6.)),
            (at(16., 10.), at(20., 6.)),
            (at(16., 10.), at(0., 10.)),
        ];
        assert_eq!(
            ring(&edges),
            Some(vec![
                at(0., 0.),
                at(20., 0.),
                at(20., 6.),
                at(16., 10.),
                at(0., 10.)
            ])
        );
        // Two rings, as a stroke's outline is, are not one.
        let two = [
            (at(0., 0.), at(1., 0.)),
            (at(1., 0.), at(0., 1.)),
            (at(0., 1.), at(0., 0.)),
            (at(5., 5.), at(6., 5.)),
            (at(6., 5.), at(5., 6.)),
            (at(5., 6.), at(5., 5.)),
        ];
        assert_eq!(ring(&two), None);
    }

    fn glyph(x: f32, color: &str) -> Glyph {
        Glyph {
            order: 1,
            rank: MONOCHROME,
            color: color.to_owned(),
            bounds: Bounds {
                origin: point(x, 10.),
                size: size(8., 10.),
            },
            mask: Bounds {
                origin: point(0., 0.),
                size: size(100., 100.),
            },
        }
    }

    #[test]
    fn a_picture_repeated_edge_to_edge_is_one_pattern() {
        let picture = |x: f32, y: f32, texture: u32| Picture {
            order: 1,
            rank: MONOCHROME,
            kind: "icon",
            texture,
            color: "#0d0d0f".to_owned(),
            bounds: Bounds::new(point(x, y), size(8., 8.)),
            turned: false,
            count: 1,
        };
        let field = [(0., 0.), (8., 0.), (0., 8.), (8., 8.)].map(|(x, y)| picture(x, y, 1));
        let joined = patterns(field.into_iter().chain([picture(4., 4., 2)]).collect());
        assert_eq!(joined.len(), 2, "another picture over it stays itself");
        assert_eq!((joined[0].count, joined[1].count), (4, 1));
        assert_eq!(joined[0].bounds, Bounds::new(point(0., 0.), size(16., 16.)));
        let apart = patterns(vec![picture(0., 0., 1), picture(12., 0., 1)]);
        assert_eq!(apart.len(), 2, "two of an icon side by side stay two");
        let two_fields = [(0., 0.), (8., 0.), (40., 0.), (48., 0.)].map(|(x, y)| picture(x, y, 1));
        let counts: Vec<usize> = patterns(two_fields.into())
            .iter()
            .map(|one| one.count)
            .collect();
        assert_eq!(counts, [2, 2], "each field is a pattern of its own");
    }

    #[test]
    fn letters_close_together_are_one_run_and_letters_apart_are_two() {
        let runs = runs(vec![
            glyph(16., "#000000"),
            glyph(0., "#000000"),
            glyph(8., "#000000"),
            // A letter-spaced letter: a gap under half the height.
            glyph(28., "#000000"),
            // Another text further along the line.
            glyph(60., "#000000"),
            // Another colour.
            glyph(68., "#ffffff"),
        ]);
        let described: Vec<(String, f32, f32, usize)> = runs
            .into_iter()
            .map(|run| {
                (
                    run.color,
                    run.bounds.origin.x,
                    run.bounds.size.width,
                    run.count,
                )
            })
            .collect();
        assert_eq!(
            described,
            vec![
                ("#000000".to_owned(), 0., 36., 4),
                ("#000000".to_owned(), 60., 8., 1),
                ("#ffffff".to_owned(), 68., 8., 1),
            ]
        );
    }

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .absolute()
                .left(px(10.))
                .top(px(20.))
                .w(px(40.))
                .h(px(30.))
                .bg(gpui::red())
                .border_1()
                .border_color(gpui::blue())
                .debug_selector(|| "probe".to_owned())
                .child("Hi")
        }
    }

    #[gpui::test]
    fn boxes_are_where_they_were_drawn_or_a_dash(cx: &mut TestAppContext) {
        let (_probe, window) = cx.add_window_view(|_, _| Probe);
        let mut window = window.clone();
        window.run_until_parked();
        assert_eq!(
            boxes(&mut window, &["probe", "nothing"]),
            "probe    10,20 40x30\nnothing  -\n"
        );
        assert_eq!(a11y_tree(&mut window), "Window\n");
    }

    /// A bar over a list; a notice is either pushed in between (and moves the list) or laid over the list.
    struct Shifting {
        notice: bool,
        over: bool,
    }

    impl Render for Shifting {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let notice = || div().h(px(24.)).debug_selector(|| "notice".to_owned());
            div()
                .relative()
                .flex()
                .flex_col()
                .size_full()
                .child(div().h(px(40.)).debug_selector(|| "bar".to_owned()))
                .when(self.notice && !self.over, |page| page.child(notice()))
                .child(div().flex_1().debug_selector(|| "list".to_owned()))
                .when(self.notice && self.over, |page| {
                    page.child(notice().absolute().top(px(40.)).left_0().right_0())
                })
        }
    }

    #[gpui::test]
    fn still_tells_which_boxes_moved(cx: &mut TestAppContext) {
        let (view, window) = cx.add_window_view(|_, _| Shifting {
            notice: false,
            over: false,
        });
        let mut window = window.clone();
        let mut still = Still::boxes(&["bar", "list"]);
        still.look(&mut window, "plain");
        view.update(&mut window, |view, cx| {
            view.notice = true;
            cx.notify();
        });
        still.look(&mut window, "pushed");
        view.update(&mut window, |view, cx| {
            view.over = true;
            cx.notify();
        });
        still.look(&mut window, "over");
        assert_eq!(
            still.moved(),
            ["pushed: list 0,40 1920x1040 -> 0,64 1920x1016"]
        );
        assert_eq!(
            still.table(),
            "box   plain           pushed          over\n\
             bar   0,0 1920x40     =               =\n\
             list  0,40 1920x1040  0,64 1920x1016  =\n"
        );
    }

    #[gpui::test]
    fn still_rows_hold_only_the_top_and_the_height(cx: &mut TestAppContext) {
        let (_view, window) = cx.add_window_view(|_, _| Shifting {
            notice: false,
            over: false,
        });
        let mut window = window.clone();
        let mut still = Still::rows(&["bar", "list"]);
        still.look(&mut window, "wide");
        window.simulate_resize(size(px(600.), px(1080.)));
        still.look(&mut window, "narrow");
        still.assert();
        let mut corners = Still::corners(&["bar"]);
        corners.states = still.states.clone();
        assert!(
            corners.moved().is_empty(),
            "the corner holds as the bar narrows"
        );
        let mut boxes = Still::boxes(&["bar"]);
        boxes.states = still
            .states
            .iter()
            .map(|(state, places)| (state.clone(), vec![places[0]]))
            .collect();
        assert_eq!(boxes.moved(), ["narrow: bar 0,0 1920x40 -> 0,0 600x40"]);
    }

    #[test]
    fn a_scene_is_its_fills_borders_and_text_in_the_order_drawn() {
        let mut scene = SceneTest::<Bare>::new(());
        let text = scene.draw(size(px(80.), px(60.)), |_, cx| cx.new(|_| Probe));
        // The fill, the border as four quads cut to its sides, then the text: two letters of 16px, 0.6em each, as a
        // block 0.7em high standing on the baseline.
        assert_eq!(
            text,
            "window 80x60\n\
             quad  #ff0000  10,20 40x30\n\
             quad  #0000ff  10,20 40x1\n\
             quad  #0000ff  10,21 1x28\n\
             quad  #0000ff  49,21 1x28\n\
             quad  #0000ff  10,49 40x1\n\
             text  #000000  11,33.5 19x11  glyphs 2\n"
        );
    }
}
