//! Only a deliberate Apply adds colours to the gallery. The pasted text never
//! leaves the editor, and an unsuccessful edit leaves the preview alone.

use saseon::Disableable as _;
use saseon::a11y::static_text;
use saseon::alert::Alert;
use saseon::button::{Button, ButtonVariants as _};
use saseon::input::{Textarea, TextareaState};
use saseon::list::ListItem;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::theme::{ActiveTheme as _, Fill, Scheme, Tone};
use saseon::{
    App, AppContext as _, Context, Entity, Global, IntoElement, ParentElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _,
};

use super::{EXTERNAL, Styles, Tools, imported};

/// Like the built-in schemes, each distinct palette can be chosen for the life
/// of the app. Retain the parsed values only, never a copy of the source file.
#[derive(Default)]
struct Palettes(Vec<&'static Scheme>);

impl Global for Palettes {}

impl Palettes {
    fn add(&mut self, palette: &Scheme) -> &'static Scheme {
        if let Some(existing) = EXTERNAL
            .as_ref()
            .ok()
            .into_iter()
            .chain(self.0.iter().copied())
            .find(|item| *item == palette)
        {
            return existing;
        }
        // Theme holds a static reference. Intern only a new, explicitly saved
        // colour scheme, never a keystroke or a frame.
        let saved: &'static Scheme = Box::leak(Box::new(*palette));
        self.0.push(saved);
        saved
    }
}

pub(super) struct Editor {
    input: Entity<TextareaState>,
    error: Option<String>,
    loading: Option<saseon::Task<()>>,
}

impl Editor {
    fn open(window: &mut Window, cx: &mut Context<Styles>) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(5)
                .placeholder("Paste :root and .dark here")
        });
        input.update(cx, |field, cx| field.focus(window, cx));
        Self {
            input,
            error: None,
            loading: None,
        }
    }

    fn replace(&mut self, text: &str, window: &mut Window, cx: &mut Context<Styles>) {
        self.error = None;
        self.input.update(cx, |field, cx| {
            field.set_value(text.to_owned(), window, cx);
            field.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn panel(&self, cx: &Context<Styles>) -> impl IntoElement {
        let theme = *cx.theme();
        let loading = self.loading.is_some();
        let hint = "Set --primary and --primary-foreground in :root and .dark using oklch().";
        div()
            .flex()
            .flex_col()
            .gap_by(Space::Gap)
            .pad(Space::Inset)
            .fill(Fill::Panel, &theme)
            .child(static_text(
                "css-hint",
                hint,
                div().step(Step::Body).tone(Tone::Ink, &theme).child(hint),
            ))
            .child(
                Textarea::new(&self.input)
                    .id("css-input")
                    .readonly(loading)
                    .accessibility_label("shadcn CSS"),
            )
            .when_some(self.error.as_ref(), |column, error| {
                column.child(Alert::error("css-error", error.clone()))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_by(Space::Near)
                    .child(
                        Button::new("css-apply")
                            .label("Apply CSS")
                            .primary()
                            .disabled(loading)
                            .on_click(cx.listener(|page, _, window, cx| page.apply(window, cx))),
                    )
                    .map(|row| {
                        #[cfg(not(target_os = "ios"))]
                        let row = row.child(
                            Button::new("css-file")
                                .label("Open file")
                                .disabled(loading)
                                .on_click(cx.listener(|page, _, window, cx| {
                                    if let Tools::Css(editor) = &mut page.tools {
                                        editor.choose_file(window, cx);
                                    }
                                })),
                        );
                        row
                    })
                    .child(
                        Button::new("css-example")
                            .label("Use example")
                            .disabled(loading)
                            .on_click(cx.listener(|page, _, window, cx| {
                                if let Tools::Css(editor) = &mut page.tools {
                                    editor.replace(include_str!("../emerald.css"), window, cx);
                                }
                            })),
                    ),
            )
    }

    #[cfg(not(target_os = "ios"))]
    fn choose_file(&mut self, window: &Window, cx: &mut Context<Styles>) {
        let selection = choose_css(cx);
        self.loading = Some(cx.spawn_in(window, async move |page, cx| {
            let result = selection.await;
            _ = page.update_in(cx, |page, window, cx| {
                if let Tools::Css(editor) = &mut page.tools {
                    editor.loading = None;
                    match result {
                        Ok(Some(text)) => editor.replace(&text, window, cx),
                        Ok(None) => {}
                        Err(message) => editor.error = Some(message),
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
}

#[cfg(not(any(target_os = "ios", target_family = "wasm")))]
fn choose_css(cx: &App) -> impl Future<Output = Result<Option<String>, String>> + use<> {
    let choice = cx.prompt_for_paths(saseon::PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Open CSS".into()),
    });
    let executor = cx.background_executor().clone();
    async move {
        let paths = choice
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let Some(path) = paths.and_then(|mut paths| paths.pop()) else {
            return Ok(None);
        };
        executor
            .spawn(async move {
                std::fs::read_to_string(path)
                    .map(Some)
                    .map_err(|e| e.to_string())
            })
            .await
    }
}

#[cfg(target_family = "wasm")]
fn choose_css(_: &App) -> impl Future<Output = Result<Option<String>, String>> + use<> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(module = "/web/choose-theme.js")]
    extern "C" {
        #[wasm_bindgen(catch, js_name = chooseTheme)]
        async fn choose_theme() -> Result<JsValue, JsValue>;
    }
    async {
        choose_theme()
            .await
            .map(|value| value.as_string())
            .map_err(|_| "Could not open this file.".to_owned())
    }
}

impl Styles {
    pub(super) fn editor_button(&self, cx: &Context<Self>) -> Button {
        Button::new("styles-css")
            .label(if matches!(self.tools, Tools::Css(_)) {
                "Cancel"
            } else {
                "Import CSS"
            })
            .aria_expanded(matches!(self.tools, Tools::Css(_)))
            .on_click(cx.listener(|page, _, window, cx| {
                page.tools = if matches!(page.tools, Tools::Css(_)) {
                    Tools::Closed
                } else {
                    Tools::Css(Editor::open(window, cx))
                };
                page.scroll.set_offset(saseon::Point::default());
                cx.notify();
            }))
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Tools::Css(editor) = &mut self.tools else {
            return;
        };
        let text = editor.input.read(cx).value();
        match imported(&text) {
            Ok(palette) => {
                self.palette = Some(cx.default_global::<Palettes>().add(&palette));
                self.tools = Tools::Closed;
                self.scroll.set_offset(saseon::Point::default());
            }
            Err(message) => {
                editor.error = Some(message);
                editor.input.update(cx, |field, cx| field.focus(window, cx));
            }
        }
        cx.notify();
    }

    pub(super) fn palette_name(scheme: &Scheme, cx: &App) -> String {
        cx.try_global::<Palettes>()
            .and_then(|saved| saved.0.iter().position(|item| *item == scheme))
            .map_or_else(
                || scheme.name().to_owned(),
                |index| format!("CSS {}", index + 1),
            )
    }

    pub(super) fn saved_palettes(selected: &Scheme, cx: &Context<Self>) -> Vec<ListItem> {
        let Some(saved) = cx.try_global::<Palettes>() else {
            return Vec::new();
        };
        saved
            .0
            .iter()
            .copied()
            .enumerate()
            .map(|(index, scheme)| {
                ListItem::new(format!("css-palette-{index}"))
                    .title(format!("CSS {}", index + 1))
                    .selected(scheme == selected)
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.palette = Some(scheme);
                        cx.notify();
                    }))
            })
            .collect()
    }
}
