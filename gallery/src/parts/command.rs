//! The examples of the command palette.

use saseon::IconName;
use saseon::command::{Command, CommandGroup, CommandItem, CommandState};
use saseon::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, Window,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["palette"];

/// The keys the page lists: those of the search and its list.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Up Down", "next_command"),
    ("Return", "run_command"),
    ("Escape", "clear_or_let_go"),
];

/// The palette's state, made the first time it is drawn.
pub(super) fn prepare(_: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let state = cx.new(|cx| CommandState::new(window, cx));
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<CommandState>().ok())
    else {
        return div().into_any_element();
    };
    div()
        .w_full()
        .max_w(px(360.))
        .child(
            Command::new(&state)
                .placeholder("Type a command or search…")
                .group(
                    CommandGroup::new()
                        .label("Edit")
                        .item(
                            CommandItem::new()
                                .label("Undo")
                                .icon(IconName::Undo)
                                .action(Box::new(Undo)),
                        )
                        .item(CommandItem::new().label("Redo").action(Box::new(Redo)))
                        .item(CommandItem::new().label("Cut").action(Box::new(Cut)))
                        .item(
                            CommandItem::new()
                                .label("Copy")
                                .icon(IconName::Copy)
                                .action(Box::new(Copy)),
                        )
                        .item(CommandItem::new().label("Paste").action(Box::new(Paste)))
                        .item(
                            CommandItem::new()
                                .label("Select all")
                                .action(Box::new(SelectAll)),
                        ),
                )
                .separator()
                .group(
                    CommandGroup::new()
                        .label("Go to")
                        .item(
                            CommandItem::new()
                                .label("Calendar")
                                .icon(IconName::Calendar),
                        )
                        .item(
                            CommandItem::new()
                                .label("Settings")
                                .icon(IconName::Settings)
                                .keywords(["preferences", "options"]),
                        )
                        .item(
                            CommandItem::new()
                                .label("Search")
                                .icon(IconName::Search)
                                .checked(true),
                        ),
                ),
        )
        .into_any_element()
}
