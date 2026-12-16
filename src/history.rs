//! Histories an app keeps of what a reader did, the behaviour layer's, as GPUI Kit re-exports them.
//!
//! A [`History`] is a browser's trail: the entries from the first to the current one, with those left behind by going
//! back kept for going forward until something new is pushed. An [`UndoHistory`] is an editor's undo and redo: each
//! change is pushed, undone and redone in turn, and changes close in time can be taken as one.
//!
//! ```
//! use saseon::history::History;
//!
//! let mut pages = History::new();
//! pages.push("Settings");
//! pages.push("Network");
//! assert_eq!(pages.back(), Some("Settings"));
//! assert_eq!(pages.forward(), Some("Network"));
//! ```

pub use gpui_base::{History, UndoHistory};

#[cfg(test)]
mod tests {
    use super::History;

    /// Going back keeps the page for going forward; pushing a new one drops it.
    #[test]
    fn a_push_after_going_back_drops_the_way_forward() {
        let mut pages = History::new();
        pages.push("Settings");
        pages.push("Network");
        assert_eq!(pages.back(), Some("Settings"));
        assert!(pages.can_forward());
        pages.push("Display");
        assert!(!pages.can_forward());
        assert_eq!(pages.current(), Some(&"Display"));
    }
}
