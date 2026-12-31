//! The pointer carries the rows of a menu: which group takes the drop, where the insertion line stands and what the
//! app is told. Each menu is drawn whole and as a virtual list, whose rows have no gap between them.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Bounds, Context, IntoElement, ListAlignment, ListState, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext, VisualTestContext,
    Window, div, point, prelude::FluentBuilder as _, px, size,
};
use gpui_base::LayoutDirection;

use super::LINE;
use crate::sidebar::{SidebarItem as _, SidebarMenu, SidebarMenuItem, SidebarRow};
use crate::test::TestWindowExt as _;
use crate::theme::ActiveTheme as _;

const LEFT: MouseButton = MouseButton::Left;
const WINDOW: Pixels = px(640.);
const MENU: Pixels = px(240.);

/// A row by its name, which is its id too.
#[derive(Clone, Copy)]
struct Row {
    name: &'static str,
    level: usize,
    open: Option<bool>,
    locked: bool,
    fixed: bool,
}

fn row(name: &'static str, level: usize, open: Option<bool>) -> Row {
    Row {
        name,
        level,
        open,
        locked: false,
        fixed: false,
    }
}

fn locked(name: &'static str, level: usize) -> Row {
    Row {
        locked: true,
        ..row(name, level, None)
    }
}

/// Groups that are open, closed, open with nothing but a note, open and empty, disabled, and without a callback.
fn groups() -> Vec<Row> {
    vec![
        row("alpha", 0, Some(true)),
        row("alpha-1", 1, None),
        row("alpha-2", 1, None),
        row("beta", 0, Some(true)),
        row("beta-1", 1, Some(true)),
        row("beta-1-1", 2, None),
        row("beta-2", 1, None),
        row("beta-3", 1, None),
        row("gamma", 0, Some(false)),
        row("delta", 0, Some(true)),
        locked("note", 1),
        row("epsilon", 0, Some(true)),
        locked("zeta", 0),
        Row {
            fixed: true,
            ..row("eta", 0, Some(true))
        },
        row("eta-1", 1, None),
    ]
}

/// What the app was told: the row that was carried, the one it landed beside, and whether past it.
type Told = Rc<RefCell<Vec<(String, &'static str, bool)>>>;

/// A menu at one side of the window, and another menu under it.
struct Shelf {
    rows: Vec<Row>,
    scroll: Option<ListState>,
    height: Pixels,
    /// The space an app leaves above each group but the first.
    apart: Pixels,
    at_the_right: bool,
    told: Told,
}

impl Shelf {
    fn new(rows: Vec<Row>, listed: bool) -> Self {
        Self {
            rows,
            scroll: listed.then(|| ListState::new(0, ListAlignment::Top, px(24.))),
            height: px(480.),
            apart: px(0.),
            at_the_right: false,
            told: Told::default(),
        }
    }

    fn menu(&self, rows: Vec<Row>) -> SidebarMenu {
        let (told, apart) = (self.told.clone(), self.apart);
        let outline = rows
            .iter()
            .map(|row| {
                SidebarRow::new(row.name, row.level)
                    .expanded(row.open)
                    .disabled(row.locked)
            })
            .collect();
        SidebarMenu::from_rows(outline, move |ix, _, _| {
            let (row, told) = (rows[ix], told.clone());
            SidebarMenuItem::new(row.name)
                .when(ix > 0 && row.level == 0, |item| item.mt(apart))
                .when(!row.fixed, |item| {
                    item.on_reorder(move |source, after, _, _| {
                        told.borrow_mut()
                            .push((source.to_string(), row.name, after));
                    })
                })
        })
    }
}

impl Render for Shelf {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = self.menu(self.rows.clone()).w_full();
        let menu = match &self.scroll {
            Some(scroll) => menu.track_scroll(scroll).h_full(),
            None => menu,
        };
        let other = self.menu(vec![row("elsewhere", 0, None)]).w_full();
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(self.at_the_right, gpui::Styled::items_end)
            .child(
                div()
                    .flex()
                    .items_start()
                    .w(MENU)
                    .h(self.height)
                    .child(menu.render("shelf", window, cx)),
            )
            .child(
                div()
                    .flex()
                    .w(MENU)
                    .child(other.render("other", window, cx)),
            )
    }
}

fn open(cx: &mut TestAppContext, shelf: Shelf) -> (VisualTestContext, Told) {
    let told = shelf.told.clone();
    let (_, window) = crate::test::open(cx, move |_, _| shelf);
    window.simulate_resize(size(WINDOW, px(640.)));
    window.run_until_parked();
    (window, told)
}

fn place(window: &mut VisualTestContext, row: &'static str) -> Bounds<Pixels> {
    window.debug_bounds(row).expect(row)
}

#[derive(Clone, Copy, Debug)]
enum Half {
    Upper,
    Lower,
}
use Half::{Lower, Upper};

impl Half {
    /// The middle of this half of a row.
    fn of(self, row: Bounds<Pixels>) -> Point<Pixels> {
        let quarter = row.size.height / 4.;
        let down = match self {
            Upper => -quarter,
            Lower => quarter,
        };
        row.center() + point(px(0.), down)
    }
}

/// Takes hold of `row` and carries it to `to`, with the button still down.
fn carry(window: &mut VisualTestContext, row: &'static str, to: Point<Pixels>) {
    let from = place(window, row).center();
    window.simulate_mouse_down(from, LEFT, Modifiers::none());
    window.simulate_mouse_move(from + point(px(9.), px(0.)), LEFT, Modifiers::none());
    window.simulate_mouse_move(to, LEFT, Modifiers::none());
    window.run_until_parked();
}

fn release(window: &mut VisualTestContext, at: Point<Pixels>) {
    window.simulate_mouse_up(at, LEFT, Modifiers::none());
    window.run_until_parked();
}

fn is_carried(window: &mut VisualTestContext) -> bool {
    window.update(|_, cx| cx.has_active_drag())
}

/// The insertion line of the frame last painted.
fn line(window: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    window.update(|window, cx| {
        let (ring, scale) = (cx.theme().ring(), window.scale_factor());
        let lines: Vec<_> = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background.as_solid() == Some(ring))
            .map(|quad| quad.bounds.map(|side| px(side.as_f32() / scale)))
            // The edge of the preview has the same colour and is a pixel thick. The line can be half a pixel off
            // its own thickness, where a scrolled list puts it between two pixels of the screen.
            .filter(|line| (line.size.height - LINE).abs() < px(0.75) && line.size.width > px(20.))
            .collect();
        assert!(lines.len() < 2, "one line at a time: {lines:?}");
        lines.first().copied()
    })
}

/// The line stands halfway between two rows, as wide as the row it is a sibling's.
#[track_caller]
fn stands_between(
    window: &mut VisualTestContext,
    [above, below]: [&'static str; 2],
    sibling: &'static str,
) {
    let line = line(window).expect("an insertion line");
    let (above, below) = (place(window, above), place(window, below));
    let sibling = place(window, sibling);
    assert_eq!(line.center().y, (above.bottom() + below.top()) / 2.);
    assert_eq!(
        (line.left(), line.right()),
        (sibling.left(), sibling.right())
    );
}

#[gpui::test]
fn a_drop_past_the_last_child_goes_after_the_whole_group(cx: &mut TestAppContext) {
    for listed in [false, true] {
        let (mut window, told) = open(cx, Shelf::new(groups(), listed));
        let to = Lower.of(place(&mut window, "beta-3"));
        carry(&mut window, "alpha", to);
        stands_between(&mut window, ["beta-3", "gamma"], "beta");
        assert!(told.borrow().is_empty(), "nothing moves before the release");
        release(&mut window, to);
        assert_eq!(told.take(), [("alpha".to_owned(), "beta", true)]);
        assert_eq!(line(&mut window), None);
        assert!(!is_carried(&mut window));
    }
}

#[gpui::test]
fn a_group_takes_the_drop_at_its_nearer_end(cx: &mut TestAppContext) {
    let cases = [
        // Five rows, of which `beta-1-1` is in the middle.
        ("beta", Upper, ["alpha-2", "beta"], "beta", false),
        ("beta", Lower, ["alpha-2", "beta"], "beta", false),
        ("beta-1", Lower, ["alpha-2", "beta"], "beta", false),
        ("beta-1-1", Upper, ["alpha-2", "beta"], "beta", false),
        ("beta-1-1", Lower, ["beta-3", "gamma"], "beta", true),
        ("beta-2", Upper, ["beta-3", "gamma"], "beta", true),
        ("beta-3", Upper, ["beta-3", "gamma"], "beta", true),
        // Closed. Before it is the same place as after the group above.
        ("gamma", Upper, ["beta-3", "gamma"], "gamma", false),
        ("gamma", Lower, ["gamma", "delta"], "gamma", true),
        // The note in an empty group is locked, the group is not.
        ("delta", Lower, ["gamma", "delta"], "delta", false),
        ("note", Upper, ["note", "epsilon"], "delta", true),
        // Open, with no row in it.
        ("epsilon", Upper, ["note", "epsilon"], "epsilon", false),
        ("epsilon", Lower, ["epsilon", "zeta"], "epsilon", true),
    ];
    for listed in [false, true] {
        let (mut window, told) = open(cx, Shelf::new(groups(), listed));
        for (over, half, between, sibling, after) in cases {
            let to = half.of(place(&mut window, over));
            carry(&mut window, "alpha", to);
            stands_between(&mut window, between, sibling);
            release(&mut window, to);
            assert_eq!(
                told.take(),
                [("alpha".to_owned(), sibling, after)],
                "{half:?} half of {over}"
            );
        }
    }
}

#[gpui::test]
fn a_child_lands_among_its_siblings_in_either_direction(cx: &mut TestAppContext) {
    for (listed, direction) in [
        (false, LayoutDirection::Ltr),
        (true, LayoutDirection::Ltr),
        (true, LayoutDirection::Rtl),
    ] {
        let (mut window, told) = open(cx, Shelf::new(groups(), listed));
        window.update(|_, cx| direction.set_global(cx));
        window.run_until_parked();
        for (carried, over, between, sibling) in [
            // A child with rows of its own is a group too.
            ("beta-3", "beta-1-1", ["beta-1-1", "beta-2"], "beta-1"),
            // The place is the one after all of `beta`. The line says which level it is for.
            ("beta-1", "beta-3", ["beta-3", "gamma"], "beta-3"),
        ] {
            let to = Lower.of(place(&mut window, over));
            carry(&mut window, carried, to);
            stands_between(&mut window, between, sibling);
            release(&mut window, to);
            assert_eq!(told.take(), [(carried.to_owned(), sibling, true)]);
        }
    }
}

#[gpui::test]
fn what_may_not_move_there_has_no_line_and_no_drop(cx: &mut TestAppContext) {
    for listed in [false, true] {
        let (mut window, told) = open(cx, Shelf::new(groups(), listed));
        for (carried, over) in [
            // A child stays under its parent.
            ("alpha-1", "alpha"),
            ("alpha-1", "beta"),
            ("alpha-1", "beta-1"),
            ("alpha-1", "beta-3"),
            ("alpha-1", "gamma"),
            ("alpha-1", "note"),
            ("beta-1-1", "beta-2"),
            // A group does not land on itself or in itself.
            ("beta", "beta"),
            ("beta", "beta-1-1"),
            ("beta", "beta-3"),
            // Neither a disabled group nor one without a callback takes it, on any of its rows.
            ("alpha", "zeta"),
            ("alpha", "eta"),
            ("alpha", "eta-1"),
            // Nor does another menu.
            ("alpha", "elsewhere"),
            ("alpha-1", "elsewhere"),
            ("elsewhere", "alpha"),
        ] {
            for half in [Upper, Lower] {
                let to = half.of(place(&mut window, over));
                carry(&mut window, carried, to);
                assert!(is_carried(&mut window), "{carried}");
                assert_eq!(
                    line(&mut window),
                    None,
                    "{carried} on the {half:?} half of {over}"
                );
                release(&mut window, to);
                assert!(
                    told.borrow().is_empty(),
                    "{carried} on the {half:?} half of {over}"
                );
            }
        }
        for stays in ["zeta", "eta", "note"] {
            let to = Lower.of(place(&mut window, "beta-3"));
            carry(&mut window, stays, to);
            assert!(!is_carried(&mut window), "{stays}");
            release(&mut window, to);
        }
    }
}

/// Change the source while the pointer stays on the last child of an expanded sibling.
/// Another movable row can occupy the old index, or the same id can now be under a different parent.
#[gpui::test]
fn a_drop_checks_the_source_again_after_the_outline_changes(cx: &mut TestAppContext) {
    let start = [
        row("parent", 0, Some(true)),
        row("target", 1, Some(true)),
        row("last-child", 2, None),
        row("between", 1, None),
    ];
    let source = row("source", 1, None);
    let peer = row("peer", 1, None);
    let other = row("other", 0, Some(true));
    let fixed = Row {
        fixed: true,
        ..source
    };
    for listed in [false, true] {
        for (change, rest, allowed) in [
            ("disabled", vec![locked("source", 1), peer, other], false),
            ("no callback", vec![fixed, peer, other], false),
            ("removed", vec![peer, other], false),
            ("new parent", vec![peer, other, source], false),
            ("same parent", vec![peer, source, other], true),
        ] {
            let rows = start.into_iter().chain([source, peer, other]).collect();
            let shelf = Shelf::new(rows, listed);
            let told = shelf.told.clone();
            let (view, mut window) = crate::test::open(cx, move |_, _| shelf);
            window.simulate_resize(size(WINDOW, px(640.)));
            window.run_until_parked();
            let to = Lower.of(place(&mut window, "last-child"));
            carry(&mut window, "source", to);
            stands_between(&mut window, ["last-child", "between"], "target");
            view.update(&mut window, |shelf, cx| {
                shelf.rows = start.into_iter().chain(rest).collect();
                cx.notify();
            });
            window.run_until_parked();
            assert!(is_carried(&mut window), "{change}");
            assert_eq!(line(&mut window).is_some(), allowed, "{change}");
            release(&mut window, to);
            if allowed {
                assert_eq!(told.take(), [("source".to_owned(), "target", true)]);
            } else {
                assert!(told.borrow().is_empty(), "{change}");
            }
        }
    }
}

#[gpui::test]
fn the_space_above_a_group_is_part_of_it_and_holds_the_line(cx: &mut TestAppContext) {
    for listed in [false, true] {
        let mut shelf = Shelf::new(groups(), listed);
        shelf.apart = px(10.);
        let (mut window, told) = open(cx, shelf);
        let (above, below) = (
            place(&mut window, "beta-3").bottom(),
            place(&mut window, "gamma").top(),
        );
        assert!(below - above >= px(10.));
        let between = point(MENU / 2., (above + below) / 2.);
        let past = Lower.of(place(&mut window, "beta-3"));
        // From either side of the space the same place has the same line, clear of both rows.
        for (to, sibling, after) in [(between, "gamma", false), (past, "beta", true)] {
            carry(&mut window, "alpha", to);
            stands_between(&mut window, ["beta-3", "gamma"], sibling);
            let line = line(&mut window).expect("an insertion line");
            assert!(line.top() >= above && line.bottom() <= below, "{line:?}");
            release(&mut window, to);
            assert_eq!(told.take(), [("alpha".to_owned(), sibling, after)]);
        }
    }
}

#[gpui::test]
fn the_room_under_the_last_row_is_after_the_last_group(cx: &mut TestAppContext) {
    let rows = vec![
        row("alpha", 0, Some(true)),
        row("alpha-1", 1, None),
        row("beta", 0, Some(true)),
        row("beta-1", 1, None),
    ];
    let (mut window, told) = open(cx, Shelf::new(rows, true));
    let last = place(&mut window, "beta-1");
    let under = point(last.center().x, last.bottom() + px(60.));
    carry(&mut window, "alpha", under);
    let shown = line(&mut window).expect("an insertion line");
    assert_eq!(shown.bottom(), last.bottom());
    assert_eq!(shown.left(), place(&mut window, "beta").left());
    release(&mut window, under);
    assert_eq!(told.take(), [("alpha".to_owned(), "beta", true)]);
    // It is not after a group that ends further up.
    carry(&mut window, "alpha-1", under);
    assert_eq!(line(&mut window), None);
    release(&mut window, under);
    assert!(told.borrow().is_empty());
}

/// A tick of the timer that scrolls the list.
fn tick(window: &mut VisualTestContext) {
    window.executor().advance_clock(Duration::from_millis(16));
    window.run_until_parked();
}

/// Names a test makes up, one for each of `count` rows.
fn names(of: &str, count: usize) -> Vec<&'static str> {
    (0..count).map(|n| &*format!("{of}-{n}").leak()).collect()
}

#[gpui::test]
fn the_line_keeps_to_the_rows_that_scroll_under_a_still_pointer(cx: &mut TestAppContext) {
    let names = names("group", 60);
    let rows = names.iter().map(|&name| row(name, 0, None)).collect();
    let mut shelf = Shelf::new(rows, true);
    shelf.height = px(200.);
    let (mut window, told) = open(cx, shelf);
    let edge = point(MENU / 2., px(197.));
    carry(&mut window, names[0], edge);
    let mut landed = "";
    for _ in 0..14 {
        tick(&mut window);
        let (name, under) = names
            .iter()
            .filter_map(|&name| Some((name, window.debug_bounds(name)?)))
            .find(|(_, row)| row.top() <= edge.y && edge.y < row.bottom())
            .expect("a row under the pointer");
        let end = if edge.y < under.center().y {
            under.top()
        } else {
            under.bottom()
        };
        // At the edge of the list the line is inside it.
        let seen = end.min(px(200.) - LINE / 2.);
        let line = line(&mut window).expect("an insertion line");
        assert!((line.center().y - seen).abs() <= px(1.), "{line:?} {end:?}");
        landed = name;
    }
    assert!(
        window.debug_bounds(names[0]).is_none(),
        "the carried row is out of view"
    );
    release(&mut window, edge);
    let told = told.take();
    assert_eq!(told.len(), 1);
    assert_eq!((told[0].0.as_str(), told[0].1), (names[0], landed));
}

/// A group taller than the list, between two rows.
fn tall(cx: &mut TestAppContext) -> (VisualTestContext, Told) {
    let mut rows = vec![row("first", 0, None), row("tall", 0, Some(true))];
    rows.extend(names("tall", 30).into_iter().map(|name| row(name, 1, None)));
    rows.push(row("last", 0, None));
    let mut shelf = Shelf::new(rows, true);
    shelf.height = px(200.);
    open(cx, shelf)
}

#[gpui::test]
fn a_group_takes_no_drop_while_its_nearer_end_is_out_of_view(cx: &mut TestAppContext) {
    let (mut window, told) = tall(cx);
    carry(&mut window, "first", point(MENU / 2., px(197.)));
    for _ in 0..12 {
        tick(&mut window);
    }
    assert!(window.debug_bounds("tall").is_none());
    let middle = point(MENU / 2., px(100.));
    window.simulate_mouse_move(middle, LEFT, Modifiers::none());
    assert!(is_carried(&mut window));
    assert_eq!(line(&mut window), None);
    release(&mut window, middle);
    assert!(told.borrow().is_empty());
}

#[gpui::test]
fn scrolling_to_the_end_of_a_tall_group_lands_after_it(cx: &mut TestAppContext) {
    let (mut window, told) = tall(cx);
    carry(&mut window, "first", point(MENU / 2., px(197.)));
    for _ in 0..80 {
        tick(&mut window);
    }
    let to = Lower.of(place(&mut window, "tall-29"));
    window.simulate_mouse_move(to, LEFT, Modifiers::none());
    window.run_until_parked();
    let shown = line(&mut window).expect("an insertion line");
    let (above, below) = (place(&mut window, "tall-29"), place(&mut window, "last"));
    let seam = (above.bottom() + below.top()) / 2.;
    assert!((shown.center().y - seam).abs() <= px(1.), "{shown:?}");
    // The head of the group is out of view, and the line is still at its level.
    assert!(window.debug_bounds("tall").is_none());
    assert_eq!((shown.left(), shown.right()), (below.left(), below.right()));
    release(&mut window, to);
    assert_eq!(told.take(), [("first".to_owned(), "tall", true)]);
}

#[gpui::test]
fn a_cancelled_drag_takes_its_line_and_its_preview_along(cx: &mut TestAppContext) {
    let (mut window, told) = open(cx, Shelf::new(groups(), true));
    let to = Lower.of(place(&mut window, "gamma"));
    carry(&mut window, "alpha", to);
    assert!(line(&mut window).is_some());
    window.update(|window, cx| assert!(cx.stop_active_drag(window)));
    window.run_until_parked();
    assert_eq!(line(&mut window), None);
    assert_eq!(window.debug_bounds("sidebar-drag-preview"), None);
    release(&mut window, to);
    assert!(told.borrow().is_empty());
}

#[gpui::test]
fn the_preview_stands_clear_of_the_menu(cx: &mut TestAppContext) {
    for at_the_right in [false, true] {
        let mut shelf = Shelf::new(groups(), true);
        shelf.at_the_right = at_the_right;
        let (mut window, _) = open(cx, shelf);
        let under = place(&mut window, "gamma");
        carry(&mut window, "alpha", under.center());
        let shown = window.update(|window, _| window.find("sidebar-drag-preview").bounds());
        assert_eq!(
            window.debug_bounds("sidebar-drag-preview"),
            Some(shown),
            "a test finds the outermost box by either name"
        );
        if at_the_right {
            assert!(shown.right() < under.left(), "{shown:?} {under:?}");
        } else {
            assert!(shown.left() > under.right(), "{shown:?} {under:?}");
        }
        assert!(shown.left() >= px(0.) && shown.right() <= WINDOW);
        assert!(shown.top() < under.center().y && under.center().y < shown.bottom());
        // Away from the menu it goes with the pointer, and stays in the window.
        let away = point(WINDOW / 2., px(600.));
        window.simulate_mouse_move(away, LEFT, Modifiers::none());
        let shown = window.update(|window, _| window.find("sidebar-drag-preview").bounds());
        assert!(
            shown.left() >= away.x && shown.right() <= WINDOW,
            "{shown:?}"
        );
        release(&mut window, away);
        window.update(|window, _| {
            assert!(window.try_find("sidebar-drag-preview").is_none());
        });
    }
}
