//! The examples of [`ColorPicker`].

use saseon::ActiveTheme as _;
use saseon::color_picker::{ColorPicker, ColorPickerState};
use saseon::theme::Shade;
use saseon::theme::palettes::BLUE;
use saseon::{AnyElement, AppContext as _, Context, Entity, IntoElement, Window, div};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["color-picker", "featured"];

/// The keys the page lists, each with what it does by the name of its words; the test below presses each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_square"),
    ("Return Space", "open_palette"),
    ("Escape", "close_palette"),
];

/// The colour, made the first time it is drawn: a picker's state needs the window. saseon's blue.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state: Entity<ColorPickerState> = cx.new(|cx| {
        ColorPickerState::new(window, cx).default_value(BLUE.shade(Shade::S500).to_hsla())
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<ColorPickerState>().ok())
    else {
        return div().into_any_element();
    };
    let picker = ColorPicker::new(&state).label("Tag colour");
    if example == "featured" {
        let theme = cx.theme();
        picker
            .featured_colors(vec![
                theme.accent(),
                theme.ink(),
                theme.muted(),
                theme.hair(),
            ])
            .into_any_element()
    } else {
        picker.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_keys_open_and_close_the_palette(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::ColorPicker, "color-picker");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Tag colour").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Tag colour").contains("expanded=true"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Tag colour").contains("expanded=false"));
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Tag colour").contains("expanded=true"));
    }
}
