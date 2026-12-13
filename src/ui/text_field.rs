//! One line a person types into: a search, a name, an address, a code, a password.

use std::{borrow::Cow, ops::Range};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, FontWeight, GlobalElementId,
    InspectorElementId, InteractiveElement as _, IntoElement, KeyDownEvent, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, Role,
    ShapedLine, SharedString, StatefulInteractiveElement as _, Style, Styled as _, TextAlign,
    TextInputAction, TextInputConfiguration, TextRun, UTF16Selection, UnderlineStyle, Window, div,
    fill, point, prelude::FluentBuilder as _, px, relative, size, svg,
};
use unicode_segmentation::UnicodeSegmentation as _;

use super::button::{Button, ButtonSize};
use crate::assets::Icon;
use crate::draw::{Cut, focus_ring, focus_visible};
use crate::theme::{SANS, Theme};

/// What a [`TextField`] tells the View that holds it. Subscribe with `cx.subscribe`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldEvent {
    /// The text changed: typed, pasted, cut, deleted or composed.
    Changed,
    /// Enter, or the return key of a software keyboard, which then goes down.
    Submitted,
    /// Escape or the clear button emptied the field.
    Cleared,
}

/// One line a person types into, 36px (or 28px) high, with a hair line round it that turns ink while it has the focus.
/// It keeps its own text, caret and selection, takes input methods (Korean, Japanese, Chinese and the like) with the
/// text being composed underlined, and handles the keys a line of text answers: the arrows and Home and End with or
/// without Shift, Backspace and Delete, select all, copy, cut and paste with the platform's command key. Enter submits;
/// Escape clears a field that has text and lets other keys through to the View. It is an entity: make it once with
/// `cx.new(|cx| TextField::new("id", cx).placeholder(..))` and render the entity.
pub struct TextField {
    id: ElementId,
    focus: FocusHandle,
    text: String,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
    layout: Option<(ShapedLine, Point<Pixels>)>,
    dragging: bool,
    placeholder: SharedString,
    name: Option<SharedString>,
    clear: Option<SharedString>,
    icon: Option<Icon>,
    masked: bool,
    size: ButtonSize,
    action: TextInputAction,
}

impl EventEmitter<FieldEvent> for TextField {}

impl TextField {
    /// An empty field with a stable id.
    pub fn new(id: impl Into<ElementId>, cx: &mut Context<Self>) -> Self {
        Self {
            id: id.into(),
            focus: cx.focus_handle().tab_stop(true),
            text: String::new(),
            anchor: 0,
            cursor: 0,
            marked: None,
            layout: None,
            dragging: false,
            placeholder: SharedString::default(),
            name: None,
            clear: None,
            icon: None,
            masked: false,
            size: ButtonSize::Regular,
            action: TextInputAction::Done,
        }
    }

    /// Show `placeholder` while the field is empty. It is the field's accessible name too, unless [`Self::name`] gives
    /// another.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Name the field for assistive technology: the label beside it, or what to type when the placeholder is an example
    /// value such as `8080`.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Show a clear button named `name` at the end while the field has text.
    #[must_use]
    pub fn clearable(mut self, name: impl Into<SharedString>) -> Self {
        self.clear = Some(name.into());
        self
    }

    /// Draw `icon` before the text, such as [`Icon::Search`].
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Show a star for each character, to the eye and to assistive technology: a password or a token.
    #[must_use]
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    /// Draw the field at `size`, as a button of that size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Label the return key of a software keyboard: Search, Go, Next, Done (the default) and the like.
    #[must_use]
    pub fn action(mut self, action: TextInputAction) -> Self {
        self.action = action;
        self
    }

    /// Change the placeholder, for example when the language changes.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    /// Change the accessible name.
    pub fn set_name(&mut self, name: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.name = Some(name.into());
        cx.notify();
    }

    /// Change the name of the clear button.
    pub fn set_clear_name(&mut self, name: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.clear = Some(name.into());
        cx.notify();
    }

    /// Replace the text, with the caret at its end. It sends no event: the View that sets it knows.
    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.text = text.into().replace(['\r', '\n'], " ");
        self.anchor = self.text.len();
        self.cursor = self.text.len();
        self.marked = None;
        cx.notify();
    }

    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Empty the field and say so with [`FieldEvent::Cleared`].
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.replace(0..self.text.len(), "", window, cx);
        cx.emit(FieldEvent::Cleared);
    }

    /// The name assistive technology reads.
    fn accessible_name(&self) -> SharedString {
        self.name
            .clone()
            .unwrap_or_else(|| self.placeholder.clone())
    }

    /// What the field shows: the text, or a star for each of its characters.
    fn shown(&self) -> Cow<'_, str> {
        if self.masked {
            Cow::Owned("*".repeat(self.text.chars().count()))
        } else {
            Cow::Borrowed(&self.text)
        }
    }

    /// The index in what the field shows of the byte `index` of the text.
    fn shown_index(&self, index: usize) -> usize {
        if self.masked {
            self.text[..index.min(self.text.len())].chars().count()
        } else {
            index
        }
    }

    /// The byte of the text at the index `shown` of what the field shows.
    fn text_index(&self, shown: usize) -> usize {
        if self.masked {
            self.text
                .char_indices()
                .nth(shown)
                .map_or(self.text.len(), |(index, _)| index)
        } else {
            shown.min(self.text.len())
        }
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn set_cursor(&mut self, cursor: usize, extend: bool, window: &Window, cx: &mut Context<Self>) {
        self.cursor = cursor;
        if !extend {
            self.anchor = cursor;
        }
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = range.start + text.len();
        self.text.replace_range(range, text);
        self.marked = None;
        self.cursor = cursor;
        self.anchor = cursor;
        window.notify_text_input_changed(&self.focus);
        cx.emit(FieldEvent::Changed);
        cx.notify();
    }

    fn previous(&self) -> usize {
        self.text
            .grapheme_indices(true)
            .rev()
            .find_map(|(index, _)| (index < self.cursor).then_some(index))
            .unwrap_or(0)
    }

    fn next(&self) -> usize {
        self.text
            .grapheme_indices(true)
            .find_map(|(index, _)| (index > self.cursor).then_some(index))
            .unwrap_or(self.text.len())
    }

    fn range_from_utf16(&self, range: Range<usize>) -> Range<usize> {
        let to_byte = |offset| {
            let mut remaining = offset;
            for (index, ch) in self.text.char_indices() {
                if remaining < ch.len_utf16() {
                    return index;
                }
                remaining -= ch.len_utf16();
            }
            self.text.len()
        };
        to_byte(range.start)..to_byte(range.end)
    }

    fn range_to_utf16(&self, range: Range<usize>) -> Range<usize> {
        let to_utf16 = |index| self.text[..index].encode_utf16().count();
        to_utf16(range.start)..to_utf16(range.end)
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        self.layout
            .as_ref()
            .map_or(self.text.len(), |(line, origin)| {
                self.text_index(line.closest_index_for_x(position.x - origin.x))
            })
    }

    /// Submit the text. On a touch device the focus goes, so the software keyboard goes down and shows what follows.
    fn submit(window: &mut Window, cx: &mut Context<Self>) {
        if cfg!(any(target_os = "ios", target_os = "android")) {
            window.blur(cx);
        }
        cx.emit(FieldEvent::Submitted);
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked.is_some() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let command = if cfg!(target_os = "macos") {
            modifiers.platform
        } else {
            modifiers.control
        };
        let selection = self.selection();
        if command {
            match key {
                "a" => {
                    self.anchor = 0;
                    self.set_cursor(self.text.len(), true, window, cx);
                }
                "c" | "x" => {
                    // A masked field gives nothing to the clipboard.
                    if !selection.is_empty() && !self.masked {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.text[selection.clone()].to_owned(),
                        ));
                        if key == "x" {
                            self.replace(selection, "", window, cx);
                        }
                    }
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.replace(selection, &text.replace(['\r', '\n'], " "), window, cx);
                    }
                }
                "left" | "right" if cfg!(target_os = "macos") => {
                    let cursor = if key == "left" { 0 } else { self.text.len() };
                    self.set_cursor(cursor, modifiers.shift, window, cx);
                }
                _ => return,
            }
            cx.stop_propagation();
            return;
        }
        match key {
            "enter" => Self::submit(window, cx),
            "escape" if !self.text.is_empty() => self.clear(window, cx),
            "left" | "right" | "home" | "end" => {
                let extend = modifiers.shift;
                let cursor = match key {
                    "home" => 0,
                    "end" => self.text.len(),
                    "left" if !extend && !selection.is_empty() => selection.start,
                    "right" if !extend && !selection.is_empty() => selection.end,
                    "left" => self.previous(),
                    _ => self.next(),
                };
                self.set_cursor(cursor, extend, window, cx);
            }
            "backspace" | "delete" => {
                let range = if !selection.is_empty() {
                    selection
                } else if key == "backspace" {
                    self.previous()..self.cursor
                } else {
                    self.cursor..self.next()
                };
                if !range.is_empty() {
                    self.replace(range, "", window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(range);
        actual.replace(self.range_to_utf16(range.clone()));
        Some(self.text[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(self.selection()),
            reversed: self.cursor < self.anchor,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.range_from_utf16(range);
        self.anchor = range.start;
        self.set_cursor(range.end, true, window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.text.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        Some(self.range_to_utf16(self.marked.clone()?))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The return key of a software keyboard comes as a line break (iOS's insertText:). The field is one line, so it
        // submits, keeping what was being composed.
        if matches!(text, "\n" | "\r" | "\r\n") {
            if self.marked.take().is_some() {
                window.notify_text_input_changed(&self.focus);
            }
            Self::submit(window, cx);
            return;
        }
        let range = range
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        self.replace(range, &text.replace(['\r', '\n'], " "), window, cx);
    }

    fn text_input_configuration(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> TextInputConfiguration {
        TextInputConfiguration {
            input_action: self.action,
            ..TextInputConfiguration::default()
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        let start = range.start;
        self.replace(range, text, window, cx);
        self.marked = (!text.is_empty()).then_some(start..self.cursor);
        if let Some(selection) = selection {
            let offset = self.text[..start].encode_utf16().count();
            let len = text.encode_utf16().count();
            let range = self.range_from_utf16(
                offset + selection.start.min(len)..offset + selection.end.min(len),
            );
            self.anchor = range.start;
            self.set_cursor(range.end, true, window, cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (line, origin) = self.layout.as_ref()?;
        let range = self.range_from_utf16(range);
        let x = |index| origin.x + line.x_for_index(self.shown_index(index));
        Some(Bounds::from_corners(
            point(x(range.start), bounds.top()),
            point(x(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let offset = self.index_at(position);
        self.text
            .get(..offset)
            .map(|prefix| prefix.encode_utf16().count())
    }
}

impl Focusable for TextField {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let height = self.size.height();
        let small = height < 36.;
        let focused = self.focus.is_focused(window);
        let keyboard = focus_visible(&self.focus, window);
        let selector = self.id.clone();
        let clear = self
            .clear
            .clone()
            .filter(|_| !self.text.is_empty())
            .map(|name| {
                let id = ElementId::Name(format!("{}-clear", self.id).into());
                div()
                    .flex_none()
                    // A press on the button is not a press in the text.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        Button::icon_only(id, Icon::Close, name)
                            .ghost()
                            .size(if small {
                                ButtonSize::Tiny
                            } else {
                                ButtonSize::Small
                            })
                            .on_click(cx.listener(|field, _, window, cx| {
                                field.clear(window, cx);
                                field.focus.focus(window, cx);
                            })),
                    )
            });
        div()
            .id(self.id.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::TextInput)
            .aria_label(self.accessible_name())
            .aria_placeholder(self.placeholder.clone())
            .aria_value(self.shown().into_owned())
            .track_focus(&self.focus)
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .h(px(height))
            .pl(px(if small { 8. } else { 12. }))
            .pr(px(if self.clear.is_some() && !self.text.is_empty() {
                3.
            } else if small {
                8.
            } else {
                12.
            }))
            .bg(theme.panel)
            .border_1()
            .border_color(if focused { theme.ink } else { theme.hair })
            .font_family(SANS)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(if small { 12. } else { 14. }))
            .line_height(px(if small { 16. } else { 20. }))
            .text_color(theme.ink)
            .cursor(CursorStyle::IBeam)
            .when(keyboard, |field| {
                field.child(focus_ring(Cut::default(), theme.ink))
            })
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|field, event: &MouseDownEvent, window, cx| {
                    field.focus.focus(window, cx);
                    field.dragging = true;
                    field.set_cursor(
                        field.index_at(event.position),
                        event.modifiers.shift,
                        window,
                        cx,
                    );
                }),
            )
            .on_mouse_move(cx.listener(|field, event: &MouseMoveEvent, window, cx| {
                if field.dragging {
                    field.set_cursor(field.index_at(event.position), true, window, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|field, _: &MouseUpEvent, _, _| field.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|field, _: &MouseUpEvent, _, _| field.dragging = false),
            )
            .when_some(self.icon, |field, icon| {
                field.child(
                    svg()
                        .flex_none()
                        .path(icon.path())
                        .size(px(16.))
                        .text_color(theme.muted),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(Line(cx.entity())),
            )
            .children(clear)
    }
}

/// The text of a [`TextField`], its selection and its caret, drawn where the field's layout put them.
struct Line(Entity<TextField>);

impl Element for Line {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let field = self.0.read(cx);
        let focus = field.focus.clone();
        let theme = *cx.global::<Theme>();
        let empty = field.text.is_empty();
        let text = if empty {
            Cow::Borrowed(field.placeholder.as_ref())
        } else {
            field.shown()
        };
        let style = window.text_style();
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: if empty { theme.muted } else { theme.ink },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = match field.marked.clone().filter(|_| !empty) {
            // What an input method is composing, underlined.
            Some(marked) => {
                let (start, end) = (
                    field.shown_index(marked.start),
                    field.shown_index(marked.end),
                );
                vec![
                    TextRun {
                        len: start,
                        ..run.clone()
                    },
                    TextRun {
                        len: end - start,
                        underline: Some(UnderlineStyle {
                            thickness: px(1.),
                            color: None,
                            wavy: false,
                        }),
                        ..run.clone()
                    },
                    TextRun {
                        len: text.len() - end,
                        ..run
                    },
                ]
            }
            None => vec![run],
        };
        let line = window.text_system().shape_line(
            text.into_owned().into(),
            style.font_size.to_pixels(window.rem_size()),
            &runs,
            None,
        );
        let cursor = line.x_for_index(if empty {
            0
        } else {
            field.shown_index(field.cursor)
        });
        // Keep the caret in sight: the line slides left when the caret passes the right edge.
        let offset = (cursor - bounds.size.width + px(2.)).max(px(0.));
        let origin = point(bounds.left() - offset, bounds.top());
        let selection = field.selection();
        let focused = focus.is_focused(window);
        let (start, end) = (
            field.shown_index(selection.start),
            field.shown_index(selection.end),
        );
        window.handle_input(&focus, ElementInputHandler::new(bounds, self.0.clone()), cx);
        if focused && !selection.is_empty() {
            let (left, right) = (line.x_for_index(start), line.x_for_index(end));
            window.paint_quad(fill(
                Bounds::new(
                    point(origin.x + left, origin.y),
                    size(right - left, bounds.size.height),
                ),
                theme.selection,
            ));
        }
        // A line the text system shaped always paints.
        let _ = line.paint(
            origin,
            window.line_height(),
            TextAlign::Left,
            None,
            window,
            cx,
        );
        if focused && selection.is_empty() {
            window.paint_quad(fill(
                Bounds::new(
                    point(origin.x + cursor, origin.y),
                    size(px(1.), bounds.size.height),
                ),
                theme.ink,
            ));
        }
        self.0
            .update(cx, |field, _| field.layout = Some((line, origin)));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{AppContext as _, Modifiers, TestAppContext, VisualTestContext};

    use super::*;
    use crate::assets::Assets;
    use crate::testing::{self, SceneTest};
    use crate::theme::{Look, Scheme};

    struct Probe {
        search: Entity<TextField>,
        token: Entity<TextField>,
        port: Entity<TextField>,
        events: Rc<RefCell<Vec<FieldEvent>>>,
    }

    impl Probe {
        fn new(cx: &mut Context<Self>) -> Self {
            let search = cx.new(|cx| {
                TextField::new("search", cx)
                    .placeholder("Search")
                    .icon(Icon::Search)
                    .clearable("Clear the search")
                    .action(TextInputAction::Search)
            });
            let token = cx.new(|cx| {
                TextField::new("token", cx)
                    .placeholder("Token")
                    .masked()
                    .size(ButtonSize::Small)
            });
            let port = cx.new(|cx| TextField::new("port", cx).placeholder("8080").name("Port"));
            let events = Rc::new(RefCell::new(Vec::new()));
            let seen = events.clone();
            cx.subscribe(&search, move |_, _, event: &FieldEvent, _| {
                seen.borrow_mut().push(*event);
            })
            .detach();
            Self {
                search,
                token,
                port,
                events,
            }
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(8.))
                .w(px(240.))
                .child(self.search.clone())
                .child(self.token.clone())
                .child(self.port.clone())
        }
    }

    const BOXES: [&str; 5] = ["search", "search-clear", "token", "port", "focus-ring"];

    fn structure(window: &mut VisualTestContext) -> String {
        format!(
            "{}\n{}",
            testing::a11y_tree(window),
            testing::boxes(window, &BOXES)
        )
    }

    #[gpui::test]
    fn typing_moving_and_clearing_with_the_keyboard(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, window) = cx.add_window_view(|_, cx| Probe::new(cx));
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        insta::assert_snapshot!("structure_empty", structure(&mut window));
        let (search, events) =
            probe.read_with(&window, |p, _| (p.search.clone(), p.events.clone()));
        // Tab takes the focus to the first field; typing fills it.
        window.update(Window::focus_next);
        window.simulate_input("line lnaguage");
        assert_eq!(
            search.read_with(&window, |f, _| f.text().to_owned()),
            "line lnaguage"
        );
        // Back over the typo with the arrows and Shift, and type over it.
        window.simulate_keystrokes("left left left left left left left left");
        window.simulate_keystrokes("shift-right shift-right shift-right shift-right");
        window.simulate_input("lang");
        assert_eq!(
            search.read_with(&window, |f, _| f.text().to_owned()),
            "line language"
        );
        window.simulate_keystrokes("backspace home delete");
        assert_eq!(
            search.read_with(&window, |f, _| f.text().to_owned()),
            "ine lanuage"
        );
        window.simulate_keystrokes("enter");
        assert_eq!(events.borrow().last(), Some(&FieldEvent::Submitted));
        window.simulate_keystrokes("shift-end");
        window.run_until_parked();
        insta::assert_snapshot!("structure_typed", structure(&mut window));
        // Escape empties a field with text and says so.
        window.simulate_keystrokes("escape");
        assert_eq!(search.read_with(&window, |f, _| f.text().to_owned()), "");
        assert_eq!(events.borrow().last(), Some(&FieldEvent::Cleared));
        // The clear button too.
        window.simulate_input("again");
        let at = window
            .debug_bounds("search-clear")
            .expect("the clear button shows")
            .center();
        window.simulate_click(at, Modifiers::none());
        assert_eq!(search.read_with(&window, |f, _| f.text().to_owned()), "");
        assert_eq!(events.borrow().last(), Some(&FieldEvent::Cleared));
        // The masked field shows stars, to assistive technology as well.
        window.update(Window::focus_next);
        window.simulate_input("s3cr3t");
        window.run_until_parked();
        insta::assert_snapshot!("structure_masked", structure(&mut window));
    }

    #[gpui::test]
    fn an_input_method_composes_then_commits(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, Look::Light)));
        let (probe, window) = cx.add_window_view(|_, cx| Probe::new(cx));
        let mut window: VisualTestContext = window.clone();
        window.run_until_parked();
        let search = probe.read_with(&window, |p, _| p.search.clone());
        window.update(Window::focus_next);
        search.update_in(&mut window, |field, window, cx| {
            field.replace_and_mark_text_in_range(None, "ㅅ", None, window, cx);
            field.replace_and_mark_text_in_range(None, "사", None, window, cx);
            assert_eq!(field.marked_text_range(window, cx), Some(0..1));
            // While a syllable is composed, the keys belong to the input method.
            field.replace_and_mark_text_in_range(None, "삿", None, window, cx);
            field.replace_text_in_range(None, "사", window, cx);
            field.replace_and_mark_text_in_range(None, "서", None, window, cx);
            field.replace_text_in_range(None, "선", window, cx);
            assert_eq!(field.marked_text_range(window, cx), None);
            assert_eq!(field.text(), "사선");
        });
    }

    #[test]
    fn the_fields_in_both_looks() {
        for (look, name) in [(Look::Light, "light"), (Look::Dark, "dark")] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, look)));
            let frame = scene.draw_after(
                size(px(240.), px(140.)),
                |_, cx| {
                    cx.new(|cx| {
                        let probe = Probe::new(cx);
                        probe
                            .search
                            .update(cx, |field, cx| field.set_text("saseon", cx));
                        probe
                            .token
                            .update(cx, |field, cx| field.set_text("secret", cx));
                        probe
                    })
                },
                |window, cx| {
                    // The search has the focus, with its last three letters chosen.
                    window.focus_next(cx);
                    window.dispatch_keystroke(
                        gpui::Keystroke::parse("shift-left").expect("a key"),
                        cx,
                    );
                    window.dispatch_keystroke(
                        gpui::Keystroke::parse("shift-left").expect("a key"),
                        cx,
                    );
                    window.dispatch_keystroke(
                        gpui::Keystroke::parse("shift-left").expect("a key"),
                        cx,
                    );
                },
            );
            insta::assert_snapshot!(format!("scene_{name}"), frame);
        }
    }
}
