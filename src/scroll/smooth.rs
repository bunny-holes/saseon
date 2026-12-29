//! An area that runs to a place, so that the eye keeps where it was and sees which way it goes.

use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Bounds, Pixels, Point, ScrollHandle, Size, Window, point, px};
use gpui_base::ScrollbarHandle;
use gpui_base::motion::Interpolate as _;
use web_time::Instant;

use crate::motion::{Pace, standard};

/// A [`ScrollHandle`] that can also glide: its area runs to a child or an offset over a moment, where
/// `scroll_to_top_of_item` and `set_offset` put it there at once. In everything else it is the `ScrollHandle` it holds,
/// and an element takes it with `track_scroll`.
///
/// The wheel, a hand on the scrollbar and a later glide each take the area over from where it is. Under
/// [`App::reduce_motion`] a glide is a jump.
///
/// ```
/// use saseon::{
///     InteractiveElement as _, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
///     Styled as _, div, px,
/// };
/// use saseon::scroll::SmoothScrollHandle;
///
/// /// A list beside a page: a press on a chapter takes the page to it.
/// fn book(scroll: &SmoothScrollHandle) -> impl IntoElement {
///     let chapters = ["Begin", "Shape", "Colour"];
///     div()
///         .flex()
///         .child(div().children(chapters.iter().enumerate().map(|(at, name)| {
///             let scroll = scroll.clone();
///             div()
///                 .id(*name)
///                 .child(*name)
///                 .on_click(move |_, window, cx| scroll.glide_to_top_of_item(at, window, cx))
///         })))
///         .child(
///             div()
///                 .id("page")
///                 .h(px(240.))
///                 .overflow_y_scroll()
///                 .track_scroll(scroll)
///                 .children(chapters.map(|name| div().child(name))),
///         )
/// }
/// # let _ = book(&SmoothScrollHandle::new());
/// ```
#[derive(Clone, Debug, Default)]
pub struct SmoothScrollHandle {
    area: ScrollHandle,
    /// The last glide, under way or done.
    glide: Rc<Cell<Option<Glide>>>,
}

/// One run of an area to a place.
#[derive(Clone, Copy, Debug)]
struct Glide {
    /// Which glide of its handle it is, so that a frame asked for by an earlier one knows it is over.
    number: usize,
    to: Place,
    /// Where it last put the area. Found elsewhere, the area is in other hands, such as the wheel's.
    at: Point<Pixels>,
    /// Whether a frame has been drawn since it was asked for.
    waited: bool,
    /// How it runs, once it has somewhere to go.
    run: Option<Run>,
}

/// Where a glide goes.
#[derive(Clone, Copy, Debug)]
enum Place {
    Item(usize),
    Offset(Point<Pixels>),
}

#[derive(Clone, Copy, Debug)]
struct Run {
    from: Point<Pixels>,
    since: Instant,
    takes: Duration,
}

impl SmoothScrollHandle {
    /// A handle for an area.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Glides until child `ix` of the area is at its top, or as near to it as the end of the content lets it come. An area
    /// that is not drawn yet, or not with that child, is put there when it is.
    pub fn glide_to_top_of_item(&self, ix: usize, window: &mut Window, cx: &mut App) {
        self.glide(Place::Item(ix), window, cx);
    }

    /// Glides to `offset`, counted as [`ScrollHandle::set_offset`] counts it: zero is the start, and further down is more
    /// negative.
    pub fn glide_to(&self, offset: Point<Pixels>, window: &mut Window, cx: &mut App) {
        self.glide(Place::Offset(offset), window, cx);
    }

    /// The child the last glide went to, or the one at the top of the offset it went to, from its start until something
    /// else moves the area. What marks the child on show, such as a list of chapters beside them, takes it before
    /// [`ScrollHandle::top_item`]: a glide passes others on its way, and the end of the content can stop it before its own
    /// is at the top.
    #[must_use]
    pub fn target_item(&self) -> Option<usize> {
        match self.holding()?.to {
            Place::Item(ix) => Some(ix),
            Place::Offset(offset) => {
                let top = self.area.bounds().top() - self.within(offset).y;
                (0..self.area.children_count()).find(|&ix| {
                    self.area
                        .bounds_for_item(ix)
                        .is_some_and(|child| child.bottom() > top)
                })
            }
        }
    }

    fn glide(&self, to: Place, window: &mut Window, cx: &App) {
        // The wheel moves the area past its end until it is next drawn.
        let at = self.within(self.area.offset());
        self.area.set_offset(at);
        let number = self.glide.get().map_or(0, |last| last.number + 1);
        let at_once = cx.reduce_motion();
        self.glide.set(Some(Glide {
            number,
            to,
            at,
            waited: at_once,
            run: None,
        }));
        if at_once {
            self.step(number, window, cx);
        } else {
            self.step_next_frame(number, window);
        }
    }

    fn step_next_frame(&self, number: usize, window: &Window) {
        let handle = self.clone();
        window.on_next_frame(move |window, cx| handle.step(number, window, cx));
    }

    /// Moves the area on to where glide `number` has it by now, unless the area is no longer its own.
    fn step(&self, number: usize, window: &mut Window, cx: &App) {
        let Some(mut glide) = self.holding().filter(|glide| glide.number == number) else {
            return;
        };
        let now = cx.background_executor().now();
        let to = self.offset_of(glide.to);
        let run = glide.run.or_else(|| self.run(glide.at, to?, now));
        let (Some(run), Some(to)) = (run, to) else {
            if !glide.waited {
                // It is there, or its child is not. The frame about to be drawn may hold what the press added, so it looks
                // once more after it.
                glide.waited = true;
                self.glide.set(Some(glide));
                self.step_next_frame(number, window);
            } else if to.is_none() {
                // GPUI puts the area there when it is drawn with it.
                match glide.to {
                    Place::Item(ix) => self.area.scroll_to_top_of_item(ix),
                    Place::Offset(offset) => self.area.set_offset(offset),
                }
            }
            return;
        };
        let share = if cx.reduce_motion() {
            1.
        } else {
            now.saturating_duration_since(run.since)
                .div_duration_f32(run.takes)
        };
        glide.run = Some(run);
        glide.at = if share < 1. {
            run.from.interpolate(&to, standard(share))
        } else {
            to
        };
        self.area.set_offset(glide.at);
        self.glide.set(Some(glide));
        window.refresh();
        if share < 1. {
            self.step_next_frame(number, window);
        }
    }

    /// The last glide, while the area is where it put it.
    fn holding(&self) -> Option<Glide> {
        self.glide
            .get()
            .filter(|glide| self.area.offset() == self.within(glide.at))
    }

    /// The offset that shows `place`; `None` until the area is drawn with it.
    fn offset_of(&self, place: Place) -> Option<Point<Pixels>> {
        let area = self.area.bounds();
        if area.is_empty() {
            return None;
        }
        Some(self.within(match place {
            Place::Item(ix) => point(
                self.area.offset().x,
                area.top() - self.area.bounds_for_item(ix)?.top(),
            ),
            Place::Offset(offset) => offset,
        }))
    }

    /// `offset`, or the end of the content it is past, as GPUI keeps an area.
    fn within(&self, offset: Point<Pixels>) -> Point<Pixels> {
        let end = self.area.max_offset();
        point(
            offset.x.clamp(-end.x, px(0.)),
            offset.y.clamp(-end.y, px(0.)),
        )
    }

    /// The run between two offsets from `since`, `None` when they are one. It takes a page's pace within what the area
    /// shows at once and longer further off, up to twice it, so that what passes can be seen to.
    fn run(&self, from: Point<Pixels>, to: Point<Pixels>, since: Instant) -> Option<Run> {
        if from == to {
            return None;
        }
        let shown = self.area.bounds().size;
        let far = ((to.x - from.x) / shown.width)
            .abs()
            .max(((to.y - from.y) / shown.height).abs());
        Some(Run {
            from,
            since,
            takes: Pace::Slide.duration().mul_f32(far.sqrt().clamp(1., 2.)),
        })
    }
}

impl Deref for SmoothScrollHandle {
    type Target = ScrollHandle;

    fn deref(&self) -> &ScrollHandle {
        &self.area
    }
}

/// So a scrollbar can be laid over its area.
impl ScrollbarHandle for SmoothScrollHandle {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.area.viewport_bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        self.area.offset()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        self.area.set_offset(offset);
    }

    fn content_size(&self) -> Size<Pixels> {
        self.area.content_size()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        Context, Entity, InteractiveElement as _, IntoElement, Modifiers, ParentElement as _,
        Render, ScrollDelta, ScrollEvent, StatefulInteractiveElement as _, Styled as _,
        TestAppContext, TouchPhase, VisualTestContext, div, size,
    };

    use super::*;
    use crate::theme::{Scheme, Theme, ThemeMode};

    /// The area shows three rows of `ROW` at once.
    const SHOWN: f32 = 3. * ROW;
    const ROW: f32 = 40.;

    struct Probe {
        rows: usize,
        scroll: SmoothScrollHandle,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("area")
                .debug_selector(|| "area".into())
                .h(px(SHOWN))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .children((0..self.rows).map(|row| div().h(px(ROW)).child(format!("Row {row}"))))
        }
    }

    fn open(
        cx: &mut TestAppContext,
        rows: usize,
    ) -> (Entity<Probe>, SmoothScrollHandle, VisualTestContext) {
        cx.update(|cx| cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light)));
        let scroll = SmoothScrollHandle::new();
        let (probe, window) = crate::test::open(cx, {
            let scroll = scroll.clone();
            move |_, _| Probe { rows, scroll }
        });
        window.simulate_resize(size(px(200.), px(SHOWN)));
        window.run_until_parked();
        (probe, scroll, window)
    }

    /// How far down the area is.
    fn down(scroll: &SmoothScrollHandle) -> f32 {
        f32::from(-scroll.area.offset().y)
    }

    /// Lets 10ms pass and draws the frame that was asked for; whether one was.
    fn frame(window: &mut VisualTestContext) -> bool {
        window.executor().advance_clock(Duration::from_millis(10));
        let asked = window.update(Window::simulate_next_frame) > 0;
        window.run_until_parked();
        asked
    }

    /// Where the area is after each frame until no more are asked for.
    fn rest(scroll: &SmoothScrollHandle, window: &mut VisualTestContext) -> Vec<f32> {
        let mut places = Vec::new();
        while frame(window) {
            places.push(down(scroll));
            assert!(places.len() < 200, "it does not come to rest");
        }
        places
    }

    #[gpui::test]
    fn it_runs_to_a_child_and_rests_there(cx: &mut TestAppContext) {
        let (_, scroll, mut window) = open(cx, 40);
        for (row, frames) in [
            // Within what is shown at once, a page's pace: the first frame starts the clock.
            (2, 31),
            // Four times as far as that and more, twice it.
            (32, 61),
        ] {
            window.update(|window, cx| scroll.glide_to_top_of_item(row, window, cx));
            assert_eq!(scroll.target_item(), Some(row));
            let from = down(&scroll);
            let to = row as f32 * ROW;
            let places = rest(&scroll, &mut window);
            assert_eq!(places.len(), frames);
            assert_eq!((places[0], places[frames - 1]), (from, to));
            assert!(places.is_sorted(), "{places:?}");
            let step = |pair: &[f32]| (pair[1] - pair[0]) / (to - from);
            assert!(
                places.windows(2).map(step).all(|step| step < 0.1),
                "{places:?}"
            );
            assert_eq!(scroll.target_item(), Some(row), "and it is there");
        }
        window.update(|window, cx| scroll.glide_to(Point::default(), window, cx));
        assert_eq!(scroll.target_item(), Some(0));
        assert_eq!(rest(&scroll, &mut window).last(), Some(&0.));
    }

    #[gpui::test]
    fn the_end_of_the_content_stops_it(cx: &mut TestAppContext) {
        let (_, scroll, mut window) = open(cx, 10);
        window.update(|window, cx| scroll.glide_to_top_of_item(9, window, cx));
        assert_eq!(rest(&scroll, &mut window).last(), Some(&(7. * ROW)));
        assert_eq!(scroll.target_item(), Some(9));
        assert_eq!(scroll.top_item(), 7, "the child at the top is another");
    }

    #[gpui::test]
    fn the_wheel_and_the_scrollbar_take_the_area_over(cx: &mut TestAppContext) {
        for wheel in [true, false] {
            let (_, scroll, mut window) = open(cx, 40);
            window.update(|window, cx| scroll.glide_to_top_of_item(8, window, cx));
            for _ in 0..12 {
                assert!(frame(&mut window));
            }
            let passed = down(&scroll);
            assert!(passed > 20. && passed < 8. * ROW);
            let up = point(px(0.), px(20.));
            if wheel {
                window.simulate_event(ScrollEvent {
                    position: scroll.bounds().center(),
                    delta: ScrollDelta::Pixels(up),
                    modifiers: Modifiers::default(),
                    touch_phase: TouchPhase::Moved,
                    ..ScrollEvent::default()
                });
            } else {
                // A scrollbar moves the area by the handle it was laid over it with.
                ScrollbarHandle::set_offset(&scroll, ScrollbarHandle::offset(&scroll) + up);
            }
            assert_eq!(scroll.target_item(), None);
            rest(&scroll, &mut window);
            assert!((down(&scroll) - (passed - 20.)).abs() < 0.01);
        }
    }

    #[gpui::test]
    fn a_later_glide_goes_on_from_where_the_area_is(cx: &mut TestAppContext) {
        let (_, scroll, mut window) = open(cx, 40);
        window.update(|window, cx| scroll.glide_to_top_of_item(8, window, cx));
        for _ in 0..12 {
            assert!(frame(&mut window));
        }
        let passed = down(&scroll);
        window.update(|window, cx| scroll.glide_to_top_of_item(1, window, cx));
        assert_eq!(scroll.target_item(), Some(1));
        let places = rest(&scroll, &mut window);
        assert_eq!((places[0], places[places.len() - 1]), (passed, ROW));
        assert!(places.is_sorted_by(|a, b| a >= b), "{places:?}");
    }

    #[gpui::test]
    fn under_reduced_motion_it_jumps(cx: &mut TestAppContext) {
        let (_, scroll, mut window) = open(cx, 40);
        window.update(|window, cx| {
            cx.set_reduce_motion(true);
            scroll.glide_to_top_of_item(8, window, cx);
        });
        assert_eq!(down(&scroll), 8. * ROW);
        assert_eq!(scroll.target_item(), Some(8));
        assert!(!frame(&mut window), "no frame is asked for");
    }

    /// A press can add what it goes to; what never comes is not waited for with frames.
    #[gpui::test]
    fn a_child_that_is_not_there_yet_is_gone_to_when_it_is(cx: &mut TestAppContext) {
        let (probe, scroll, mut window) = open(cx, 4);
        let go = |rows, row, cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                probe.update(cx, |probe, cx| {
                    probe.rows = rows;
                    cx.notify();
                });
                scroll.glide_to_top_of_item(row, window, cx);
            });
        };
        go(20, 8, &mut window);
        let places = rest(&scroll, &mut window);
        assert!(places.iter().any(|&place| place > 0. && place < 8. * ROW));
        assert_eq!(places.last(), Some(&(8. * ROW)));

        go(20, 30, &mut window);
        assert_eq!(rest(&scroll, &mut window).last(), Some(&(8. * ROW)));
        probe.update(&mut window, |probe, cx| {
            probe.rows = 40;
            cx.notify();
        });
        window.run_until_parked();
        assert_eq!(down(&scroll), 30. * ROW);
    }

    #[gpui::test]
    fn an_area_that_is_not_drawn_yet_opens_there(cx: &mut TestAppContext) {
        for still in [false, true] {
            cx.update(|cx| {
                cx.set_global(Theme::new(&Scheme::SASEON, ThemeMode::Light));
                cx.set_reduce_motion(still);
            });
            for to_a_child in [false, true] {
                let scroll = SmoothScrollHandle::new();
                let (_, mut window) = crate::test::open(cx, |_, _| gpui::Empty);
                window.update(|window, cx| {
                    if to_a_child {
                        scroll.glide_to_top_of_item(8, window, cx);
                    } else {
                        scroll.glide_to(point(px(0.), px(-8. * ROW)), window, cx);
                    }
                });
                rest(&scroll, &mut window);
                let (_, window) = crate::test::open(cx, {
                    let scroll = scroll.clone();
                    move |_, _| Probe { rows: 40, scroll }
                });
                window.simulate_resize(size(px(200.), px(SHOWN)));
                window.run_until_parked();
                assert_eq!(down(&scroll), 8. * ROW);
            }
        }
    }
}
