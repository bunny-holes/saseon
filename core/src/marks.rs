//! Accessibility properties observed while drawing a test frame.

use std::collections::BTreeSet;

thread_local! {
    /// What `a11y`'s wrappers marked since `marks` last took it: each element's id with its mark.
    static MARKS: std::cell::RefCell<BTreeSet<(String, &'static str)>> =
        const { std::cell::RefCell::new(BTreeSet::new()) };
}

/// Keeps the marks `node` carries for [`marks`], under the id of the element that wrote it: what a UI crate's wrapper
/// that writes a disabled, modal, multiselectable or hidden flag calls, so a test sees the flag GPUI's dump leaves out.
pub fn note_marks(id: Option<gpui::ElementId>, node: &accesskit::Node) {
    let Some(id) = id else {
        return;
    };
    MARKS.with_borrow_mut(|marks| {
        for (on, mark) in [
            (node.is_modal(), "modal"),
            (node.is_hidden(), "hidden"),
            (node.is_disabled(), "disabled"),
            (node.is_multiselectable(), "multiselectable"),
        ] {
            if on {
                marks.insert((id.to_string(), mark));
            }
        }
    });
}

/// What GPUI's dump of the accessibility tree leaves out: the elements saseon marked modal, hidden, multiselectable
/// or disabled through `a11y` since the last call, one a
/// line as `id  mark`, sorted. It empties the record, so call it once before what the test looks at and once after.
/// It holds what this thread wrote; each test runs in a thread of its own.
pub fn marks() -> String {
    let marks = MARKS.with_borrow_mut(std::mem::take);
    let width = marks.iter().map(|(id, _)| id.len()).max().unwrap_or(0);
    marks
        .into_iter()
        .fold(String::new(), |mut text, (id, mark)| {
            use std::fmt::Write as _;
            let _ = writeln!(text, "{id:width$}  {mark}");
            text
        })
}
