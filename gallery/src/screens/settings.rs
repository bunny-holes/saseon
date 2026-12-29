//! An app's settings, in the parts that were there before the instruments: a page for each matter, switches, choices and
//! numbers that are kept as they are set, and a question before what cannot be taken back.

use saseon::button::{Button, ButtonVariant, ButtonVariants as _};
use saseon::icon::IconName;
use saseon::setting::{
    NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection,
    Settings as Pages,
};
use saseon::styled::ThemeStyled as _;
use saseon::theme::Fill;
use saseon::{ActiveTheme as _, WindowExt as _};
use saseon::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};

/// The width of a window under which the column of pages is narrower.
const NARROW: f32 = 760.;

/// What the settings change.
#[derive(Clone, PartialEq, Debug)]
struct Prefs {
    starts: bool,
    clipboard: bool,
    edge: SharedString,
    delay: f64,
    port: f64,
}

impl Prefs {
    fn new() -> Self {
        Self {
            starts: true,
            clipboard: true,
            edge: "Any edge".into(),
            delay: 120.,
            port: 24801.,
        }
    }
}

pub(super) struct Settings {
    prefs: Entity<Prefs>,
}

impl Settings {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            prefs: cx.new(|_| Prefs::new()),
        }
    }

    fn switch(
        &self,
        name: &'static str,
        says: &'static str,
        read: fn(&Prefs) -> bool,
        write: fn(&mut Prefs, bool),
    ) -> SettingItem {
        let (prefs, kept) = (self.prefs.clone(), self.prefs.clone());
        SettingItem::new(
            name,
            SettingField::switch(
                move |cx: &App| read(prefs.read(cx)),
                move |on: bool, cx: &mut App| kept.update(cx, |prefs, _| write(prefs, on)),
            )
            .default_value(true),
        )
        .description(says)
    }

    fn number(
        &self,
        name: &'static str,
        says: &'static str,
        (min, max): (f64, f64),
        read: fn(&Prefs) -> f64,
        write: fn(&mut Prefs, f64),
    ) -> SettingItem {
        let (prefs, kept) = (self.prefs.clone(), self.prefs.clone());
        SettingItem::new(
            name,
            SettingField::number_input(
                NumberFieldOptions {
                    min,
                    max,
                    ..NumberFieldOptions::default()
                },
                move |cx: &App| read(prefs.read(cx)),
                move |number: f64, cx: &mut App| kept.update(cx, |prefs, _| write(prefs, number)),
            ),
        )
        .description(says)
    }

    fn sharing(&self) -> SettingPage {
        let (prefs, kept) = (self.prefs.clone(), self.prefs.clone());
        let edges = ["Any edge", "Left and right", "Never"];
        let edge = SettingItem::new(
            "Cross at",
            SettingField::dropdown(
                edges.map(|edge| (edge.into(), edge.into())).to_vec(),
                move |cx: &App| prefs.read(cx).edge.clone(),
                move |edge: SharedString, cx: &mut App| {
                    kept.update(cx, |prefs, _| prefs.edge = edge);
                },
            )
            .default_value("Any edge"),
        )
        .description("Where the pointer goes over to the next screen.");
        SettingPage::new("Sharing").icon(IconName::Cursor).groups([
            SettingGroup::new().title("Start").items([
                self.switch(
                    "Share when the computer starts",
                    "It connects by itself, with no window.",
                    |prefs| prefs.starts,
                    |prefs, on| prefs.starts = on,
                ),
                self.switch(
                    "Share the clipboard",
                    "What is copied on one computer is pasted on the next.",
                    |prefs| prefs.clipboard,
                    |prefs, on| prefs.clipboard = on,
                ),
            ]),
            SettingGroup::new().title("Pointer").items([
                edge,
                self.number(
                    "Wait at the edge",
                    "How long it stays there before it goes over, in milliseconds.",
                    (0., 1000.),
                    |prefs| prefs.delay,
                    |prefs, delay| prefs.delay = delay,
                ),
            ]),
        ])
    }

    fn network(&self) -> SettingPage {
        let prefs = self.prefs.clone();
        SettingPage::new("Network").icon(IconName::Port).groups([
            SettingGroup::new().title("Connection").item(self.number(
                "Port",
                "The same on every computer.",
                (1024., 65535.),
                |prefs| prefs.port,
                |prefs, port| prefs.port = port,
            )),
            SettingGroup::new()
                .title("Start again")
                .item(SettingItem::render(move |_, _, _| {
                    let prefs = prefs.clone();
                    Button::new("reset")
                        .label("Reset every setting")
                        .danger()
                        .outline()
                        .on_click(move |_, window, cx| {
                            let prefs = prefs.clone();
                            window.open_alert_dialog(cx, move |dialog, _, _| {
                                let prefs = prefs.clone();
                                dialog
                                    .icon(IconName::Undo)
                                    .title("Reset every setting?")
                                    .description("The computers stay where they are.")
                                    .confirm()
                                    .ok_text("Reset")
                                    .ok_variant(ButtonVariant::Danger)
                                    .on_ok(move |_, _, cx| {
                                        prefs.update(cx, |prefs, cx| {
                                            *prefs = Prefs::new();
                                            cx.notify();
                                        });
                                        true
                                    })
                            });
                        })
                })),
        ])
    }
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let narrow = window.viewport_size().width < px(NARROW);
        div().size_full().fill(Fill::Panel, &theme).child(
            Pages::new("settings-screen")
                .sidebar_width(px(if narrow { 140. } else { 220. }))
                .page(self.sharing())
                .page(self.network())
                .section(
                    SettingSection::new("More").page(
                        SettingPage::new("About").icon(IconName::Info).group(
                            SettingGroup::new().item(SettingItem::render(|_, _, _| {
                                div().child("Made with saseon.")
                            })),
                        ),
                    ),
                ),
        )
    }
}
