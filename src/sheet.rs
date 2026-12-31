//! A panel that slides over the window from one of its edges, for what does not fit in the view: a form, details,
//! settings.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, FocusHandle, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::button::{Button, ButtonVariants as _};
use crate::dialog::{Close, cast, veil};
use crate::draw::{Lift, square_shadow};
use crate::icon::IconName;
use crate::space::Space;
use crate::styled::{Side, ThemeStyled as _};
use crate::text::Step;
use crate::theme::unit;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Placement, Sizable as _, component::Size};

/// The width (or the height, from the top or the bottom) a sheet takes unless told.
const SIZE: f32 = 380.;

type OnClose = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// GPUI Kit's `Sheet` in saseon's lines, on the behaviour layer's: a panel along one edge of the window, the right
/// unless [`crate::WindowExt::open_sheet_at`] says, over a veil, edged on its open side with an ink line, with its title
/// and a close button at its top, what it holds under them, scrolling, and its footer, if any, at its bottom. Escape,
/// the close button and a press on the veil close it; Tab and Shift-Tab go round its controls. It is read as a dialog
/// named by its title.
///
/// A sheet is opened by [`crate::WindowExt::open_sheet`], whose builder is handed a new one.
pub struct Sheet {
    title: SharedString,
    footer: Option<AnyElement>,
    size: Pixels,
    overlay: bool,
    overlay_closable: bool,
    on_close: Option<OnClose>,
    children: Vec<AnyElement>,
}

impl Sheet {
    /// A sheet with nothing in it yet.
    pub fn new(_: &mut Window, _: &mut App) -> Self {
        Self {
            title: SharedString::default(),
            footer: None,
            size: px(SIZE),
            overlay: true,
            overlay_closable: true,
            on_close: None,
            children: Vec::new(),
        }
    }

    /// Its title, which is its name too.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// What stands at its bottom, under a hair line: its commands.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Its width, from the left or the right, or its height, from the top or the bottom: 380px unless told.
    #[must_use]
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Whether the veil is drawn under it, as it is unless told.
    #[must_use]
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Whether a press on the veil closes it, as it does unless told.
    #[must_use]
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Run `close` when it closes by its button, Escape or the veil.
    #[must_use]
    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(close));
        self
    }

    /// The sheet as the window's layers draw it: `focus` is its own, `close` takes it away.
    pub(crate) fn hosted(
        self,
        focus: FocusHandle,
        close: Close,
        placement: Placement,
    ) -> HostedSheet {
        HostedSheet {
            sheet: self,
            focus,
            close,
            placement,
        }
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A sheet with what the window's layers give it.
#[derive(IntoElement)]
pub(crate) struct HostedSheet {
    sheet: Sheet,
    focus: FocusHandle,
    close: Close,
    placement: Placement,
}

impl RenderOnce for HostedSheet {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            sheet,
            focus,
            close,
            placement,
        } = self;
        let on_close = sheet.on_close.clone();
        let closing: Close = Rc::new(move |window, cx| {
            if let Some(on_close) = &on_close {
                on_close(&ClickEvent::default(), window, cx);
            }
            close(window, cx);
        });
        let button = closing.clone();
        let header = div()
            .flex()
            .items_center()
            .gap(unit(Space::Near.px()))
            .pl(unit(Space::Margin.px()))
            .pr(unit(Space::Gap.px()))
            .py(unit(Space::Gap.px()))
            .rule(Side::Bottom, Tone::Hair, &theme)
            .child(
                div()
                    .id("sheet-title")
                    .flex_1()
                    .min_w_0()
                    .role(gpui::Role::Heading)
                    .aria_level(2)
                    .aria_label(sheet.title.clone())
                    .step(Step::Title)
                    .tone(Tone::Ink, &theme)
                    .truncate()
                    .child(sheet.title.clone()),
            )
            .child(
                Button::icon_only("sheet-close", IconName::Close, "Close")
                    .ghost()
                    .with_size(Size::Small)
                    .on_click(move |_, window, cx| button(window, cx)),
            );
        let body = div()
            .id("sheet-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(unit(Space::Gap.px()))
            .p(unit(Space::Margin.px()))
            .step(Step::Body)
            .tone(Tone::Ink, &theme)
            .children(sheet.children);
        let footer = sheet.footer.map(|footer| {
            div()
                .flex()
                .justify_end()
                .flex_wrap()
                .gap(unit(Space::Near.px()))
                .p(unit(Space::Gap.px()))
                .rule(Side::Top, Tone::Hair, &theme)
                .child(footer)
        });
        let edge = match placement {
            Placement::Left => Side::Right,
            Placement::Right => Side::Left,
            Placement::Top => Side::Bottom,
            Placement::Bottom => Side::Top,
        };
        // It falls on the page, whichever side of the window the sheet came from.
        let mut shadow = square_shadow(Lift::Dialog, cast(sheet.overlay, &theme));
        match placement {
            Placement::Left | Placement::Top => {}
            Placement::Right => shadow.offset.x = -shadow.offset.x,
            Placement::Bottom => shadow.offset.y = -shadow.offset.y,
        }
        let size = sheet.size;
        let title = sheet.title;
        let surface = div()
            .id("sheet")
            .debug_selector(|| "sheet".to_owned())
            .role(gpui::Role::Dialog)
            .aria_label(title)
            .absolute()
            .map(|surface| match placement {
                Placement::Left => surface.left_0().top_0().h_full().w(size),
                Placement::Right => surface.right_0().top_0().h_full().w(size),
                Placement::Top => surface.top_0().left_0().w_full().h(size),
                Placement::Bottom => surface.bottom_0().left_0().w_full().h(size),
            })
            .max_w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .bg(theme.panel())
            .rule(edge, Tone::Ink, &theme)
            .shadow(vec![shadow])
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(header)
            .child(body)
            .children(footer);
        // The host takes a press on the veil, over which it lays its own catcher, and closes the sheet when told.
        gpui_base::Sheet::new(cx)
            .focus_handle(focus)
            .overlay_closable(sheet.overlay_closable)
            .overlay_interactive(sheet.overlay)
            .request_close(move |window, cx| closing(window, cx))
            .when(sheet.overlay, |host| host.overlay(veil(None, true, cx)))
            .surface(surface)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;
    use crate::WindowExt as _;
    use crate::test::TestWindowExt as _;

    struct Behind;

    impl Render for Behind {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().bg(cx.theme().ground()).child(
                Button::new("open").label("Open").on_click(|_, window, cx| {
                    window.open_sheet(cx, |sheet, _, _| {
                        sheet
                            .title("Filters")
                            .child(
                                Button::new("first")
                                    .label("Recent first")
                                    .on_click(|_, _, _| {}),
                            )
                            .footer(
                                Button::new("apply")
                                    .label("Apply")
                                    .primary()
                                    .on_click(|_, window, cx| window.close_sheet(cx)),
                            )
                    });
                }),
            )
        }
    }

    #[gpui::test]
    fn escape_and_the_veil_close_it_and_the_focus_comes_back(cx: &mut TestAppContext) {
        cx.update(|cx| {
            cx.set_global(crate::theme::Theme::new(
                &crate::theme::Scheme::SASEON,
                crate::theme::ThemeMode::Light,
            ));
            crate::app::install(cx, crate::app::Commands::new("Example"));
        });
        let (_, mut window) = crate::test::open(cx, |_, _| Behind);
        window.simulate_resize(gpui::size(px(640.), px(480.)));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(window.update(super::super::window_ext::WindowExt::has_active_sheet));
        let tree = crate::test::a11y_tree(&mut window);
        assert!(tree.contains("Dialog \"Filters\""), "{tree}");
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!window.update(super::super::window_ext::WindowExt::has_active_sheet));
        let tree = crate::test::a11y_tree(&mut window);
        assert!(
            tree.contains("\"Open\"")
                && tree
                    .lines()
                    .any(|line| line.contains("\"Open\"") && line.ends_with("focused")),
            "{tree}"
        );
        // Open again, and press the veil, at the window's left.
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(window.update(super::super::window_ext::WindowExt::has_active_sheet));
        window.simulate_click(gpui::point(px(20.), px(300.)), gpui::Modifiers::none());
        window.run_until_parked();
        assert!(!window.update(super::super::window_ext::WindowExt::has_active_sheet));
    }
    #[test]
    fn the_sheet_in_both_looks() {
        for placement in [Placement::Right, Placement::Bottom] {
            for (look, name) in [
                (crate::theme::ThemeMode::Light, "light"),
                (crate::theme::ThemeMode::Dark, "dark"),
            ] {
                let mut scene = crate::test::SceneTest::new(crate::assets::Assets);
                scene.app().update(|cx| {
                    cx.set_global(crate::theme::Theme::new(
                        &crate::theme::Scheme::SASEON,
                        look,
                    ));
                });
                let frame = scene.draw_after(
                    gpui::size(px(480.), px(360.)),
                    |_, cx| cx.new(|_| Behind),
                    move |window, cx| {
                        window.open_sheet_at(placement, cx, |sheet, _, _| {
                            sheet
                                .title("Filters")
                                .size(px(240.))
                                .child("Only what changed this week.")
                                .footer(
                                    Button::new("apply")
                                        .label("Apply")
                                        .primary()
                                        .on_click(|_, _, _| {}),
                                )
                        });
                    },
                );
                insta::assert_snapshot!(
                    format!("scene_{placement:?}_{name}").to_lowercase(),
                    frame
                );
            }
        }
    }
}
