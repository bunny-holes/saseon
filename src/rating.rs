//! A rating: a row of stars, the first so many of them filled, that a press sets.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Toggled, Window, div, prelude::FluentBuilder as _, px, svg,
};
use gpui_base::{LogicalStyledExt as _, StyledExt as _};

use crate::draw::{Fade, Radius, focus_ring, focus_visible};
use crate::icon::IconName;
use crate::theme::{ActiveTheme as _, Tone};
use crate::{Disableable, Sizable, component::Size};

/// What a press on a star does: it is told the rating the press set.
type OnClick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A row of stars, GPUI Kit's `Rating`: the first [`Self::value`] of [`Self::max`] are filled in the accent, the rest
/// outlined in muted. Each star is a toggle a press sets the rating to, one stop in the tab order; a press on the last
/// filled star takes one away. Under the pointer, the stars up to it show in the accent. The row keeps the rating a press
/// set until the app gives another value. A disabled one ([`Disableable`]) is dimmed and deaf.
#[derive(IntoElement)]
pub struct Rating {
    id: ElementId,
    style: StyleRefinement,
    size: Size,
    disabled: bool,
    tone: Tone,
    value: usize,
    max: usize,
    accessibility_label: Option<SharedString>,
    on_click: Option<OnClick>,
}

/// What a rating keeps between frames: the value it was given, to see the app change it, the rating set, and the star
/// under the pointer.
struct Kept {
    given: usize,
    value: usize,
    hovered: usize,
}

impl Rating {
    /// Five stars, none filled.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            size: Size::default(),
            disabled: false,
            tone: Tone::Accent,
            value: 0,
            max: 5,
            accessibility_label: None,
            on_click: None,
        }
    }

    /// The tone the filled stars are drawn in: GPUI Kit's `color`, which saseon takes from the theme. The accent unless
    /// told.
    #[must_use]
    pub fn color(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// How many stars are filled, at most [`Self::max`].
    #[must_use]
    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }

    /// How many stars there are, at least one; five unless told.
    #[must_use]
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    /// What a screen reader reads for the row; each star reads as "3 of 5".
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Called with the rating a press set.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The size of a star, as GPUI Kit's own `with_size`, which needs no [`Sizable`] in scope.
    #[must_use]
    pub fn with_size(self, size: impl Into<Size>) -> Self {
        Sizable::with_size(self, size)
    }
}

impl Styled for Rating {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The size of a star: 12, 14, 16 or 20 pixels.
impl Sizable for Rating {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl Rating {
    /// Out of reach, as GPUI Kit's, without [`Disableable`] in scope.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Disableable for Rating {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id;
        let (max, given, disabled) = (self.max, self.value.min(self.max), self.disabled);
        let star = match self.size {
            Size::XSmall => 12.,
            Size::Small => 14.,
            Size::Large => 20.,
            Size::Medium | Size::Size(_) => 16.,
        };
        let kept = window.use_keyed_state(id.clone(), cx, |_, _| Kept {
            given,
            value: given,
            hovered: 0,
        });
        if kept.read(cx).given != given {
            kept.update(cx, |kept, _| {
                kept.given = given;
                kept.value = given;
            });
        }
        let (value, hovered) = {
            let kept = kept.read(cx);
            (kept.value, kept.hovered)
        };
        let lit = theme.tone(self.tone);
        let stars: Vec<gpui::AnyElement> = (1..=max)
            .map(|ix| {
                let filled = ix <= value;
                let focus = window
                    .use_keyed_state(
                        (id.clone(), SharedString::from(format!("star-{ix}"))),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
                    .tab_stop(!disabled);
                let keyboard = focus_visible(&focus, window);
                let color = if filled || ix <= hovered {
                    lit
                } else {
                    theme.muted()
                };
                div()
                    .id(ix)
                    .relative()
                    .flex_none()
                    .p(px(2.))
                    .role(Role::Button)
                    .aria_label(SharedString::from(format!("{ix} of {max}")))
                    .aria_toggled(if filled {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .aria_selected(filled)
                    .child(
                        svg()
                            .path(if filled {
                                IconName::StarFilled.path()
                            } else {
                                IconName::Star.path()
                            })
                            .size(px(star))
                            .text_color(color),
                    )
                    .when(keyboard, |star| {
                        star.child(focus_ring(Radius::Key, theme.ring()))
                    })
                    .when(!disabled, |star| {
                        let on_click = self.on_click.clone();
                        let kept = kept.clone();
                        star.track_focus(&focus)
                            .cursor_pointer()
                            .on_mouse_move(window.listener_for(
                                &kept,
                                move |kept: &mut Kept, _, _, cx| {
                                    if kept.hovered != ix {
                                        kept.hovered = ix;
                                        cx.notify();
                                    }
                                },
                            ))
                            .on_click(move |_: &ClickEvent, window, cx| {
                                let rating = if value >= ix { ix - 1 } else { ix };
                                kept.update(cx, |kept, cx| {
                                    kept.value = rating;
                                    cx.notify();
                                });
                                if let Some(on_click) = &on_click {
                                    on_click(&rating, window, cx);
                                }
                            })
                    })
            })
            .map(|star| {
                if disabled {
                    crate::a11y::disabled(star).into_any_element()
                } else {
                    crate::a11y::brought_into_view(star).into_any_element()
                }
            })
            .collect();
        let selector = id.clone();
        div()
            .id(id)
            .debug_selector(|| selector.to_string())
            .flex_row_dir(cx)
            .flex_nowrap()
            .items_center()
            .role(Role::Group)
            .when_some(
                self.accessibility_label,
                gpui::StatefulInteractiveElement::aria_label,
            )
            .when(disabled, |row| row.opacity(Fade::Disabled.share()))
            .refine_style(&self.style)
            .on_hover(
                window.listener_for(&kept, |kept: &mut Kept, hovered: &bool, _, cx| {
                    if !hovered && kept.hovered != 0 {
                        kept.hovered = 0;
                        cx.notify();
                    }
                }),
            )
            .children(stars)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    struct Probe {
        picks: Rc<RefCell<Vec<usize>>>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let picks = self.picks.clone();
            div()
                .size_full()
                .p(px(8.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .bg(cx.theme().panel())
                .child(
                    Rating::new("rating")
                        .value(3)
                        .accessibility_label("Rating")
                        .on_click(move |rating, _, _| picks.borrow_mut().push(*rating)),
                )
                .child(Rating::new("small").small().value(2).color(Tone::Warning))
                .child(Rating::new("off").value(4).disabled(true))
        }
    }

    crate::test::states!(
        |_, _| Probe {
            picks: Rc::default()
        },
        (160., 96.),
        ["rating", "small", "off"]
    );

    #[gpui::test]
    fn a_press_sets_the_rating_and_the_last_star_takes_one_away(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let picks: Rc<RefCell<Vec<usize>>> = Rc::default();
        let held = picks.clone();
        let (_, mut window) = crate::test::open(cx, move |_, _| Probe { picks: held });
        window.simulate_resize(gpui::size(px(160.), px(96.)));
        window.run_until_parked();
        let row = window.debug_bounds("rating").expect("drawn");
        // The fifth star, then the fifth again.
        let fifth = gpui::point(row.origin.x + px(4. * 20. + 10.), row.center().y);
        window.simulate_click(fifth, Modifiers::none());
        window.run_until_parked();
        window.simulate_click(fifth, Modifiers::none());
        window.run_until_parked();
        assert_eq!(*picks.borrow(), [5, 4]);
    }
}
