//! The library page: the language on its first page, then the parts by what they are for ([`Group`]), each with its
//! examples live beside their names, as on a data sheet.

use std::cell::Cell;
use std::rc::Rc;

use saseon::ActiveTheme as _;
use saseon::a11y::static_text;
use saseon::icon::IconName;
use saseon::label::Label;
use saseon::motion::PageSlide;
use saseon::scroll::SmoothScrollHandle;
use saseon::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};
use saseon::space::Space;
use saseon::styled::{Side, ThemeStyled as _};
use saseon::text::Step;
use saseon::theme::{Theme, Tone};
use saseon::{
    AnyElement, App, AppContext as _, Axis, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Point, Render, Role, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

use super::{
    GAP, NARROW, PADDING, card, drawing, fills, form, icons, lettering, spacing, steps, tokens,
    type_specimen,
};
use crate::groups::Group;
use crate::parts::{Demo, Part, ROW_PADDING};

/// The width of the list of groups.
const LIST: f32 = 208.;
/// The column of the examples' names, as wide as the longest of them.
const NAMES: f32 = 128.;

/// A part and its examples, each as it was left while its group is on show.
struct Shown {
    part: Part,
    // A control may keep state in GPUI's element tree as well as in its Demo.
    interacted: Rc<Cell<bool>>,
    examples: Vec<(&'static str, Entity<Demo>)>,
}

pub(crate) struct Library {
    /// The group on show; the language when there is none.
    group: Option<Group>,
    leaving: Option<Box<Self>>,
    parts: Vec<Shown>,
    scroll: SmoothScrollHandle,
    previous: Option<(saseon::Size<saseon::Pixels>, saseon::Pixels)>,
    settle: Option<saseon::Task<()>>,
}

impl Library {
    /// The library opened at `group`, or at the language.
    pub(crate) fn new(group: Option<Group>, cx: &mut App) -> Self {
        Self {
            group,
            leaving: None,
            parts: shown(group, cx),
            scroll: SmoothScrollHandle::new(),
            previous: None,
            settle: None,
        }
    }

    /// During a scroll keep the last measured heights outside the viewport. Restore the
    /// complete tab order at rest, and always keep the tree intact for a screen reader.
    fn moving(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let size = window.viewport_size();
        let y = self.scroll.offset().y;
        let previous = self.previous.replace((size, y));
        if window.is_a11y_active()
            || window.last_input_was_keyboard()
            || previous.is_none_or(|(old_size, _)| old_size != size)
        {
            self.settle = None;
            return false;
        }
        if previous != Some((size, y)) {
            self.settle = Some(cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
                _ = this.update(cx, |library, cx| {
                    library.settle = None;
                    cx.notify();
                });
            }));
        }
        self.settle.is_some()
    }

    /// Shows a page from its top. A group has its own heading even when it has children.
    fn open(&mut self, group: Option<Group>, window: &mut Window, cx: &mut Context<Self>) {
        if self.group == group {
            self.scroll.glide_to(Point::default(), window, cx);
        } else {
            let next = self
                .leaving
                .take()
                .filter(|old| old.group == group)
                .map_or_else(|| Self::new(group, cx), |old| *old);
            let mut old = std::mem::replace(self, next);
            old.settle = None;
            self.leaving = Some(Box::new(old));
            cx.notify();
        }
    }

    /// The language and the groups, the one on show with its parts under it.
    fn list(&self, narrow: bool, cx: &Context<Self>) -> impl IntoElement {
        // The mark is on the part the page was taken to, or on the one at its top. The page's first child is its heading:
        // the group's own row has the mark then, and where the list shows no parts.
        let child = self.scroll.target_item();
        let at = child
            .unwrap_or_else(|| self.scroll.top_item())
            .checked_sub(1);
        let row = |id: &'static str, title: &'static str, icon, group| {
            SidebarMenuItem::new(title)
                .id(id)
                .icon(icon)
                .active(self.group == group && (at.is_none() || group.is_none() || narrow))
                .on_click(cx.listener(move |library, _, window, cx| {
                    library.open(group, window, cx);
                }))
        };
        let groups = Group::ALL.map(|group| {
            row(group.name(), group.title(), group.icon(), Some(group))
                .suffix(move |_, cx| {
                    div()
                        .step(Step::Mono)
                        .tone(Tone::Muted, cx.theme())
                        .child(group.parts().len().to_string())
                })
                .when(self.group == Some(group), |row| {
                    row.default_open(true).click_to_toggle(!narrow).children(
                        group.parts().iter().enumerate().map(|(nth, part)| {
                            SidebarMenuItem::new(part.title())
                                .id(format!("go-{}", part.name()))
                                .active(at == Some(nth))
                                .on_click(cx.listener(move |library, _, window, cx| {
                                    library.scroll.glide_to_top_of_item(nth + 1, window, cx);
                                }))
                        }),
                    )
                })
        });
        Sidebar::new("groups").w(px(LIST)).collapsed(narrow).child(
            SidebarMenu::new()
                .child(row("language", "Language", IconName::Palette, None))
                .children(groups),
        )
    }
}

/// The examples of every part of `group`, as they start.
fn shown(group: Option<Group>, cx: &mut App) -> Vec<Shown> {
    let parts = group.map_or(&[][..], Group::parts);
    parts
        .iter()
        .map(|&part| Shown {
            part,
            interacted: Rc::default(),
            examples: part
                .examples()
                .iter()
                .map(|&example| {
                    let demo = cx.new(|_| Demo::new(part, example).in_row());
                    (example, demo)
                })
                .collect(),
        })
        .collect()
}

/// A page's name in the lettering, what it holds in a line, and how much of it there is.
fn heading(
    title: &'static str,
    says: &'static str,
    count: Option<String>,
    narrow: bool,
    theme: &Theme,
) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap_by(Space::Gap)
        .child(
            div()
                .min_w_0()
                .child(static_text(
                    "library-title",
                    title,
                    div()
                        .step(if narrow { Step::Figure } else { Step::Sign })
                        .child(title),
                ))
                .child(static_text(
                    "library-says",
                    says,
                    div().step(Step::Body).tone(Tone::Muted, theme).child(says),
                )),
        )
        .when_some(count, |row, count| {
            row.child(static_text(
                "library-count",
                count.clone(),
                Label::micro(count).text_color(theme.muted()),
            ))
        })
        .into_any_element()
}

/// The language itself: what every part is drawn from. The cards side by side are about as tall as each other.
fn language(theme: &Theme) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .gap(px(GAP))
        .child(card("COLOUR", tokens(theme), theme))
        .child(card("FILLS & TONES", fills(theme), theme))
        .child(card("TYPE", type_specimen(theme), theme))
        .child(card("LETTERING", lettering(theme), theme))
        .child(card("TEXT STEPS", steps(theme), theme))
        .child(card("SPACE", spacing(theme), theme))
        .child(card("FORM", form(theme), theme))
        .child(card("DRAWING", drawing(theme), theme))
        .child(card("ICONS", icons(theme), theme))
        .into_any_element()
}

/// A part: its name over its examples, each beside the name an address takes it by.
fn sheet(shown: &Shown, narrow: bool, theme: &Theme) -> AnyElement {
    let clicked = shown.interacted.clone();
    let keyed = shown.interacted.clone();
    let title = shown.part.title();
    let last = shown.examples.len() - 1;
    div()
        .id(shown.part.name())
        .capture_any_mouse_down(move |_, _, _| clicked.set(true))
        .capture_key_down(move |_, _, _| keyed.set(true))
        .role(Role::Group)
        .aria_label(title.clone())
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .step(Step::Name)
                .pb(px(Space::Near.px()))
                .rule(Side::Bottom, Tone::Hair, theme)
                .child(title),
        )
        .children(shown.examples.iter().enumerate().map(|(at, (name, demo))| {
            div()
                .flex()
                .when(narrow, saseon::Styled::flex_col)
                .when(at < last, |row| row.rule(Side::Bottom, Tone::Faint, theme))
                .child(
                    div()
                        .flex_none()
                        .w(px(NAMES))
                        .pt(px(ROW_PADDING))
                        .child(static_text(
                            format!("{}-{name}", shown.part.name()),
                            *name,
                            div().step(Step::Mono).tone(Tone::Muted, theme).child(*name),
                        )),
                )
                .child(div().flex_1().min_w_0().child(demo.clone()))
        }))
        .into_any_element()
}

impl Library {
    fn page(
        &self,
        moving: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> saseon::Stateful<saseon::Div> {
        let theme = *cx.theme();
        // The list of groups then folds to its icons, and an example stands under its name.
        let narrow = window.viewport_size().width < px(NARROW);
        // What the home indicator covers on a phone; nothing on a desktop.
        let safe = window.insets().safe_area;
        let edge = px(if narrow { Space::Inset.px() } else { PADDING });
        let page = div()
            .id("library")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .gap_by(Space::Wide)
            .pt(px(GAP))
            .pr(edge + safe.right)
            .pb(edge + safe.bottom)
            .pl(edge);
        if let Some(group) = self.group {
            let viewport = self.scroll.bounds();
            let offset = self.scroll.offset().y;
            let count = format!("{} PARTS", self.parts.len());
            page.child(heading(
                group.title(),
                group.says(),
                Some(count),
                narrow,
                &theme,
            ))
            .children(self.parts.iter().enumerate().map(|(ix, part)| {
                if moving
                    && !part.interacted.get()
                    && let Some(bounds) = self.scroll.bounds_for_item(ix + 1)
                    && (bounds.bottom() + offset < viewport.top() - px(GAP)
                        || bounds.top() + offset > viewport.bottom() + px(GAP))
                {
                    return div().flex_none().h(bounds.size.height).into_any_element();
                }
                sheet(part, narrow, &theme)
            }))
        } else {
            page.child(heading(
                "Language",
                "What every part is drawn from.",
                None,
                narrow,
                &theme,
            ))
            .child(language(&theme))
        }
    }
}

impl Render for Library {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = window.viewport_size().width < px(NARROW);
        let safe = window.insets().safe_area;
        let moving = self.group.is_some() && self.moving(window, cx);
        let at = self.group.map_or(0, |group| group as usize + 1);
        let mut slide = PageSlide::new(
            "library-travel",
            at,
            Axis::Vertical,
            self.page(moving, window, cx),
        )
        .paired(window, cx);
        if let (Some(_), Some(old)) = (slide.previous_index(), &self.leaving) {
            slide = slide.outgoing(old.page(true, window, cx));
        } else {
            self.leaving = None;
        }
        div()
            .size_full()
            .flex()
            .pl(safe.left)
            .child(self.list(narrow, cx))
            .child(div().flex_1().min_w_0().h_full().child(slide))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use saseon::assets::Assets;
    use saseon::test::{self, SceneTest, a11y_tree};
    use saseon::theme::{Scheme, ThemeMode};
    use saseon::{Modifiers, TestAppContext, VisualTestContext, size};

    use super::*;
    use crate::WINDOW;

    /// A phone's window.
    const PHONE: (f32, f32) = (390., 780.);

    fn set(look: ThemeMode, cx: &mut App) {
        saseon::init(cx);
        cx.set_global(Theme::new(&Scheme::SASEON, look));
        cx.set_reduce_motion(true);
    }

    fn open(
        cx: &mut TestAppContext,
        group: Option<Group>,
        (width, height): (f32, f32),
    ) -> (Entity<Library>, VisualTestContext) {
        cx.update(|cx| set(ThemeMode::Light, cx));
        cx.update(|cx| test::system(cx, saseon::OperatingSystem::Mac));
        let (library, window) = test::open(cx, move |_, cx| Library::new(group, cx));
        window.simulate_resize(size(px(width), px(height)));
        window.run_until_parked();
        (library, window)
    }

    fn click(window: &mut VisualTestContext, id: &'static str) {
        let at = window.debug_bounds(id).expect(id).center();
        window.simulate_click(at, Modifiers::none());
        window.run_until_parked();
    }

    #[saseon::test]
    fn scrolling_skips_unseen_examples_without_moving_the_page(cx: &mut TestAppContext) {
        cx.disable_accessibility();
        let (library, mut window) = open(cx, Some(Group::Navigation), WINDOW);
        let scroll = library.read_with(&window, |library, _| library.scroll.clone());
        let extent = scroll.max_offset();
        let top = window.debug_bounds("pages-tab-0").expect("the first tab");
        let move_to = |window: &mut VisualTestContext, offset| {
            window.update(|window, _| {
                scroll.set_offset(offset);
                window.refresh();
            });
            window.run_until_parked();
            assert_eq!(scroll.max_offset(), extent);
        };
        move_to(&mut window, -extent);
        assert!(window.debug_bounds("pages-tab-0").is_none());
        assert!(
            window.debug_bounds("Sound").is_some(),
            "the last example stays visible"
        );
        window.executor().advance_clock(Duration::from_millis(120));
        window.run_until_parked();
        assert!(window.debug_bounds("pages-tab-0").is_some());
        move_to(&mut window, Point::default());
        assert_eq!(window.debug_bounds("pages-tab-0"), Some(top));
        assert!(window.debug_bounds("Sound").is_none());
        click(&mut window, "pages-tab-1");
        move_to(&mut window, -extent);
        assert!(
            window.debug_bounds("pages-tab-1").is_some(),
            "keep an interacted sheet mounted"
        );
    }

    #[saseon::test]
    fn a_press_on_a_group_shows_its_parts_and_one_on_a_part_goes_to_it(cx: &mut TestAppContext) {
        let (library, mut window) = open(cx, None, WINDOW);
        for group in Group::ALL {
            click(&mut window, group.name());
            let tree = a11y_tree(&mut window);
            for part in group.parts() {
                let title = format!("Group \"{}\"", part.title());
                assert!(tree.contains(&title), "no {title} in {}", group.name());
            }
        }
        let top = |window: &VisualTestContext| {
            library.read_with(window, |library, _| library.scroll.top_item())
        };
        click(&mut window, "data");
        assert_eq!(top(&window), 0, "a group opens at its heading");
        click(&mut window, "go-table");
        let table = Group::Data.parts().iter().position(|&p| p == Part::Table);
        assert_eq!(Some(top(&window) - 1), table);
        // The chevron folds the list without following the group's own link.
        let position = top(&window);
        for expanded in [false, true] {
            let row = window.debug_bounds("data").expect("the group row");
            let arrow = saseon::point(row.right() - px(15.), row.center().y);
            window.simulate_click(arrow, Modifiers::none());
            window.run_until_parked();
            assert_eq!(window.debug_bounds("go-table").is_some(), expanded);
            assert_eq!(top(&window), position);
        }
        for expanded in [false, true] {
            click(&mut window, "data");
            assert_eq!(window.debug_bounds("go-table").is_some(), expanded);
            assert!(
                a11y_tree(&mut window).contains(&format!("Button \"Data\"  expanded={expanded}"))
            );
            assert_eq!(top(&window), 0, "the row goes to its own heading");
        }
    }

    /// The page runs to a part, and the list marks it from the press on, also when the page ends before the part is at its
    /// top.
    #[saseon::test]
    fn a_press_on_a_part_takes_the_page_and_the_mark_to_it(cx: &mut TestAppContext) {
        let (library, mut window) = open(cx, Some(Group::Overlays), WINDOW);
        window.update(|_, cx| cx.set_reduce_motion(false));
        let marked = |window: &mut VisualTestContext| {
            let tree = a11y_tree(window);
            let rows = tree
                .lines()
                .filter(|line| line.contains("Button") && line.contains("selected=true"));
            let names = rows.filter_map(|line| line.split('"').nth(1).map(str::to_owned));
            names.collect::<Vec<_>>()
        };
        assert_eq!(marked(&mut window), ["Overlays"], "at the page's heading");
        for part in Group::Overlays.parts() {
            let id: &'static str = format!("go-{}", part.name()).leak();
            click(&mut window, id);
            loop {
                assert_eq!(marked(&mut window), [part.title()]);
                window.executor().advance_clock(Duration::from_millis(10));
                if window.update(Window::simulate_next_frame) == 0 {
                    break;
                }
                window.run_until_parked();
            }
        }
        let end = library.read_with(&window, |library, _| {
            library.scroll.offset().y == -library.scroll.max_offset().y
        });
        assert!(end, "the last part is where the page ends");
        click(&mut window, "overlays");
        assert_eq!(marked(&mut window), ["Overlays"]);
    }

    #[saseon::test]
    fn an_example_stays_as_it_is_left_until_its_group_is(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Some(Group::Status), WINDOW);
        let untouched = "Not retried yet";
        assert!(a11y_tree(&mut window).contains(untouched));
        click(&mut window, "retry");
        click(&mut window, "go-meter");
        assert!(!a11y_tree(&mut window).contains(untouched));
        click(&mut window, "data");
        click(&mut window, "status");
        assert!(a11y_tree(&mut window).contains(untouched));
    }

    /// In the gallery's own window and on a phone, where only two months side by side have no room.
    #[saseon::test]
    fn no_example_runs_past_its_row(cx: &mut TestAppContext) {
        for (width, edge, wider) in [
            (WINDOW.0, PADDING, &[][..]),
            (PHONE.0, Space::Inset.px(), &[Part::Calendar][..]),
        ] {
            for group in Group::ALL {
                let (library, mut window) = open(cx, Some(group), (width, 9000.));
                let rows: Vec<_> = library.read_with(&window, |library, _| {
                    // The page's heading is its first child.
                    let places = (1..).map_while(|at: usize| library.scroll.bounds_for_item(at));
                    group.parts().iter().copied().zip(places).collect()
                });
                assert_eq!(rows.len(), group.parts().len());
                let past = window.update(|window, _| {
                    let scale = window.scale_factor();
                    let end = (width - edge + 0.5) * scale;
                    let quads = window.painted_quads();
                    let past = quads.iter().filter(|quad| {
                        quad.bounds.intersect(&quad.content_mask.bounds).right().0 > end
                    });
                    let tops: Vec<f32> = past.map(|quad| quad.bounds.top().0 / scale).collect();
                    rows.iter()
                        .filter(|(_, row)| {
                            let row = f32::from(row.top())..f32::from(row.bottom());
                            tops.iter().any(|top| row.contains(top))
                        })
                        .map(|(part, _)| *part)
                        .collect::<Vec<_>>()
                });
                let known: Vec<_> = wider.iter().filter(|p| group.parts().contains(p)).collect();
                assert_eq!(past.iter().collect::<Vec<_>>(), known, "at {width}");
                window.update(|window, _| window.remove_window());
            }
        }
    }

    #[saseon::test]
    fn a_group_keeps_what_a_screen_reader_is_told(cx: &mut TestAppContext) {
        for (room, name) in [(WINDOW, "window"), (PHONE, "phone")] {
            let (_, mut window) = open(cx, Some(Group::Navigation), room);
            insta::assert_snapshot!(format!("structure_{name}"), a11y_tree(&mut window));
        }
    }

    #[test]
    fn a_group_keeps_its_scene() {
        for (look, (width, height), name) in [
            (ThemeMode::Light, WINDOW, "window"),
            (ThemeMode::Dark, PHONE, "phone"),
        ] {
            let mut scene = SceneTest::new(Assets);
            scene
                .app()
                .update(|cx| test::system(cx, saseon::OperatingSystem::Mac));
            scene.app().update(|cx| set(look, cx));
            insta::assert_snapshot!(
                format!("scene_{name}"),
                scene.draw(size(px(width), px(height)), |_, cx| {
                    cx.new(|cx| Library::new(Some(Group::Navigation), cx))
                })
            );
        }
    }
}
