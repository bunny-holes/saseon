//! The examples of [`DockArea`] drawn by [`DockSkin`].

use saseon::ActiveTheme as _;
use saseon::dock::{
    BasePanel, DockArea, DockLayout, DockPlacement, DockSkin, Panel, PanelEvent, panel_handle,
};
use saseon::{
    AnyElement, App, AppContext as _, Context, EventEmitter, FocusHandle, Focusable, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["dock"];

/// The keys the page lists: none, as tabs are chosen and dragged with the pointer; the test below shows it takes no
/// focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

/// A panel that shows its name.
struct Page {
    name: &'static str,
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for Page {}

impl Focusable for Page {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(12.))
            .text_color(cx.theme().muted())
            .child(self.name)
    }
}

impl BasePanel for Page {
    fn panel_name(&self) -> &'static str {
        "page"
    }
}

impl Panel for Page {
    fn tab_name(&self, _: &App) -> Option<SharedString> {
        Some(self.name.into())
    }

    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.name
    }
}

/// The area, made the first time it is drawn: an area's state needs the window. Files in the left dock, two pages in
/// tabs beside a third, and a log in the bottom dock.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let (area, _) = DockSkin::dock_area("gallery-dock", Some(1), window, cx);
    let page = |name, cx: &mut Context<Demo>| {
        panel_handle(cx.new(|cx| Page {
            name,
            focus: cx.focus_handle(),
        }))
    };
    let files = page("Files", cx);
    let readme = page("README.md", cx);
    let main = page("main.rs", cx);
    let lib = page("lib.rs", cx);
    let log = page("Log", cx);
    area.update(cx, |area, cx| {
        area.set_center(
            DockLayout::h_split()
                .child(
                    DockLayout::tabs()
                        .panel_view(readme, cx)
                        .panel_view(main, cx),
                    None,
                )
                .child(DockLayout::tabs().panel_view(lib, cx), None),
            window,
            cx,
        );
        area.set_dock(
            DockPlacement::Left,
            DockLayout::tabs().panel_view(files, cx),
            window,
            cx,
        );
        area.set_dock(
            DockPlacement::Bottom,
            DockLayout::tabs().panel_view(log, cx),
            window,
            cx,
        );
    });
    demo.held = Some(area.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(area) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<DockArea>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(640.))
        .h(px(360.))
        .child(area)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn the_tabs_take_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Dock, "dock");
        assert!(reaches_nothing(&mut window));
    }
}
