// SPDX-FileCopyrightText: 2026 Saseon Devs
// SPDX-License-Identifier: Apache-2.0
//
// Written by saseon for the diff taken from longbridge/gpui-kit v1.0.0 (9c586e3a): what Kit's diff read from Kit's
// theme, its `Button` and its `Icon`, handed in by the design layer instead.

//! What the diff is drawn with: its colours, its code font, its syntax styles, its icons, its buttons and its focus ring.
//!
//! The design layer sets [`DiffTheme`] as a global; until it does, the diff draws in greys with plain buttons.

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Global, HighlightStyle, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_base::input::HighlightStyleResolver;

/// An icon the diff draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiffIcon {
    /// Show the lines below.
    ArrowDown,
    /// Show the lines above.
    ArrowUp,
    /// Show every hidden line, some above and some below.
    ChevronsUpDown,
    /// An open file, or show every hidden line.
    ChevronDown,
    /// A collapsed file.
    ChevronRight,
    /// Add an annotation.
    Plus,
}

/// Draws one of the diff's icons in a colour, at a size.
pub type DrawIcon = Rc<dyn Fn(DiffIcon, Hsla, Pixels) -> AnyElement>;

/// Draws one of the diff's buttons.
pub type DrawButton = Rc<dyn Fn(DiffButton, &mut Window, &mut App) -> AnyElement>;

/// Draws the ring around the diff, over the whole of it and as its child.
pub type DrawRing = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// What a click on one of the diff's buttons does.
pub(crate) type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What the diff is drawn with, set by the design layer as a global.
#[derive(Clone)]
#[non_exhaustive]
pub struct DiffTheme {
    /// The diff's ground.
    pub background: Hsla,
    /// Its borders and the line between the sides.
    pub border: Hsla,
    /// A removed line.
    pub danger: Hsla,
    /// Its text.
    pub foreground: Hsla,
    /// An incoming change.
    pub info: Hsla,
    /// A row under the pointer.
    pub list_hover: Hsla,
    /// The family of its code.
    pub mono_font_family: SharedString,
    /// The size of its code.
    pub mono_font_size: Pixels,
    /// Folds and headers.
    pub muted: Hsla,
    /// Line numbers and quiet text.
    pub muted_foreground: Hsla,
    /// The add-annotation button.
    pub primary: Hsla,
    /// The add-annotation button's mark.
    pub primary_foreground: Hsla,
    /// The corner of the add-annotation button.
    pub radius: Pixels,
    /// Selected text and rows.
    pub selection: Hsla,
    /// An added line, and a current change.
    pub success: Hsla,
    /// A span highlight and a hovered range.
    pub warning: Hsla,
    /// The styles of syntax highlight names.
    pub highlight_theme: Arc<dyn HighlightStyleResolver>,
    /// Draws the diff's icons.
    pub icon: DrawIcon,
    /// Draws the diff's buttons.
    pub button: DrawButton,
    /// Draws the ring around the diff while the keyboard has its focus there.
    pub focus_ring: DrawRing,
}

struct NoHighlightStyles;

impl HighlightStyleResolver for NoHighlightStyles {
    fn style(&self, _: &str) -> Option<HighlightStyle> {
        None
    }
}

impl Default for DiffTheme {
    fn default() -> Self {
        let grey = |l| gpui::hsla(0., 0., l, 1.);
        Self {
            background: grey(1.),
            border: grey(0.85),
            danger: grey(0.4),
            foreground: grey(0.1),
            info: grey(0.5),
            list_hover: grey(0.95),
            mono_font_family: "monospace".into(),
            mono_font_size: px(13.),
            muted: grey(0.92),
            muted_foreground: grey(0.45),
            primary: grey(0.1),
            primary_foreground: grey(1.),
            radius: px(0.),
            selection: grey(0.85),
            success: grey(0.6),
            warning: grey(0.7),
            highlight_theme: Arc::new(NoHighlightStyles),
            icon: Rc::new(|_, _, size| div().size(size).into_any_element()),
            button: Rc::new(|button, _, _| {
                let label = button.label.clone().or(button.accessibility_label.clone());
                let on_click = button.on_click.clone();
                div()
                    .id(button.id.clone())
                    .children(label)
                    .when_some_click(on_click)
                    .into_any_element()
            }),
            focus_ring: Rc::new(move |_, _| {
                div()
                    .absolute()
                    .inset_0()
                    .border_2()
                    .border_color(grey(0.1))
                    .into_any_element()
            }),
        }
    }
}

trait WhenSomeClick {
    fn when_some_click(self, on_click: Option<OnClick>) -> Self;
}

impl WhenSomeClick for gpui::Stateful<gpui::Div> {
    fn when_some_click(self, on_click: Option<OnClick>) -> Self {
        match on_click {
            Some(on_click) => self.on_click(move |event, window, cx| on_click(event, window, cx)),
            None => self,
        }
    }
}

impl Global for DiffTheme {}

/// The diff's look as the app has it: what the design layer set, or greys until it does.
pub(crate) trait ActiveTheme {
    fn theme(&self) -> &DiffTheme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &DiffTheme {
        self.try_global::<DiffTheme>()
            .unwrap_or_else(|| default_theme())
    }
}

thread_local! {
    // `DiffTheme` holds `Rc`s, so the greys are one per thread, made once and kept.
    static DEFAULT: &'static DiffTheme = Box::leak(Box::new(DiffTheme::default()));
}

fn default_theme() -> &'static DiffTheme {
    DEFAULT.with(|theme| *theme)
}

/// One of the diff's buttons, as the design layer draws it.
#[derive(IntoElement)]
pub struct DiffButton {
    id: ElementId,
    icon: Option<DiffIcon>,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    text_color: Option<Hsla>,
    on_click: Option<OnClick>,
}

impl DiffButton {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: None,
            accessibility_label: None,
            text_color: None,
            on_click: None,
        }
    }

    // Kit's diff asks a ghost, extra small, content-wide button; every button here is one.
    pub(crate) fn ghost(self) -> Self {
        self
    }

    pub(crate) fn xsmall(self) -> Self {
        self
    }

    pub(crate) fn w_auto(self) -> Self {
        self
    }

    pub(crate) fn icon(mut self, icon: DiffIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(crate) fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub(crate) fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The button's id.
    pub fn id(&self) -> &ElementId {
        &self.id
    }

    /// Its icon, if it has one.
    pub fn icon_name(&self) -> Option<DiffIcon> {
        self.icon
    }

    /// Its text, if it shows one.
    pub fn label_text(&self) -> Option<&SharedString> {
        self.label.as_ref()
    }

    /// What assistive technology reads for it, if not its text.
    pub fn accessibility_label_text(&self) -> Option<&SharedString> {
        self.accessibility_label.as_ref()
    }

    /// The colour of its text and icon, if the diff asks one.
    pub fn color(&self) -> Option<Hsla> {
        self.text_color
    }

    /// What a click does.
    pub fn click_handler(&self) -> Option<OnClick> {
        self.on_click.clone()
    }
}

impl RenderOnce for DiffButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draw = cx.theme().button.clone();
        draw(self, window, cx)
    }
}

/// One of the diff's icons, drawn by the design layer.
#[derive(IntoElement)]
pub(crate) struct Icon {
    name: DiffIcon,
}

impl Icon {
    pub(crate) fn new(name: DiffIcon) -> Self {
        Self { name }
    }

    pub(crate) fn xsmall(self) -> Self {
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        (theme.icon)(self.name, theme.primary_foreground, px(12.))
    }
}
